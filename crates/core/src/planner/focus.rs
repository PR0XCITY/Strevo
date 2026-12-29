use super::{Input, Pour, Task};
use crate::Day;
use serde::{Deserialize, Serialize};

pub const LEAST_MINUTES: u32 = 5;
pub const MOST_MINUTES: u32 = 180;
const STEP: u32 = 5;
const SHORTEST: u32 = 15;
const LONGEST: u32 = 60;

const LENGTHS: [(&str, &str, u32); 4] = [
    ("15 min", "Just start", 15),
    ("25 min", "One sitting", 25),
    ("45 min", "Proper work", 45),
    ("60 min", "Deep work", 60),
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Easy,
    #[default]
    Medium,
    Hard,
}

impl Level {
    const ALL: [(Level, &'static str, u32); 3] = [
        (Level::Easy, "Easy", 20),
        (Level::Medium, "Medium", 40),
        (Level::Hard, "Hard", 60),
    ];
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FocusPlan {
    pub ask: &'static str,
    pub minutes: u32,
    pub least: u32,
    pub most: u32,
    pub step: u32,
    pub options: Vec<FocusOption>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FocusOption {
    pub name: String,
    pub detail: String,
    pub minutes: u32,
    pub level: Option<Level>,
}

pub fn plan_focus(i: &Input, d: Day, t: &Task, last: Level) -> Option<FocusPlan> {
    let fresh = match i.log(d, &t.id) {
        Some(l) => l.value == Pour::Nothing,
        None => true,
    };
    if d != i.today || !fresh || t.minutes == 0 || t.id == "wrk" {
        return None;
    }
    let mut l = Vec::new();
    let mut m = t.minutes.clamp(SHORTEST, LONGEST).div_ceil(STEP) * STEP;
    if t.has_levels {
        for (k, n, x) in Level::ALL {
            if k == last {
                m = x;
            }
            l.push(FocusOption {
                name: n.into(),
                detail: format!("{x} min"),
                minutes: x,
                level: Some(k),
            });
        }
    } else {
        for (n, s, x) in LENGTHS {
            l.push(FocusOption {
                name: n.into(),
                detail: s.into(),
                minutes: x,
                level: None,
            });
        }
    }
    Some(FocusPlan {
        ask: if t.has_levels {
            "How hard is this one?"
        } else {
            "How long can you give it?"
        },
        minutes: m,
        least: LEAST_MINUTES,
        most: MOST_MINUTES,
        step: STEP,
        options: l,
    })
}

pub fn done_label(t: &Task) -> &'static str {
    if t.has_levels {
        "Solved it"
    } else {
        "Finished it"
    }
}
