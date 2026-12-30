use super::change::{Known, EXAM_PRACTICE, EXAM_REVISION};
use super::input::parts_asked;
use super::words::{count_of, lower_first};
use super::{custom_task, week, ClassSlot, DayPlan, ExamSlot, Input, Override, Pour, Task, When};
use crate::profile::{
    Class, Exam, ExamVersion, Habit, LabExam, OffKind, Paper, Profile, ShortVersion, Source,
};
use crate::{Day, Weekday};

const PAPER_DAY_MINUTES: i64 = 330;
const FREE_DAY_MINUTES: i64 = 570;
const AFTER_CLASS_REST: i64 = 120;
const CUSTOM_ORDER: u8 = 5;
const LAB_NOTICE_DAYS: i64 = 3;
const CANNOT_MOVE: &str = "The one thing today that can't move.";

struct Shape<'a> {
    exam: Option<(&'a Exam, &'a Paper, bool)>,
    auto: Option<Weekday>,
    runs: Option<Weekday>,
    live: Vec<&'a Class>,
    cancelled: bool,
}

impl Shape<'_> {
    fn is_free(&self) -> bool {
        self.live.is_empty()
    }

    fn has_paper(&self) -> bool {
        matches!(self.exam, Some((_, _, true)))
    }
}

struct Papers<'a> {
    exam: &'a Exam,
    real: Vec<&'a Paper>,
    first: Day,
    last: Day,
}

pub fn plan(i: &Input, p: &Profile, d: Day) -> DayPlan {
    let s = shape_of(i, p, d);
    let l = real_papers(i, p);
    let w = exam_window(&l, d);
    let r = exam_soon(&l, d);
    let mut t = match w {
        Some(w) => exam_tasks(i, p, &s, w, d),
        None => usual_tasks(i, p, &s, r, d),
    };
    for c in &i.customs {
        if is_custom_on(c, d, s.is_free(), w.is_some()) {
            t.push(custom_task(c, CUSTOM_ORDER));
        }
    }
    DayPlan {
        date: d,
        note: note_for(p, &s, d),
        free: free_text(&s),
        kind: None,
        busy_until: None,
        headline: headline_for(&s, w, r),
        classes: class_slots(p, &s),
        usual: s.auto,
        runs_as: s.runs,
        exam: exam_slot(&s),
        lab: lab_exam_between(p, d, d).map(lab_course),
        reminder: reminder_for(p, d),
        dropped: Vec::new(),
        skipped: Vec::new(),
        skipped_ml: 0,
        tasks: t,
        capacity: capacity_of(p, &s),
        spare: 0,
    }
}

fn class_slots(p: &Profile, s: &Shape) -> Vec<ClassSlot> {
    let mut r = Vec::new();
    let Some(w) = s.runs.or(s.auto) else {
        return r;
    };
    for c in p.timetable.get(&w).into_iter().flatten() {
        r.push(ClassSlot {
            start: c.start,
            end: c.end,
            course: c.course.clone(),
            room: c.room.clone(),
            is_off: !s.live.contains(&c),
        });
    }
    r
}

fn exam_slot(s: &Shape) -> Option<ExamSlot> {
    let (x, q, h) = s.exam?;
    Some(ExamSlot {
        exam: x.name.clone(),
        slot: q.slot.clone(),
        name: paper_name(q),
        has_paper: h,
    })
}

fn lab_course(l: &LabExam) -> String {
    l.course.clone()
}

fn reminder_for(p: &Profile, d: Day) -> Option<String> {
    for n in &p.calendar.notes {
        if n.date == d {
            return Some(n.text.clone());
        }
    }
    None
}

fn shape_of<'a>(i: &Input, p: &'a Profile, d: Day) -> Shape<'a> {
    let mut s = Shape {
        exam: None,
        auto: None,
        runs: None,
        live: Vec::new(),
        cancelled: false,
    };
    for x in &p.exams {
        for q in &x.papers {
            if q.date == d {
                s.exam = Some((x, q, has_paper(i, q)));
                return s;
            }
        }
    }
    s.auto = auto_day(p, d);
    s.runs = match i.overrides.get(&d) {
        Some(Override::Off) => None,
        Some(Override::RunsAs(w)) => Some(*w),
        _ => s.auto,
    };
    let Some(w) = s.runs else {
        return s;
    };
    for c in p.timetable.get(&w).into_iter().flatten() {
        if is_cancelled(i, d, c) {
            s.cancelled = true;
        } else {
            s.live.push(c);
        }
    }
    s
}

fn has_paper(i: &Input, q: &Paper) -> bool {
    *i.papers.get(&q.date).unwrap_or(&q.has_paper)
}

fn is_cancelled(i: &Input, d: Day, c: &Class) -> bool {
    for x in &i.cancels {
        if x.date == d && x.start == c.start && x.course == c.course {
            return true;
        }
    }
    false
}

fn auto_day(p: &Profile, d: Day) -> Option<Weekday> {
    for r in &p.calendar.runs_as {
        if r.date == d {
            return Some(r.day);
        }
    }
    let s = &p.semester;
    let w = d.weekday();
    let inside = s.first_class_day <= d && d <= s.last_class_day;
    (inside && !w.is_weekend() && day_off(p, d).is_none()).then_some(w)
}

fn day_off(p: &Profile, d: Day) -> Option<(&str, OffKind)> {
    for o in &p.calendar.off {
        if o.date == d {
            return Some((&o.name, o.kind));
        }
    }
    None
}

fn lab_exam_between(p: &Profile, from: Day, to: Day) -> Option<&LabExam> {
    let mut b: Option<&LabExam> = None;
    for x in &p.lab_exams.as_ref()?.days {
        let sooner = match b {
            Some(y) => x.date < y.date,
            None => true,
        };
        if from <= x.date && x.date <= to && sooner {
            b = Some(x);
        }
    }
    b
}

fn lab_label(p: &Profile) -> &str {
    match &p.lab_exams {
        Some(l) => &l.label,
        None => "",
    }
}

fn real_papers<'a>(i: &Input, p: &'a Profile) -> Vec<Papers<'a>> {
    let mut r = Vec::new();
    for x in &p.exams {
        let mut l = Vec::new();
        for q in &x.papers {
            if has_paper(i, q) {
                l.push(q);
            }
        }
        if let (Some(a), Some(b)) = (l.first(), l.last()) {
            r.push(Papers {
                exam: x,
                first: a.date,
                last: b.date,
                real: l,
            });
        }
    }
    r
}

fn exam_window<'a, 'b>(l: &'b [Papers<'a>], d: Day) -> Option<&'b Papers<'a>> {
    for w in l {
        if w.first <= d && d <= w.last {
            return Some(w);
        }
    }
    None
}

fn exam_soon<'a, 'b>(l: &'b [Papers<'a>], d: Day) -> Option<&'b Papers<'a>> {
    for w in l {
        let n = w.first.days_since(d);
        if n > 0 && n <= w.real.len() as i64 {
            return Some(w);
        }
    }
    None
}

fn note_for(p: &Profile, s: &Shape, d: Day) -> String {
    if let Some((x, q, h)) = s.exam {
        let e = if h { "" } else { ", no paper" };
        return format!("{}{e}", with_slot(&x.name, q));
    }
    let lab = lab_exam_between(p, d, d);
    if let Some(w) = s.runs {
        return match (w == d.weekday(), lab) {
            (true, None) => String::new(),
            (true, Some(l)) => format!("{}, {}", lab_label(p), l.course),
            (false, None) => format!("{} timetable", w.long_name()),
            (false, Some(_)) => {
                format!("{} timetable, {}", w.long_name(), lower_first(lab_label(p)))
            }
        };
    }
    if s.auto.is_some() {
        return "Holiday".into();
    }
    if let Some((n, _)) = day_off(p, d) {
        return n.into();
    }
    if let Some(n) = &p.semester.before_start {
        if d < p.semester.first_class_day {
            return n.clone();
        }
    }
    if let Some(a) = &p.semester.after_end {
        if d > p.semester.last_class_day && d <= a.until {
            return a.note.clone();
        }
    }
    "No classes".into()
}

fn free_text(s: &Shape) -> String {
    match (s.exam, s.live.last()) {
        (Some((_, _, true)), _) => "Paper day".into(),
        (Some(_), _) => "No paper".into(),
        (None, Some(c)) => format!("Free from {}", c.end),
        (None, None) => "Free all day".into(),
    }
}

fn has_slots(p: &Profile) -> bool {
    for x in &p.exams {
        for q in &x.papers {
            if !q.slot.is_empty() {
                return true;
            }
        }
    }
    false
}

fn with_slot(s: &str, q: &Paper) -> String {
    if q.slot.is_empty() {
        s.into()
    } else {
        format!("{s}, slot {}", q.slot)
    }
}

fn paper_name(q: &Paper) -> String {
    match &q.course {
        Some(c) => c.clone(),
        None if q.slot.is_empty() => "No paper".into(),
        None => format!("Slot {}", q.slot),
    }
}

fn headline_for(s: &Shape, w: Option<&Papers>, r: Option<&Papers>) -> String {
    if let Some((_, q, true)) = s.exam {
        return format!("{} first. Then breathe.", paper_name(q));
    }
    if w.is_some() {
        return "Gap day. Use it well.".into();
    }
    if let Some(r) = r {
        return format!("{} is close. Revise early.", r.exam.name);
    }
    if s.is_free() {
        "No classes. Fill it up.".into()
    } else {
        "Classes first, then pour.".into()
    }
}

fn capacity_of(p: &Profile, s: &Shape) -> i64 {
    if s.has_paper() {
        return PAPER_DAY_MINUTES;
    }
    match s.live.last() {
        Some(c) => p.settings.bedtime.minutes() - c.end.minutes() - AFTER_CLASS_REST,
        None => FREE_DAY_MINUTES,
    }
}

fn is_custom_on(c: &super::CustomTask, d: Day, free: bool, exams: bool) -> bool {
    match c.when {
        When::JustThisDay => c.date == Some(d),
        When::EveryDay => !exams,
        When::WorkDays => !exams && !free,
        When::FreeDays => !exams && free,
    }
}

fn exam_tasks(i: &Input, p: &Profile, s: &Shape, w: &Papers, d: Day) -> Vec<Task> {
    let mut r = Vec::new();
    if let Some((x, q, true)) = s.exam {
        r.push(Task {
            id: "ppr".into(),
            name: format!("{} paper", paper_name(q)),
            detail: with_slot(&x.name, q),
            ml: 30,
            cost: CANNOT_MOVE.into(),
            ..Task::default()
        });
    }
    for q in &w.real {
        if q.date > d {
            r.push(next_paper_task(q, d));
            break;
        }
    }
    for h in &p.habits {
        let Habit::Daily {
            id,
            exam_version: Some(e),
            focus,
            ..
        } = h
        else {
            continue;
        };
        if !i.is_resting(d, id, id, &e.id) {
            r.push(exam_version_task(id, e, focus.is_some()));
        }
    }
    if let Some(w) = &p.workout {
        r.push(exam_walk(&w.exam_day, w.order));
    }
    if let Some(w) = &i.own {
        r.extend(week::light_tasks(i, w, d));
    }
    r
}

pub fn leetcode_keys(p: &Profile) -> Vec<String> {
    let mut r = Vec::new();
    for h in &p.habits {
        if let Habit::Daily {
            id,
            source: Some(Source::Leetcode),
            ..
        } = h
        {
            r.push(id.clone());
            r.push(exam_key(id));
        }
    }
    r
}

fn exam_key(id: &str) -> String {
    format!("{id}:exam")
}

fn exam_version_task(id: &str, e: &ExamVersion, levels: bool) -> Task {
    Task {
        id: e.id.clone(),
        key: exam_key(id),
        name: e.name.clone(),
        detail: e.detail.clone(),
        ml: e.ml,
        minutes: e.minutes,
        order: 6,
        cost: "Exams are when habits die. The small version saves it.".into(),
        has_levels: levels,
        ..Task::default()
    }
}

fn next_paper_task(q: &Paper, d: Day) -> Task {
    let c = if q.date.days_since(d) == 1 {
        "That paper is tomorrow. There is no catching up after it.".into()
    } else {
        let l = q.date.label();
        format!("That paper is on {l}. This gap is your head start.")
    };
    Task {
        name: format!("Revise {}", paper_name(q)),
        tail: paper_name(q),
        detail: format!("Paper on {}", q.date.label()),
        cost: c,
        ..revision_task()
    }
}

fn revision_task() -> Task {
    Task {
        id: "rev".into(),
        key: EXAM_REVISION.into(),
        name: "Revise for exams".into(),
        head: "Revise".into(),
        tail: "for exams".into(),
        writes_detail: true,
        ml: 40,
        minutes: 180,
        order: 2,
        ..Task::default()
    }
}

fn exam_walk(e: &ShortVersion, o: u8) -> Task {
    Task {
        id: "wrk".into(),
        key: "wrk".into(),
        name: e.name.clone(),
        detail: e.detail.clone(),
        ml: e.ml,
        minutes: e.minutes,
        order: o,
        cost: "You sit all day in exam week. Your back will say it.".into(),
        ..Task::default()
    }
}

fn usual_tasks(i: &Input, p: &Profile, s: &Shape, soon: Option<&Papers>, d: Day) -> Vec<Task> {
    let mut r = Vec::new();
    for h in &p.habits {
        r.extend(series_task(i, h, d));
    }
    r.extend(workout_task(i, p, d));
    for h in &p.habits {
        r.extend(daily_task(h, d));
    }
    if let Some(w) = &i.own {
        r.extend(week::chosen_tasks(i, w, d));
    }
    if let Some(w) = soon {
        r.push(early_revision_task(w, s, d));
        return r;
    }
    if let (Some(l), false) = (lab_exam_between(p, d, d), s.is_free()) {
        r.push(Task {
            id: "fat".into(),
            name: format!("{}, {}", lab_label(p), l.course),
            detail: if has_slots(p) {
                "Check the exact slot".into()
            } else {
                "Check the exact time".into()
            },
            ml: 30,
            cost: CANNOT_MOVE.into(),
            ..Task::default()
        });
    }
    if let Some(l) = lab_exam_between(p, d.plus(1), d.plus(LAB_NOTICE_DAYS)) {
        r.push(lab_practice_task(lab_label(p), l));
        return r;
    }
    if let Some((_, OffKind::Event)) = day_off(p, d) {
        return r;
    }
    if s.is_free() {
        for h in &p.habits {
            if is_in_season(h, d) {
                r.extend(free_day_task(h, s.auto.is_some()));
            }
        }
        if let Some(w) = &i.own {
            r.extend(week::free_day_extras(i, w, d, s.auto.is_some()));
        }
        return r;
    }
    if s.cancelled {
        r.extend(cancelled_class_task(i, p, d));
    }
    for h in &p.habits {
        r.extend(review_task(h));
    }
    r
}

fn series_task(i: &Input, h: &Habit, d: Day) -> Option<Task> {
    let Habit::Series {
        id,
        name,
        groups,
        per_group,
        done_at_import,
        done_as_of,
        due,
        ml,
        minutes,
        order,
        why,
    } = h
    else {
        return None;
    };
    let n = groups * per_group;
    let k = i.parts_done_before(id, (*done_at_import, *done_as_of), (n, *due), d);
    if k >= n {
        return None;
    }
    let m = match i.log(d, id) {
        Some(l) if l.value == Pour::Full => l.parts.clamp(1, n - k),
        _ => parts_asked(n - k, *due, d),
    };
    Some(Task {
        id: id.clone(),
        key: id.clone(),
        name: series_name(name, k, m, *per_group),
        head: series_head(name),
        tail: series_name(series_marks(name), k, m, *per_group),
        writes_detail: true,
        detail: series_detail(i64::from(n - k), m, *due, d),
        ml: *ml,
        minutes: *minutes,
        parts: m,
        order: *order,
        cost: series_cost(i64::from(n - k), *due, d, why.as_deref()),
        ..Task::default()
    })
}

fn series_name(name: &str, done: u32, count: u32, per_group: u32) -> String {
    let a = part_name(name, done, per_group);
    if count < 2 {
        return a;
    }
    let b = part_name(name, done + count - 1, per_group);
    let (Some(s), Some(e)) = (name.find('{'), name.rfind('}')) else {
        return a;
    };
    let w = if count == 2 { "and" } else { "to" };
    let t = &name[e + 1..];
    format!("{} {w} {}", &a[..a.len() - t.len()], &b[s..])
}

fn series_marks(name: &str) -> &str {
    match (name.find('{'), name.rfind('}')) {
        (Some(s), Some(e)) => &name[s..=e],
        _ => "",
    }
}

fn series_head(name: &str) -> String {
    let s = name.replace(series_marks(name), " ");
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn part_name(name: &str, done: u32, per_group: u32) -> String {
    let g = (done / per_group + 1).to_string();
    let q = (done % per_group + 1).to_string();
    name.replace("{group}", &g).replace("{part}", &q)
}

fn series_detail(parts: i64, asked: u32, due: Day, d: Day) -> String {
    let days = due.days_since(d) + 1;
    if days < 1 {
        return format!(
            "Was due {}, {} left",
            due.short_label(),
            count_of(parts, "part")
        );
    }
    if asked > 1 {
        return format!("{asked} parts today to finish by {}", due.short_label());
    }
    match (parts, days) {
        (1, 1) => "The last one. Due tonight.".into(),
        (1, _) => format!("The last one, due {}", due.short_label()),
        _ => format!(
            "{} left after this, due {}",
            count_of(parts - 1, "part"),
            due.short_label()
        ),
    }
}

fn series_cost(parts: i64, due: Day, d: Day, why: Option<&str>) -> String {
    let days = due.days_since(d);
    let e = match why {
        Some(w) => format!(", and {w}."),
        None => ".".into(),
    };
    if days < 0 {
        return format!("It is already late{e}");
    }
    if days == 0 {
        return format!("It closes tonight{e}");
    }
    let l = format!("{} for {}.", count_of(parts, "part"), count_of(days, "day"));
    if parts > days {
        format!("{l} That means a double day{e}")
    } else {
        format!("{l} It still fits, with less room{e}")
    }
}

fn workout_task(i: &Input, p: &Profile, d: Day) -> Option<Task> {
    let w = p.workout.as_ref()?;
    let s = &w.week[d.weekday().index()];
    let (n, t) = match i.workouts.get(&d.weekday()) {
        Some((n, t)) => (n, t),
        None => (&s.name, &s.detail),
    };
    if n == "Rest" {
        return None;
    }
    let c = match &w.target {
        Some(g) if g.by >= d => format!(
            "{} doesn't move. One missed session is fine, a missed week isn't.",
            g.by.short_label()
        ),
        _ => "One missed session is fine. A missed week is not.".into(),
    };
    Some(Task {
        id: "wrk".into(),
        key: "wrk".into(),
        name: n.clone(),
        detail: t.clone(),
        ml: w.ml,
        minutes: w.minutes,
        order: w.order,
        cost: c,
        ..Task::default()
    })
}

fn daily_task(h: &Habit, d: Day) -> Option<Task> {
    let Habit::Daily {
        id,
        name,
        detail,
        ml,
        minutes,
        order,
        goal_date,
        focus,
        ..
    } = h
    else {
        return None;
    };
    let c = match goal_date {
        Some(g) if g.days_since(d) > 0 => format!(
            "2 tomorrow. One a day to {} is {}.",
            g.short_label(),
            g.days_since(d) + 1
        ),
        _ => "2 tomorrow.".into(),
    };
    Some(Task {
        id: id.clone(),
        key: id.clone(),
        has_levels: focus.is_some(),
        name: name.clone(),
        detail: detail.clone(),
        ml: *ml,
        minutes: *minutes,
        order: *order,
        cost: c,
        ..Task::default()
    })
}

fn early_revision_task(w: &Papers, s: &Shape, d: Day) -> Task {
    let n = w.first.days_since(d);
    let q = w.real[(n - 1) as usize % w.real.len()];
    let h = if s.is_free() { 3 } else { 2 };
    Task {
        name: format!("Revise {}", paper_name(q)),
        tail: paper_name(q),
        detail: format!("{} on {}", with_slot(&format!("{h} hours"), q), q.date.label()),
        minutes: h * 60,
        cost: format!(
            "{} starts in {}, then a paper almost every day. You only get one clean pass per subject.",
            w.exam.name,
            count_of(n, "day")
        ),
        ..revision_task()
    }
}

fn lab_practice_task(label: &str, l: &LabExam) -> Task {
    let n = label.strip_prefix("Lab ").unwrap_or(label);
    Task {
        name: format!("Practise for {} {n}", l.course),
        tail: format!("{} {n}", l.course),
        detail: format!("{label} on {}", l.date.label()),
        cost: format!("{label} is hands on. Reading about it the night before does not work."),
        ..practice_task(label)
    }
}

fn practice_task(label: &str) -> Task {
    Task {
        id: "lab".into(),
        key: EXAM_PRACTICE.into(),
        name: format!("Practise for {label}"),
        head: "Practise for".into(),
        tail: label.into(),
        writes_detail: true,
        ml: 30,
        minutes: 90,
        order: 3,
        ..Task::default()
    }
}

fn is_in_season(h: &Habit, d: Day) -> bool {
    match h {
        Habit::FreeDay { from, to, .. } => from.unwrap_or(d) <= d && d <= to.unwrap_or(d),
        _ => true,
    }
}

fn free_day_task(h: &Habit, freed: bool) -> Option<Task> {
    let Habit::FreeDay {
        id,
        name,
        detail,
        ml,
        minutes,
        order,
        drop_rank,
        from,
        cost,
        ..
    } = h
    else {
        return None;
    };
    Some(Task {
        id: id.clone(),
        key: match from {
            Some(f) => format!("{id}:{f}"),
            None => id.clone(),
        },
        name: name.clone(),
        detail: detail.clone(),
        ml: *ml,
        minutes: *minutes,
        order: *order,
        drop_rank: *drop_rank,
        cost: cost.clone(),
        is_new: freed,
        ..Task::default()
    })
}

fn cancelled_class_task(i: &Input, p: &Profile, d: Day) -> Option<Task> {
    for h in &p.habits {
        let Some(t) = cancelled_version_task(h) else {
            continue;
        };
        if !i.is_resting(d, &t.id, h.id(), &t.id) && !i.is_resting(d, &t.id, &t.key, &t.id) {
            return Some(t);
        }
    }
    None
}

fn cancelled_version_task(h: &Habit) -> Option<Task> {
    let Habit::FreeDay {
        id,
        order,
        drop_rank,
        cancelled_class_version: Some(v),
        ..
    } = h
    else {
        return None;
    };
    Some(Task {
        id: id.clone(),
        key: format!("{id}:cancelled"),
        name: v.name.clone(),
        detail: v.detail.clone(),
        ml: v.ml,
        minutes: v.minutes,
        order: *order,
        drop_rank: *drop_rank,
        cost: "A free hour gone to scrolling.".into(),
        is_new: true,
        ..Task::default()
    })
}

fn review_task(h: &Habit) -> Option<Task> {
    let Habit::Review {
        id,
        name,
        detail,
        ml,
        minutes,
        order,
        drop_rank,
        cost,
    } = h
    else {
        return None;
    };
    Some(Task {
        id: id.clone(),
        key: id.clone(),
        name: name.clone(),
        detail: detail.clone(),
        ml: *ml,
        minutes: *minutes,
        order: *order,
        drop_rank: *drop_rank,
        cost: cost.clone(),
        ..Task::default()
    })
}

pub fn known_tasks(i: &Input, p: &Profile, d: Day) -> Vec<Known> {
    let mut r = Vec::new();
    for h in &p.habits {
        let (t, starts) = match h {
            Habit::Series { .. } => (series_task(i, h, d), None),
            Habit::Daily { .. } => (daily_task(h, d), None),
            Habit::Review { .. } => (review_task(h), None),
            Habit::FreeDay { to: Some(e), .. } if *e < d => (None, None),
            Habit::FreeDay { from, .. } => (free_day_task(h, false), *from),
        };
        if let Some(task) = t {
            r.push(Known {
                starts,
                ..Known::habit(task)
            });
        }
    }
    for h in &p.habits {
        if let Habit::Daily {
            id,
            exam_version: Some(e),
            focus,
            ..
        } = h
        {
            r.push(Known::extra(exam_version_task(id, e, focus.is_some())));
        }
        if let Some(t) = cancelled_version_task(h) {
            r.push(Known::extra(t));
        }
    }
    if let Some(w) = &i.own {
        for k in week::known_tasks(w) {
            r.push(k);
        }
    }
    r.push(Known::extra(revision_task()));
    r.push(Known::extra(practice_task(lab_label(p))));
    r
}
