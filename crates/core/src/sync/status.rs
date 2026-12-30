use crate::store::{Seen, Store};
use crate::Result;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Pc,
    Phone,
}

impl Side {
    fn other(self) -> &'static str {
        match self {
            Side::Pc => "phone",
            Side::Phone => "PC",
        }
    }
}

pub fn status_line(
    s: &Store,
    side: Side,
    seen: &Seen,
    has_synced: bool,
    problem: Option<&str>,
) -> Result<String> {
    let o = side.other();
    Ok(match (s.waiting_logs(seen)?, problem) {
        (1, _) => format!("1 log waiting for your {o}"),
        (n, _) if n > 1 => format!("{n} logs waiting for your {o}"),
        (_, Some(p)) => p.into(),
        _ if has_synced => format!("Synced with your {o}"),
        _ => format!("Waiting for your {o}"),
    })
}
