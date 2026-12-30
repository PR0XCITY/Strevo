use std::net::{TcpListener, TcpStream};
use std::thread::{spawn, JoinHandle};
use std::time::{Duration, Instant};
use strevo_core::planner::{Log, LogSource, Pour};
use strevo_core::store::{GoalRow, Seen, Store};
use strevo_core::sync::{
    answer_round, connect, join_pc, new_key, run_round, Book, Door, Guest, Key, Offer, Outcome,
    Purpose, StoreBook, SyncError, SyncResult,
};
use strevo_core::Day;

fn log(id: &str, v: Pour) -> Log {
    Log {
        date: Day::try_from("2030-09-02".to_string()).unwrap(),
        task_id: id.into(),
        value: v,
        ml: 30,
        minutes: 0,
        day_total: 80,
        source: LogSource::User,
        parts: 0,
    }
}

fn goal(n: usize, size: usize) -> GoalRow {
    GoalRow {
        id: format!("goal-{n}"),
        name: "n".into(),
        value: Some("v".repeat(size)),
        track: None,
        due: None,
    }
}

fn listen() -> (TcpListener, std::net::SocketAddr) {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let a = l.local_addr().unwrap();
    (l, a)
}

fn serve(
    mut pc: Store,
    phone: String,
    k: Key,
    l: TcpListener,
) -> JoinHandle<(Store, SyncResult<Outcome>)> {
    spawn(move || {
        let d = Door {
            offer: None,
            peers: vec![(phone.clone(), k)],
        };
        let (s, _) = l.accept().unwrap();
        let (g, mut c) = d.let_in(s, Instant::now()).unwrap();
        assert_eq!(g, Guest::Known(phone.clone()));
        let mut b = StoreBook {
            store: &mut pc,
            name: "PC",
        };
        let r = answer_round(&mut c, &mut b, &phone);
        (pc, r)
    })
}

fn sync(pc: Store, phone: &mut Store) -> (Store, SyncResult<Outcome>, SyncResult<Outcome>) {
    let k = new_key().unwrap();
    let (l, a) = listen();
    let id = pc.device().to_string();
    let h = serve(pc, phone.device().into(), k, l);
    let mut c = connect(a, &k, Purpose::Sync).unwrap();
    let mut b = StoreBook {
        store: phone,
        name: "Phone",
    };
    let r = run_round(&mut c, &mut b, &id);
    drop(c);
    let (pc, x) = h.join().unwrap();
    (pc, x, r)
}

fn new_store() -> Store {
    Store::open_in_memory().unwrap()
}

#[test]
fn a_log_made_offline_arrives_and_the_count_goes_to_zero() {
    let (mut pc, mut phone) = (new_store(), new_store());
    phone.save(&log("run", Pour::Full)).unwrap();
    pc.save(&log("read", Pour::Half)).unwrap();
    assert_eq!(phone.waiting_logs(&Seen::new()).unwrap(), 1);
    let (pc, a, b) = sync(pc, &mut phone);
    let (a, b) = (a.unwrap(), b.unwrap());
    assert_eq!((a.received, b.received), (1, 1));
    assert_eq!(phone.waiting_logs(&b.theirs).unwrap(), 0);
    assert_eq!(pc.waiting_logs(&a.theirs).unwrap(), 0);
    assert_eq!(pc.all::<Log>().unwrap(), phone.all::<Log>().unwrap());
    let (_, a, b) = sync(pc, &mut phone);
    assert_eq!((a.unwrap().received, b.unwrap().received), (0, 0));
}

#[test]
fn a_large_history_crosses_in_rounds() {
    let (mut pc, mut phone) = (new_store(), new_store());
    for n in 0..60 {
        pc.save(&goal(n, 100_000)).unwrap();
        phone.save(&goal(n + 60, 100_000)).unwrap();
    }
    for _ in 0..4 {
        let (p, a, b) = sync(pc, &mut phone);
        a.unwrap();
        b.unwrap();
        pc = p;
    }
    assert_eq!(pc.all::<GoalRow>().unwrap().len(), 120);
    assert_eq!(phone.all::<GoalRow>().unwrap().len(), 120);
}

struct Dying<'a> {
    b: StoreBook<'a>,
    left: usize,
}

impl Book for Dying<'_> {
    fn hello(&mut self) -> strevo_core::Result<strevo_core::sync::Hello> {
        self.b.hello()
    }

    fn changes_after(
        &mut self,
        s: &Seen,
        n: usize,
    ) -> strevo_core::Result<strevo_core::store::Batch> {
        self.b.changes_after(s, n)
    }

    fn apply(&mut self, l: &[strevo_core::store::Change]) -> strevo_core::Result<usize> {
        if self.left == 0 {
            return Err(std::io::Error::other("gone").into());
        }
        self.left -= 1;
        self.b.apply(l)
    }

    fn seen(&mut self) -> strevo_core::Result<Seen> {
        self.b.seen()
    }

    fn join(&mut self) -> strevo_core::Result<()> {
        self.b.join()
    }
}

#[test]
fn a_round_cut_half_way_is_finished_by_the_next() {
    let (mut pc, mut phone) = (new_store(), new_store());
    for n in 0..30 {
        pc.save(&goal(n, 100_000)).unwrap();
    }
    phone.save(&log("run", Pour::Full)).unwrap();
    let k = new_key().unwrap();
    let (l, a) = listen();
    let id = pc.device().to_string();
    let h = serve(pc, phone.device().into(), k, l);
    let mut c = connect(a, &k, Purpose::Sync).unwrap();
    let mut b = Dying {
        b: StoreBook {
            store: &mut phone,
            name: "Phone",
        },
        left: 1,
    };
    assert!(run_round(&mut c, &mut b, &id).is_err());
    drop(c);
    let (pc, r) = h.join().unwrap();
    assert!(r.is_err());
    let n = phone.all::<GoalRow>().unwrap().len();
    assert!(n > 0 && n < 30, "{n}");
    let (pc, _, r) = sync(pc, &mut phone);
    r.unwrap();
    assert_eq!(phone.all::<GoalRow>().unwrap().len(), 30);
    assert_eq!(pc.all::<Log>().unwrap().len(), 1);
}

#[test]
fn a_stranger_with_a_known_key_but_another_name_is_refused() {
    let (pc, mut phone) = (new_store(), new_store());
    let k = new_key().unwrap();
    let (l, a) = listen();
    let id = pc.device().to_string();
    let h = serve(pc, strevo_core::store::new_id(), k, l);
    phone.save(&log("run", Pour::Full)).unwrap();
    let mut c = connect(a, &k, Purpose::Sync).unwrap();
    let mut b = StoreBook {
        store: &mut phone,
        name: "Phone",
    };
    assert!(run_round(&mut c, &mut b, &id).is_err());
    let (pc, r) = h.join().unwrap();
    assert!(matches!(r, Err(SyncError::Locked)));
    assert!(pc.all::<Log>().unwrap().is_empty());
}

#[test]
fn another_schema_says_which_app_to_update() {
    let (mut pc, mut phone) = (new_store(), new_store());
    let mut a = StoreBook {
        store: &mut pc,
        name: "PC",
    };
    let mut b = StoreBook {
        store: &mut phone,
        name: "Phone",
    };
    let x = a.hello().unwrap();
    let mut y = b.hello().unwrap();
    assert!(x.check(&y).is_ok());
    y.schema += 1;
    assert!(matches!(y.check(&x), Err(SyncError::OldHere)));
    assert!(matches!(x.check(&y), Err(SyncError::OldThere)));
}

fn pc_offer(pc: &Store, port: u16) -> Offer {
    Offer::new(pc.device(), vec![[127, 0, 0, 1].into()], port).unwrap()
}

#[test]
fn pairing_gives_both_sides_one_new_key() {
    let (mut pc, mut phone) = (new_store(), new_store());
    let (l, a) = listen();
    let o = pc_offer(&pc, a.port());
    let scanned = Offer::from_text(&o.to_text()).unwrap();
    let own = StoreBook {
        store: &mut phone,
        name: "Phone",
    }
    .hello()
    .unwrap();
    let id = own.device.clone();
    let h = spawn(move || {
        let mut code = String::new();
        let j = join_pc(&scanned, &own, |c| code = c.into()).unwrap();
        (code, j.key, j.pc.name)
    });
    let d = Door {
        offer: Some(o.clone()),
        peers: Vec::new(),
    };
    let (g, mut c) = d.let_in(l.accept().unwrap().0, Instant::now()).unwrap();
    assert_eq!(g, Guest::New);
    let own = StoreBook {
        store: &mut pc,
        name: "PC",
    }
    .hello()
    .unwrap();
    let guest = Offer::read_guest(&mut c, &own).unwrap();
    assert_eq!((guest.device, guest.name.as_str()), (id, "Phone"));
    let k = new_key().unwrap();
    let code = c.code().to_string();
    Offer::confirm(&mut c, own, &k, true).unwrap();
    let (shown, got, name) = h.join().unwrap();
    assert_eq!((shown, got, name.as_str()), (code, k, "PC"));
    assert_ne!(k, o.key);
}

#[test]
fn a_pairing_turned_down_on_the_pc_gives_no_key() {
    let (mut pc, mut phone) = (new_store(), new_store());
    let (l, a) = listen();
    let o = pc_offer(&pc, a.port());
    let x = o.clone();
    let own = StoreBook {
        store: &mut phone,
        name: "Phone",
    }
    .hello()
    .unwrap();
    let h = spawn(move || join_pc(&x, &own, |_| {}).err());
    let d = Door {
        offer: Some(o),
        peers: Vec::new(),
    };
    let (_, mut c) = d.let_in(l.accept().unwrap().0, Instant::now()).unwrap();
    let own = StoreBook {
        store: &mut pc,
        name: "PC",
    }
    .hello()
    .unwrap();
    Offer::read_guest(&mut c, &own).unwrap();
    let r = Offer::confirm(&mut c, own, &new_key().unwrap(), false);
    assert!(matches!(r, Err(SyncError::Declined)));
    assert!(matches!(h.join().unwrap(), Some(SyncError::Declined)));
}

#[test]
fn an_expired_code_opens_nothing() {
    let (pc, mut phone) = (new_store(), new_store());
    let (l, a) = listen();
    let o = pc_offer(&pc, a.port());
    let x = o.clone();
    let own = StoreBook {
        store: &mut phone,
        name: "Phone",
    }
    .hello()
    .unwrap();
    let h = spawn(move || join_pc(&x, &own, |_| {}).err());
    let d = Door {
        offer: Some(o),
        peers: vec![("someone".into(), [9; 32])],
    };
    let late = Instant::now() + Duration::from_secs(121);
    let s: TcpStream = l.accept().unwrap().0;
    assert!(matches!(d.let_in(s, late).err(), Some(SyncError::Locked)));
    assert!(matches!(h.join().unwrap(), Some(SyncError::Expired)));
}
