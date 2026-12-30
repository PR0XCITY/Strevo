use super::{Class, Exam, Habit, Profile};
use crate::{Day, Weekday};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

const MAX_TEXT: usize = 500;
const MAX_NAME: usize = 120;
const MAX_ITEMS: usize = 1000;
const MAX_MINUTES: u32 = 600;
const MAX_ML: u32 = 100;
const MAX_PARTS: u32 = 1000;
const MAX_DROP_RANK: u8 = 4;
const NUDGES: [u32; 3] = [5, 10, 15];

type Checked = Result<(), String>;
type Dates = (Option<Day>, Option<Day>);

pub fn find_first_problem(p: &Profile, v: &Value) -> Option<String> {
    check_all(p, v).err()
}

fn check_all(p: &Profile, v: &Value) -> Checked {
    check_sizes(v, "")?;
    check_semester(p)?;
    for (w, l) in &p.timetable {
        check_classes(*w, l)?;
    }
    check_calendar(p)?;
    check_exams(&p.exams)?;
    check_lab_exams(p)?;
    check_habits(&p.habits)?;
    check_workout(p)?;
    check_extras(p)
}

fn check_sizes(v: &Value, at: &str) -> Checked {
    match v {
        Value::String(s) if s.chars().count() > MAX_TEXT => Err(format!(
            "The text at {at} is longer than {MAX_TEXT} characters."
        )),
        Value::Array(l) if l.len() > MAX_ITEMS => {
            Err(format!("The list at {at} has more than {MAX_ITEMS} items."))
        }
        Value::Array(l) => {
            for (i, x) in l.iter().enumerate() {
                check_sizes(x, &format!("{at}[{i}]"))?;
            }
            Ok(())
        }
        Value::Object(m) => {
            for (k, x) in m {
                let n = if at.is_empty() {
                    k.clone()
                } else {
                    format!("{at}.{k}")
                };
                check_sizes(x, &n)?;
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

fn check_name(s: &str, what: &str) -> Checked {
    if s.trim().is_empty() {
        return Err(format!("{what} has no name."));
    }
    if s.chars().count() > MAX_NAME {
        return Err(format!(
            "{what} has a name longer than {MAX_NAME} characters."
        ));
    }
    Ok(())
}

fn check_amounts(s: &str, ml: u32, m: u32) -> Checked {
    if ml == 0 || ml > MAX_ML {
        return Err(format!("{s:?} needs between 1 and {MAX_ML} ml."));
    }
    if m > MAX_MINUTES {
        return Err(format!("{s:?} is longer than {MAX_MINUTES} minutes."));
    }
    Ok(())
}

fn check_semester(p: &Profile) -> Checked {
    let s = &p.semester;
    check_name(&s.name, "The semester")?;
    if s.last_class_day < s.first_class_day {
        return Err("The last class day is before the first one.".into());
    }
    if let Some(a) = &s.after_end {
        if a.until <= s.last_class_day {
            return Err("The note after the semester ends before it starts.".into());
        }
    }
    Ok(())
}

fn check_classes(w: Weekday, l: &[Class]) -> Checked {
    let n = w.long_name();
    if w.is_weekend() {
        return Err(format!(
            "The timetable has {n}, it can only have Monday to Friday."
        ));
    }
    let mut e = None;
    for c in l {
        check_name(&c.course, &format!("A class on {n}"))?;
        if c.end <= c.start {
            return Err(format!("{} on {n} ends before it starts.", c.course));
        }
        if e > Some(c.start) {
            return Err(format!("{} on {n} is out of order or overlaps.", c.course));
        }
        e = Some(c.end);
    }
    Ok(())
}

fn check_calendar(p: &Profile) -> Checked {
    let mut u = BTreeSet::new();
    for o in &p.calendar.off {
        check_name(&o.name, &format!("The day off on {}", o.date))?;
        if !u.insert(o.date) {
            return Err(format!("{} is listed twice as a day off.", o.date));
        }
    }
    let mut r = BTreeSet::new();
    for x in &p.calendar.runs_as {
        if x.day.is_weekend() {
            return Err(format!("{} can only run as Monday to Friday.", x.date));
        }
        if !r.insert(x.date) {
            return Err(format!("{} runs as two different days.", x.date));
        }
    }
    Ok(())
}

fn check_exams(l: &[Exam]) -> Checked {
    let mut u = BTreeSet::new();
    for x in l {
        check_name(&x.name, "An exam")?;
        let mut q: Option<Day> = None;
        for p in &x.papers {
            if !u.insert(p.date) {
                return Err(format!("{} has two papers.", p.date));
            }
            if q > Some(p.date) {
                return Err(format!("The papers of {} are out of order.", x.name));
            }
            if p.has_paper && p.course.is_none() {
                return Err(format!("The paper on {} has no course.", p.date));
            }
            if !p.slot.is_empty() {
                check_name(&p.slot, &format!("The slot on {}", p.date))?;
            }
            q = Some(p.date);
        }
    }
    Ok(())
}

fn check_lab_exams(p: &Profile) -> Checked {
    let Some(l) = &p.lab_exams else {
        return Ok(());
    };
    check_name(&l.label, "The lab exam label")?;
    let mut u = BTreeSet::new();
    for x in &l.days {
        check_name(&x.course, &format!("The lab exam on {}", x.date))?;
        if !u.insert(x.date) {
            return Err(format!("{} has two lab exams.", x.date));
        }
    }
    Ok(())
}

fn check_habits(l: &[Habit]) -> Checked {
    let mut u: BTreeMap<&str, Vec<Dates>> = BTreeMap::new();
    let mut taken = BTreeSet::from(["ppr", "fat", "lab", "wrk"]);
    for h in l {
        check_habit(h)?;
        let i = h.id();
        if taken.contains(i) || i.starts_with("dl") {
            return Err(format!("The habit id {i:?} is used twice or reserved."));
        }
        let Habit::FreeDay { from, to, .. } = h else {
            if u.contains_key(i) {
                return Err(format!("The habit id {i:?} is used twice or reserved."));
            }
            taken.insert(i);
            if let Habit::Daily {
                exam_version: Some(e),
                ..
            } = h
            {
                if !taken.insert(&e.id) {
                    return Err(format!(
                        "The habit id {:?} is used twice or reserved.",
                        e.id
                    ));
                }
            }
            continue;
        };
        let r = u.entry(i).or_default();
        for (a, b) in r.iter() {
            if ranges_touch((*a, *b), (*from, *to)) {
                return Err(format!(
                    "The habit id {i:?} is used twice on the same dates."
                ));
            }
        }
        r.push((*from, *to));
    }
    Ok(())
}

fn ranges_touch(a: Dates, b: Dates) -> bool {
    starts_by(a.0, b.1) && starts_by(b.0, a.1)
}

fn starts_by(s: Option<Day>, e: Option<Day>) -> bool {
    match (s, e) {
        (Some(s), Some(e)) => s <= e,
        _ => true,
    }
}

fn check_habit(h: &Habit) -> Checked {
    check_name(h.id(), "A habit id")?;
    match h {
        Habit::Series {
            name,
            groups,
            per_group,
            done_at_import,
            ml,
            minutes,
            ..
        } => {
            check_name(name, "A habit")?;
            check_amounts(name, *ml, *minutes)?;
            let n = groups.saturating_mul(*per_group);
            if n == 0 || n > MAX_PARTS {
                return Err(format!("{name:?} needs between 1 and {MAX_PARTS} parts."));
            }
            if *done_at_import > n {
                return Err(format!("{name:?} has more parts done than it has."));
            }
        }
        Habit::Daily {
            name,
            ml,
            minutes,
            exam_version,
            ..
        } => {
            check_name(name, "A habit")?;
            check_amounts(name, *ml, *minutes)?;
            if let Some(e) = exam_version {
                check_name(&e.id, "An exam version id")?;
                check_name(&e.name, "An exam version")?;
                check_amounts(&e.name, e.ml, e.minutes)?;
            }
        }
        Habit::Review {
            name,
            ml,
            minutes,
            drop_rank,
            ..
        } => {
            check_name(name, "A habit")?;
            check_amounts(name, *ml, *minutes)?;
            check_drop_rank(name, *drop_rank)?;
        }
        Habit::FreeDay {
            name,
            ml,
            minutes,
            drop_rank,
            from,
            to,
            cancelled_class_version,
            ..
        } => {
            check_name(name, "A habit")?;
            check_amounts(name, *ml, *minutes)?;
            check_drop_rank(name, *drop_rank)?;
            if !starts_by(*from, *to) {
                return Err(format!("{name:?} ends before it starts."));
            }
            if let Some(c) = cancelled_class_version {
                check_name(&c.name, "A cancelled class version")?;
                check_amounts(&c.name, c.ml, c.minutes)?;
            }
        }
    }
    Ok(())
}

fn check_drop_rank(s: &str, r: u8) -> Checked {
    if r > MAX_DROP_RANK {
        return Err(format!("{s:?} has a drop rank above {MAX_DROP_RANK}."));
    }
    Ok(())
}

fn check_workout(p: &Profile) -> Checked {
    let Some(w) = &p.workout else {
        return Ok(());
    };
    for s in &w.week {
        check_name(&s.name, "A workout")?;
    }
    check_amounts("The workout", w.ml, w.minutes)?;
    check_name(&w.exam_day.name, "The exam day workout")?;
    check_amounts(&w.exam_day.name, w.exam_day.ml, w.exam_day.minutes)
}

fn check_extras(p: &Profile) -> Checked {
    for g in &p.goals {
        check_name(&g.name, "A goal")?;
    }
    let r = &p.rewards;
    for x in [&r.day, &r.day_at_home, &r.week, &r.month]
        .into_iter()
        .flatten()
    {
        check_name(&x.name, "A reward")?;
        if x.timer_minutes.unwrap_or(1) == 0 || x.timer_minutes.unwrap_or(1) > MAX_MINUTES {
            return Err(format!("The timer of {:?} is out of range.", x.name));
        }
    }
    for i in &p.ideas {
        check_name(&i.0, "An idea")?;
    }
    if !NUDGES.contains(&p.settings.nudge_minutes) {
        return Err("The nudge must be 5, 10 or 15 minutes.".into());
    }
    if p.settings.day_ends_at.minutes() != 180 {
        return Err("The day always ends at 03:00.".into());
    }
    Ok(())
}
