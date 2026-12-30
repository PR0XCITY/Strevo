use super::channel::{accept_any, set_timeouts, Channel, Purpose, TIMEOUT};
use super::{Key, Offer, SyncError, SyncResult};
use std::net::TcpStream;
use std::time::Instant;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Guest {
    New,
    Known(String),
}

#[derive(Clone, Default)]
pub struct Door {
    pub offer: Option<Offer>,
    pub peers: Vec<(String, Key)>,
}

impl Door {
    pub fn is_shut(&self, now: Instant) -> bool {
        self.peers.is_empty() && !self.has_offer(now)
    }

    fn has_offer(&self, now: Instant) -> bool {
        match &self.offer {
            Some(o) => o.is_open(now),
            None => false,
        }
    }

    pub fn keys(&self) -> Vec<Key> {
        let mut l = Vec::new();
        for (_, k) in &self.peers {
            l.push(*k);
        }
        l
    }

    pub fn let_in(&self, s: TcpStream, now: Instant) -> SyncResult<(Guest, Channel<TcpStream>)> {
        s.set_nodelay(true)?;
        set_timeouts(&s, TIMEOUT)?;
        let mut l = Vec::new();
        for (_, k) in &self.peers {
            l.push((Purpose::Sync, *k));
        }
        if let (true, Some(o)) = (self.has_offer(now), &self.offer) {
            l.push((Purpose::Pair, o.key));
        }
        if l.is_empty() {
            return Err(SyncError::Locked);
        }
        let (n, c) = accept_any(s, &l)?;
        let g = match self.peers.get(n) {
            Some((d, _)) => Guest::Known(d.clone()),
            None => Guest::New,
        };
        Ok((g, c))
    }
}
