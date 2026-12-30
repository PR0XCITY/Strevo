use super::actions::{all_ever, seed_from_profile, SETUP_DONE};
use super::changes::settled_logs;
use super::rows::*;
use super::{find_row, read_all, write, Store};
use crate::planner::{
    plan_day, usual_kind, Cancel, CustomTask, DayKind, DayPlan, HabitState, Input, Log, Override,
    Pour, Setup, TaskChange, TaskState, WeekSetup, When, FREE_TIMES, RESERVED, WORKOUT,
};
use crate::profile::{read_profile, Habit, Profile, Source, Workout};
use crate::{Clock, Day, Error, Result, Weekday};
use rusqlite::Connection;
use serde::Deserialize;
use std::collections::BTreeMap;

pub(super) const WEEK: &str = "week";
pub(super) const WEIGHTS_KEPT: &str = "weights_kept_locked";
const NAME: &str = "name";
const PROFILE_ID: &str = "profile";
const LEETCODE_HABIT: &str = "Coding practice";
const DEADLINE_START: &str = "dl";
const MOST_HABITS: usize = 20;
const MOST_HABIT_NAME: usize = 60;
const KEPT_ML: u32 = 100;
const KEPT_DETAIL: usize = 200;

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WeekDraft {
    pub habits: Vec<String>,
    pub busy: Vec<Weekday>,
    pub free_from: Clock,
}

fn invalid<T>(s: &str) -> Result<T> {
    Err(Error::Invalid(s.into()))
}

pub(super) fn read_week_setup(s: &str) -> Result<WeekSetup> {
    Ok(serde_json::from_str(s)?)
}

impl Store {
    pub fn set_day(&mut self, d: Day, o: Option<Override>) -> Result<()> {
        let t = self.c.transaction()?;
        write_day(&t, &self.device, d, o)?;
        t.commit()?;
        Ok(())
    }

    pub fn set_kind(&mut self, today: Day, d: Day, k: DayKind) -> Result<()> {
        if d < today {
            return invalid("Past days stay as they are.");
        }
        let i = self.planner_input(today)?;
        let Setup::Week(w) = &i.setup else {
            return invalid("This day follows your timetable.");
        };
        let o = (usual_kind(w, d) != k).then_some(Override::Kind(k));
        let before = plan_day(&i, today);
        let t = self.c.transaction()?;
        write_day(&t, &self.device, d, o)?;
        settle_today(&t, &self.device, today, &before)?;
        t.commit()?;
        Ok(())
    }

    pub fn import_profile(
        &mut self,
        b: &[u8],
        parts: &BTreeMap<String, u32>,
        today: Day,
    ) -> Result<Profile> {
        let file = read_profile(b)?;
        let before = plan_day(&self.planner_input(today)?, today);
        let old = self.profile()?;
        let l: Vec<HabitRow> = self.all()?;
        let t = self.c.transaction()?;
        seed_from_profile(&t, &self.device, &file, today)?;
        for g in &file.goals {
            if let Some(r) = find_row::<GoalRow>(&t, &[&kept_goal_id(&g.name)])? {
                write(&t, &self.device, &r, true)?;
            }
        }
        for h in &file.habits {
            if let Habit::Series {
                id,
                groups,
                per_group,
                done_at_import,
                ..
            } = h
            {
                let n = *parts.get(id).unwrap_or(done_at_import);
                let r = HabitRow {
                    habit_id: id.clone(),
                    done_count: n.min(groups * per_group),
                    as_of: Some(today.plus(-1)),
                    paused: is_paused(&l, id),
                };
                write(&t, &self.device, &r, false)?;
            }
        }
        let p = match old {
            Some(o) if !has_habits(&file) => with_own_parts(file, o),
            _ => file,
        };
        write(&t, &self.device, &doc_of(&p, today)?, false)?;
        settle_today(&t, &self.device, today, &before)?;
        t.commit()?;
        Ok(p)
    }

    pub fn remove_timetable(&mut self, today: Day, w: &WeekDraft) -> Result<()> {
        let Some(p) = self.profile()? else {
            return invalid("There is no timetable to remove.");
        };
        let i = self.planner_input(today)?;
        let before = plan_day(&i, today);
        let r = self.tidy_week(w)?;
        let is_locked = self.has_weight_lock()?;
        let t = self.c.transaction()?;
        if let Some(x) = &p.workout {
            keep_workouts(&t, &self.device, &i, x)?;
        }
        if is_locked {
            write_setting(&t, &self.device, WEIGHTS_KEPT, "yes")?;
        }
        if !p.name.trim().is_empty() {
            write_setting(&t, &self.device, NAME, p.name.trim())?;
        }
        for g in &p.goals {
            if g.track.as_deref() == Some("exams") {
                continue;
            }
            let r = GoalRow {
                id: kept_goal_id(&g.name),
                name: g.name.clone(),
                value: g.value.clone(),
                track: None,
                due: g.by,
            };
            write(&t, &self.device, &r, false)?;
        }
        write_week(&t, &self.device, &i, &r)?;
        write(&t, &self.device, &doc_of(&p, today)?, true)?;
        settle_today(&t, &self.device, today, &before)?;
        t.commit()?;
        Ok(())
    }

    pub fn put_back_timetable(&mut self, today: Day) -> Result<()> {
        if self.profile()?.is_some() {
            return Ok(());
        }
        let Some(r) = all_ever::<ProfileDoc>(&self.c, "id", PROFILE_ID)?.pop() else {
            return invalid("There is no timetable to put back.");
        };
        let p: Profile = serde_json::from_str(&r.json)?;
        let before = plan_day(&self.planner_input(today)?, today);
        let t = self.c.transaction()?;
        for g in &p.goals {
            if let Some(x) = find_row::<GoalRow>(&t, &[&kept_goal_id(&g.name)])? {
                write(&t, &self.device, &x, true)?;
            }
        }
        write(&t, &self.device, &r, false)?;
        settle_today(&t, &self.device, today, &before)?;
        t.commit()?;
        Ok(())
    }

    pub fn save_week(&mut self, today: Day, w: &WeekDraft) -> Result<()> {
        let i = self.planner_input(today)?;
        if self.profile()?.as_ref().is_some_and(has_habits) {
            return invalid("Your habits come from your file. Change them under Your habits.");
        }
        let before = plan_day(&i, today);
        let r = self.tidy_week(w)?;
        let t = self.c.transaction()?;
        write_week(&t, &self.device, &i, &r)?;
        settle_today(&t, &self.device, today, &before)?;
        t.commit()?;
        Ok(())
    }

    pub fn save_week_setup(&mut self, w: &WeekSetup) -> Result<()> {
        let t = self.c.transaction()?;
        write_setting(&t, &self.device, WEEK, &serde_json::to_string(w)?)?;
        t.commit()?;
        Ok(())
    }

    fn tidy_week(&self, w: &WeekDraft) -> Result<WeekSetup> {
        let old = read_week(&self.c)?.unwrap_or_default();
        let mut habits: Vec<String> = Vec::new();
        for h in &w.habits {
            let h = h.trim();
            if h.is_empty() || has_name(&habits, h) {
                continue;
            }
            if h.chars().count() > MOST_HABIT_NAME || h.chars().any(char::is_control) {
                return invalid("That habit name is too long. Use a few words.");
            }
            if RESERVED.contains(&h) || h.starts_with(DEADLINE_START) {
                return Err(Error::Invalid(format!(
                    "\"{h}\" cannot be a habit name. Add a word to it."
                )));
            }
            habits.push(h.into());
        }
        if habits.is_empty() {
            return invalid("Pick at least one habit.");
        }
        if habits.len() > MOST_HABITS {
            return invalid("That is a lot of habits. Start with a few.");
        }
        let mut busy = w.busy.clone();
        busy.sort();
        busy.dedup();
        Ok(WeekSetup {
            habits,
            busy,
            free_from: w.free_from,
            ..old
        })
    }

    pub fn profile(&self) -> Result<Option<Profile>> {
        read_doc(&self.c)
    }

    pub fn user_name(&self) -> Result<String> {
        if let Some(p) = self.profile()? {
            if !p.name.trim().is_empty() {
                return Ok(p.name.trim().into());
            }
        }
        match self.find::<Setting>(&[NAME])? {
            Some(s) => Ok(s.value),
            None => Ok(String::new()),
        }
    }

    pub fn needs_habits(&self) -> Result<bool> {
        if self.profile()?.as_ref().is_some_and(has_habits) {
            return Ok(false);
        }
        Ok(match read_week(&self.c)? {
            Some(w) => w.habits.is_empty(),
            None => true,
        })
    }

    pub fn is_ready(&self) -> Result<bool> {
        Ok(self.flag(SETUP_DONE)? && !self.needs_habits()?)
    }

    pub fn has_workouts(&self) -> Result<bool> {
        let i = self.planner_input(Day::default())?;
        if let Setup::Timetable(p) = &i.setup {
            if p.workout.is_some() {
                return Ok(true);
            }
        }
        Ok(i.own_week().is_some_and(has_own_workouts))
    }

    pub fn suggested_week(&self, today: Day) -> Result<WeekSetup> {
        let i = self.planner_input(today)?;
        if let Some(mut w) = read_week(&self.c)? {
            let mut l = Vec::new();
            for h in w.habits {
                if i.state_on(today, &h) != TaskState::Removed {
                    l.push(h);
                }
            }
            w.habits = l;
            return Ok(w);
        }
        Ok(match self.profile()? {
            Some(p) => week_from(&p),
            None => WeekSetup::default(),
        })
    }

    pub fn planner_input(&self, today: Day) -> Result<Input> {
        read_input(&self.c, today)
    }
}

pub(crate) fn has_own_workouts(w: &WeekSetup) -> bool {
    has_name(&w.habits, WORKOUT)
}

pub fn has_habits(p: &Profile) -> bool {
    !p.habits.is_empty() || p.workout.is_some()
}

fn has_name(l: &[String], n: &str) -> bool {
    for x in l {
        if x.eq_ignore_ascii_case(n) {
            return true;
        }
    }
    false
}

fn is_paused(l: &[HabitRow], id: &str) -> bool {
    for h in l {
        if h.habit_id == id {
            return h.paused;
        }
    }
    false
}

fn kept_goal_id(n: &str) -> String {
    format!("kept {n}")
}

fn doc_of(p: &Profile, today: Day) -> Result<ProfileDoc> {
    Ok(ProfileDoc {
        id: PROFILE_ID.into(),
        json: serde_json::to_string(p)?,
        imported_at: today,
    })
}

fn with_own_parts(file: Profile, own: Profile) -> Profile {
    let mut semester = file.semester;
    semester.before_start = semester.before_start.or(own.semester.before_start);
    if semester.after_end.is_none() {
        if let Some(a) = own.semester.after_end {
            if a.until > semester.last_class_day {
                semester.after_end = Some(a);
            }
        }
    }
    let mut calendar = file.calendar;
    if calendar.notes.is_empty() {
        calendar.notes = own.calendar.notes;
    }
    Profile {
        semester,
        timetable: file.timetable,
        calendar,
        exams: file.exams,
        lab_exams: file.lab_exams,
        ..own
    }
}

fn week_from(p: &Profile) -> WeekSetup {
    let mut w = WeekSetup::default();
    for h in &p.habits {
        let n = match h {
            Habit::Daily {
                source: Some(Source::Leetcode),
                ..
            } => LEETCODE_HABIT,
            Habit::Daily { name, .. } | Habit::Review { name, .. } => name,
            _ => continue,
        };
        let n: String = n.chars().take(MOST_HABIT_NAME).collect();
        if !has_name(&w.habits, &n) {
            w.habits.push(n);
        }
    }
    if p.workout.is_some() {
        w.habits.push(WORKOUT.into());
    }
    let mut last = None;
    let mut busy = Vec::new();
    for (d, l) in &p.timetable {
        for c in l {
            last = last.max(Some(c.end));
        }
        if !l.is_empty() {
            busy.push(*d);
        }
    }
    w.busy = busy;
    if let Some(e) = last {
        w.free_from = FREE_TIMES[FREE_TIMES.len() - 1];
        for t in FREE_TIMES.iter().rev() {
            if *t >= e {
                w.free_from = *t;
            }
        }
    }
    w
}

fn keep_workouts(c: &Connection, device: &str, i: &Input, w: &Workout) -> Result<()> {
    for (d, s) in Weekday::ALL.iter().zip(&w.week) {
        if i.workouts.contains_key(d) {
            continue;
        }
        let r = WorkoutPlan {
            weekday: *d,
            name: s.name.clone(),
            detail: s.detail.chars().take(KEPT_DETAIL).collect(),
            exercises: Vec::new(),
        };
        write(c, device, &r, false)?;
    }
    Ok(())
}

fn write_setting(c: &Connection, device: &str, k: &str, v: &str) -> Result<()> {
    let s = Setting {
        key: k.into(),
        value: v.into(),
        local: false,
    };
    write(c, device, &s, false)
}

fn write_week(c: &Connection, device: &str, i: &Input, w: &WeekSetup) -> Result<()> {
    for h in &w.habits {
        if i.state_on(i.today, h) == TaskState::Removed {
            let r = TaskChange {
                state: TaskState::On,
                ..TaskChange::next(i, h)
            };
            write(c, device, &r, false)?;
        }
    }
    write_setting(c, device, WEEK, &serde_json::to_string(w)?)
}

fn write_day(c: &Connection, device: &str, d: Day, o: Option<Override>) -> Result<()> {
    for x in read_all::<Cancel>(c)? {
        if x.date == d {
            write(c, device, &x, true)?;
        }
    }
    let r = DayOverride {
        date: d,
        runs_as: match o {
            Some(Override::Off) => Some(RunsAsDay::Off),
            Some(Override::RunsAs(w)) => Some(RunsAsDay::Weekday(w)),
            _ => None,
        },
        kind: match o {
            Some(Override::Kind(k)) => Some(k),
            _ => None,
        },
    };
    write(c, device, &r, o.is_none())
}

fn settle_today(c: &Connection, device: &str, today: Day, before: &DayPlan) -> Result<()> {
    let mut i = read_input(c, today)?;
    if !i.logs.contains_key(&today) {
        return Ok(());
    }
    let (mut own, mut rest) = (Vec::new(), Vec::new());
    for x in std::mem::take(&mut i.customs) {
        if x.when == When::JustThisDay && x.date == Some(today) {
            own.push(x);
        } else {
            rest.push(x);
        }
    }
    i.customs = rest;
    let p = plan_day(&i, today);
    for x in own {
        if has_task(&p, &x.id) {
            write(c, device, &x, true)?;
        } else {
            i.customs.push(x);
        }
    }
    let p = plan_day(&i, today);
    for l in i.logs.get(&today).into_iter().flatten() {
        if l.value == Pour::Nothing || has_task(&p, &l.task_id) {
            continue;
        }
        for t in &before.tasks {
            if t.id == l.task_id {
                let x = CustomTask {
                    id: t.id.clone(),
                    name: t.name.chars().take(KEPT_DETAIL).collect(),
                    ml: t.ml.min(KEPT_ML),
                    minutes: t.minutes,
                    when: When::JustThisDay,
                    date: Some(today),
                };
                write(c, device, &x, false)?;
            }
        }
    }
    for l in settled_logs(&read_input(c, today)?) {
        write(c, device, &l, false)?;
    }
    Ok(())
}

fn has_task(p: &DayPlan, id: &str) -> bool {
    for t in &p.tasks {
        if t.id == id {
            return true;
        }
    }
    false
}

fn read_doc(c: &Connection) -> Result<Option<Profile>> {
    match find_row::<ProfileDoc>(c, &[PROFILE_ID])? {
        Some(r) => Ok(Some(serde_json::from_str(&r.json)?)),
        None => Ok(None),
    }
}

fn read_week(c: &Connection) -> Result<Option<WeekSetup>> {
    match find_row::<Setting>(c, &[WEEK])? {
        Some(r) => Ok(Some(read_week_setup(&r.value)?)),
        None => Ok(None),
    }
}

fn read_input(c: &Connection, today: Day) -> Result<Input> {
    let week = read_week(c)?;
    let mut i = match read_doc(c)? {
        Some(p) => {
            let own = if has_habits(&p) { None } else { week };
            let mut i = Input::new(today, Setup::Timetable(Box::new(p)));
            i.own = own;
            i
        }
        None => Input::new(today, Setup::Week(week.unwrap_or_default())),
    };
    for r in read_all::<DayOverride>(c)? {
        let o = match (r.runs_as, r.kind) {
            (Some(RunsAsDay::Off), _) => Override::Off,
            (Some(RunsAsDay::Weekday(w)), _) => Override::RunsAs(w),
            (None, Some(k)) => Override::Kind(k),
            (None, None) => continue,
        };
        i.overrides.insert(r.date, o);
    }
    i.cancels = read_all(c)?;
    for r in read_all::<PaperOverride>(c)? {
        i.papers.insert(r.date, r.has_paper);
    }
    i.customs = read_all(c)?;
    for r in read_all::<HabitRow>(c)? {
        let h = HabitState {
            done_count: r.done_count,
            as_of: r.as_of,
            paused: r.paused,
        };
        i.habits.insert(r.habit_id, h);
    }
    for r in read_all::<WorkoutPlan>(c)? {
        i.workouts.insert(r.weekday, (r.name, r.detail));
    }
    for r in read_all::<DeadlineRow>(c)? {
        i.deadlines.push(r.into());
    }
    for r in read_all::<Log>(c)? {
        i.logs.entry(r.date).or_default().push(r);
    }
    i.skips = read_all(c)?;
    i.changes = read_all(c)?;
    Ok(i)
}
