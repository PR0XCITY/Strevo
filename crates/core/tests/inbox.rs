mod common;

use common::{day, sample_store, NOW, TODAY};
use serde_json::{json, Value};
use std::path::Path;
use strevo_core::full::build_full_view;
use strevo_core::inbox::*;
use strevo_core::store::*;

fn sample() -> Value {
    json!({
        "schema": 1,
        "kind": "internship",
        "title": "Security intern, Example Ltd",
        "detail": "Asks for Python and network security.",
        "link": "https://example.com/jobs/1",
        "due": "2030-09-20",
        "hours": 2,
        "source": "Duet"
    })
}

fn with(k: &str, v: Value) -> Value {
    let mut x = sample();
    x[k] = v;
    x
}

fn read(v: &Value) -> Reading {
    read_find(v.to_string().as_bytes(), day(TODAY))
}

fn good(v: &Value) -> Find {
    match read(v) {
        Reading::Good(f) => f,
        r => panic!("{r:?}"),
    }
}

fn draft(due: &str) -> DeadlineDraft {
    DeadlineDraft {
        id: None,
        kind: "Internship".into(),
        name: "Security intern".into(),
        due: day(due),
        minutes: 120,
    }
}

fn write(d: &Path, n: &str, v: &str) {
    std::fs::write(d.join(n), v).unwrap();
}

#[test]
fn a_find_is_read() {
    let f = good(&sample());
    assert_eq!(f.title, "Security intern, Example Ltd");
    assert_eq!(f.hours, Some(2.0));
    assert_eq!(f.state, FindState::New);
    let mut x = sample();
    for k in ["detail", "link", "due", "hours"] {
        x.as_object_mut().unwrap().remove(k);
    }
    let f = good(&x);
    assert_eq!((f.link, f.due, f.hours), (None, None, None));
}

#[test]
fn hostile_files_are_refused() {
    let bad = [
        with("schema", json!(2)),
        with("schema", json!("1")),
        with("kind", json!("idea")),
        with("kind", json!("<b>job</b>")),
        with("title", json!("")),
        with("title", json!("   ")),
        with("title", json!(["x"])),
        with("title", json!("x".repeat(121))),
        with("title", json!("two\nlines")),
        with("title", json!("moc.elpmaxe\u{202e}")),
        with("title", json!("a\u{0}b")),
        with("detail", json!("x".repeat(401))),
        with("detail", json!("\u{1b}[31mred")),
        with("source", json!("x".repeat(61))),
        with("source", Value::Null),
        with("due", json!("2030-02-30")),
        with("due", json!("tomorrow")),
        with("due", json!("2032-01-01")),
        with("hours", json!(0.4)),
        with("hours", json!(20.5)),
        with("hours", json!(-1)),
        with("hours", json!("2")),
        with("extra", json!(1)),
        json!([sample()]),
        json!(null),
    ];
    for x in &bad {
        assert_eq!(read(x), Reading::Bad, "{x}");
    }
    for l in [
        "http://example.com",
        "HTTPS://example.com",
        "javascript:alert(1)",
        "file:///c:/windows/system32/calc.exe",
        "https://",
        "https://localhost",
        "https://user:pass@example.com/",
        "https://example.com@evil.example/",
        "https://exa mple.com",
        "https://example.com/\u{202e}gpj",
        "https://ex\u{0430}mple.com",
        "https://example.com/\"&calc",
        "https://example.com\\@evil.example",
        "https://example.com:99999/",
    ] {
        assert_eq!(read(&with("link", json!(l))), Reading::Bad, "{l}");
    }
    assert!(is_plain_link("https://example.com:8443/a?b=c&d=%20#e"));
    let twice = r#"{"schema":1,"schema":1,"kind":"job","title":"a","source":"b"}"#;
    let deep = "[".repeat(10_000);
    for b in [twice, deep.as_str(), "", "{", "\u{feff}{}"] {
        assert_eq!(read_find(b.as_bytes(), day(TODAY)), Reading::Bad);
    }
    assert_eq!(read_find(&[0xff, 0xfe, 0x00], day(TODAY)), Reading::Bad);
    let long = format!("{}{}", sample(), " ".repeat(16 * 1024));
    assert_eq!(read_find(long.as_bytes(), day(TODAY)), Reading::Bad);
    assert_eq!(read(&with("due", json!("2030-09-02"))), Reading::Past);
}

#[test]
fn a_file_is_read_once_it_has_settled() {
    let t = tempfile::tempdir().unwrap();
    let d = t.path();
    let mut w = Watch::default();
    write(d, "strevo-2030-09-03-a.json", "{\"schema\":");
    assert!(w.read_folder(d, day(TODAY)).unwrap().is_empty());
    write(d, "strevo-2030-09-03-a.json", &sample().to_string());
    assert!(w.read_folder(d, day(TODAY)).unwrap().is_empty());
    assert_eq!(w.read_folder(d, day(TODAY)).unwrap().len(), 1);
    assert!(w.read_folder(d, day(TODAY)).unwrap().is_empty());
    assert_eq!(w.skipped(), 0);
}

#[test]
fn folder_passes_are_small_and_leave_files_alone() {
    let t = tempfile::tempdir().unwrap();
    let d = t.path();
    for n in 0..60 {
        let x = with("link", json!(format!("https://example.com/{n}")));
        write(d, &format!("strevo-{n}.json"), &x.to_string());
    }
    write(d, "strevo-bad.json", "nope");
    write(d, "strevo-big.json", &" ".repeat(17 * 1024));
    write(d, "other.json", "nope");
    write(d, "strevo-note.txt", "nope");
    std::fs::create_dir(d.join("strevo-folder.json")).unwrap();
    let mut w = Watch::default();
    let mut n = Vec::new();
    for _ in 0..4 {
        n.push(w.read_folder(d, day(TODAY)).unwrap().len());
    }
    assert_eq!(n, [0, 50, 10, 0]);
    assert_eq!(w.skipped(), 2);
    assert_eq!(std::fs::read_dir(d).unwrap().count(), 65);
    std::fs::remove_file(d.join("strevo-bad.json")).unwrap();
    w.read_folder(d, day(TODAY)).unwrap();
    assert_eq!(w.skipped(), 1);
    assert!(w.read_folder(&d.join("gone"), day(TODAY)).is_err());
}

#[test]
fn adding_makes_a_deadline_once() {
    let mut s = sample_store();
    let f = good(&sample());
    assert_eq!(s.keep_finds(std::slice::from_ref(&f)).unwrap(), 1);
    let v = build_full_view(&s, day(TODAY), None, NOW).unwrap();
    assert!(v.inbox.is_shown);
    assert_eq!(v.inbox.finds[0].by, "Duet. Due Fri 20 Sep");
    assert_eq!(v.inbox.finds[0].minutes, 120);
    s.judge(day(TODAY), &draft("2030-09-20")).unwrap();
    assert!(s.add_find(day(TODAY), &f.id, &draft("2030-09-01")).is_err());
    assert_eq!(s.new_finds().unwrap().len(), 1);
    s.add_find(day(TODAY), &f.id, &draft("2030-09-20")).unwrap();
    assert_eq!(s.all::<DeadlineRow>().unwrap().len(), 1);
    assert!(s.add_find(day(TODAY), &f.id, &draft("2030-09-20")).is_err());
    assert_eq!(s.keep_finds(&[f]).unwrap(), 0);
    assert!(s.new_finds().unwrap().is_empty());
}

#[test]
fn not_for_me_is_for_good() {
    let mut s = sample_store();
    let f = good(&sample());
    s.keep_finds(std::slice::from_ref(&f)).unwrap();
    assert_eq!(s.find_link(&f.id).unwrap(), "https://example.com/jobs/1");
    s.hide_find(&f.id).unwrap();
    let again = good(&with("title", json!("Same link, new title")));
    assert_eq!(s.keep_finds(&[again]).unwrap(), 0);
    assert!(s.new_finds().unwrap().is_empty());
    assert!(s.find_link(&f.id).is_err());
    assert!(s.hide_find(&f.id).is_err());
}

#[test]
fn a_flood_stops_at_two_hundred() {
    let mut s = sample_store();
    let mut l = Vec::new();
    for n in 0..210 {
        l.push(good(&with(
            "link",
            json!(format!("https://example.com/{n}")),
        )));
    }
    assert_eq!(s.keep_finds(&l).unwrap(), 200);
    assert_eq!(s.keep_finds(&l).unwrap(), 0);
}
