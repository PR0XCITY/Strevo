mod common;

use common::{day, TODAY};
use strevo_core::store::{erase_data, Store};

#[test]
fn everything_strevo_made_is_gone_and_nothing_else() {
    let t = tempfile::tempdir().unwrap();
    let (d, b) = (t.path(), t.path().join("backups"));
    let mut s = Store::open(&d.join("strevo.db")).unwrap();
    s.set_enjoyed(&["Music".into()]).unwrap();
    s.back_up(&b, day(TODAY), true).unwrap();
    std::fs::write(d.join("strevo.before-3.db"), "x").unwrap();
    std::fs::write(d.join("notes.txt"), "mine").unwrap();
    let old = s.device().to_string();
    drop(s);
    erase_data(d, &b).unwrap();
    let mut l = Vec::new();
    for e in std::fs::read_dir(d).unwrap() {
        l.push(e.unwrap().file_name().into_string().unwrap());
    }
    assert_eq!(l, ["notes.txt"]);
    let s = Store::open(&d.join("strevo.db")).unwrap();
    assert!(s.enjoyed().unwrap().is_empty());
    assert_ne!(s.device(), old);
}

#[cfg(windows)]
#[test]
fn data_in_use_is_left_whole() {
    let t = tempfile::tempdir().unwrap();
    let (d, b) = (t.path(), t.path().join("backups"));
    let p = d.join("strevo.db");
    let s = Store::open(&p).unwrap();
    s.back_up(&b, day(TODAY), true).unwrap();
    let e = erase_data(d, &b).unwrap_err();
    assert!(e.to_string().contains("Close Claude"), "{e}");
    assert_eq!(std::fs::read_dir(&b).unwrap().count(), 1);
}
