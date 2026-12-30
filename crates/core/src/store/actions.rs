use super::rows::*;
use super::wishes::add_first_wishes;
use super::{read_rows, write, Record, Store};
use crate::planner::{plan_day, Cancel, Input, Log, LogSource, Override, Pour, WHYS};
use crate::profile::Profile;
use crate::{Clock, Day, Error, Result, Weekday};
use rusqlite::{params, Connection};
use std::path::{Path, PathBuf};

pub const SETUP_DONE: &str = "setup_done";
pub const ENJOY: &str = "enjoy";
pub const AT_HOME: &str = "at_home";
pub const WEIGHTS_OPEN: &str = "weights_open";
const YES: &str = "yes";
const NO: &str = "no";
const WORKOUT_ID: &str = "wrk";
const MAX_ENJOY: usize = 50;
const MAX_NAME: usize = 200;
const BACKUPS_KEPT: usize = 7;
pub(super) const BACKUP_PREFIX: &str = "strevo-";

pub(super) struct Poured {
    log: Log,
    workout: Option<WorkoutLog>,
}

impl Poured {
    pub(super) fn write(&self, c: &Connection, device: &str) -> Result<()> {
        write(c, device, &self.log, false)?;
        if let Some(w) = &self.workout {
            write(c, device, w, w.value == Pour::Nothing)?;
        }
        Ok(())
    }
}

impl Store {
    pub fn flag(&self, k: &str) -> Result<bool> {
        match self.find::<Setting>(&[k])? {
            Some(s) => Ok(s.value == YES),
            None => Ok(false),
        }
    }

    pub fn set_flag(&mut self, k: &str, on: bool, local: bool) -> Result<()> {
        self.save(&Setting {
            key: k.into(),
            value: if on { YES } else { NO }.into(),
            local,
        })
    }

    pub fn enjoyed(&self) -> Result<Vec<String>> {
        match self.find::<Setting>(&[ENJOY])? {
            Some(s) => Ok(serde_json::from_str(&s.value)?),
            None => Ok(Vec::new()),
        }
    }

    pub fn set_enjoyed(&mut self, l: &[String]) -> Result<()> {
        let mut r: Vec<String> = Vec::new();
        for s in l {
            let s = s.trim().to_string();
            if s.chars().count() > MAX_NAME {
                return Err(Error::Invalid("That name is too long.".into()));
            }
            if !s.is_empty() && !r.contains(&s) {
                r.push(s);
            }
        }
        if r.len() > MAX_ENJOY {
            return Err(Error::Invalid(
                "That is a lot of things. Remove one first.".into(),
            ));
        }
        self.save(&Setting {
            key: ENJOY.into(),
            value: serde_json::to_string(&r)?,
            local: false,
        })
    }

    pub fn pour(&mut self, today: Day, d: Day, id: &str, v: Pour) -> Result<()> {
        self.pour_from(today, d, id, v, LogSource::User)
    }

    pub(crate) fn pour_from(
        &mut self,
        today: Day,
        d: Day,
        id: &str,
        v: Pour,
        source: LogSource,
    ) -> Result<()> {
        let l = self.plan_pour(today, d, id, v, source)?;
        let t = self.c.transaction()?;
        l.write(&t, &self.device)?;
        t.commit()?;
        Ok(())
    }

    pub fn save_review(&mut self, today: Day, d: Day, why: &str) -> Result<()> {
        let mut known = false;
        for w in WHYS {
            known |= w.0 == why;
        }
        if !known || d.week_start() > today {
            return Err(Error::Invalid("Pick one of the reasons.".into()));
        }
        self.save(&Review {
            week: d.week_start(),
            why: why.into(),
        })
    }

    pub(super) fn plan_pour(
        &self,
        today: Day,
        d: Day,
        id: &str,
        v: Pour,
        source: LogSource,
    ) -> Result<Poured> {
        if d > today {
            return Err(Error::Invalid("That day has not started yet.".into()));
        }
        let i = self.planner_input(today)?;
        let p = plan_day(&i, d);
        let mut n = p.skipped_ml;
        let mut f = None;
        for x in &p.tasks {
            n += x.ml;
            if x.id == id {
                f = Some(x);
            }
        }
        let Some(x) = f else {
            return Err(Error::Invalid("That task is not on this day.".into()));
        };
        if d < today {
            n = stored_total(&i, d).unwrap_or(n);
        }
        let r = Log {
            date: d,
            task_id: id.into(),
            value: v,
            ml: x.ml,
            minutes: if x.is_deadline { x.minutes } else { 0 },
            day_total: n,
            source,
            parts: match v {
                Pour::Full => x.parts,
                Pour::Half => x.parts / 2,
                Pour::Nothing => 0,
            },
        };
        let w = WorkoutLog {
            date: d,
            name: x.name.clone(),
            value: v,
            km: None,
            minutes: None,
            note: String::new(),
        };
        Ok(Poured {
            log: r,
            workout: (id == WORKOUT_ID).then_some(w),
        })
    }

    pub fn toggle_holiday(&mut self, today: Day, d: Day) -> Result<()> {
        let p = plan_day(&self.planner_input(today)?, d);
        let o = match (p.runs_as, p.usual) {
            (Some(_), Some(_)) => Some(Override::Off),
            _ => None,
        };
        self.set_day(d, o)
    }

    pub fn run_day_as(&mut self, today: Day, d: Day, w: Option<Weekday>) -> Result<()> {
        let p = plan_day(&self.planner_input(today)?, d);
        let o = match w {
            Some(w) if w.is_weekend() => {
                let m = "A day can only run as Monday to Friday.";
                return Err(Error::Invalid(m.into()));
            }
            w if w == p.usual => None,
            Some(w) => Some(Override::RunsAs(w)),
            None => Some(Override::Off),
        };
        self.set_day(d, o)
    }

    pub fn toggle_class(&mut self, today: Day, d: Day, start: Clock, course: &str) -> Result<()> {
        let p = plan_day(&self.planner_input(today)?, d);
        let mut known = false;
        for c in &p.classes {
            known |= c.start == start && c.course == course;
        }
        if !known {
            return Err(Error::Invalid("That class is not on this day.".into()));
        }
        if p.runs_as.is_none() {
            self.set_day(d, None)?;
        }
        let t = self.c.transaction()?;
        for c in &p.classes {
            let hit = c.start == start && c.course == course;
            let r = Cancel {
                date: d,
                start: c.start,
                course: c.course.clone(),
            };
            if p.runs_as.is_none() {
                if !hit {
                    write(&t, &self.device, &r, false)?;
                }
            } else if hit {
                write(&t, &self.device, &r, c.is_off)?;
            }
        }
        t.commit()?;
        Ok(())
    }

    pub fn toggle_paper(&mut self, today: Day, d: Day) -> Result<()> {
        let p = plan_day(&self.planner_input(today)?, d);
        let Some(x) = p.exam else {
            return Err(Error::Invalid("There is no exam on this day.".into()));
        };
        self.save(&PaperOverride {
            date: d,
            has_paper: !x.has_paper,
        })
    }

    pub fn set_workout_week(&mut self, l: &[WorkoutPlan]) -> Result<()> {
        let old: Vec<WorkoutPlan> = self.all()?;
        let mut r = l.to_vec();
        for x in &mut r {
            x.exercises = Vec::new();
            for o in &old {
                if o.weekday == x.weekday && o.name == x.name {
                    x.exercises = o.exercises.clone();
                }
            }
        }
        self.save_all(&r)
    }

    pub fn back_up(&self, dir: &Path, today: Day, again: bool) -> Result<PathBuf> {
        std::fs::create_dir_all(dir)?;
        let p = dir.join(format!("{BACKUP_PREFIX}{today}.db"));
        if p.exists() && !again {
            return Ok(p);
        }
        let n = p.with_extension("part");
        if n.exists() {
            std::fs::remove_file(&n)?;
        }
        self.c
            .execute("VACUUM INTO ?1", params![n.to_string_lossy()])?;
        std::fs::rename(&n, &p)?;
        remove_old_backups(dir)?;
        Ok(p)
    }
}

pub fn list_backups(dir: &Path) -> Result<Vec<Day>> {
    let mut r = Vec::new();
    if !dir.exists() {
        return Ok(r);
    }
    for e in std::fs::read_dir(dir)? {
        let n = e?.file_name().to_string_lossy().into_owned();
        let Some(s) = n.strip_prefix(BACKUP_PREFIX) else {
            continue;
        };
        let Some(s) = s.strip_suffix(".db") else {
            continue;
        };
        if let Ok(d) = Day::try_from(s.to_string()) {
            r.push(d);
        }
    }
    r.sort();
    Ok(r)
}

fn remove_old_backups(dir: &Path) -> Result<()> {
    let l = list_backups(dir)?;
    for d in &l[..l.len().saturating_sub(BACKUPS_KEPT)] {
        std::fs::remove_file(dir.join(format!("{BACKUP_PREFIX}{d}.db")))?;
    }
    Ok(())
}

fn stored_total(i: &Input, d: Day) -> Option<u32> {
    Some(i.logs.get(&d)?.last()?.day_total)
}

pub fn seed_from_profile(c: &Connection, device: &str, p: &Profile, today: Day) -> Result<()> {
    seed_rewards(c, device, p)?;
    if !p.enjoy.is_empty() && all_ever::<Setting>(c, "key", ENJOY)?.is_empty() {
        let s = Setting {
            key: ENJOY.into(),
            value: serde_json::to_string(&p.enjoy)?,
            local: false,
        };
        write(c, device, &s, false)?;
    }
    for x in p.ideas.iter().rev() {
        if all_ever::<Idea>(c, "name", &x.0)?.is_empty() {
            let r = Idea {
                id: super::new_id(),
                name: x.0.clone(),
                detail: x.1.clone(),
                parked_at: today,
            };
            write(c, device, &r, false)?;
        }
    }
    Ok(())
}

fn seed_rewards(c: &Connection, device: &str, p: &Profile) -> Result<()> {
    let r = &p.rewards;
    for g in [
        vec![(Tier::Day, &r.day), (Tier::DayHome, &r.day_at_home)],
        vec![(Tier::Week, &r.week)],
        vec![(Tier::Month, &r.month)],
    ] {
        let mut l = Vec::new();
        let mut is_new = all_ever::<Wish>(c, "tier", &tier_text(g[0].0)?)?.is_empty();
        for (t, x) in g {
            is_new &= all_ever::<RewardRow>(c, "tier", &tier_text(t)?)?.is_empty();
            if let Some(x) = x {
                l.push(RewardRow {
                    tier: t,
                    name: x.name.clone(),
                    timer_minutes: x.timer_minutes,
                });
            }
        }
        if is_new {
            add_first_wishes(c, device, &l)?;
        }
    }
    Ok(())
}

fn tier_text(t: Tier) -> Result<String> {
    Ok(serde_json::from_value(serde_json::to_value(t)?)?)
}

pub(super) fn all_ever<R: Record>(c: &Connection, k: &str, v: &str) -> Result<Vec<R>> {
    let q = format!("SELECT * FROM \"{}\" WHERE \"{k}\" = ?1", R::TABLE);
    read_rows(c, &q, &[super::Cell::Text(v.into())])
}
