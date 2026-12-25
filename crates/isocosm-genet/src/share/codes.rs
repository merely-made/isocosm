use crate::family_table::invite::{TERMS, now_ms};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use flate2::Compression;
use flate2::read::DeflateDecoder;
use flate2::write::DeflateEncoder;
use graphshell_host::invitation::{Card, Contact, Invitation};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};

const FRIEND: &str = "ISOCOSM-FRIEND-";
const INVITE: &str = "ISOCOSM-INVITE-";
const LONGEST_TEXT: u64 = 128 * 1024;
const LONGEST_CONTENT: u64 = 256 * 1024;
const FRIEND_LIFETIME_MS: u64 = 7 * 24 * 60 * 60 * 1000;
const CLOCK_SLACK_MS: u64 = 24 * 60 * 60 * 1000;
const VERSION: u8 = 1;

const NOT_A_CODE: &str = "That is not an Isocosm code.";
const DAMAGED: &str = "That code is damaged or incomplete. Copy the whole line again.";
const OTHER_VERSION: &str = "That code comes from a different version of Isocosm.";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct FriendCode {
    version: u8,
    pub name: String,
    pub contact: Contact,
    made: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum Way {
    Internet,
    ThisNetwork,
    Reticulum,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct InviteCode {
    version: u8,
    pub table: String,
    pub way: Way,
    pub invitation: Invitation,
    pub card: Card,
}

fn encode(prefix: &str, value: &impl Serialize) -> Result<String, String> {
    let bytes = serde_json::to_vec(value).map_err(|error| error.to_string())?;
    let mut packed = DeflateEncoder::new(Vec::new(), Compression::best());
    packed.write_all(&bytes).map_err(|error| error.to_string())?;
    let packed = packed.finish().map_err(|error| error.to_string())?;
    Ok(format!("{prefix}{}", URL_SAFE_NO_PAD.encode(&packed)))
}

pub(super) fn typed_or_file(text: &str) -> String {
    let path = std::path::Path::new(text.trim().trim_matches(['"', '\'']));
    let small = std::fs::metadata(path)
        .is_ok_and(|held| held.is_file() && held.len() <= LONGEST_TEXT);
    match small.then(|| std::fs::read_to_string(path)) {
        Some(Ok(contents)) => contents,
        _ => text.to_owned(),
    }
}

fn decode<T: DeserializeOwned>(prefix: &str, text: &str) -> Result<T, String> {
    if text.len() as u64 > LONGEST_TEXT {
        return Err(NOT_A_CODE.into());
    }
    let line: String = text.chars().filter(|letter| !letter.is_whitespace()).collect();
    let Some(body) = line.strip_prefix(prefix) else {
        return Err(if line.starts_with(INVITE) {
            "That is an invitation. Paste your friend's code here instead.".into()
        } else if line.starts_with(FRIEND) {
            "That is a friend's code. Paste the invitation the host sent you.".into()
        } else {
            NOT_A_CODE.into()
        });
    };
    let packed = URL_SAFE_NO_PAD.decode(body.as_bytes()).map_err(|_| DAMAGED)?;
    let mut bytes = Vec::new();
    DeflateDecoder::new(packed.as_slice())
        .take(LONGEST_CONTENT)
        .read_to_end(&mut bytes)
        .map_err(|_| DAMAGED)?;
    let value: serde_json::Value = serde_json::from_slice(&bytes).map_err(|_| DAMAGED)?;
    if value.get("version").and_then(serde_json::Value::as_u64) != Some(u64::from(VERSION)) {
        return Err(OTHER_VERSION.into());
    }
    serde_json::from_value(value).map_err(|_| DAMAGED.into())
}

impl FriendCode {
    pub(super) fn write(name: &str, contact: Contact) -> Result<String, String> {
        let code = Self { version: VERSION, name: name.to_owned(), contact, made: now_ms() };
        encode(FRIEND, &code)
    }

    pub(super) fn read(text: &str, host: &Contact, now: u64) -> Result<Self, String> {
        let code: Self = decode(FRIEND, text)?;
        code.contact.check(&TERMS).map_err(|_| DAMAGED)?;
        if code.contact.peer() == host.peer() {
            return Err("That is your own code.".into());
        }
        if now.saturating_sub(code.made) > FRIEND_LIFETIME_MS
            || code.made.saturating_sub(now) > CLOCK_SLACK_MS
        {
            return Err("That friend code is too old. Ask them to make a new one.".into());
        }
        Ok(code)
    }
}

impl InviteCode {
    pub(super) fn write(table: &str, way: Way, invitation: Invitation, card: Card) -> Result<String, String> {
        let code = Self { version: VERSION, table: table.to_owned(), way, invitation, card };
        encode(INVITE, &code)
    }

    pub(super) fn read(text: &str, me: &Contact, now: u64) -> Result<Self, String> {
        let code: Self = decode(INVITE, text)?;
        let invitation = &code.invitation;
        invitation.check(&TERMS).map_err(|_| DAMAGED)?;
        if invitation.guest.peer() != me.peer() {
            return Err("That invitation was made for someone else.".into());
        }
        code.card
            .check(&TERMS, invitation)
            .map_err(|_| "That invitation is for a different table than the one it names.")?;
        if invitation.guest_access(me.peer(), false, false, now).is_err() {
            return Err("That invitation has run out. Ask the host for a new one.".into());
        }
        Ok(code)
    }
}
