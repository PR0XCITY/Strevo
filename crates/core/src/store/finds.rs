use super::rows::*;
use super::{
    actions::all_ever, actions::WEIGHTS_OPEN, new_id, setup::WEIGHTS_KEPT, write, DeadlineDraft,
    Record, Store,
};
use crate::claude::{find_lifting, read_week, MOST_SESSIONS, WORKOUT_WEEK};
use crate::inbox::{check_due, IDEA};
use crate::{Day, Error, Result};

pub const CLAUDE: &str = "Claude";
const CLAUDE_ON: &str = "claude_on";
const INBOX_FOLDER: &str = "inbox_folder";
const MOST_NEW: usize = 200;
const MOST_OPEN: usize = 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kept {
    New,
    Waiting,
    Added,
    Hidden,
}

impl Store {
    pub fn is_claude_on(&self) -> Result<bool> {
        self.flag(CLAUDE_ON)
    }

    pub fn set_claude(&mut self, on: bool) -> Result<()> {
        self.set_flag(CLAUDE_ON, on, true)
    }

    pub fn inbox_folder(&self) -> Result<Option<String>> {
        match self.find::<Setting>(&[INBOX_FOLDER])? {
            Some(s) if !s.value.is_empty() => Ok(Some(s.value)),
            _ => Ok(None),
        }
    }

    pub fn set_inbox_folder(&mut self, p: Option<&str>) -> Result<()> {
        self.save(&Setting {
            key: INBOX_FOLDER.into(),
            value: p.unwrap_or_default().into(),
            local: true,
        })
    }

    pub fn new_finds(&self) -> Result<Vec<Find>> {
        let mut r = Vec::new();
        for f in self.all::<Find>()?.into_iter().rev() {
            if f.state == FindState::New {
                r.push(f);
            }
        }
        Ok(r)
    }

    pub fn keep_finds(&mut self, l: &[Find]) -> Result<usize> {
        let mut n = self.new_finds()?.len();
        let mut added = 0;
        for f in l {
            if n >= MOST_NEW {
                break;
            }
            if self.known_find(&f.id)?.is_none() {
                self.save(f)?;
                n += 1;
                added += 1;
            }
        }
        Ok(added)
    }

    pub fn propose_find(&mut self, today: Day, f: &Find) -> Result<Kept> {
        if let Some(d) = f.due {
            check_due(d, today)?;
        }
        match self.known_find(&f.id)? {
            Some(FindState::New) => return Ok(Kept::Waiting),
            Some(FindState::Added) => return Ok(Kept::Added),
            Some(FindState::Hidden) => return Ok(Kept::Hidden),
            None => {}
        }
        self.check_room()?;
        self.save(f)?;
        Ok(Kept::New)
    }

    pub fn add_find(&mut self, today: Day, id: &str, x: &DeadlineDraft) -> Result<()> {
        let mut f = self.open_find(id)?;
        if x.id.is_some() || f.kind == IDEA {
            return Err(gone());
        }
        let r = self.draft_row(today, x)?;
        f.state = FindState::Added;
        self.save_two(&r, &f)
    }

    pub fn park_find(&mut self, today: Day, id: &str) -> Result<()> {
        let mut f = self.open_find(id)?;
        if f.kind != IDEA {
            return Err(gone());
        }
        let r = Idea {
            id: new_id(),
            name: f.title.clone(),
            detail: f.detail.clone(),
            parked_at: today,
        };
        f.state = FindState::Added;
        self.save_two(&r, &f)
    }

    pub fn hide_find(&mut self, id: &str) -> Result<()> {
        let mut f = self.open_find(id)?;
        f.state = FindState::Hidden;
        self.save(&f)
    }

    pub fn find_link(&self, id: &str) -> Result<String> {
        match self.open_find(id)?.link {
            Some(l) if crate::inbox::is_plain_link(&l) => Ok(l),
            _ => Err(gone()),
        }
    }

    pub fn open_proposals(&self) -> Result<Vec<Proposal>> {
        let mut r = Vec::new();
        for p in self.all::<Proposal>()?.into_iter().rev() {
            if p.state == ProposalState::Open {
                r.push(p);
            }
        }
        Ok(r)
    }

    pub fn week_proposals(&self) -> Result<Vec<Proposal>> {
        let mut r = Vec::new();
        for p in self.open_proposals()? {
            if p.kind == WORKOUT_WEEK {
                r.push(p);
            }
        }
        Ok(r)
    }

    pub fn are_weights_locked(&self) -> Result<bool> {
        Ok(self.has_weight_lock()? && !self.flag(WEIGHTS_OPEN)?)
    }

    pub fn has_weight_lock(&self) -> Result<bool> {
        let is_kept = match self.profile()? {
            Some(p) => p.workout.is_some_and(is_kept_locked),
            None => false,
        };
        Ok(is_kept || self.flag(WEIGHTS_KEPT)?)
    }

    pub fn propose_week(&mut self, l: &[WorkoutPlan]) -> Result<()> {
        self.check_sessions(l)?;
        self.check_room()?;
        self.save(&Proposal {
            id: new_id(),
            kind: WORKOUT_WEEK.into(),
            json: serde_json::to_string(l)?,
            state: ProposalState::Open,
        })
    }

    pub fn answer_proposal(&mut self, id: &str, accept: bool) -> Result<()> {
        let open = self.week_proposals()?;
        let mut hit = None;
        for p in &open {
            if p.id == id {
                hit = Some(p);
            }
        }
        let Some(p) = hit else {
            return Err(Error::Invalid("That suggestion is gone.".into()));
        };
        if !accept {
            return self.save(&answered(p, ProposalState::Rejected));
        }
        let l = read_week(&p.json)?;
        self.check_sessions(&l)?;
        let ever = self.exercises_ever()?;
        let t = self.c.transaction()?;
        super::body::add_planned(&t, &self.device, ever, &l)?;
        for r in &l {
            write(&t, &self.device, r, false)?;
        }
        for x in &open {
            let s = if x.id == id {
                ProposalState::Accepted
            } else {
                ProposalState::Rejected
            };
            write(&t, &self.device, &answered(x, s), false)?;
        }
        t.commit()?;
        Ok(())
    }

    fn check_sessions(&self, l: &[WorkoutPlan]) -> Result<()> {
        if l.is_empty() || l.len() > MOST_SESSIONS {
            return Err(Error::Invalid("Give between 1 and 7 sessions.".into()));
        }
        for r in l {
            r.check()?;
        }
        if !self.has_workouts()? {
            return Err(Error::Invalid(
                "There is no workout plan in Strevo yet.".into(),
            ));
        }
        if self.are_weights_locked()? {
            if let Some(s) = find_lifting(l) {
                return Err(Error::Invalid(format!(
                    "Weights are locked, and \"{s}\" is lifting. Only the user can unlock them, in Strevo."
                )));
            }
        }
        Ok(())
    }

    pub(super) fn check_room(&self) -> Result<()> {
        let mut n = self.open_proposals()?.len();
        for f in self.new_finds()? {
            n += usize::from(f.source == CLAUDE);
        }
        if n >= MOST_OPEN {
            return Err(Error::Invalid(
                "There are already 20 open suggestions. The user has to answer some first.".into(),
            ));
        }
        Ok(())
    }

    fn known_find(&self, id: &str) -> Result<Option<FindState>> {
        Ok(match all_ever::<Find>(&self.c, "id", id)?.pop() {
            Some(f) => Some(f.state),
            None => None,
        })
    }

    fn open_find(&self, id: &str) -> Result<Find> {
        match self.find::<Find>(&[id])? {
            Some(f) if f.state == FindState::New => Ok(f),
            _ => Err(gone()),
        }
    }

    fn save_two<A: Record, B: Record>(&mut self, a: &A, b: &B) -> Result<()> {
        let t = self.c.transaction()?;
        write(&t, &self.device, a, false)?;
        write(&t, &self.device, b, false)?;
        t.commit()?;
        Ok(())
    }
}

fn is_kept_locked(w: crate::profile::Workout) -> bool {
    w.weights_locked
}

fn answered(p: &Proposal, state: ProposalState) -> Proposal {
    Proposal { state, ..p.clone() }
}

fn gone() -> Error {
    Error::Invalid("That find is gone.".into())
}
