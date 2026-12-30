use super::{plan_day, Input, Log, Pour};
use crate::Day;
use serde::Serialize;

const WEEK_GOAL: u32 = 5;
const MONTH_GOAL: u32 = 20;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Fill {
    pub poured_halves: u32,
    pub total: u32,
}

impl Fill {
    pub fn is_full(self) -> bool {
        self.total > 0 && self.poured_halves >= self.total * 2
    }

    pub fn ratio(self) -> f64 {
        if self.total == 0 {
            return 0.0;
        }
        (f64::from(self.poured_halves) / f64::from(self.total * 2)).min(1.0)
    }
}

pub fn day_fill(i: &Input, d: Day) -> Fill {
    if d < i.today {
        return match i.logs.get(&d) {
            Some(l) => stored_fill(l),
            None => Fill::default(),
        };
    }
    let p = plan_day(i, d);
    let mut f = Fill {
        poured_halves: 0,
        total: p.skipped_ml,
    };
    for t in p.tasks {
        f.total += t.ml;
        if let Some(l) = i.log(d, &t.id) {
            f.poured_halves += t.ml * l.value.halves();
        }
    }
    f
}

fn stored_fill(l: &[Log]) -> Fill {
    let mut f = Fill::default();
    for x in l {
        f.poured_halves += x.ml * x.value.halves();
        f.total = x.day_total;
    }
    f
}

pub fn full_days_in_week(i: &Input, d: Day) -> u32 {
    let s = d.week_start();
    let mut n = 0;
    for k in 0..7 {
        n += u32::from(is_full_day(i, s.plus(k)));
    }
    n
}

pub fn full_days_in_month(i: &Input, d: Day) -> u32 {
    let mut n = 0;
    for x in i.logs.keys() {
        if x.is_same_month(d) {
            n += u32::from(is_full_day(i, *x));
        }
    }
    n
}

pub fn is_week_reward_ready(i: &Input, d: Day) -> bool {
    full_days_in_week(i, d) >= WEEK_GOAL
}

pub fn is_month_reward_ready(i: &Input, d: Day) -> bool {
    full_days_in_month(i, d) >= MONTH_GOAL
}

fn is_full_day(i: &Input, d: Day) -> bool {
    i.logs.contains_key(&d) && day_fill(i, d).is_full()
}

pub fn has_pour(i: &Input, d: Day) -> bool {
    for l in i.logs.get(&d).into_iter().flatten() {
        if l.value != Pour::Nothing {
            return true;
        }
    }
    false
}

pub fn count_streak(i: &Input) -> u32 {
    let mut n = u32::from(has_pour(i, i.today));
    let mut dry = 0;
    let mut d = i.today.plus(-1);
    while dry < 2 {
        if has_pour(i, d) {
            n += 1;
            dry = 0;
        } else {
            dry += 1;
        }
        d = d.plus(-1);
    }
    n
}
