use crate::Weekday;

const WORDS: [(&str, &str); 19] = [
    ("timetable", "the timetable"),
    ("semester", "the semester"),
    ("firstClassDay", "the first class day"),
    ("lastClassDay", "the last class day"),
    ("calendar", "the calendar"),
    ("off", "days off"),
    ("runsAs", "days that follow another day"),
    ("notes", "notes"),
    ("exams", "the exams"),
    ("papers", "papers"),
    ("hasPaper", "has a paper"),
    ("labExams", "the lab exams"),
    ("days", "days"),
    ("start", "the start time"),
    ("end", "the end time"),
    ("date", "the date"),
    ("habits", "the habits"),
    ("rewards", "the rewards"),
    ("workout", "the workout"),
];

pub fn explain(at: &str, cause: &str) -> String {
    let steps = steps_of(at);
    let cause = without_position(cause);
    let w = if at == "." || at.is_empty() {
        String::new()
    } else {
        format!(" ({at})")
    };
    if let Some(f) = quoted_after(cause, "unknown field ") {
        let p = place(&without_last(&steps, f));
        return format!("Strevo does not know \"{f}\" in {p}. Take it out{w}.");
    }
    if let Some(f) = quoted_after(cause, "missing field ") {
        return format!("\"{f}\" is missing in {}{w}.", place(&steps));
    }
    if let Some((got, want)) = cause
        .strip_prefix("invalid type: ")
        .and_then(split_expected)
    {
        return format!(
            "In {}, this should be {want}, but it is {got}{w}.",
            place(&steps)
        );
    }
    format!("In {}, {cause}{w}.", place(&steps))
}

fn split_expected(s: &str) -> Option<(&str, &str)> {
    s.split_once(", expected ")
}

fn without_position(s: &str) -> &str {
    match s.find(" at line ") {
        Some(k) => &s[..k],
        None => s,
    }
}

fn quoted_after<'a>(s: &'a str, start: &str) -> Option<&'a str> {
    s.strip_prefix(start)?.strip_prefix('`')?.split('`').next()
}

fn is_step_end(c: char) -> bool {
    c == '.' || c == '[' || c == ']'
}

fn steps_of(at: &str) -> Vec<&str> {
    let mut r = Vec::new();
    for s in at.split(is_step_end) {
        if !s.is_empty() {
            r.push(s);
        }
    }
    r
}

fn without_last<'a>(l: &[&'a str], f: &str) -> Vec<&'a str> {
    let mut r = l.to_vec();
    if r.last() == Some(&f) {
        r.pop();
    }
    r
}

fn place(l: &[&str]) -> String {
    let mut r = Vec::new();
    for s in l {
        r.push(word(s));
    }
    if r.is_empty() {
        "the file".into()
    } else {
        r.join(", ")
    }
}

fn word(s: &str) -> String {
    if let Ok(n) = s.parse::<usize>() {
        return format!("number {}", n + 1);
    }
    if let Ok(w) = Weekday::try_from(s.to_string()) {
        return w.long_name().into();
    }
    for (k, w) in WORDS {
        if k == s {
            return w.into();
        }
    }
    s.into()
}
