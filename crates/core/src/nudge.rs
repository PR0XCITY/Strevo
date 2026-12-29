use crate::{Day, Moment};
use serde::{Deserialize, Serialize};

const SNOOZE_MINUTES: u32 = 30;
const AWAY_MINUTES: u32 = 30;
const IDLE_MINUTES: u32 = 5;
const EVENING_GAP: u32 = 120;
const DAY_STARTS: i64 = 3 * 60;
const EVENING_STARTS: i64 = 18 * 60;
const EVENING_ENDS: i64 = 23 * 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Stage {
    First,
    Evening,
    Silent,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NudgeState {
    pub day: Day,
    pub stage: Stage,
    pub last: Option<Moment>,
    pub again: Option<Moment>,
    pub paused: bool,
}

impl NudgeState {
    pub fn new(day: Day) -> NudgeState {
        NudgeState {
            day,
            stage: Stage::First,
            last: None,
            again: None,
            paused: false,
        }
    }

    pub fn show(&mut self, now: Moment) {
        if self.again.take().is_none() {
            self.stage = match self.stage {
                Stage::First => Stage::Evening,
                _ => Stage::Silent,
            };
        }
        self.last = Some(now);
    }

    pub fn snooze(&mut self, now: Moment) {
        self.again = Some(now.plus_minutes(SNOOZE_MINUTES));
    }

    pub fn answer(&mut self) {
        self.again = None;
        self.stage = Stage::Silent;
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Presence {
    pub last_input: Moment,
    pub arrived: Moment,
}

impl Presence {
    pub fn new(now: Moment) -> Presence {
        Presence {
            last_input: now,
            arrived: now,
        }
    }

    pub fn see(&mut self, input: Moment) {
        if input >= self.last_input.plus_minutes(AWAY_MINUTES) {
            self.arrived = input;
        }
        self.last_input = self.last_input.max(input);
    }

    pub fn is_away(&self, now: Moment) -> bool {
        now >= self.last_input.plus_minutes(IDLE_MINUTES)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Facts {
    pub now: Moment,
    pub minute: i64,
    pub arrived: Moment,
    pub delay: u32,
    pub classes_end: Option<i64>,
    pub has_work: bool,
    pub is_held: bool,
}

pub fn is_nudge_due(s: &NudgeState, f: &Facts) -> bool {
    if s.paused || f.is_held || !f.has_work {
        return false;
    }
    if let Some(t) = s.again {
        return f.now >= t;
    }
    match s.stage {
        Stage::First => arrived_today(f) && f.now >= f.arrived.plus_minutes(f.delay),
        Stage::Evening => is_evening(f) && is_rested(s, f),
        Stage::Silent => false,
    }
}

fn arrived_today(f: &Facts) -> bool {
    f.now.millis() - f.arrived.millis() <= (f.minute - DAY_STARTS + 1) * 60_000
}

fn is_evening(f: &Facts) -> bool {
    let a = EVENING_STARTS.max(f.classes_end.unwrap_or(0));
    (a..EVENING_ENDS).contains(&f.minute)
}

fn is_rested(s: &NudgeState, f: &Facts) -> bool {
    match s.last {
        Some(t) => f.now >= t.plus_minutes(EVENING_GAP),
        None => true,
    }
}
