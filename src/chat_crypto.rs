//! Rust port of CastDooChatCrypto cryptographic formats.
//! Android Keystore integration is deliberately a separate provider boundary: master key bytes
//! must be supplied by an Android Keystore adapter and must never be persisted in plaintext.

use aes_gcm::{Aes256Gcm, KeyInit, Nonce, aead::{Aead, Payload}};
use base64::{Engine as _, engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD}};
use hkdf::Hkdf;
use p256::{PublicKey, SecretKey, ecdh::diffie_hellman, pkcs8::{DecodePrivateKey, DecodePublicKey, EncodePrivateKey, EncodePublicKey}};
use rand_core::{OsRng, RngCore};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::fmt;

pub const AAD_PREFIX:&str="CastDoo-E2EE-v1|";
pub const GROUP_AAD_PREFIX:&str="CastDoo-Group-v1|";
pub const ENVELOPE_VERSION:u8=1;

#[derive(Debug,Clone,PartialEq,Eq)]
pub struct CryptoError(pub String);
impl fmt::Display for CryptoError { fn fmt(&self,f:&mut fmt::Formatter<'_>)->fmt::Result{f.write_str(&self.0)} }
impl std::error::Error for CryptoError {}
fn err(code:&str)->CryptoError{CryptoError(code.into())}

#[derive(Debug,Clone,PartialEq,Eq)]
pub struct IdentityKeyMaterial { pub public_key_b64:String,pub private_key_pkcs8_b64:String }

pub fn generate_identity_keypair()->Result<IdentityKeyMaterial,CryptoError>{
    let secret=SecretKey::random(&mut OsRng);
    let public_der=secret.public_key().to_public_key_der().map_err(|_|err("KEY_ENCODE_FAILED"))?;
    let private_der=secret.to_pkcs8_der().map_err(|_|err("KEY_ENCODE_FAILED"))?;
    Ok(IdentityKeyMaterial{
        public_key_b64:STANDARD.encode(public_der.as_bytes()),
        private_key_pkcs8_b64:STANDARD.encode(private_der.as_bytes())
    })
}

pub fn peer_fingerprint(public_key_b64:&str)->Result<String,CryptoError>{
    let bytes=STANDARD.decode(public_key_b64).map_err(|_|err("INVALID_PUBLIC_KEY"))?;
    Ok(URL_SAFE_NO_PAD.encode(Sha256::digest(bytes)))
}

/// Trust-on-first-use helper. Callers persist this fingerprint and compare it on every key refresh.
pub fn peer_key_matches(existing_fingerprint:Option<&str>,incoming_public_key_b64:&str)->Result<bool,CryptoError>{
    let incoming=peer_fingerprint(incoming_public_key_b64)?;
    Ok(existing_fingerprint.map(|v|v==incoming).unwrap_or(true))
}

fn derive_key(shared:&[u8],salt:&[u8],info:&[u8])->Result<[u8;32],CryptoError>{
    let hk=Hkdf::<Sha256>::new(Some(salt),shared);
    let mut key=[0u8;32];
    hk.expand(info,&mut key).map_err(|_|err("KEY_DERIVATION_FAILED"))?;
    Ok(key)
}
fn random_bytes<const N:usize>()->[u8;N]{let mut out=[0u8;N];OsRng.fill_bytes(&mut out);out}
fn decode_public(encoded:&str)->Result<PublicKey,CryptoError>{
    let der=STANDARD.decode(encoded).map_err(|_|err("INVALID_PUBLIC_KEY"))?;
    PublicKey::from_public_key_der(&der).map_err(|_|err("INVALID_PUBLIC_KEY"))
}
fn decode_private(encoded:&str)->Result<SecretKey,CryptoError>{
    let der=STANDARD.decode(encoded).map_err(|_|err("INVALID_PRIVATE_KEY"))?;
    SecretKey::from_pkcs8_der(&der).map_err(|_|err("INVALID_PRIVATE_KEY"))
}

pub fn encrypt_for(recipient_public_key_b64:&str,recipient_profile_id:&str,plain_text:&str)->Result<Value,CryptoError>{
    let recipient=decode_public(recipient_public_key_b64)?;
    let ephemeral=SecretKey::random(&mut OsRng);
    let shared=diffie_hellman(ephemeral.to_nonzero_scalar(),recipient.as_affine());
    let salt=random_bytes::<16>();
    let nonce=random_bytes::<12>();
    let info=format!("{AAD_PREFIX}{recipient_profile_id}");
    let key=derive_key(shared.raw_secret_bytes().as_slice(),&salt,info.as_bytes())?;
    let cipher=Aes256Gcm::new_from_slice(&key).map_err(|_|err("CIPHER_INIT_FAILED"))?;
    let ciphertext=cipher.encrypt(Nonce::from_slice(&nonce),Payload{msg:plain_text.as_bytes(),aad:info.as_bytes()})
        .map_err(|_|err("ENCRYPT_FAILED"))?;
    let ephemeral_public=ephemeral.public_key().to_public_key_der().map_err(|_|err("KEY_ENCODE_FAILED"))?;
    Ok(json!({
        "v":ENVELOPE_VERSION,
        "ephemeralPublicKey":STANDARD.encode(ephemeral_public.as_bytes()),
        "salt":STANDARD.encode(salt),
        "nonce":STANDARD.encode(nonce),
        "ciphertext":STANDARD.encode(ciphertext)
    }))
}

pub fn decrypt_for(identity_private_pkcs8_b64:&str,recipient_profile_id:&str,envelope:&Value)->Result<String,CryptoError>{
    if envelope.get("v").and_then(Value::as_u64).unwrap_or(1)!=ENVELOPE_VERSION as u64{return Err(err("UNSUPPORTED_ENVELOPE_VERSION"));}
    let private=decode_private(identity_private_pkcs8_b64)?;
    let ephemeral=decode_public(envelope.get("ephemeralPublicKey").and_then(Value::as_str).ok_or_else(||err("INVALID_ENVELOPE"))?)?;
    let salt=STANDARD.decode(envelope.get("salt").and_then(Value::as_str).ok_or_else(||err("INVALID_ENVELOPE"))?).map_err(|_|err("INVALID_ENVELOPE"))?;
    let nonce=STANDARD.decode(envelope.get("nonce").and_then(Value::as_str).ok_or_else(||err("INVALID_ENVELOPE"))?).map_err(|_|err("INVALID_ENVELOPE"))?;
    let ciphertext=STANDARD.decode(envelope.get("ciphertext").and_then(Value::as_str).ok_or_else(||err("INVALID_ENVELOPE"))?).map_err(|_|err("INVALID_ENVELOPE"))?;
    if salt.len()!=16||nonce.len()!=12{return Err(err("INVALID_ENVELOPE"));}
    let shared=diffie_hellman(private.to_nonzero_scalar(),ephemeral.as_affine());
    let info=format!("{AAD_PREFIX}{recipient_profile_id}");
    let key=derive_key(shared.raw_secret_bytes().as_slice(),&salt,info.as_bytes())?;
    let cipher=Aes256Gcm::new_from_slice(&key).map_err(|_|err("CIPHER_INIT_FAILED"))?;
    let plain=cipher.decrypt(Nonce::from_slice(&nonce),Payload{msg:&ciphertext,aad:info.as_bytes()}).map_err(|_|err("DECRYPT_FAILED"))?;
    String::from_utf8(plain).map_err(|_|err("INVALID_UTF8"))
}

pub fn new_group_key()->[u8;32]{random_bytes::<32>()}
pub fn encrypt_group(group_id:&str,group_key:&[u8],plain_text:&str)->Result<Value,CryptoError>{
    if group_key.len()!=32{return Err(err("INVALID_GROUP_KEY"));}
    let nonce=random_bytes::<12>();
    let aad=format!("{GROUP_AAD_PREFIX}{group_id}");
    let cipher=Aes256Gcm::new_from_slice(group_key).map_err(|_|err("CIPHER_INIT_FAILED"))?;
    let ciphertext=cipher.encrypt(Nonce::from_slice(&nonce),Payload{msg:plain_text.as_bytes(),aad:aad.as_bytes()}).map_err(|_|err("ENCRYPT_FAILED"))?;
    Ok(json!({"v":ENVELOPE_VERSION,"nonce":STANDARD.encode(nonce),"ciphertext":STANDARD.encode(ciphertext)}))
}
pub fn decrypt_group(group_id:&str,group_key:&[u8],envelope:&Value)->Result<String,CryptoError>{
    if group_key.len()!=32{return Err(err("INVALID_GROUP_KEY"));}
    if envelope.get("v").and_then(Value::as_u64).unwrap_or(1)!=ENVELOPE_VERSION as u64{return Err(err("UNSUPPORTED_ENVELOPE_VERSION"));}
    let nonce=STANDARD.decode(envelope.get("nonce").and_then(Value::as_str).ok_or_else(||err("INVALID_ENVELOPE"))?).map_err(|_|err("INVALID_ENVELOPE"))?;
    let ciphertext=STANDARD.decode(envelope.get("ciphertext").and_then(Value::as_str).ok_or_else(||err("INVALID_ENVELOPE"))?).map_err(|_|err("INVALID_ENVELOPE"))?;
    if nonce.len()!=12{return Err(err("INVALID_ENVELOPE"));}
    let aad=format!("{GROUP_AAD_PREFIX}{group_id}");
    let cipher=Aes256Gcm::new_from_slice(group_key).map_err(|_|err("CIPHER_INIT_FAILED"))?;
    let plain=cipher.decrypt(Nonce::from_slice(&nonce),Payload{msg:&ciphertext,aad:aad.as_bytes()}).map_err(|_|err("DECRYPT_FAILED"))?;
    String::from_utf8(plain).map_err(|_|err("INVALID_UTF8"))
}

/// Encrypt local chat state with a 256-bit Android Keystore master key.
pub fn encrypt_local_text(master_key:&[u8],value:&str)->Result<String,CryptoError>{
    if master_key.len()!=32{return Err(err("INVALID_MASTER_KEY"));}
    let nonce=random_bytes::<12>();
    let cipher=Aes256Gcm::new_from_slice(master_key).map_err(|_|err("CIPHER_INIT_FAILED"))?;
    let ciphertext=cipher.encrypt(Nonce::from_slice(&nonce),value.as_bytes()).map_err(|_|err("ENCRYPT_FAILED"))?;
    Ok(json!({"iv":STANDARD.encode(nonce),"data":STANDARD.encode(ciphertext)}).to_string())
}
pub fn decrypt_local_text(master_key:&[u8],packet:&str)->Result<String,CryptoError>{
    if master_key.len()!=32{return Err(err("INVALID_MASTER_KEY"));}
    let value:Value=serde_json::from_str(packet).map_err(|_|err("INVALID_LOCAL_PACKET"))?;
    let nonce=STANDARD.decode(value.get("iv").and_then(Value::as_str).ok_or_else(||err("INVALID_LOCAL_PACKET"))?).map_err(|_|err("INVALID_LOCAL_PACKET"))?;
    let ciphertext=STANDARD.decode(value.get("data").and_then(Value::as_str).ok_or_else(||err("INVALID_LOCAL_PACKET"))?).map_err(|_|err("INVALID_LOCAL_PACKET"))?;
    if nonce.len()!=12{return Err(err("INVALID_LOCAL_PACKET"));}
    let cipher=Aes256Gcm::new_from_slice(master_key).map_err(|_|err("CIPHER_INIT_FAILED"))?;
    let plain=cipher.decrypt(Nonce::from_slice(&nonce),ciphertext.as_ref()).map_err(|_|err("DECRYPT_FAILED"))?;
    String::from_utf8(plain).map_err(|_|err("INVALID_UTF8"))
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn direct_message_envelope_matches_castdoo_format_and_round_trips(){
        let alice=generate_identity_keypair().unwrap();
        let envelope=encrypt_for(&alice.public_key_b64,"alice-profile","hello CastDoo").unwrap();
        assert!(envelope.get("ephemeralPublicKey").is_some());
        assert!(envelope.get("salt").is_some());
        assert_eq!(decrypt_for(&alice.private_key_pkcs8_b64,"alice-profile",&envelope).unwrap(),"hello CastDoo");
        assert!(decrypt_for(&alice.private_key_pkcs8_b64,"wrong-profile",&envelope).is_err());
    }
    #[test] fn group_message_round_trips_and_authenticates_group_id(){
        let key=new_group_key();
        let envelope=encrypt_group("room-9",&key,"party message").unwrap();
        assert_eq!(decrypt_group("room-9",&key,&envelope).unwrap(),"party message");
        assert!(decrypt_group("room-8",&key,&envelope).is_err());
    }
    #[test] fn local_encrypted_preferences_packet_round_trips(){
        let key=[7u8;32];
        let packet=encrypt_local_text(&key,"encrypted local chat").unwrap();
        assert_eq!(decrypt_local_text(&key,&packet).unwrap(),"encrypted local chat");
        assert!(decrypt_local_text(&[8u8;32],&packet).is_err());
    }
    #[test] fn trust_on_first_use_fingerprint_rejects_replacement(){
        let a=generate_identity_keypair().unwrap();
        let b=generate_identity_keypair().unwrap();
        let fingerprint=peer_fingerprint(&a.public_key_b64).unwrap();
        assert!(peer_key_matches(None,&a.public_key_b64).unwrap());
        assert!(peer_key_matches(Some(&fingerprint),&a.public_key_b64).unwrap());
        assert!(!peer_key_matches(Some(&fingerprint),&b.public_key_b64).unwrap());
    }
}
