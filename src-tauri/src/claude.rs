use std::env::var_os;
use std::path::PathBuf;

const FILE: &str = "claude_desktop_config.json";

pub fn find_config_file() -> Option<String> {
    let mut l = list_places();
    for p in &l {
        if p.is_file() {
            return Some(p.to_string_lossy().into_owned());
        }
    }
    Some(l.pop()?.to_string_lossy().into_owned())
}

fn list_places() -> Vec<PathBuf> {
    let mut r = Vec::new();
    if let Some(d) = var_os("LOCALAPPDATA").map(PathBuf::from) {
        push_named(&mut r, d.join("Claude-Data"), "");
        push_named(&mut r, d.join("Packages"), "LocalCache/Roaming/Claude");
    }
    if let Some(d) = var_os("APPDATA").map(PathBuf::from) {
        r.push(d.join("Claude").join(FILE));
    }
    r
}

fn push_named(r: &mut Vec<PathBuf>, folder: PathBuf, inner: &str) {
    let Ok(l) = std::fs::read_dir(folder) else {
        return;
    };
    for e in l.flatten() {
        let n = e.file_name().to_string_lossy().to_lowercase();
        if n.starts_with("claude_") {
            r.push(e.path().join(inner).join(FILE));
        }
    }
}
