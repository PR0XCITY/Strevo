use super::rows::*;
use super::{read_rows, write, Cell, Store};
use crate::planner::{plan_day, plan_focus, Level, LogSource, Pour, LEAST_MINUTES, MOST_MINUTES};
use crate::{Day, Error, Moment, Result};

const LEVEL: &str = "focus_level";

fn invalid<T>(s: &str) -> Result<T> {
    Err(Error::Invalid(s.into()))
}

impl Store {
    pub fn last_level(&self) -> Result<Level> {
        match self.find::<Setting>(&[LEVEL])? {
            Some(s) => Ok(serde_json::from_str(&s.value).unwrap_or_default()),
            None => Ok(Level::default()),
        }
    }

    pub fn open_sessions(&self) -> Result<Vec<FocusSession>> {
        let q = "SELECT * FROM focus_session
                 WHERE deleted = 0 AND result IS NULL AND device = ?1 ORDER BY started";
        read_rows(&self.c, q, &[Cell::Text(self.device.clone())])
    }

    pub fn start_focus(
        &mut self,
        today: Day,
        now: Moment,
        id: &str,
        minutes: u32,
        level: Option<Level>,
    ) -> Result<()> {
        if !(LEAST_MINUTES..=MOST_MINUTES).contains(&minutes) {
            return invalid("Pick between 5 minutes and 3 hours.");
        }
        let i = self.planner_input(today)?;
        let mut ok = false;
        for t in &plan_day(&i, today).tasks {
            ok |= t.id == id && plan_focus(&i, today, t, Level::default()).is_some();
        }
        if !ok {
            return invalid("That task does not need a timer.");
        }
        let old = self.open_sessions()?;
        let t = self.c.transaction()?;
        for mut s in old {
            s.result = Some(FocusResult::Left);
            write(&t, &self.device, &s, false)?;
        }
        if let Some(l) = level {
            let r = Setting {
                key: LEVEL.into(),
                value: serde_json::to_string(&l)?,
                local: false,
            };
            write(&t, &self.device, &r, false)?;
        }
        let r = FocusSession {
            id: super::new_id(),
            date: today,
            task_id: id.into(),
            minutes,
            started: now,
            ends: now.plus_minutes(minutes),
            result: None,
        };
        write(&t, &self.device, &r, false)?;
        t.commit()?;
        Ok(())
    }

    pub fn end_focus(&mut self, today: Day, now: Moment, id: &str, r: FocusResult) -> Result<()> {
        let Some(mut s) = self.find::<FocusSession>(&[id])? else {
            return invalid("That focus is not running.");
        };
        if s.result.is_some() {
            return invalid("That focus has already ended.");
        }
        if r == FocusResult::Half && now < s.half_at() {
            return invalid("Half a pour unlocks after half the time.");
        }
        s.result = Some(r);
        let v = match r {
            FocusResult::Full => Pour::Full,
            FocusResult::Half => Pour::Half,
            FocusResult::Left => return self.save(&s),
        };
        let l = self.plan_pour(today, s.date, &s.task_id, v, LogSource::Focus)?;
        let t = self.c.transaction()?;
        l.write(&t, &self.device)?;
        write(&t, &self.device, &s, false)?;
        t.commit()?;
        Ok(())
    }
}
