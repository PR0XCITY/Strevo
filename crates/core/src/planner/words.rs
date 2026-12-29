use std::fmt::Display;

pub fn hours_and_minutes(m: u32) -> String {
    match (m / 60, m % 60) {
        (0, r) => format!("{r}m"),
        (h, 0) => format!("{h}h"),
        (h, r) => format!("{h}h {r}m"),
    }
}

pub fn count_of(n: impl Display + PartialEq<i64>, s: &str) -> String {
    if n == 1 {
        format!("{n} {s}")
    } else {
        format!("{n} {s}s")
    }
}

pub fn lower_first(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_lowercase().chain(c).collect(),
        None => String::new(),
    }
}
