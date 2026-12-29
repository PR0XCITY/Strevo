use super::words::count_of;
use super::{first_part, full_days_in_week, plan_days, Input};
use crate::Day;

pub const WHYS: [(&str, &str); 5] = [
    (
        "Tired",
        "Sleep first. Pick shorter sessions until Wednesday, but still start every day.",
    ),
    (
        "Too much on",
        "Park one thing today. Three done beats six half done.",
    ),
    (
        "Forgot",
        "Set the first nudge to 5 minutes, and keep the phone app on your home screen.",
    ),
    (
        "Phone",
        "Start each focus with the phone in another room. Scrolling is the reward, not the warm-up.",
    ),
    (
        "Went fine",
        "Change nothing. Boring and steady is what works.",
    ),
];

pub fn full_days_line(i: &Input, d: Day) -> String {
    match full_days_in_week(i, d) {
        0 => "No full days yet this week. That is information, not a verdict.".into(),
        n => format!("{} this week.", count_of(i64::from(n), "full day")),
    }
}

pub fn skipped_line(i: &Input, d: Day) -> String {
    let e = d.week_start().plus(6).min(i.today.plus(-1));
    let first = match i.logs.keys().next() {
        Some(f) if *f <= e => d.week_start().max(*f),
        _ => return "No finished days to look back on yet.".into(),
    };
    let mut l: Vec<(String, u32)> = Vec::new();
    for p in plan_days(i, first, e) {
        for t in &p.tasks {
            if !i.is_touched(p.date, &t.id) {
                add_one(&mut l, short_name(&t.name));
            }
        }
    }
    let mut top: Option<&(String, u32)> = None;
    for x in &l {
        if x.1 > top.map_or(0, count_in) {
            top = Some(x);
        }
    }
    match top {
        Some((n, k)) => format!(
            "{n} got skipped the most, {}.",
            count_of(i64::from(*k), "time")
        ),
        None => "Nothing leaked. Clean week.".into(),
    }
}

fn add_one(l: &mut Vec<(String, u32)>, n: &str) {
    for x in l.iter_mut() {
        if x.0 == n {
            x.1 += 1;
            return;
        }
    }
    l.push((n.into(), 1));
}

fn short_name(s: &str) -> &str {
    let s = first_part(s);
    for (k, c) in s.char_indices() {
        if c == ' ' && s[k + 1..].starts_with(char::is_numeric) {
            return &s[..k];
        }
    }
    s
}

fn count_in(x: &(String, u32)) -> u32 {
    x.1
}
