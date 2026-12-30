use super::{SyncError, SyncResult, PROTOCOL};
use crate::store::{Change, Seen};
use crate::Error;
use serde::{Deserialize, Serialize};

const MAX_NAME: usize = 60;
const MAX_SEEN: usize = 64;

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase", deny_unknown_fields)]
pub enum Message {
    Hello(Hello),
    Changes { list: Vec<Change>, more: bool },
    Ack { clock: Seen },
    Welcome { hello: Hello, key: String },
    Joined,
    Stop { reason: Tellable },
    Bye,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hello {
    pub version: u32,
    pub schema: u32,
    pub device: String,
    pub name: String,
    pub clock: Seen,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tellable {
    OldThere,
    OldHere,
    Clock,
    Declined,
    Other,
}

impl Tellable {
    pub fn from_error(e: &SyncError) -> Option<Tellable> {
        Some(match e {
            SyncError::OldHere => Tellable::OldThere,
            SyncError::OldThere => Tellable::OldHere,
            SyncError::Store(Error::Ahead) => Tellable::Clock,
            SyncError::Declined => Tellable::Declined,
            SyncError::Io(_) | SyncError::Unreachable => return None,
            _ => Tellable::Other,
        })
    }
}

impl From<Tellable> for SyncError {
    fn from(t: Tellable) -> SyncError {
        match t {
            Tellable::OldThere => SyncError::OldThere,
            Tellable::OldHere => SyncError::OldHere,
            Tellable::Clock => SyncError::ClockHere,
            Tellable::Declined => SyncError::Declined,
            Tellable::Other => SyncError::Stopped,
        }
    }
}

impl Hello {
    pub fn check(&self, own: &Hello) -> SyncResult<()> {
        let theirs = (self.version, self.schema);
        let ours = (PROTOCOL, own.schema);
        if theirs > ours {
            return Err(SyncError::OldHere);
        }
        if theirs < ours {
            return Err(SyncError::OldThere);
        }
        let is_named = (1..=MAX_NAME).contains(&self.name.chars().count());
        if !is_named || !is_device(&self.device) || self.device == own.device {
            return Err(SyncError::Malformed);
        }
        check_seen(&self.clock)
    }
}

pub fn is_device(s: &str) -> bool {
    uuid::Uuid::try_parse(s).is_ok_and(|u| u.to_string() == s)
}

pub fn check_seen(l: &Seen) -> SyncResult<()> {
    if l.len() > MAX_SEEN {
        return Err(SyncError::Malformed);
    }
    for (d, h) in l {
        if !is_device(d) || !h.ends_with(d.as_str()) || h.len() > 80 {
            return Err(SyncError::Malformed);
        }
    }
    Ok(())
}
