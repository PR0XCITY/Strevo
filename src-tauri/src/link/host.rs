use super::*;
use crate::vault::{keep_key, read_key};
use std::io::ErrorKind;
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};
use strevo_core::sync::{
    answer_probe, answer_round, draw_qr, new_key, own_addresses, set_timeouts, Door, Guard, Guest,
    Offer, OFFER_SECONDS, PORT,
};

const MOST_GUESTS: usize = 8;
const LOOK_AGAIN: Duration = Duration::from_secs(1);

#[derive(Default)]
pub struct HostState {
    door: Door,
    server: Option<Arc<AtomicBool>>,
    guard: Guard,
    guests: usize,
    waiting: Option<Waiting>,
}

struct Waiting {
    view: GuestView,
    answer: Sender<bool>,
}

fn port() -> u16 {
    if cfg!(debug_assertions) {
        if let Ok(s) = std::env::var("STREVO_PORT") {
            return s.parse().unwrap_or(PORT);
        }
    }
    PORT
}

fn pc_name() -> String {
    short_name(&std::env::var("COMPUTERNAME").unwrap_or_default())
}

pub fn describe(g: &LinkState, v: &mut LinkView) {
    if let Some(w) = &g.host.waiting {
        v.guest = Some(w.view.clone());
    }
    let Some(o) = &g.host.door.offer else {
        return;
    };
    let age = o.made.elapsed().as_secs();
    if age >= OFFER_SECONDS {
        return;
    }
    if let Ok((size, cells)) = draw_qr(&o.to_text()) {
        v.offer = Some(OfferView {
            size,
            cells,
            seconds: OFFER_SECONDS - age,
        });
    }
}

fn read_peers(a: &AppHandle) -> Reply<Vec<(String, strevo_core::sync::Key)>> {
    let k = a.state::<Desk>();
    let peers = k.check(k.open()?.store()?.peers())?;
    let mut l = Vec::new();
    for p in peers {
        if let Some(x) = read_key(a, &p.key_ref)? {
            l.push((p.device, x));
        }
    }
    Ok(l)
}

pub fn refresh(a: &AppHandle) -> Reply<()> {
    let l = read_peers(a)?;
    a.state::<Link>().lock().host.door.peers = l;
    keep_listening(a);
    Ok(())
}

pub fn keep_listening(a: &AppHandle) {
    let l = a.state::<Link>();
    let mut g = l.lock();
    if g.host.server.is_some() || g.host.door.is_shut(Instant::now()) {
        return;
    }
    let at = (Ipv4Addr::UNSPECIFIED, port());
    let (t, u) = match (TcpListener::bind(at), UdpSocket::bind(at)) {
        (Ok(t), Ok(u)) => (t, u),
        (t, u) => {
            let e = t.err().or(u.err());
            a.state::<Desk>().note(&format!("{e:?}"));
            g.problem = Some("Another program is using the port Strevo needs.".into());
            return;
        }
    };
    g.problem = None;
    let stop = Arc::new(AtomicBool::new(false));
    g.host.server = Some(stop.clone());
    let (b, s) = (a.clone(), stop.clone());
    std::thread::spawn(move || accept_guests(&b, &t, &s));
    let b = a.clone();
    std::thread::spawn(move || answer_probes(&b, &u, &stop));
}

fn answer_probes(a: &AppHandle, u: &UdpSocket, stop: &AtomicBool) {
    let _ = u.set_read_timeout(Some(LOOK_AGAIN));
    let mut b = [0; 128];
    loop {
        let l = a.state::<Link>();
        {
            let mut g = l.lock();
            if g.host.door.is_shut(Instant::now()) {
                g.host.server = None;
                g.host.door.offer = None;
                break;
            }
        }
        let Ok((n, from)) = u.recv_from(&mut b) else {
            continue;
        };
        let keys = l.lock().host.door.keys();
        if let Some(r) = answer_probe(&b[..n], &keys, port()) {
            let _ = u.send_to(&r, from);
        }
    }
    stop.store(true, Ordering::Release);
    let _ = TcpStream::connect((Ipv4Addr::LOCALHOST, port()));
    announce(a);
}

fn accept_guests(a: &AppHandle, t: &TcpListener, stop: &AtomicBool) {
    loop {
        let r = t.accept();
        if stop.load(Ordering::Acquire) {
            return;
        }
        let Ok((s, from)) = r else {
            std::thread::sleep(LOOK_AGAIN);
            continue;
        };
        let l = a.state::<Link>();
        {
            let mut g = l.lock();
            let now = Instant::now();
            if g.host.guests >= MOST_GUESTS || !g.host.guard.lets_in(from.ip(), now) {
                continue;
            }
            g.host.guests += 1;
        }
        let b = a.clone();
        std::thread::spawn(move || {
            serve(&b, s, from);
            b.state::<Link>().lock().host.guests -= 1;
        });
    }
}

fn serve(a: &AppHandle, s: TcpStream, from: SocketAddr) {
    let l = a.state::<Link>();
    let door = l.lock().host.door.clone();
    let (g, c) = match door.let_in(s, Instant::now()) {
        Ok(x) => x,
        Err(_) => {
            l.lock().host.guard.failed(from.ip(), Instant::now());
            return;
        }
    };
    let r = match g {
        Guest::Known(d) => sync_with(a, c, d),
        Guest::New => {
            let is_first = l.lock().host.door.offer.take().is_some();
            if !is_first {
                return;
            }
            pair_with(a, c)
        }
    };
    if let Err(e) = r {
        let is_cut = matches!(&e, SyncError::Io(x) if x.kind() != ErrorKind::Other);
        if is_cut {
            a.state::<Desk>().note(&format!("{e:?}"));
            announce(a);
        } else {
            set_problem(a, Some(&e));
        }
    }
}

type Wire = strevo_core::sync::Channel<TcpStream>;

fn book<'a>(k: &'a Desk, peer: Option<String>) -> DeskBook<'a> {
    DeskBook {
        desk: k,
        name: pc_name(),
        peer,
    }
}

fn sync_with(a: &AppHandle, mut c: Wire, device: String) -> Result<(), SyncError> {
    let k = a.state::<Desk>();
    let o = answer_round(&mut c, &mut book(&k, Some(device.clone())), &device)?;
    finish_round(a, &device, None, &o);
    Ok(())
}

fn pair_with(a: &AppHandle, mut c: Wire) -> Result<(), SyncError> {
    let k = a.state::<Desk>();
    let own = book(&k, None).hello()?;
    let h = Offer::read_guest(&mut c, &own)?;
    let (answer, line) = channel();
    a.state::<Link>().lock().host.waiting = Some(Waiting {
        view: GuestView {
            name: h.name.clone(),
            code: c.code().into(),
        },
        answer,
    });
    announce(a);
    let is_yes = line.recv_timeout(Duration::from_secs(OFFER_SECONDS - 5)) == Ok(true);
    a.state::<Link>().lock().host.waiting = None;
    announce(a);
    let x = new_key()?;
    set_timeouts(c.stream(), Duration::from_secs(10))?;
    match Offer::confirm(&mut c, own, &x, is_yes) {
        Err(SyncError::Declined) => return Ok(()),
        r => r?,
    }
    let kept = keep_key(a, &key_name(&h.device), &x)
        .and_then(|()| add_peer(a, &h, None))
        .and_then(|()| refresh(a));
    if let Err(p) = kept {
        return Err(Error::Invalid(p.0).into());
    }
    set_problem(a, None);
    Ok(())
}

#[tauri::command(async)]
pub fn offer_pairing(a: AppHandle) -> Reply<LinkView> {
    let k = a.state::<Desk>();
    let device = k.open()?.store()?.device().to_string();
    let l = own_addresses();
    if l.is_empty() {
        return Err(Problem("Connect this PC to a network first.".into()));
    }
    match Offer::new(&device, l, port()) {
        Ok(o) => a.state::<Link>().lock().host.door.offer = Some(o),
        Err(e) => return Err(into_problem(&a, e)),
    }
    keep_listening(&a);
    super::describe(&a)
}

#[tauri::command(async)]
pub fn cancel_pairing(a: AppHandle) -> Reply<LinkView> {
    a.state::<Link>().lock().host.door.offer = None;
    super::describe(&a)
}

#[tauri::command(async)]
pub fn answer_pairing(a: AppHandle, yes: bool) -> Reply<LinkView> {
    if let Some(w) = a.state::<Link>().lock().host.waiting.take() {
        let _ = w.answer.send(yes);
    }
    super::describe(&a)
}
