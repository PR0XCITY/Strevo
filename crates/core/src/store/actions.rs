use super::rows::*;
use super::{read_rows, write, Record, Store};
use crate::planner::{plan_day, Cancel, Input, Log, LogSource, Override, Pour, WHYS};
use crate::profile::{Profile, Reward};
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
const BACKUP_PREFIX: &str = "strevo-";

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

    pub fn set_rewards(&mut self, l: &[RewardRow]) -> Result<()> {
        let old: Vec<RewardRow> = self.all()?;
        let t = self.c.transaction()?;
        for r in l {
            let mut r = r.clone();
            r.name = r.name.trim().to_string();
            if r.name.is_empty() {
                write(&t, &self.device, &r, true)?;
                continue;
            }
            for o in &old {
                if o.tier == r.tier && o.name == r.name && r.timer_minutes.is_none() {
                    r.timer_minutes = o.timer_minutes;
                }
            }
            write(&t, &self.device, &r, false)?;
        }
        t.commit()?;
        Ok(())
    }

    pub fn pour(&mut self, today: Day, d: Day, id: &str, v: Pour) -> Result<()> {
        let l = self.plan_pour(today, d, id, v, LogSource::User)?;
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
        let t = self.c.transaction()?;
        for r in l {
            write(&t, &self.device, r, false)?;
        }
        t.commit()?;
        Ok(())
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
    let r = &p.rewards;
    for (t, x) in [
        (Tier::Day, &r.day),
        (Tier::DayHome, &r.day_at_home),
        (Tier::Week, &r.week),
        (Tier::Month, &r.month),
    ] {
        seed_reward(c, device, t, x.as_ref())?;
    }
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

fn seed_reward(c: &Connection, device: &str, t: Tier, x: Option<&Reward>) -> Result<()> {
    let Some(x) = x else {
        return Ok(());
    };
    let k: String = serde_json::from_value(serde_json::to_value(t)?)?;
    if !all_ever::<RewardRow>(c, "tier", &k)?.is_empty() {
        return Ok(());
    }
    let r = RewardRow {
        tier: t,
        name: x.name.clone(),
        timer_minutes: x.timer_minutes,
    };
    write(c, device, &r, false)
}

fn all_ever<R: Record>(c: &Connection, k: &str, v: &str) -> Result<Vec<R>> {
    let q = format!("SELECT * FROM \"{}\" WHERE \"{k}\" = ?1", R::TABLE);
    read_rows(c, &q, &[super::Cell::Text(v.into())])
}
