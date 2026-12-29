use super::words::hours_and_minutes;
use super::{base_day, first_part, BaseDays, Deadline, Input, Task};
use crate::Day;
use serde::Serialize;
use std::collections::BTreeMap;

const STEP: u32 = 15;
const SMALLEST_SHARE: u32 = 30;
const DROP_RANKS: [u8; 4] = [1, 2, 3, 4];
const LISTED_DAYS: usize = 5;
const LISTED_NAMES: usize = 3;

#[derive(Default)]
pub struct Allocation {
    given: BTreeMap<Day, Vec<(String, u32)>>,
    dropped: BTreeMap<Day, Vec<Task>>,
    spare: BTreeMap<Day, i64>,
    short: BTreeMap<String, u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Fit {
    Fits,
    Moves,
    Short,
}

impl Fit {
    pub fn title(self) -> &'static str {
        match self {
            Fit::Fits => "Fits",
            Fit::Moves => "Fits, if something moves",
            Fit::Short => "Doesn't fit",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Verdict {
    pub fit: Fit,
    pub detail: String,
    pub already: Option<String>,
}

impl Allocation {
    pub fn given_on(&self, d: Day) -> &[(String, u32)] {
        match self.given.get(&d) {
            Some(l) => l,
            None => &[],
        }
    }

    pub fn gives(&self, d: Day, id: &str) -> bool {
        self.minutes_for(d, id) > 0
    }

    pub fn has_dropped(&self, d: Day, id: &str) -> bool {
        for t in self.dropped.get(&d).into_iter().flatten() {
            if t.id == id {
                return true;
            }
        }
        false
    }

    fn short_for(&self, id: &str) -> u32 {
        self.short.get(id).copied().unwrap_or(0)
    }

    fn total_short(&self) -> u32 {
        self.short.values().sum()
    }

    fn minutes_for(&self, d: Day, id: &str) -> u32 {
        for (k, m) in self.given_on(d) {
            if k == id {
                return *m;
            }
        }
        0
    }

    fn spare_on(&mut self, i: &Input, b: &mut BaseDays, d: Day) -> i64 {
        if let Some(n) = self.spare.get(&d) {
            return *n;
        }
        let n = base_day(i, b, d).spare;
        self.spare.insert(d, n);
        n
    }

    fn give(&mut self, d: Day, id: &str, m: u32) {
        *self.spare.entry(d).or_default() -= i64::from(m);
        let l = self.given.entry(d).or_default();
        for x in l.iter_mut() {
            if x.0 == id {
                x.1 += m;
                return;
            }
        }
        l.push((id.into(), m));
    }

    fn give_up_to(&mut self, i: &Input, b: &mut BaseDays, d: Day, id: &str, want: u32) -> u32 {
        let s = self.spare_on(i, b, d).max(0) as u32;
        let m = round_down(want.min(s));
        if m >= STEP {
            self.give(d, id, m);
        }
        m
    }

    fn drop_one(&mut self, i: &Input, b: &mut BaseDays, d: Day, k: u8) -> bool {
        let s = self.spare_on(i, b, d);
        let mut f = None;
        for t in &base_day(i, b, d).tasks {
            if t.drop_rank == k && !self.has_dropped(d, &t.id) && !i.is_touched(d, &t.id) {
                f = Some(t.clone());
                break;
            }
        }
        let Some(t) = f else {
            return false;
        };
        let n = s + i64::from(t.minutes);
        if n < i64::from(STEP) {
            return false;
        }
        self.spare.insert(d, n);
        self.dropped.entry(d).or_default().push(t);
        true
    }
}

fn round_up(m: u32) -> u32 {
    m.div_ceil(STEP) * STEP
}

fn round_down(m: u32) -> u32 {
    m / STEP * STEP
}

fn due_day(q: &&Deadline) -> Day {
    q.due
}

pub fn allocate(i: &Input, l: &[Deadline], b: &mut BaseDays) -> Allocation {
    let mut a = Allocation::default();
    let mut o = Vec::new();
    for q in l {
        if !q.is_closed {
            o.push(q);
        }
    }
    o.sort_by_key(due_day);
    for q in o {
        let n = spread(i, q, b, &mut a);
        if n > 0 {
            a.short.insert(q.id.clone(), n);
        }
    }
    a
}

fn work_days(i: &Input, q: &Deadline) -> Vec<Day> {
    let mut d = i.today.max(q.start);
    let e = d.max(q.due.plus(-1));
    let mut r = Vec::new();
    while d <= e {
        r.push(d);
        d = d.plus(1);
    }
    r
}

fn spread(i: &Input, q: &Deadline, b: &mut BaseDays, a: &mut Allocation) -> u32 {
    let mut r = round_up(i.minutes_left(q, i.today));
    if r == 0 {
        return 0;
    }
    let l = work_days(i, q);
    for (k, d) in l.iter().enumerate() {
        let n = (l.len() - k) as u32;
        let w = SMALLEST_SHARE.max(r.div_ceil(STEP * n) * STEP);
        r -= a.give_up_to(i, b, *d, &q.id, r.min(w));
    }
    for d in &l {
        r -= a.give_up_to(i, b, *d, &q.id, r);
    }
    for k in DROP_RANKS {
        for d in &l {
            if r > 0 && a.drop_one(i, b, *d, k) {
                r -= a.give_up_to(i, b, *d, &q.id, r);
            }
        }
    }
    r
}

pub fn deadline_task(i: &Input, q: &Deadline, d: Day, m: u32) -> Task {
    let l = i.minutes_left(q, d);
    let n = q.due.days_since(d) - 1;
    let c = if n > 0 {
        let e = hours_and_minutes(round_up(l.div_ceil(n as u32)));
        if n > 1 {
            format!("Skip it and the other {n} days need {e} each instead.")
        } else {
            format!("Skip it and the last day needs {e} instead.")
        }
    } else {
        "There is no day left to push it to.".into()
    };
    Task {
        id: q.task_id(),
        name: q.name.clone(),
        detail: format!(
            "{} today, {} left. {}",
            hours_and_minutes(m),
            hours_and_minutes(l),
            due_text(q.due, d)
        ),
        ml: ((m + 15) / 30 * 10).clamp(10, 40),
        minutes: m,
        order: 1,
        cost: c,
        is_deadline: true,
        ..Task::default()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DueLine {
    pub id: String,
    pub name: String,
    pub when: String,
    pub left: String,
    pub logged: String,
    pub short: Option<String>,
    pub days: i64,
}

pub fn list_due(i: &Input, d: Day) -> Vec<DueLine> {
    let a = allocate(i, &i.deadlines, &mut BaseDays::new());
    let mut o = Vec::new();
    for q in &i.deadlines {
        if !q.is_closed && q.start <= d && i.minutes_left(q, d.plus(1)) > 0 {
            o.push(q);
        }
    }
    o.sort_by_key(due_day);
    let mut r = Vec::new();
    for q in o {
        let n = i.minutes_left(q, d.plus(1));
        r.push(DueLine {
            id: q.id.clone(),
            name: q.name.clone(),
            when: due_text(q.due, d),
            left: format!("{} left", hours_and_minutes(n)),
            logged: format!(
                "{} of {} logged",
                hours_and_minutes(q.minutes_needed - n),
                hours_and_minutes(q.minutes_needed)
            ),
            short: over_text(a.short.get(&q.id)),
            days: q.due.days_since(d),
        });
    }
    r
}

fn over_text(m: Option<&u32>) -> Option<String> {
    Some(format!("{} over", hours_and_minutes(*m?)))
}

pub(crate) fn due_text(due: Day, d: Day) -> String {
    match due.days_since(d) {
        i64::MIN..=-1 => "Overdue".into(),
        0 => "Due today".into(),
        1 => "Due tomorrow".into(),
        _ => format!("Due {}", due.label()),
    }
}

pub fn judge_deadline(i: &Input, q: &Deadline) -> Verdict {
    let mut b = BaseDays::new();
    let mut o = Vec::new();
    for x in &i.deadlines {
        if x.id != q.id {
            o.push(x.clone());
        }
    }
    let a = allocate(i, &o, &mut b);
    let mut l = o.clone();
    l.push(q.clone());
    let n = allocate(i, &l, &mut b);
    let s = n.total_short().saturating_sub(a.total_short());
    let (fit, detail) = if s > 0 {
        (Fit::Short, shortage_text(&o, &a, &n, &q.id, s))
    } else {
        describe_room(&a, &n, &q.id)
    };
    Verdict {
        fit,
        detail,
        already: already_short_text(&o, &a),
    }
}

fn shortage_text(o: &[Deadline], old: &Allocation, new: &Allocation, id: &str, m: u32) -> String {
    let h = hours_and_minutes(m);
    let mut l = Vec::new();
    for x in o {
        if new.short_for(&x.id) > old.short_for(&x.id) {
            l.push(x.name.clone());
        }
    }
    if new.short_for(id) > 0 || l.is_empty() {
        return format!(
            "You are {h} short even after clearing the extras. Start with the hardest part today, or cut the scope."
        );
    }
    let n = l.len();
    let e = if n > 1 { " in total" } else { "" };
    format!("This leaves {} {h} short{e}.", join_some(&l, " and "))
}

fn already_short_text(o: &[Deadline], a: &Allocation) -> Option<String> {
    let mut l = Vec::new();
    for x in o {
        let m = a.short_for(&x.id);
        if m > 0 {
            l.push(format!("{}, {}", x.name, hours_and_minutes(m)));
        }
    }
    if l.is_empty() {
        return None;
    }
    Some(format!("Already short: {}.", join_some(&l, "; ")))
}

fn describe_room(old: &Allocation, new: &Allocation, id: &str) -> (Fit, String) {
    let p = list_days(new, id);
    if p.is_empty() {
        return (Fit::Fits, "Every hour of it is already logged.".into());
    }
    let o = list_new_drops(old, new);
    if o.is_empty() {
        return (Fit::Fits, format!("{p}. Nothing gets dropped."));
    }
    let s = join_some(&o, ", ");
    (Fit::Moves, format!("{p}. Makes room by dropping {s}."))
}

fn join_some(l: &[String], sep: &str) -> String {
    let s = l[..l.len().min(LISTED_NAMES)].join(sep);
    if l.len() > LISTED_NAMES {
        return format!("{s} and {} more", l.len() - LISTED_NAMES);
    }
    s
}

fn list_days(a: &Allocation, id: &str) -> String {
    let mut r = Vec::new();
    for d in a.given.keys() {
        let m = a.minutes_for(*d, id);
        if m > 0 && r.len() < LISTED_DAYS {
            r.push(format!(
                "{} {}",
                d.weekday().short_name(),
                hours_and_minutes(m)
            ));
        }
    }
    r.join(", ")
}

fn list_new_drops(old: &Allocation, new: &Allocation) -> Vec<String> {
    let mut r = Vec::new();
    for (d, l) in &new.dropped {
        for t in l {
            if !old.has_dropped(*d, &t.id) {
                let n = first_part(&t.name);
                r.push(format!("{n} on {}", d.weekday().short_name()));
            }
        }
    }
    r
}
