use super::message::{Message, Tellable};
use super::{Key, SyncError, SyncResult};
use sha2::{Digest, Sha256};
use snow::{Builder, HandshakeState, TransportState};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

const PATTERN: &str = "Noise_NNpsk0_25519_ChaChaPoly_BLAKE2s";
const MAX_FRAME: usize = 65_535;
const MAX_HANDSHAKE: usize = 256;
const TAG: usize = 16;
const PIECE: usize = MAX_FRAME - TAG - 1;
const LAST: u8 = 0;
const MORE: u8 = 1;
pub const MAX_ROUND: usize = 8_000_000;
pub const TIMEOUT: Duration = Duration::from_secs(10);
const CONNECT_TIMEOUT: Duration = Duration::from_millis(1_500);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    Pair,
    Sync,
}

impl Purpose {
    fn prologue(self) -> &'static [u8] {
        match self {
            Purpose::Pair => b"strevo pair 1",
            Purpose::Sync => b"strevo sync 1",
        }
    }
}

pub struct Channel<S> {
    s: S,
    t: TransportState,
    code: String,
    received: usize,
}

fn start(k: &Key, p: Purpose, is_first: bool) -> SyncResult<HandshakeState> {
    let n = PATTERN.parse().or(Err(SyncError::Locked))?;
    let b = Builder::new(n)
        .prologue(p.prologue())
        .and_then(|b| b.psk(0, k))
        .or(Err(SyncError::Locked))?;
    if is_first {
        b.build_initiator()
    } else {
        b.build_responder()
    }
    .or(Err(SyncError::Locked))
}

fn read_frame(s: &mut impl Read, most: usize) -> SyncResult<Vec<u8>> {
    let mut n = [0; 2];
    s.read_exact(&mut n)?;
    let n = usize::from(u16::from_be_bytes(n));
    if n > most {
        return Err(SyncError::TooLarge);
    }
    let mut b = vec![0; n];
    s.read_exact(&mut b)?;
    Ok(b)
}

fn write_frame(s: &mut impl Write, b: &[u8]) -> SyncResult<()> {
    let n = u16::try_from(b.len()).or(Err(SyncError::TooLarge))?;
    let mut f = Vec::with_capacity(b.len() + 2);
    f.extend(n.to_be_bytes());
    f.extend(b);
    s.write_all(&f)?;
    s.flush()?;
    Ok(())
}

fn six_digits(hash: &[u8]) -> String {
    let d = Sha256::new()
        .chain_update(b"strevo code")
        .chain_update(hash)
        .finalize();
    let mut n = 0u64;
    for b in &d[..8] {
        n = n << 8 | u64::from(*b);
    }
    format!("{:06}", n % 1_000_000)
}

pub fn accept_any<S: Read + Write>(
    mut s: S,
    keys: &[(Purpose, Key)],
) -> SyncResult<(usize, Channel<S>)> {
    let f = read_frame(&mut s, MAX_HANDSHAKE)?;
    for (n, (p, k)) in keys.iter().enumerate() {
        let mut h = start(k, *p, false)?;
        let mut b = [0; MAX_HANDSHAKE];
        if h.read_message(&f, &mut b).is_ok() {
            let m = h.write_message(&[], &mut b).or(Err(SyncError::Locked))?;
            write_frame(&mut s, &b[..m])?;
            return Ok((n, Channel::new(s, h)?));
        }
    }
    Err(SyncError::Locked)
}

pub fn connect(a: SocketAddr, k: &Key, p: Purpose) -> SyncResult<Channel<TcpStream>> {
    let s = TcpStream::connect_timeout(&a, CONNECT_TIMEOUT).or(Err(SyncError::Unreachable))?;
    s.set_nodelay(true)?;
    set_timeouts(&s, TIMEOUT)?;
    Channel::open(s, k, p)
}

pub fn set_timeouts(s: &TcpStream, d: Duration) -> SyncResult<()> {
    s.set_read_timeout(Some(d))?;
    s.set_write_timeout(Some(TIMEOUT))?;
    Ok(())
}

impl<S: Read + Write> Channel<S> {
    pub fn open(mut s: S, k: &Key, p: Purpose) -> SyncResult<Channel<S>> {
        let mut h = start(k, p, true)?;
        let mut b = [0; MAX_HANDSHAKE];
        let n = h.write_message(&[], &mut b).or(Err(SyncError::Locked))?;
        write_frame(&mut s, &b[..n])?;
        let f = match read_frame(&mut s, MAX_HANDSHAKE) {
            Err(SyncError::Io(e)) if e.kind() == std::io::ErrorKind::UnexpectedEof => {
                return Err(SyncError::Locked)
            }
            r => r?,
        };
        h.read_message(&f, &mut b).or(Err(SyncError::Locked))?;
        Channel::new(s, h)
    }

    fn new(s: S, h: HandshakeState) -> SyncResult<Channel<S>> {
        let code = six_digits(h.get_handshake_hash());
        Ok(Channel {
            s,
            t: h.into_transport_mode().or(Err(SyncError::Locked))?,
            code,
            received: 0,
        })
    }

    pub fn code(&self) -> &str {
        &self.code
    }

    pub fn stream(&self) -> &S {
        &self.s
    }

    pub fn send(&mut self, m: &Message) -> SyncResult<()> {
        let j = serde_json::to_vec(m).or(Err(SyncError::Malformed))?;
        let n = j.chunks(PIECE).count();
        let mut b = vec![0; MAX_FRAME];
        for (k, p) in j.chunks(PIECE).enumerate() {
            let mut x = Vec::with_capacity(p.len() + 1);
            x.push(if k + 1 == n { LAST } else { MORE });
            x.extend(p);
            let z = self
                .t
                .write_message(&x, &mut b)
                .or(Err(SyncError::Malformed))?;
            write_frame(&mut self.s, &b[..z])?;
        }
        Ok(())
    }

    pub fn receive(&mut self) -> SyncResult<Message> {
        let mut j = Vec::new();
        let mut b = vec![0; MAX_FRAME];
        loop {
            let f = read_frame(&mut self.s, MAX_FRAME)?;
            self.received += f.len();
            if self.received > MAX_ROUND {
                return Err(SyncError::TooLarge);
            }
            let n = self
                .t
                .read_message(&f, &mut b)
                .or(Err(SyncError::Malformed))?;
            let Some((flag, p)) = b[..n].split_first() else {
                return Err(SyncError::Malformed);
            };
            j.extend(p);
            match *flag {
                LAST => break,
                MORE => {}
                _ => return Err(SyncError::Malformed),
            }
        }
        let m: Message = serde_json::from_slice(&j).or(Err(SyncError::Malformed))?;
        match m {
            Message::Stop { reason } => Err(reason.into()),
            m => Ok(m),
        }
    }

    pub fn fail<T>(&mut self, e: SyncError) -> SyncResult<T> {
        if let Some(reason) = Tellable::from_error(&e) {
            let _ = self.send(&Message::Stop { reason });
        }
        Err(e)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;
    use std::thread::spawn;

    fn joined(k: Key) -> (Channel<TcpStream>, Channel<TcpStream>) {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let a = l.local_addr().unwrap();
        let h = spawn(move || connect(a, &k, Purpose::Sync).unwrap());
        let (s, _) = l.accept().unwrap();
        let (_, c) = accept_any(s, &[(Purpose::Sync, k)]).unwrap();
        (h.join().unwrap(), c)
    }

    #[test]
    fn messages_pass_and_both_sides_show_one_code() {
        let (mut a, mut b) = joined([7; 32]);
        assert_eq!(a.code(), b.code());
        assert_eq!(a.code().len(), 6);
        a.send(&Message::Bye).unwrap();
        assert_eq!(b.receive().unwrap(), Message::Bye);
    }

    #[test]
    fn unknown_keys_and_wrong_purposes_are_refused() {
        for (k, p) in [([8; 32], Purpose::Sync), ([7; 32], Purpose::Pair)] {
            let l = TcpListener::bind("127.0.0.1:0").unwrap();
            let a = l.local_addr().unwrap();
            let h = spawn(move || connect(a, &k, p).err());
            let (s, _) = l.accept().unwrap();
            let r = accept_any(s, &[(Purpose::Sync, [7; 32])]);
            assert!(matches!(r.err(), Some(SyncError::Locked)));
            assert!(h.join().unwrap().is_some());
        }
    }

    #[test]
    fn a_replayed_frame_is_refused() {
        let (mut a, mut b) = joined([7; 32]);
        let mut f = vec![0; 200];
        let n = a.t.write_message(b"\0\"bye\"", &mut f).unwrap();
        write_frame(&mut a.s, &f[..n]).unwrap();
        write_frame(&mut a.s, &f[..n]).unwrap();
        assert_eq!(b.receive().unwrap(), Message::Bye);
        assert!(matches!(b.receive(), Err(SyncError::Malformed)));
    }

    #[test]
    fn a_replayed_session_gets_nothing_out_of_the_pc() {
        let k = [7; 32];
        let mut h = start(&k, Purpose::Sync, true).unwrap();
        let mut b = [0; 256];
        let n = h.write_message(&[], &mut b).unwrap();
        let mut first = Vec::new();
        write_frame(&mut first, &b[..n]).unwrap();
        let mut old = vec![0; 40];
        old[1] = 38;
        first.extend(old);
        let s = Wire {
            input: std::io::Cursor::new(first),
            output: Vec::new(),
        };
        let (_, mut c) = accept_any(s, &[(Purpose::Sync, k)]).unwrap();
        let sent = c.s.output.len();
        assert!(matches!(c.receive(), Err(SyncError::Malformed)));
        assert_eq!(c.s.output.len(), sent);
    }

    #[test]
    fn oversized_and_malformed_input_is_refused() {
        let big = Wire {
            input: std::io::Cursor::new(vec![255; 70_000]),
            output: Vec::new(),
        };
        let r = accept_any(big, &[(Purpose::Sync, [7; 32])]);
        assert!(matches!(r.err(), Some(SyncError::TooLarge)));

        for t in [
            &b"\0not json"[..],
            b"\0{\"unknown\":{}}",
            b"\x09\"bye\"",
            b"",
        ] {
            let (mut a, mut b) = joined([7; 32]);
            let mut f = vec![0; 200];
            let n = a.t.write_message(t, &mut f).unwrap();
            write_frame(&mut a.s, &f[..n]).unwrap();
            assert!(matches!(b.receive(), Err(SyncError::Malformed)));
        }
    }

    #[test]
    fn a_round_over_the_limit_is_cut() {
        let (mut a, mut b) = joined([7; 32]);
        let h = spawn(move || {
            let mut f = vec![0; MAX_FRAME];
            let mut p = vec![b' '; PIECE + 1];
            p[0] = MORE;
            for _ in 0..200 {
                let n = a.t.write_message(&p, &mut f).unwrap();
                if write_frame(&mut a.s, &f[..n]).is_err() {
                    return;
                }
            }
        });
        assert!(matches!(b.receive(), Err(SyncError::TooLarge)));
        drop(b);
        h.join().unwrap();
    }

    struct Wire {
        input: std::io::Cursor<Vec<u8>>,
        output: Vec<u8>,
    }

    impl Read for Wire {
        fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> {
            self.input.read(b)
        }
    }

    impl Write for Wire {
        fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
            self.output.write(b)
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
}
