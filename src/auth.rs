//! Rust port of CastDooAuthGate's Supabase challenge/login protocol.
//! The original Supabase Edge Function contract and proof-of-work format are retained.

use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::fmt;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub const SUPABASE_URL: &str = "https://gpqvxqtqqsqfheecermk.supabase.co";
pub const SUPABASE_FUNCTION: &str = "https://gpqvxqtqqsqfheecermk.supabase.co/functions/v1/castdoo-social";
pub const SUPABASE_PUBLISHABLE_KEY: &str = "sb_publishable_E0oh5JkKpt69FrB4_1V_AQ_9uXgOgVr";
pub const TERMS_VERSION: &str = "1.0";
pub const TERMS_URL: &str = "https://playovia.xyz/castdoo-terms.html";
pub const PRIVACY_URL: &str = "https://playovia.xyz/castdoo-privacy.html";
pub const DEVICE_ID_FALLBACK: &str = "castdoo-android-device";
pub const PROOF_SEARCH_LIMIT: u64 = 20_000_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthError { pub code: String }
impl AuthError { pub fn new(code: impl Into<String>) -> Self { Self { code: code.into() } } }
impl fmt::Display for AuthError {
    fn fmt(&self, f:&mut fmt::Formatter<'_>)->fmt::Result { write!(f,"{}",self.code) }
}
impl std::error::Error for AuthError {}

#[derive(Debug, Clone, PartialEq)]
pub struct AuthSession {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_at: u64,
    pub profile: Value,
}

#[derive(Debug, Clone)]
pub struct SignupInput<'a> {
    pub email: &'a str,
    pub username: &'a str,
    pub display_name: &'a str,
    pub password: &'a str,
    pub device_id: &'a str,
}

pub fn password_is_valid(value:&str)->bool {
    value.chars().count()>=8
        && value.chars().any(|c| c.is_uppercase())
        && value.chars().any(|c| c.is_lowercase())
        && value.chars().any(|c| c.is_ascii_digit())
}
pub fn username_is_valid(value:&str)->bool {
    let n=value.chars().count();
    (3..=24).contains(&n) && value.chars().all(|c| c.is_ascii_alphanumeric() || c=='.' || c=='_')
}
pub fn device_id_or_fallback(android_id:Option<&str>)->String {
    android_id.filter(|id|id.chars().count()>=16).unwrap_or(DEVICE_ID_FALLBACK).to_string()
}
pub fn challenge_payload(device_id:&str)->Value { json!({"action":"challenge","device_id":device_id}) }
pub fn login_payload(identifier:&str,password:&str)->Value {
    json!({"action":"login","identifier":identifier.trim(),"password":password})
}
pub fn signup_payload(input:&SignupInput<'_>,nonce:&str,proof:&str)->Value {
    let username=input.username.trim();
    let display_name=if input.display_name.trim().is_empty(){username}else{input.display_name.trim()};
    json!({
        "action":"signup",
        "email":input.email.trim(),
        "username":username,
        "display_name":display_name,
        "password":input.password,
        "device_id":input.device_id,
        "challenge_nonce":nonce,
        "proof":proof
    })
}

pub fn solve_proof(nonce:&str,device_id:&str)->Result<String,AuthError> {
    solve_proof_with_limit(nonce,device_id,PROOF_SEARCH_LIMIT)
}
fn solve_proof_with_limit(nonce:&str,device_id:&str,limit:u64)->Result<String,AuthError> {
    let mut hasher=Sha256::new();
    for counter in 0..limit {
        hasher.update(format!("{nonce}:{device_id}:{counter}").as_bytes());
        let digest=hasher.finalize_reset();
        if digest[0]==0 && digest[1]==0 { return Ok(counter.to_string()); }
    }
    Err(AuthError::new("SECURITY_CHECK_TIMEOUT"))
}

fn now_epoch()->u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()
}
pub fn parse_session(response:&Value)->Result<AuthSession,AuthError> {
    let session=response.get("session").ok_or_else(||AuthError::new("SESSION_MISSING"))?;
    let access=session.get("access_token").and_then(Value::as_str).unwrap_or_default();
    let refresh=session.get("refresh_token").and_then(Value::as_str).unwrap_or_default();
    if access.is_empty() || refresh.is_empty() { return Err(AuthError::new("SESSION_MISSING")); }
    let expires_at=session.get("expires_at").and_then(Value::as_u64)
        .unwrap_or_else(||now_epoch()+session.get("expires_in").and_then(Value::as_u64).unwrap_or(3600));
    let mut profile=response.get("profile").cloned().unwrap_or_else(||json!({}));
    if !profile.is_object() { profile=json!({}); }
    if let Some(user)=response.get("user") {
        if let Some(email)=user.get("email").and_then(Value::as_str).filter(|v|!v.is_empty()) {
            profile["email"]=Value::String(email.to_string());
        }
        if let Some(created)=user.get("created_at").and_then(Value::as_str).filter(|v|!v.is_empty()) {
            profile["created_at"]=Value::String(created.to_string());
        }
    }
    Ok(AuthSession{access_token:access.into(),refresh_token:refresh.into(),expires_at,profile})
}

#[derive(Clone)]
pub struct SupabaseAuthClient { agent:ureq::Agent }
impl Default for SupabaseAuthClient {
    fn default()->Self {
        Self{agent:ureq::AgentBuilder::new()
            .timeout_connect(Duration::from_secs(15))
            .timeout_read(Duration::from_secs(30))
            .build()}
    }
}
impl SupabaseAuthClient {
    pub fn call_function(&self,payload:&Value)->Result<Value,AuthError> {
        let response=self.agent.post(SUPABASE_FUNCTION)
            .set("apikey",SUPABASE_PUBLISHABLE_KEY)
            .set("Content-Type","application/json")
            .send_json(payload);
        let body=match response {
            Ok(response)=>response.into_string().map_err(|_|AuthError::new("NETWORK_ERROR"))?,
            Err(ureq::Error::Status(_,response))=>{
                let body=response.into_string().unwrap_or_default();
                let parsed:Value=serde_json::from_str(&body).unwrap_or_else(|_|json!({}));
                return Err(AuthError::new(parsed.get("error").and_then(Value::as_str).unwrap_or("NETWORK_ERROR")));
            },
            Err(_)=>return Err(AuthError::new("NETWORK_ERROR")),
        };
        serde_json::from_str(&body).map_err(|_|AuthError::new("INVALID_SERVER_RESPONSE"))
    }

    pub fn login(&self,identifier:&str,password:&str)->Result<AuthSession,AuthError> {
        let response=self.call_function(&login_payload(identifier,password))?;
        parse_session(&response)
    }

    pub fn signup(&self,input:&SignupInput<'_>)->Result<AuthSession,AuthError> {
        if !username_is_valid(input.username.trim()) { return Err(AuthError::new("INVALID_USERNAME")); }
        if !password_is_valid(input.password) { return Err(AuthError::new("WEAK_PASSWORD")); }
        let challenge=self.call_function(&challenge_payload(input.device_id))?;
        let nonce=challenge.get("nonce").and_then(Value::as_str).ok_or_else(||AuthError::new("CHALLENGE_INVALID"))?;
        let proof=solve_proof(nonce,input.device_id)?;
        let response=self.call_function(&signup_payload(input,nonce,&proof))?;
        parse_session(&response)
    }

    pub fn refresh(&self,refresh_token:&str)->Result<AuthSession,AuthError> {
        let url=format!("{SUPABASE_URL}/auth/v1/token?grant_type=refresh_token");
        let response=self.agent.post(&url)
            .set("apikey",SUPABASE_PUBLISHABLE_KEY)
            .set("Content-Type","application/json")
            .send_json(json!({"refresh_token":refresh_token}));
        let body=match response {
            Ok(response)=>response.into_string().map_err(|_|AuthError::new("NETWORK_ERROR"))?,
            Err(ureq::Error::Status(_,response))=>{
                let body=response.into_string().unwrap_or_default();
                let parsed:Value=serde_json::from_str(&body).unwrap_or_else(|_|json!({}));
                return Err(AuthError::new(parsed.get("error_code").or_else(||parsed.get("error")).and_then(Value::as_str).unwrap_or("INVALID_CREDENTIALS")));
            },
            Err(_)=>return Err(AuthError::new("NETWORK_ERROR")),
        };
        let renewed:Value=serde_json::from_str(&body).map_err(|_|AuthError::new("INVALID_SERVER_RESPONSE"))?;
        let mut wrapped=json!({"session":renewed.clone(),"profile":{}});
        if let Some(user)=renewed.get("user") { wrapped["user"]=user.clone(); }
        parse_session(&wrapped)
    }
}

pub fn friendly_auth_error(code:&str)->&'static str {
    match code {
        "INVALID_CREDENTIALS"=>"Email/username or password is incorrect.",
        "INVALID_EMAIL"=>"Enter a valid email address.",
        "INVALID_USERNAME"=>"Username must be 3–24 letters, numbers, dots or underscores.",
        "WEAK_PASSWORD"=>"Use 8+ characters with uppercase, lowercase and a number.",
        "USERNAME_TAKEN"=>"That username is already taken. Try another.",
        "RATE_LIMITED"=>"Too many signup attempts. Please try again later.",
        "CHALLENGE_INVALID"|"CHALLENGE_REQUIRED"=>"Security check expired. Please try again.",
        "SECURITY_CHECK_TIMEOUT"=>"Could not complete the security check. Try again.",
        "SESSION_MISSING"=>"Account created, but the session could not be saved. Please sign in.",
        _=>"Sign in failed. Please check your details and try again.",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn password_rules_match_existing_castdoo_gate() {
        assert!(password_is_valid("CastDoo123"));
        assert!(!password_is_valid("castdoo123"));
        assert!(!password_is_valid("CASTDOO123"));
        assert!(!password_is_valid("CastDoo"));
    }
    #[test] fn username_rules_match_existing_edge_function_contract() {
        assert!(username_is_valid("creator_2026"));
        assert!(username_is_valid("abc.name"));
        assert!(!username_is_valid("ab"));
        assert!(!username_is_valid("bad name"));
    }
    #[test] fn signup_payload_preserves_original_edge_function_keys() {
        let input=SignupInput{email:" a@b.com ",username:" gamer ",display_name:" ",password:"CastDoo123",device_id:"device-1234567890"};
        let body=signup_payload(&input,"nonce","42");
        assert_eq!(body["action"],"signup");
        assert_eq!(body["username"],"gamer");
        assert_eq!(body["display_name"],"gamer");
        assert_eq!(body["challenge_nonce"],"nonce");
    }
    #[test] fn session_parse_keeps_refresh_and_profile_metadata() {
        let value=json!({"session":{"access_token":"access","refresh_token":"refresh","expires_in":3600},"user":{"email":"a@b.com","created_at":"now"},"profile":{"username":"gamer"}});
        let session=parse_session(&value).unwrap();
        assert_eq!(session.access_token,"access");
        assert_eq!(session.refresh_token,"refresh");
        assert_eq!(session.profile["email"],"a@b.com");
        assert_eq!(session.profile["username"],"gamer");
    }
    #[test] fn proof_matches_two_zero_byte_sha256_rule() {
        let proof=solve_proof_with_limit("nonce","device",200_000).unwrap();
        let hash=Sha256::digest(format!("nonce:device:{proof}").as_bytes());
        assert_eq!(&hash[..2],&[0,0]);
    }
}
