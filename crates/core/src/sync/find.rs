use super::{Key, KEY_BYTES};
use hmac::{Hmac, KeyInit, Mac};
use if_addrs::{get_if_addrs, IfAddr};
use sha2::Sha256;
use std::net::{Ipv4Addr, SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

const NONCE: usize = 16;
const PROBE: usize = NONCE + KEY_BYTES;
const ANSWER: usize = KEY_BYTES + 2;
const WAIT: Duration = Duration::from_millis(1_200);

fn keyed(k: &Key, label: &[u8], b: &[u8]) -> Option<Hmac<Sha256>> {
    let mut m = Hmac::<Sha256>::new_from_slice(k).ok()?;
    m.update(label);
    m.update(b);
    Some(m)
}

fn make_probe(k: &Key) -> Option<[u8; PROBE]> {
    let mut b = [0; PROBE];
    getrandom::fill(&mut b[..NONCE]).ok()?;
    let h = keyed(k, b"strevo probe", &b[..NONCE])?.finalize();
    b[NONCE..].copy_from_slice(&h.into_bytes());
    Some(b)
}

fn answer_text(nonce: &[u8], port: [u8; 2]) -> Vec<u8> {
    [nonce, &port].concat()
}

pub fn answer_probe(b: &[u8], keys: &[Key], port: u16) -> Option<Vec<u8>> {
    if b.len() != PROBE {
        return None;
    }
    let (n, h) = b.split_at(NONCE);
    for k in keys {
        if keyed(k, b"strevo probe", n)?.verify_slice(h).is_ok() {
            let p = port.to_be_bytes();
            let m = keyed(k, b"strevo answer", &answer_text(n, p))?.finalize();
            return Some([&m.into_bytes()[..], &p].concat());
        }
    }
    None
}

fn read_answer(b: &[u8], k: &Key, nonce: &[u8]) -> Option<u16> {
    if b.len() != ANSWER {
        return None;
    }
    let (h, p) = b.split_at(KEY_BYTES);
    let p = [p[0], p[1]];
    keyed(k, b"strevo answer", &answer_text(nonce, p))?
        .verify_slice(h)
        .ok()?;
    Some(u16::from_be_bytes(p))
}

pub fn own_addresses() -> Vec<Ipv4Addr> {
    let mut near = Vec::new();
    let mut far = Vec::new();
    for i in get_if_addrs().unwrap_or_default() {
        let IfAddr::V4(a) = i.addr else {
            continue;
        };
        if a.ip.is_loopback() || a.ip.is_link_local() {
            continue;
        }
        if a.ip.is_private() && !is_virtual(&i.name) {
            near.push(a.ip);
        } else {
            far.push(a.ip);
        }
    }
    near.extend(far);
    near
}

fn is_virtual(s: &str) -> bool {
    let s = s.to_lowercase();
    for w in ["vethernet", "virtual", "vmware", "docker", "wsl"] {
        if s.contains(w) {
            return true;
        }
    }
    false
}

pub fn broadcast_addresses() -> Vec<Ipv4Addr> {
    let mut l = Vec::new();
    for i in get_if_addrs().unwrap_or_default() {
        if let IfAddr::V4(a) = i.addr {
            if let (false, Some(b)) = (a.ip.is_loopback(), a.broadcast) {
                l.push(b);
            }
        }
    }
    l.push(Ipv4Addr::BROADCAST);
    l
}

pub fn find_pc(k: &Key, to: &[Ipv4Addr], port: u16) -> Option<SocketAddr> {
    let s = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
    s.set_broadcast(true).ok()?;
    s.set_read_timeout(Some(Duration::from_millis(200))).ok()?;
    let p = make_probe(k)?;
    let end = Instant::now() + WAIT;
    let mut b = [0; 128];
    while Instant::now() < end {
        for a in to {
            let _ = s.send_to(&p, (*a, port));
        }
        while let Ok((n, a)) = s.recv_from(&mut b) {
            if let Some(q) = read_answer(&b[..n], k, &p[..NONCE]) {
                return Some(SocketAddr::new(a.ip(), q));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_paired_phone_gets_an_answer() {
        let (k, x) = ([1; 32], [2; 32]);
        let p = make_probe(&k).unwrap();
        assert!(answer_probe(&p, &[x], 5).is_none());
        assert!(answer_probe(&p[1..], &[k], 5).is_none());
        let r = answer_probe(&p, &[x, k], 5).unwrap();
        assert_eq!(read_answer(&r, &k, &p[..NONCE]), Some(5));
        assert_eq!(read_answer(&r, &x, &p[..NONCE]), None);
        assert_eq!(read_answer(&r, &k, &[0; NONCE]), None);
    }

    #[test]
    fn the_pc_is_found_over_udp() {
        let s = UdpSocket::bind("127.0.0.1:0").unwrap();
        let port = s.local_addr().unwrap().port();
        let k = [3; 32];
        let h = std::thread::spawn(move || {
            let mut b = [0; 128];
            let (n, a) = s.recv_from(&mut b).unwrap();
            let r = answer_probe(&b[..n], &[k], 4000).unwrap();
            s.send_to(&r, a).unwrap();
        });
        let a = find_pc(&k, &[Ipv4Addr::LOCALHOST], port).unwrap();
        assert_eq!(a.port(), 4000);
        h.join().unwrap();
    }
}
