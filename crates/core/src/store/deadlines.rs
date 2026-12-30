use super::rows::*;
use super::Store;
use crate::planner::{judge_deadline, Deadline, Verdict};
use crate::{Day, Error, Result};
use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeadlineDraft {
    pub id: Option<String>,
    pub kind: String,
    pub name: String,
    pub due: Day,
    pub minutes: u32,
}

impl From<DeadlineRow> for Deadline {
    fn from(r: DeadlineRow) -> Deadline {
        Deadline {
            name: format!("{}, {}", r.kind, r.name),
            id: r.id,
            start: r.start,
            due: r.due,
            minutes_needed: r.minutes_needed,
            is_closed: r.status == DeadlineStatus::Done,
        }
    }
}

impl Store {
    pub fn judge(&self, today: Day, x: &DeadlineDraft) -> Result<Verdict> {
        let r = self.draft_row(today, x)?;
        Ok(judge_deadline(&self.planner_input(today)?, &r.into()))
    }

    pub fn save_deadline(&mut self, today: Day, x: &DeadlineDraft) -> Result<()> {
        let r = self.draft_row(today, x)?;
        self.save(&r)
    }

    pub fn close_deadline(&mut self, id: &str, done: bool) -> Result<()> {
        let mut r = self.known_deadline(id)?;
        r.status = if done {
            DeadlineStatus::Done
        } else {
            DeadlineStatus::Open
        };
        self.save(&r)
    }

    pub fn delete_deadline(&mut self, id: &str) -> Result<()> {
        let r = self.known_deadline(id)?;
        self.remove(&r)
    }

    fn known_deadline(&self, id: &str) -> Result<DeadlineRow> {
        match self.find::<DeadlineRow>(&[id])? {
            Some(r) => Ok(r),
            None => Err(Error::Invalid("That deadline is gone.".into())),
        }
    }

    pub(super) fn draft_row(&self, today: Day, x: &DeadlineDraft) -> Result<DeadlineRow> {
        let old = match &x.id {
            Some(k) => Some(self.known_deadline(k)?),
            None => None,
        };
        let kept = match &old {
            Some(o) => o.due == x.due,
            None => false,
        };
        if x.due < today && !kept {
            return Err(Error::Invalid("Pick today or a later day.".into()));
        }
        let (id, start, status) = match old {
            Some(o) => (o.id, o.start, o.status),
            None => (super::new_id(), today, DeadlineStatus::Open),
        };
        Ok(DeadlineRow {
            id,
            name: x.name.trim().into(),
            kind: x.kind.trim().into(),
            start,
            due: x.due,
            minutes_needed: x.minutes,
            status,
        })
    }
}
