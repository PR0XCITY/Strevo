mod channel;
mod door;
mod find;
mod guard;
mod message;
mod offer;
mod qr;
mod round;
mod status;

pub use channel::{connect, set_timeouts, Channel, Purpose};
pub use door::{Door, Guest};
pub use find::{answer_probe, broadcast_addresses, find_pc, own_addresses};
pub use guard::Guard;
pub use message::Hello;
pub use offer::{join_pc, new_key, Joined, Offer, OFFER_SECONDS};
pub use qr::{draw_qr, read_qr};
pub use round::{answer_round, run_round, Book, Outcome, StoreBook};
pub use status::{status_line, Side};

use crate::error::trace_io;
use crate::Error;

pub const PORT: u16 = 47613;
pub const KEY_BYTES: usize = 32;
pub const PROTOCOL: u32 = 1;

pub type Key = [u8; KEY_BYTES];
pub type SyncResult<T> = std::result::Result<T, SyncError>;

#[derive(Debug, thiserror::Error)]
pub enum SyncError {
    #[error("Connect to the same network to sync")]
    Unreachable,
    #[error("The connection stopped half way. It will try again.")]
    Io(#[from] std::io::Error),
    #[error("The other device does not know this one. Pair them again.")]
    Locked,
    #[error("The other device sent something Strevo cannot read.")]
    Malformed,
    #[error("The other device sent too much at once.")]
    TooLarge,
    #[error("Update Strevo on this device to sync.")]
    OldHere,
    #[error("Update Strevo on the other device to sync.")]
    OldThere,
    #[error("Check the date and time on this device.")]
    ClockHere,
    #[error("The other device could not save the changes.")]
    Stopped,
    #[error("That code has run out. Show a new one on the PC.")]
    Expired,
    #[error("The pairing was not confirmed on the PC.")]
    Declined,
    #[error("That is not a Strevo pairing code.")]
    NotOurs,
    #[error("{0}")]
    Store(#[from] Error),
}

impl SyncError {
    pub fn trace(&self) -> String {
        match self {
            SyncError::Store(e) => format!("sync {}", e.trace()),
            SyncError::Io(e) => format!("sync {}", trace_io(e)),
            e => format!("sync {e:?}"),
        }
    }
}
