//! Rust port of CastDooChatLogic.kt. Compact JSON keys are preserved for existing
//! on-device chat records; operations return new values and never mutate shared input.

use serde_json::{json, Value};
use std::collections::HashSet;

pub const CHAT_MAX_CONVOS:usize=100;
pub const CHAT_MAX_MESSAGES:usize=500;
pub const CHAT_MAX_LENGTH:usize=2000;

#[derive(Debug,Clone,PartialEq,Eq)]
pub struct ChatContact { pub id:String,pub name:String,pub avatar_url:String,pub avatar_id:String,pub banner_id:String,pub public_id:String }
impl ChatContact {
    pub fn new(id:impl Into<String>,name:impl Into<String>)->Self { Self{id:id.into(),name:name.into(),avatar_url:String::new(),avatar_id:"photo".into(),banner_id:"castdoo".into(),public_id:String::new()} }
}

#[derive(Debug,Clone,PartialEq,Eq)]
pub struct ChatEntry {
    pub id:u64,pub mine:bool,pub text:String,pub at:i64,pub status:u8,pub reply_to:u64,
    pub reaction:String,pub edited:bool,pub deleted:bool,pub starred:bool,pub forwarded:bool,
    pub image:String,pub remote_id:String,pub sender_id:String,pub sender_name:String,
}
impl ChatEntry {
    pub fn new(id:u64,mine:bool,text:impl Into<String>,at:i64)->Self {
        Self{id,mine,text:text.into(),at,status:0,reply_to:0,reaction:String::new(),edited:false,deleted:false,starred:false,forwarded:false,image:String::new(),remote_id:String::new(),sender_id:String::new(),sender_name:String::new()}
    }
}

#[derive(Debug,Clone,PartialEq,Eq)]
pub struct ChatConvo {
    pub id:String,pub name:String,pub pinned:bool,pub muted:bool,pub archived:bool,pub unread:u32,
    pub draft:String,pub messages:Vec<ChatEntry>,pub is_group:bool,pub members:Vec<String>,pub owner_id:String,
}
impl ChatConvo {
    pub fn new(id:impl Into<String>,name:impl Into<String>)->Self {
        Self{id:id.into(),name:name.into(),pinned:false,muted:false,archived:false,unread:0,draft:String::new(),messages:Vec::new(),is_group:false,members:Vec::new(),owner_id:String::new()}
    }
}

fn s<'a>(v:&'a Value,key:&str)->&'a str { v.get(key).and_then(Value::as_str).unwrap_or("") }
fn b(v:&Value,key:&str)->bool { v.get(key).and_then(Value::as_bool).unwrap_or(false) }
fn i(v:&Value,key:&str)->i64 { v.get(key).and_then(Value::as_i64).unwrap_or(0) }

pub fn encode_chats(convos:&[ChatConvo])->String {
    let values:Vec<Value>=convos.iter().take(CHAT_MAX_CONVOS).map(|c|{
        let messages:Vec<Value>=c.messages.iter().rev().take(CHAT_MAX_MESSAGES).collect::<Vec<_>>().into_iter().rev().map(|m|json!({
            "i":m.id,"m":m.mine,"t":m.text,"a":m.at,"s":m.status,"r":m.reply_to,"x":m.reaction,
            "e":m.edited,"d":m.deleted,"st":m.starred,"f":m.forwarded,"im":m.image,"rid":m.remote_id,
            "sid":m.sender_id,"sn":m.sender_name
        })).collect();
        json!({"id":c.id,"n":c.name,"p":c.pinned,"mu":c.muted,"ar":c.archived,"u":c.unread,"dr":c.draft,
            "ms":messages,"g":c.is_group,"members":c.members,"owner":c.owner_id})
    }).collect();
    serde_json::to_string(&values).unwrap_or_else(|_|"[]".into())
}

pub fn decode_chats(raw:Option<&str>)->Vec<ChatConvo> {
    let Some(raw)=raw.filter(|v|!v.trim().is_empty()) else{return Vec::new()};
    let Ok(Value::Array(items))=serde_json::from_str::<Value>(raw) else{return Vec::new()};
    let mut out=Vec::new(); let mut seen_convos=HashSet::new();
    for item in items {
        let id=s(&item,"id").to_string();
        if id.is_empty()||!seen_convos.insert(id.clone()){continue;}
        let mut messages=Vec::new(); let mut seen_messages=HashSet::new();
        if let Some(items)=item.get("ms").and_then(Value::as_array) {
            for m in items {
                let id=i(m,"i");
                if id<=0||!seen_messages.insert(id as u64){continue;}
                messages.push(ChatEntry{
                    id:id as u64,mine:b(m,"m"),text:s(m,"t").to_string(),at:i(m,"a"),
                    status:i(m,"s").clamp(0,2) as u8,reply_to:i(m,"r").max(0) as u64,
                    reaction:s(m,"x").to_string(),edited:b(m,"e"),deleted:b(m,"d"),starred:b(m,"st"),
                    forwarded:b(m,"f"),image:s(m,"im").to_string(),remote_id:s(m,"rid").to_string(),
                    sender_id:s(m,"sid").to_string(),sender_name:s(m,"sn").to_string()
                });
            }
        }
        messages.sort_by_key(|m|m.at);
        let members=item.get("members").and_then(Value::as_array).map(|a|a.iter().filter_map(Value::as_str).filter(|v|!v.is_empty()).map(str::to_string).collect()).unwrap_or_default();
        out.push(ChatConvo{
            id,name:if s(&item,"n").is_empty(){"Chat".into()}else{s(&item,"n").into()},
            pinned:b(&item,"p"),muted:b(&item,"mu"),archived:b(&item,"ar"),unread:i(&item,"u").max(0) as u32,
            draft:s(&item,"dr").into(),messages,is_group:b(&item,"g"),members,owner_id:s(&item,"owner").into()
        });
    }
    out.truncate(CHAT_MAX_CONVOS); out
}

fn change<F>(convos:&[ChatConvo],id:&str,f:F)->Vec<ChatConvo> where F:Fn(&ChatConvo)->ChatConvo {
    convos.iter().map(|c|if c.id==id{f(c)}else{c.clone()}).collect()
}
pub fn ensure_convo(convos:&[ChatConvo],contact:&ChatContact)->Vec<ChatConvo> {
    if convos.iter().any(|c|c.id==contact.id){convos.to_vec()}else{let mut out=convos.to_vec();out.push(ChatConvo::new(&contact.id,&contact.name));out}
}
fn distinct_members(members:&[String])->Vec<String> {
    let mut seen=HashSet::new();members.iter().filter(|m|seen.insert((*m).clone())).cloned().collect()
}
pub fn ensure_group_convo(convos:&[ChatConvo],group_id:&str,name:&str,members:&[String],owner_id:&str)->Vec<ChatConvo> {
    if convos.iter().any(|c|c.id==group_id){
        change(convos,group_id,|c|{let mut n=c.clone();if !name.is_empty(){n.name=name.into();}n.is_group=true;n.members=distinct_members(members);if !owner_id.is_empty(){n.owner_id=owner_id.into();}n})
    }else{let mut c=ChatConvo::new(group_id,name);c.is_group=true;c.members=distinct_members(members);c.owner_id=owner_id.into();let mut out=convos.to_vec();out.push(c);out}
}
pub fn next_message_id(convo:Option<&ChatConvo>,now:i64)->u64 {
    now.max(convo.and_then(|c|c.messages.iter().map(|m|m.id).max()).unwrap_or(0) as i64+1).max(1) as u64
}
pub fn send_message(convos:&[ChatConvo],convo_id:&str,text:&str,now:i64,reply_to:u64,image:&str,forwarded:bool,remote_id:&str)->Vec<ChatConvo> {
    let clean:String=text.trim().chars().take(CHAT_MAX_LENGTH).collect();
    if clean.is_empty()&&image.is_empty(){return convos.to_vec();}
    change(convos,convo_id,|c|{
        let valid_reply=if reply_to!=0&&c.messages.iter().any(|m|m.id==reply_to){reply_to}else{0};
        let mut m=ChatEntry::new(next_message_id(Some(c),now),true,clean.clone(),now);
        m.reply_to=valid_reply;m.image=image.into();m.forwarded=forwarded;m.remote_id=remote_id.into();
        let mut n=c.clone();n.messages.push(m);if n.messages.len()>CHAT_MAX_MESSAGES{n.messages.drain(0..n.messages.len()-CHAT_MAX_MESSAGES);}n.draft.clear();n.archived=false;n
    })
}
pub fn receive_message(convos:&[ChatConvo],convo_id:&str,text:&str,now:i64,chat_open:bool,remote_id:&str,sender_id:&str,sender_name:&str,image:&str)->Vec<ChatConvo> {
    change(convos,convo_id,|c|{
        if !remote_id.is_empty()&&c.messages.iter().any(|m|!m.mine&&m.remote_id==remote_id){return c.clone();}
        let clean:String=text.trim().chars().take(CHAT_MAX_LENGTH).collect();
        let legacy=c.messages.iter().rposition(|m|!m.mine&&m.remote_id.is_empty()&&m.text==clean&&(m.at-now).abs()<=5000);
        if !remote_id.is_empty() {
            if let Some(index)=legacy {
                let mut n=c.clone();n.messages[index].remote_id=remote_id.into();return n;
            }
        }
        let mut m=ChatEntry::new(next_message_id(Some(c),now),false,clean.clone(),now);
        m.image=image.into();m.remote_id=remote_id.into();m.sender_id=sender_id.into();m.sender_name=sender_name.into();
        let mut n=c.clone();n.messages.push(m);if n.messages.len()>CHAT_MAX_MESSAGES{n.messages.drain(0..n.messages.len()-CHAT_MAX_MESSAGES);}
        if !chat_open&&!n.muted{n.unread=n.unread.saturating_add(1);}n
    })
}
pub fn mark_opened(convos:&[ChatConvo],id:&str)->Vec<ChatConvo>{change(convos,id,|c|{let mut n=c.clone();n.unread=0;n})}
pub fn mark_mine_read(convos:&[ChatConvo],id:&str)->Vec<ChatConvo>{change(convos,id,|c|{let mut n=c.clone();for m in &mut n.messages{if m.mine&&m.status<2{m.status=2;}}n})}
pub fn mark_mine_delivered(convos:&[ChatConvo],id:&str)->Vec<ChatConvo>{change(convos,id,|c|{let mut n=c.clone();for m in &mut n.messages{if m.mine&&m.status<1{m.status=1;}}n})}
pub fn mark_message_status(convos:&[ChatConvo],cid:&str,message_id:&str,status:u8)->Vec<ChatConvo>{
    let legacy=message_id.parse::<u64>().ok();change(convos,cid,|c|{let mut n=c.clone();for m in &mut n.messages{if m.mine&&(m.remote_id==message_id||legacy==Some(m.id)){m.status=m.status.max(status.min(2));}}n})
}
fn change_message<F>(convos:&[ChatConvo],cid:&str,mid:u64,f:F)->Vec<ChatConvo> where F:Fn(&ChatEntry)->ChatEntry {
    change(convos,cid,|c|{let mut n=c.clone();for m in &mut n.messages{if m.id==mid{*m=f(m);}}n})
}
pub fn edit_message(convos:&[ChatConvo],cid:&str,mid:u64,text:&str)->Vec<ChatConvo>{
    let clean:String=text.trim().chars().take(CHAT_MAX_LENGTH).collect();if clean.is_empty(){return convos.to_vec();}
    change_message(convos,cid,mid,|m|{let mut n=m.clone();if m.mine&&!m.deleted&&m.image.is_empty()&&m.text!=clean{n.text=clean.clone();n.edited=true;}n})
}
pub fn delete_for_everyone(convos:&[ChatConvo],cid:&str,mid:u64)->Vec<ChatConvo>{
    change_message(convos,cid,mid,|m|{let mut n=m.clone();if m.mine{n.deleted=true;n.text.clear();n.image.clear();n.reaction.clear();n.starred=false;}n})
}
pub fn delete_for_me(convos:&[ChatConvo],cid:&str,mid:u64)->Vec<ChatConvo>{change(convos,cid,|c|{let mut n=c.clone();n.messages.retain(|m|m.id!=mid);n})}
pub fn toggle_reaction(convos:&[ChatConvo],cid:&str,mid:u64,emoji:&str)->Vec<ChatConvo>{
    change_message(convos,cid,mid,|m|{let mut n=m.clone();if !m.deleted{n.reaction=if m.reaction==emoji{String::new()}else{emoji.into()};}n})
}
pub fn apply_remote_message_action(convos:&[ChatConvo],cid:&str,remote_id:&str,action:&str,value:&str)->Vec<ChatConvo>{
    change(convos,cid,|c|{let mut n=c.clone();for m in &mut n.messages{if m.remote_id==remote_id{match action{"delete_for_everyone"=>{m.deleted=true;m.text.clear();m.image.clear();m.reaction.clear();m.starred=false;},"reaction"=>m.reaction=value.chars().take(16).collect(),_=>{}}}}n})
}
pub fn toggle_star(convos:&[ChatConvo],cid:&str,mid:u64)->Vec<ChatConvo>{change_message(convos,cid,mid,|m|{let mut n=m.clone();if !m.deleted{n.starred=!m.starred;}n})}
pub fn set_pinned(convos:&[ChatConvo],id:&str,value:bool)->Vec<ChatConvo>{change(convos,id,|c|{let mut n=c.clone();n.pinned=value;n})}
pub fn set_muted(convos:&[ChatConvo],id:&str,value:bool)->Vec<ChatConvo>{change(convos,id,|c|{let mut n=c.clone();n.muted=value;n})}
pub fn set_archived(convos:&[ChatConvo],id:&str,value:bool)->Vec<ChatConvo>{change(convos,id,|c|{let mut n=c.clone();n.archived=value;if value{n.pinned=false;}n})}
pub fn set_draft(convos:&[ChatConvo],id:&str,value:&str)->Vec<ChatConvo>{change(convos,id,|c|{let mut n=c.clone();n.draft=value.chars().take(CHAT_MAX_LENGTH).collect();n})}
pub fn clear_chat(convos:&[ChatConvo],id:&str)->Vec<ChatConvo>{change(convos,id,|c|{let mut n=c.clone();n.messages.clear();n.unread=0;n})}
pub fn delete_chat(convos:&[ChatConvo],id:&str)->Vec<ChatConvo>{convos.iter().filter(|c|c.id!=id).cloned().collect()}
pub fn forward_message(convos:&[ChatConvo],from_id:&str,mid:u64,to_id:&str,now:i64)->Vec<ChatConvo>{
    let Some(msg)=convos.iter().find(|c|c.id==from_id).and_then(|c|c.messages.iter().find(|m|m.id==mid)) else{return convos.to_vec()};
    if msg.deleted||(msg.text.is_empty()&&msg.image.is_empty()){return convos.to_vec();}
    send_message(convos,to_id,&msg.text,now,0,&msg.image,true,"")
}
pub fn preview_of(convo:&ChatConvo)->String {
    let Some(last)=convo.messages.last() else{return "No messages yet".into()};
    let body=if last.deleted{"Message deleted".into()}else if !last.image.is_empty()&&last.text.is_empty(){"Photo".into()}else if !last.image.is_empty(){format!("Photo, {}",last.text)}else{last.text.clone()};
    if last.mine{format!("You: {body}")}else{body}
}
pub fn visible_chats(convos:&[ChatConvo],query:&str,archived:bool,unread_only:bool)->Vec<ChatConvo>{
    let q=query.trim().to_lowercase();
    let mut out:Vec<ChatConvo>=convos.iter().filter(|c|c.archived==archived&&(!unread_only||c.unread>0))
        .filter(|c|q.is_empty()||c.name.to_lowercase().contains(&q)||c.messages.iter().any(|m|!m.deleted&&m.text.to_lowercase().contains(&q))).cloned().collect();
    out.sort_by(|a,b|b.pinned.cmp(&a.pinned).then_with(||b.messages.last().map(|m|m.at).unwrap_or(0).cmp(&a.messages.last().map(|m|m.at).unwrap_or(0))));out
}
pub fn search_in_chat(convo:&ChatConvo,query:&str)->Vec<u64>{
    let q=query.trim().to_lowercase();if q.is_empty(){return Vec::new();}
    convo.messages.iter().filter(|m|!m.deleted&&m.text.to_lowercase().contains(&q)).map(|m|m.id).collect()
}
pub fn total_unread(convos:&[ChatConvo])->u32{convos.iter().filter(|c|!c.muted&&!c.archived).map(|c|c.unread).sum()}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn compact_chat_storage_keys_round_trip(){
        let mut c=ChatConvo::new("peer-1","Friend");let mut m=ChatEntry::new(10,true,"hello",100);m.remote_id="r-10".into();c.messages.push(m);
        let json=encode_chats(&[c.clone()]);assert!(json.contains("\"ms\"")&&json.contains("\"rid\""));
        assert_eq!(decode_chats(Some(&json)),vec![c]);
    }
    #[test] fn receive_deduplicates_remote_and_legacy_replays(){
        let mut c=ChatConvo::new("peer","Friend");let mut old=ChatEntry::new(100,false,"hello",10);c.messages.push(old.clone());
        let one=receive_message(&[c],"peer","hello",11,false,"remote-1","sender","Name","");
        assert_eq!(one[0].messages.len(),1);assert_eq!(one[0].messages[0].remote_id,"remote-1");
        let two=receive_message(&one,"peer","hello",12,false,"remote-1","sender","Name","");
        assert_eq!(two[0].messages.len(),1);old.remote_id="remote-1".into();
    }
    #[test] fn unread_muting_archiving_and_sorting_follow_existing_rules(){
        let mut a=ChatConvo::new("a","A");a.unread=2;a.pinned=true;
        let mut b=ChatConvo::new("b","B");b.unread=4;b.muted=true;
        assert_eq!(total_unread(&[a.clone(),b.clone()]),2);
        let sorted=visible_chats(&[b,a], "", false,false);assert_eq!(sorted[0].id,"a");
        let archived=set_archived(&sorted,"a",true);assert!(!archived[0].pinned);
    }
    #[test] fn send_reply_edit_delete_and_react_behave_like_chat_logic(){
        let c=ChatConvo::new("peer","Friend");
        let sent=send_message(&[c],"peer"," hi ",100,0,"",false,"");
        let id=sent[0].messages[0].id;
        let replied=send_message(&sent,"peer","reply",101,id,"",false,"");
        assert_eq!(replied[0].messages[1].reply_to,id);
        let edited=edit_message(&replied,"peer",id,"updated");
        assert!(edited[0].messages[0].edited);
        let reacted=toggle_reaction(&edited,"peer",id,"👍");
        assert_eq!(reacted[0].messages[0].reaction,"👍");
        let deleted=delete_for_everyone(&reacted,"peer",id);
        assert!(deleted[0].messages[0].deleted);
    }
}
