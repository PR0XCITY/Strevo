use super::rows::*;
use super::wishes::{find_wish, mend_picks};
use super::{write, Store};
use crate::planner::{day_fill, is_month_reward_ready, is_week_reward_ready, Input};
use crate::{Day, Error, Moment, Result};

const MOST_TIMER_MINUTES: u32 = 720;

pub fn claim_period(t: Tier, d: Day) -> String {
    match t {
        Tier::Day | Tier::DayHome => d.to_string(),
        Tier::Week => d.week_start().to_string(),
        Tier::Month => d.to_string().chars().take(7).collect(),
    }
}

pub fn find_claim(l: &[RewardClaim], t: Tier, d: Day) -> Option<&RewardClaim> {
    let p = claim_period(t, d);
    let mut b: Option<&RewardClaim> = None;
    for c in l {
        if c.period != p || same_bottle(c.tier) != same_bottle(t) {
            continue;
        }
        match b {
            Some(x) if x.claimed_at <= c.claimed_at => {}
            _ => b = Some(c),
        }
    }
    b
}

pub(super) fn same_bottle(t: Tier) -> Tier {
    match t {
        Tier::DayHome => Tier::Day,
        t => t,
    }
}

pub(super) fn minutes_in(s: &str) -> Option<u32> {
    let s = s.to_lowercase();
    let mut w = Vec::new();
    for x in s.split(is_gap) {
        if !x.is_empty() {
            w.push(x);
        }
    }
    for k in 1..w.len() {
        let u = match w[k] {
            "minute" | "minutes" | "min" | "mins" => 1,
            "hour" | "hours" => 60,
            _ => continue,
        };
        let half = u == 60 && (w[k - 1] == "half" || (k > 1 && w[k - 2] == "half"));
        let n = if half { Some(30) } else { times(w[k - 1], u) };
        if n.is_some_and(is_sane) {
            return n;
        }
    }
    None
}

pub(super) fn is_bottle_full(i: &Input, t: Tier, d: Day) -> bool {
    match t {
        Tier::Day | Tier::DayHome => i.logs.contains_key(&d) && day_fill(i, d).is_full(),
        Tier::Week => is_week_reward_ready(i, d),
        Tier::Month => is_month_reward_ready(i, d),
    }
}

fn timer_end(now: Moment, m: Option<u32>) -> Option<Moment> {
    Some(now.plus_minutes(m?))
}

fn is_gap(c: char) -> bool {
    !c.is_alphanumeric()
}

fn is_sane(n: u32) -> bool {
    (1..=MOST_TIMER_MINUTES).contains(&n)
}

fn times(s: &str, u: u32) -> Option<u32> {
    let n: u32 = match s {
        "a" | "an" | "one" => 1,
        "two" => 2,
        "three" => 3,
        s => s.parse().ok()?,
    };
    n.checked_mul(u)
}

impl Store {
    pub fn claim_reward(&mut self, today: Day, now: Moment, d: Day, t: Tier) -> Result<()> {
        let t = match t {
            Tier::Day | Tier::DayHome => self.day_tier()?,
            t => t,
        };
        let i = self.planner_input(today)?;
        if !is_bottle_full(&i, t, d) {
            return Err(Error::Invalid("That bottle is not full yet.".into()));
        }
        if find_claim(&self.all::<RewardClaim>()?, t, d).is_some() {
            return Err(Error::Invalid("That bottle is already open.".into()));
        }
        let l: Vec<Wish> = self.all()?;
        let Some(w) = find_wish(&l, &self.all::<WishPick>()?, t, d) else {
            return Err(Error::Invalid(
                "Add something worth filling this for first.".into(),
            ));
        };
        let r = RewardClaim {
            tier: t,
            period: claim_period(t, d),
            claimed_at: now,
            name: w.name.clone(),
            ends: timer_end(now, w.timer_minutes),
            wish_id: Some(w.id.clone()),
        };
        let mut w = w.clone();
        let t = self.c.transaction()?;
        write(&t, &self.device, &r, false)?;
        if w.once {
            w.enjoyed = Some(today);
            write(&t, &self.device, &w, false)?;
            mend_picks(&t, &self.device, &l, today)?;
        }
        t.commit()?;
        Ok(())
    }

    pub fn end_reward(&mut self, t: Tier, period: &str) -> Result<()> {
        for mut c in self.all::<RewardClaim>()? {
            if c.tier == t && c.period == period {
                c.ends = None;
                return self.save(&c);
            }
        }
        Err(Error::Invalid("That reward is not running.".into()))
    }
}

#[cfg(test)]
mod tests {
    use super::minutes_in;

    #[test]
    fn minutes_are_read_from_the_name() {
        for (s, m) in [
            ("Reels, 30 minutes", Some(30)),
            ("One hour of gaming", Some(60)),
            ("2 hours of cricket", Some(120)),
            ("Half an hour outside", Some(30)),
            ("One episode", None),
            ("Happy hour", None),
            ("99999999999 hours", None),
            ("4000000000 hours", None),
            ("0 minutes", None),
            ("", None),
        ] {
            assert_eq!(minutes_in(s), m, "{s}");
        }
    }
}
