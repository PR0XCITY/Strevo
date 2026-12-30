use crate::{Error, Result};
use serde::Deserialize;

const KINDS: [(&str, &str); 10] = [
    ("f64", "a number"),
    ("f32", "a number"),
    ("u32", "a whole number"),
    ("a string", "text in quotes"),
    ("a borrowed string", "text in quotes"),
    ("a boolean", "true or false"),
    ("a sequence", "a list in square brackets"),
    ("sequence", "a list in square brackets"),
    ("string or map", "text in quotes"),
    ("map", "a block in curly brackets"),
];

#[derive(Clone, Copy)]
pub struct Page<'a> {
    all: &'a str,
}

impl<'a> Page<'a> {
    pub fn new(all: &'a str) -> Page<'a> {
        Page { all }
    }

    fn line_of(&self, s: &str) -> usize {
        let at = (s.as_ptr() as usize).saturating_sub(self.all.as_ptr() as usize);
        let mut n = 1;
        for b in self.all.bytes().take(at) {
            n += usize::from(b == b'\n');
        }
        n
    }

    pub fn read<T: Deserialize<'a>>(&self, s: &'a str, who: &str) -> Result<T> {
        match serde_json::from_str(s) {
            Ok(x) => Ok(x),
            Err(e) => {
                let n = self.line_of(s) + e.line().saturating_sub(1);
                Err(at_line(n, who, &plain_cause(&e)))
            }
        }
    }

    pub fn wrong(&self, s: &str, field: &str, who: &str, why: &str) -> Error {
        let k = s.find(&format!("\"{field}\"")).unwrap_or(0);
        at_line(self.line_of(&s[k..]), who, why)
    }
}

fn at_line(n: usize, who: &str, why: &str) -> Error {
    let w = if who.is_empty() {
        String::new()
    } else {
        format!(", {who}")
    };
    Error::Invalid(format!("Line {n}{w}: {why}"))
}

fn plain_cause(e: &serde_json::Error) -> String {
    let s = e.to_string();
    let s = match s.rfind(" at line ") {
        Some(k) => &s[..k],
        None => &s,
    };
    if e.is_eof() {
        return "The text stops too early. Copy all of it, down to the last bracket.".into();
    }
    if let Some(f) = quoted_after(s, "unknown field ") {
        return format!("Strevo does not know \"{f}\" here. Take it out.");
    }
    if let Some(f) = quoted_after(s, "missing field ") {
        return format!("\"{f}\" is missing.");
    }
    if let Some(f) = quoted_after(s, "duplicate field ") {
        return format!("\"{f}\" is there twice.");
    }
    if let Some((got, want)) = expected(s, "unknown variant ") {
        let want = want.trim_start_matches("one of ").replace('`', "");
        return format!("{} is not known here. Use {want}.", got.replace('`', "\""));
    }
    for start in ["invalid type: ", "invalid value: "] {
        if let Some((got, want)) = expected(s, start) {
            return format!("This should be {}, but it is {}.", kind(want), word(got));
        }
    }
    if e.is_syntax() {
        return "A comma, a quote or a bracket is wrong here.".into();
    }
    format!("{}.", s.trim_end_matches('.'))
}

fn quoted_after<'a>(s: &'a str, start: &str) -> Option<&'a str> {
    s.strip_prefix(start)?.strip_prefix('`')?.split('`').next()
}

fn expected<'a>(s: &'a str, start: &str) -> Option<(&'a str, &'a str)> {
    s.strip_prefix(start)?.split_once(", expected ")
}

fn kind(s: &str) -> &str {
    for (k, w) in KINDS {
        if k == s {
            return w;
        }
    }
    if s.starts_with("struct") {
        "a block in curly brackets"
    } else {
        s
    }
}

fn word(s: &str) -> String {
    let s = s
        .replace("floating point ", "")
        .replace("integer ", "")
        .replace("string ", "the text ");
    match s.as_str() {
        "map" => "a block in curly brackets".into(),
        "sequence" => "a list".into(),
        _ => s.replace('`', ""),
    }
}
