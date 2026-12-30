use std::fs::{create_dir_all, metadata, read_to_string, remove_file, rename, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

const MAX_BYTES: u64 = 1_000_000;
const FILES: u32 = 5;
const LAST_LINES: usize = 40;

pub struct LogFile {
    dir: PathBuf,
}

impl LogFile {
    pub fn new(dir: PathBuf) -> LogFile {
        LogFile { dir }
    }

    pub fn write(&self, s: &str) {
        let _ = self.append(s);
    }

    pub fn clear(&self) {
        for k in 0..FILES {
            let _ = remove_file(file_path(&self.dir, k));
        }
    }

    pub fn read_end(&self) -> String {
        let s = read_to_string(file_path(&self.dir, 0)).unwrap_or_default();
        let l: Vec<&str> = s.lines().collect();
        l[l.len().saturating_sub(LAST_LINES)..].join("\n")
    }

    fn append(&self, s: &str) -> std::io::Result<()> {
        create_dir_all(&self.dir)?;
        let p = file_path(&self.dir, 0);
        if let Ok(m) = metadata(&p) {
            if m.len() > MAX_BYTES {
                self.rotate();
            }
        }
        let mut f = OpenOptions::new().create(true).append(true).open(p)?;
        writeln!(f, "{} {s}", strevo_core::now_label())
    }

    fn rotate(&self) {
        for k in (0..FILES - 1).rev() {
            let _ = rename(file_path(&self.dir, k), file_path(&self.dir, k + 1));
        }
    }
}

fn file_path(d: &Path, k: u32) -> PathBuf {
    if k == 0 {
        d.join("strevo.log")
    } else {
        d.join(format!("strevo.{k}.log"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn log_rotates_and_keeps_five() {
        let d = std::env::temp_dir().join(format!("strevo-log-{}", std::process::id()));
        let l = LogFile::new(d.clone());
        let s = "x".repeat(MAX_BYTES as usize + 1);
        for _ in 0..8 {
            l.write(&s);
        }
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), FILES as usize);
        for n in 0..60 {
            l.write(&format!("line {n}"));
        }
        assert_eq!(l.read_end().lines().count(), LAST_LINES);
        assert!(l.read_end().ends_with("line 59"));
        l.clear();
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), 0);
        std::fs::remove_dir_all(d).unwrap();
    }
}
