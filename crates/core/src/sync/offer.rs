use super::channel::{connect, set_timeouts, Channel, Purpose};
use super::message::{is_device, Hello, Message};
use super::{Key, SyncError, SyncResult, KEY_BYTES};
use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr};
use std::time::{Duration, Instant};

pub const OFFER_SECONDS: u64 = 120;
const MARK: &str = "STREVO1";
const MOST_ADDRESSES: usize = 6;
const PATIENCE: Duration = Duration::from_secs(OFFER_SECONDS);

pub fn new_key() -> SyncResult<Key> {
    let mut k = [0; KEY_BYTES];
    getrandom::fill(&mut k).or(Err(SyncError::Locked))?;
    Ok(k)
}

fn to_hex(k: &Key) -> String {
    let mut s = String::with_capacity(KEY_BYTES * 2);
    for b in k {
        s += &format!("{b:02X}");
    }
    s
}

fn from_hex(s: &str) -> Option<Key> {
    if s.len() != KEY_BYTES * 2 || !s.is_ascii() {
        return None;
    }
    let mut k = [0; KEY_BYTES];
    for (n, b) in k.iter_mut().enumerate() {
        *b = u8::from_str_radix(&s[n * 2..n * 2 + 2], 16).ok()?;
    }
    Some(k)
}

#[derive(Clone, PartialEq)]
pub struct Offer {
    pub device: String,
    pub addresses: Vec<Ipv4Addr>,
    pub port: u16,
    pub key: Key,
    pub made: Instant,
}

impl Offer {
    pub fn new(device: &str, addresses: Vec<Ipv4Addr>, port: u16) -> SyncResult<Offer> {
        Ok(Offer {
            device: device.into(),
            addresses,
            port,
            key: new_key()?,
            made: Instant::now(),
        })
    }

    pub fn is_open(&self, now: Instant) -> bool {
        now < self.made + Duration::from_secs(OFFER_SECONDS)
    }

    pub fn to_text(&self) -> String {
        let mut l = Vec::new();
        for a in self.addresses.iter().take(MOST_ADDRESSES) {
            l.push(a.to_string());
        }
        format!(
            "{MARK}:{}:{}:{}:{}",
            to_hex(&self.key),
            self.port,
            l.join("*"),
            self.device.to_uppercase()
        )
    }

    pub fn from_text(s: &str) -> SyncResult<Offer> {
        read_offer(s).ok_or(SyncError::NotOurs)
    }

    pub fn confirm<S: Read + Write>(
        c: &mut Channel<S>,
        own: Hello,
        k: &Key,
        is_yes: bool,
    ) -> SyncResult<()> {
        if !is_yes {
            return c.fail(SyncError::Declined);
        }
        c.send(&Message::Welcome {
            hello: own,
            key: to_hex(k),
        })?;
        match c.receive()? {
            Message::Joined => Ok(()),
            _ => Err(SyncError::Malformed),
        }
    }

    pub fn read_guest<S: Read + Write>(c: &mut Channel<S>, own: &Hello) -> SyncResult<Hello> {
        let Message::Hello(h) = c.receive()? else {
            return Err(SyncError::Malformed);
        };
        match h.check(own) {
            Ok(()) => Ok(h),
            Err(e) => c.fail(e),
        }
    }
}

fn read_offer(s: &str) -> Option<Offer> {
    let mut l = Vec::new();
    for p in s.trim().splitn(6, ':') {
        l.push(p);
    }
    let [MARK, k, port, a, d] = l[..] else {
        return None;
    };
    let mut addresses = Vec::new();
    for x in a.split('*').take(MOST_ADDRESSES) {
        if !x.is_empty() {
            addresses.push(x.parse().ok()?);
        }
    }
    let device = d.to_lowercase();
    is_device(&device).then_some(())?;
    Some(Offer {
        device,
        addresses,
        port: port.parse().ok()?,
        key: from_hex(k)?,
        made: Instant::now(),
    })
}

pub struct Joined {
    pub pc: Hello,
    pub key: Key,
    pub address: SocketAddr,
}

pub fn join_pc(o: &Offer, own: &Hello, mut show: impl FnMut(&str)) -> SyncResult<Joined> {
    let mut r = Err(SyncError::Unreachable);
    for a in &o.addresses {
        let a = SocketAddr::from((*a, o.port));
        match connect(a, &o.key, Purpose::Pair) {
            Ok(c) => {
                r = Ok((a, c));
                break;
            }
            Err(SyncError::Unreachable) => {}
            Err(SyncError::Locked) => r = Err(SyncError::Expired),
            Err(e) => r = Err(e),
        }
    }
    let (address, mut c) = r?;
    c.send(&Message::Hello(own.clone()))?;
    show(c.code());
    set_timeouts(c.stream(), PATIENCE)?;
    let Message::Welcome { hello, key } = c.receive()? else {
        return Err(SyncError::Malformed);
    };
    hello.check(own)?;
    let key = from_hex(&key).ok_or(SyncError::Malformed)?;
    if hello.device != o.device {
        return c.fail(SyncError::Malformed);
    }
    c.send(&Message::Joined)?;
    Ok(Joined {
        pc: hello,
        key,
        address,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn offer() -> Offer {
        let l = vec![[192, 168, 43, 7].into(), [10, 0, 0, 4].into()];
        Offer::new(&crate::store::new_id(), l, 47613).unwrap()
    }

    #[test]
    fn an_offer_survives_the_qr_code() {
        let o = offer();
        let r = Offer::from_text(&o.to_text()).unwrap();
        assert_eq!(
            (r.device, r.addresses, r.port, r.key),
            (o.device, o.addresses, o.port, o.key)
        );
    }

    #[test]
    fn an_offer_runs_out() {
        let o = offer();
        assert!(o.is_open(o.made + Duration::from_secs(119)));
        assert!(!o.is_open(o.made + Duration::from_secs(120)));
    }

    #[test]
    fn foreign_codes_are_refused() {
        let t = offer().to_text();
        for s in [
            "",
            "https://example.org",
            "STREVO1:12:1:1.1.1.1:x",
            &t.replace("STREVO1", "STREVO2"),
            &t.replace("192", "999"),
            &t.replace(":47613:", ":99999:"),
            &format!("{t}:more"),
            &"é".repeat(64),
        ] {
            assert!(Offer::from_text(s).is_err(), "{s}");
        }
    }
}
