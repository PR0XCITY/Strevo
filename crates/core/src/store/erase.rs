use super::actions::BACKUP_PREFIX;
use crate::{Error, Result};
use std::fs::{read_dir, remove_dir, remove_file};
use std::io::ErrorKind;
use std::path::Path;

const FILE: &str = "strevo.db";
const OLD_PREFIX: &str = "strevo.";

pub fn erase_data(dir: &Path, backups: &Path) -> Result<()> {
    drop_file(&dir.join(FILE))?;
    drop_named(dir, OLD_PREFIX)?;
    drop_named(backups, BACKUP_PREFIX)?;
    let _ = remove_dir(backups);
    Ok(())
}

fn drop_named(dir: &Path, start: &str) -> Result<()> {
    if !dir.exists() {
        return Ok(());
    }
    for e in read_dir(dir)? {
        let e = e?;
        let n = e.file_name().to_string_lossy().into_owned();
        if e.file_type()?.is_file() && n.starts_with(start) && is_ours(&n) {
            drop_file(&e.path())?;
        }
    }
    Ok(())
}

fn is_ours(n: &str) -> bool {
    for s in [".db", ".db-wal", ".db-shm", ".part"] {
        if n.ends_with(s) {
            return true;
        }
    }
    false
}

fn drop_file(p: &Path) -> Result<()> {
    match remove_file(p) {
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        Err(e) if is_in_use(&e) => Err(Error::Invalid(
            "Another program is using your data. Close Claude and try again.".into(),
        )),
        r => Ok(r?),
    }
}

fn is_in_use(e: &std::io::Error) -> bool {
    cfg!(windows) && e.raw_os_error() == Some(32)
}
