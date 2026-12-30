use super::rows::{HabitRow, Record};
use super::{write, Store};
use crate::planner::{
    is_open_on, list_known, plan_day, Input, KnownKind, Log, Pour, TaskChange, TaskEdit, TaskSkip,
    TaskState,
};
use crate::{Day, Error, Result};

fn invalid<T>(s: &str) -> Result<T> {
    Err(Error::Invalid(s.into()))
}

impl Store {
    pub fn skip_task(&mut self, today: Day, d: Day, id: &str) -> Result<()> {
        if d < today {
            return invalid("Past days stay as they are.");
        }
        let mut i = self.planner_input(today)?;
        let mut ok = false;
        for t in &plan_day(&i, d).tasks {
            if t.id == id {
                if !is_open_on(&i, d, t) {
                    return invalid("That one is already poured.");
                }
                ok = t.can_skip();
            }
        }
        if !ok {
            return invalid("That task cannot be skipped here.");
        }
        let s = TaskSkip {
            date: d,
            task_id: id.into(),
        };
        i.skips.push(s.clone());
        self.save_and_settle(&i, &s, false)
    }

    pub fn bring_back_task(&mut self, today: Day, d: Day, id: &str) -> Result<()> {
        if d < today {
            return invalid("Past days stay as they are.");
        }
        let mut i = self.planner_input(today)?;
        let s = TaskSkip {
            date: d,
            task_id: id.into(),
        };
        let mut l = Vec::new();
        for x in &i.skips {
            if *x != s {
                l.push(x.clone());
            }
        }
        i.skips = l;
        self.save_and_settle(&i, &s, true)
    }

    pub fn edit_task(&mut self, today: Day, key: &str, e: &TaskEdit) -> Result<()> {
        let i = self.planner_input(today)?;
        known_kind(&i, key)?;
        let c = TaskChange::next(&i, key).edited(e);
        self.save_change(i, c)
    }

    pub fn set_task_state(&mut self, today: Day, key: &str, s: TaskState) -> Result<()> {
        let mut i = self.planner_input(today)?;
        if known_kind(&i, key)? != KnownKind::Habit && s == TaskState::Off {
            return invalid("Only habits can be switched off.");
        }
        if s == TaskState::On {
            self.unpause(&mut i, key)?;
        }
        let c = TaskChange {
            state: s,
            ..TaskChange::next(&i, key)
        };
        self.save_change(i, c)
    }

    fn unpause(&mut self, i: &mut Input, key: &str) -> Result<()> {
        if let Some(mut h) = self.find::<HabitRow>(&[key])? {
            if h.paused {
                h.paused = false;
                self.save(&h)?;
                *i = self.planner_input(i.today)?;
            }
        }
        Ok(())
    }

    fn save_change(&mut self, mut i: Input, c: TaskChange) -> Result<()> {
        let mut l = vec![c.clone()];
        for x in i.changes {
            if x.task_key != c.task_key || x.since != c.since {
                l.push(x);
            }
        }
        i.changes = l;
        self.save_and_settle(&i, &c, false)
    }

    fn save_and_settle<R: Record>(&mut self, i: &Input, r: &R, deleted: bool) -> Result<()> {
        let l = settled_logs(i);
        let t = self.c.transaction()?;
        write(&t, &self.device, r, deleted)?;
        for x in &l {
            write(&t, &self.device, x, false)?;
        }
        t.commit()?;
        Ok(())
    }
}

pub(super) fn settled_logs(i: &Input) -> Vec<Log> {
    let mut l = i.logs.get(&i.today).cloned().unwrap_or_default();
    let p = plan_day(i, i.today);
    let mut n = p.skipped_ml;
    for t in &p.tasks {
        n += t.ml;
        for x in &mut l {
            if x.task_id == t.id && x.value != Pour::Nothing {
                x.ml = t.ml;
            }
        }
    }
    if let Some(x) = l.last_mut() {
        x.day_total = n;
    }
    if i.logs.get(&i.today) == Some(&l) {
        return Vec::new();
    }
    l
}

fn known_kind(i: &Input, key: &str) -> Result<KnownKind> {
    for k in list_known(i) {
        if k.task.key == key {
            return Ok(k.kind);
        }
    }
    invalid("That task is not in your plan.")
}
