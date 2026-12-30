use super::channel::Channel;
use super::message::{check_seen, Hello, Message};
use super::{SyncError, SyncResult, PROTOCOL};
use crate::store::{wall_millis, Batch, Change, Seen, Store};
use crate::Result;
use std::io::{Read, Write};

const MOST_IN_MESSAGE: usize = 1_000_000;
const MOST_IN_ROUND: usize = 4_000_000;

pub trait Book {
    fn hello(&mut self) -> Result<Hello>;
    fn changes_after(&mut self, seen: &Seen, most_bytes: usize) -> Result<Batch>;
    fn apply(&mut self, l: &[Change]) -> Result<usize>;
    fn seen(&mut self) -> Result<Seen>;
    fn join(&mut self) -> Result<()>;
}

pub struct StoreBook<'a> {
    pub store: &'a mut Store,
    pub name: &'a str,
}

impl Book for StoreBook<'_> {
    fn hello(&mut self) -> Result<Hello> {
        Ok(Hello {
            version: PROTOCOL,
            schema: self.store.schema()?,
            device: self.store.device().into(),
            name: self.name.into(),
            clock: self.store.seen()?,
        })
    }

    fn changes_after(&mut self, seen: &Seen, most_bytes: usize) -> Result<Batch> {
        self.store.changes_after(seen, most_bytes)
    }

    fn apply(&mut self, l: &[Change]) -> Result<usize> {
        self.store.apply_changes(l, wall_millis())
    }

    fn seen(&mut self) -> Result<Seen> {
        self.store.seen()
    }

    fn join(&mut self) -> Result<()> {
        self.store.join()
    }
}

#[derive(Debug, Default, PartialEq)]
pub struct Outcome {
    pub received: usize,
    pub theirs: Seen,
    pub more: bool,
}

fn send_all<S: Read + Write>(
    c: &mut Channel<S>,
    b: &mut impl Book,
    mut theirs: Seen,
) -> SyncResult<(Seen, bool)> {
    let mut n = 0;
    loop {
        let x = b.changes_after(&theirs, MOST_IN_MESSAGE)?;
        for y in &x.changes {
            n += y.json.len();
        }
        let more = x.more && n < MOST_IN_ROUND;
        c.send(&Message::Changes {
            list: x.changes,
            more,
        })?;
        let Message::Ack { clock } = c.receive()? else {
            return Err(SyncError::Malformed);
        };
        check_seen(&clock)?;
        theirs = clock;
        if !more {
            return Ok((theirs, x.more));
        }
    }
}

fn receive_all<S: Read + Write>(c: &mut Channel<S>, b: &mut impl Book) -> SyncResult<usize> {
    let mut n = 0;
    loop {
        let Message::Changes { list, more } = c.receive()? else {
            return Err(SyncError::Malformed);
        };
        n += b.apply(&list)?;
        c.send(&Message::Ack { clock: b.seen()? })?;
        if !more {
            return Ok(n);
        }
    }
}

fn greet<S: Read + Write>(c: &mut Channel<S>, own: &Hello, peer: &str) -> SyncResult<Hello> {
    let Message::Hello(h) = c.receive()? else {
        return Err(SyncError::Malformed);
    };
    h.check(own)?;
    if h.device != peer {
        return Err(SyncError::Locked);
    }
    Ok(h)
}

fn ask<S: Read + Write>(c: &mut Channel<S>, b: &mut impl Book, peer: &str) -> SyncResult<Outcome> {
    let own = b.hello()?;
    c.send(&Message::Hello(own.clone()))?;
    let h = greet(c, &own, peer)?;
    let received = receive_all(c, b)?;
    let has_all = is_covered(&h.clock, &b.seen()?);
    if has_all {
        b.join()?;
    }
    let theirs = if has_all {
        send_all(c, b, h.clock)?
    } else {
        (h.clock, true)
    };
    c.send(&Message::Bye)?;
    Ok(Outcome {
        received,
        theirs: theirs.0,
        more: theirs.1,
    })
}

fn is_covered(theirs: &Seen, ours: &Seen) -> bool {
    for (d, h) in theirs {
        if ours.get(d) < Some(h) {
            return false;
        }
    }
    true
}

fn answer<S: Read + Write>(
    c: &mut Channel<S>,
    b: &mut impl Book,
    peer: &str,
) -> SyncResult<Outcome> {
    let own = b.hello()?;
    let h = greet(c, &own, peer)?;
    c.send(&Message::Hello(own))?;
    let (mut theirs, mut more) = send_all(c, b, h.clock)?;
    b.join()?;
    let mut received = 0;
    loop {
        match c.receive()? {
            Message::Bye => break,
            Message::Changes { list, more: next } => {
                received += b.apply(&list)?;
                let clock = b.seen()?;
                for x in &list {
                    let k = theirs.entry(x.device.clone()).or_default();
                    if *k < x.hlc {
                        *k = x.hlc.clone();
                    }
                }
                more |= next;
                c.send(&Message::Ack { clock })?;
            }
            _ => return Err(SyncError::Malformed),
        }
    }
    Ok(Outcome {
        received,
        theirs,
        more,
    })
}

pub fn run_round<S: Read + Write>(
    c: &mut Channel<S>,
    b: &mut impl Book,
    peer: &str,
) -> SyncResult<Outcome> {
    match ask(c, b, peer) {
        Ok(x) => Ok(x),
        Err(e) => c.fail(e),
    }
}

pub fn answer_round<S: Read + Write>(
    c: &mut Channel<S>,
    b: &mut impl Book,
    peer: &str,
) -> SyncResult<Outcome> {
    match answer(c, b, peer) {
        Ok(x) => Ok(x),
        Err(e) => c.fail(e),
    }
}
