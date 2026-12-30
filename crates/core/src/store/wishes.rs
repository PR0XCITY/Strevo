use super::claims::{is_bottle_full, minutes_in, same_bottle};
use super::rows::*;
use super::{new_id, read_all, write, Store};
use crate::{Day, Error, Result};
use rusqlite::Connection;
use serde::Deserialize;

const SLOTS: [Tier; 4] = [Tier::Day, Tier::DayHome, Tier::Week, Tier::Month];

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WishDraft {
    pub id: Option<String>,
    pub tier: Tier,
    pub name: String,
    pub place: Place,
    pub timer_minutes: Option<u32>,
    pub once: bool,
}

fn invalid<T>(s: &str) -> Result<T> {
    Err(Error::Invalid(s.into()))
}

fn position_of(w: &&Wish) -> u32 {
    w.position
}

pub fn live_wishes(l: &[Wish], t: Tier) -> Vec<&Wish> {
    let mut r = Vec::new();
    for w in l {
        if w.tier == same_bottle(t) && w.enjoyed.is_none() {
            r.push(w);
        }
    }
    r.sort_by_key(position_of);
    r
}

fn suits(w: &Wish, slot: Tier) -> bool {
    w.enjoyed.is_none()
        && w.tier == same_bottle(slot)
        && match slot {
            Tier::Day => w.place != Place::Home,
            Tier::DayHome => w.place != Place::Away,
            _ => true,
        }
}

pub fn has_places(l: &[Wish]) -> bool {
    for w in live_wishes(l, Tier::Day) {
        if w.place != Place::Any {
            return true;
        }
    }
    false
}

fn wish_with<'a>(l: &'a [Wish], id: &str) -> Option<&'a Wish> {
    for w in l {
        if w.id == id {
            return Some(w);
        }
    }
    None
}

fn latest_pick(p: &[WishPick], slot: Tier, end: Option<Day>) -> Option<&WishPick> {
    let mut b: Option<&WishPick> = None;
    for x in p {
        let is_known = match end {
            Some(e) => x.since <= e,
            None => true,
        };
        let is_later = match b {
            Some(y) => x.since > y.since,
            None => true,
        };
        if x.slot == slot && is_known && is_later {
            b = Some(x);
        }
    }
    b
}

fn period_end(slot: Tier, d: Day) -> Day {
    match slot {
        Tier::Day | Tier::DayHome => d,
        Tier::Week => d.week_start().plus(6),
        Tier::Month => d.next_month().plus(-1),
    }
}

pub fn find_wish<'a>(l: &'a [Wish], p: &[WishPick], slot: Tier, d: Day) -> Option<&'a Wish> {
    for e in [Some(period_end(slot, d)), None] {
        if let Some(x) = latest_pick(p, slot, e) {
            if let Some(w) = wish_with(l, &x.wish_id) {
                if suits(w, slot) {
                    return Some(w);
                }
            }
        }
    }
    first_after(l, slot, None)
}

fn first_after(l: &[Wish], slot: Tier, after: Option<u32>) -> Option<&Wish> {
    let mut first = None;
    for w in live_wishes(l, slot) {
        if !suits(w, slot) {
            continue;
        }
        if after < Some(w.position) {
            return Some(w);
        }
        first = first.or(Some(w));
    }
    first
}

fn first_day() -> Day {
    Day::from_parts(2000, 1, 1).unwrap_or_default()
}

pub(super) fn mend_picks(c: &Connection, device: &str, old: &[Wish], today: Day) -> Result<()> {
    let l: Vec<Wish> = read_all(c)?;
    let p: Vec<WishPick> = read_all(c)?;
    for slot in SLOTS {
        let x = latest_pick(&p, slot, None);
        let mut after = None;
        if let Some(x) = x {
            match wish_with(&l, &x.wish_id) {
                Some(w) if suits(w, slot) => continue,
                _ => {}
            }
            if let Some(w) = wish_with(old, &x.wish_id) {
                after = Some(w.position);
            }
        }
        if let Some(w) = first_after(&l, slot, after) {
            let r = WishPick {
                slot,
                since: if x.is_some() { today } else { first_day() },
                wish_id: w.id.clone(),
            };
            write(c, device, &r, false)?;
        }
    }
    Ok(())
}

fn next_position(l: &[Wish], t: Tier) -> u32 {
    match live_wishes(l, t).last() {
        Some(w) => w.position + 1,
        None => 0,
    }
}

fn wish_from(r: &RewardRow, place: Place, position: u32) -> Wish {
    Wish {
        id: new_id(),
        tier: same_bottle(r.tier),
        name: r.name.trim().into(),
        place,
        timer_minutes: r.timer_minutes.or(minutes_in(&r.name)),
        once: false,
        position,
        enjoyed: None,
    }
}

fn place_for(t: Tier, has_home: bool) -> Place {
    match t {
        Tier::DayHome => Place::Home,
        Tier::Day if has_home => Place::Away,
        _ => Place::Any,
    }
}

fn has_home(l: &[RewardRow]) -> bool {
    for r in l {
        if r.tier == Tier::DayHome && !r.name.trim().is_empty() {
            return true;
        }
    }
    false
}

pub(super) fn add_first_wishes(c: &Connection, device: &str, l: &[RewardRow]) -> Result<()> {
    let old: Vec<Wish> = read_all(c)?;
    for r in l {
        let own: Vec<Wish> = read_all(c)?;
        let w = wish_from(
            r,
            place_for(r.tier, has_home(l)),
            next_position(&own, r.tier),
        );
        write(c, device, &w, false)?;
    }
    mend_picks(c, device, &old, first_day())
}

pub(super) fn move_rewards(c: &Connection, device: &str) -> Result<()> {
    let l: Vec<RewardRow> = read_all(c)?;
    if l.is_empty() {
        return Ok(());
    }
    let old: Vec<Wish> = read_all(c)?;
    for r in &l {
        let own: Vec<Wish> = read_all(c)?;
        let n = wish_from(
            r,
            place_for(r.tier, has_home(&l)),
            next_position(&own, r.tier),
        );
        let w = match same_wish(&own, &n) {
            Some(w) => w.clone(),
            None => {
                write(c, device, &n, false)?;
                n
            }
        };
        for mut x in read_all::<RewardClaim>(c)? {
            if x.tier == r.tier && x.wish_id.is_none() && (x.name.is_empty() || x.name == r.name) {
                x.name = r.name.clone();
                x.wish_id = Some(w.id.clone());
                write(c, device, &x, false)?;
            }
        }
        write(c, device, r, true)?;
    }
    mend_picks(c, device, &old, first_day())
}

fn same_wish<'a>(l: &'a [Wish], n: &Wish) -> Option<&'a Wish> {
    for w in live_wishes(l, n.tier) {
        if w.name == n.name && w.place == n.place {
            return Some(w);
        }
    }
    None
}

impl Store {
    pub fn day_tier(&self) -> Result<Tier> {
        Ok(if has_places(&self.all()?) && self.flag(super::AT_HOME)? {
            Tier::DayHome
        } else {
            Tier::Day
        })
    }

    pub fn is_locked(&self, today: Day, t: Tier) -> Result<bool> {
        if find_claim_now(self, t, today)? {
            return Ok(false);
        }
        let l: Vec<Wish> = self.all()?;
        Ok(!live_wishes(&l, t).is_empty() && is_bottle_full(&self.planner_input(today)?, t, today))
    }

    fn check_free(&self, today: Day, w: &Wish) -> Result<()> {
        let l: Vec<Wish> = self.all()?;
        let p: Vec<WishPick> = self.all()?;
        for slot in SLOTS {
            let is_now = find_wish(&l, &p, slot, today) == Some(w);
            if is_now && self.is_locked(today, slot)? {
                return invalid("That bottle is full. Open it first.");
            }
        }
        Ok(())
    }

    fn live_wish(&self, id: &str) -> Result<Wish> {
        match self.find::<Wish>(&[id])? {
            Some(w) if w.enjoyed.is_none() => Ok(w),
            _ => invalid("That wish is gone."),
        }
    }

    pub fn save_wish(&mut self, today: Day, x: &WishDraft) -> Result<()> {
        let old: Vec<Wish> = self.all()?;
        let tier = same_bottle(x.tier);
        let before = match &x.id {
            Some(k) => Some(self.live_wish(k)?),
            None => None,
        };
        if let Some(w) = &before {
            self.check_free(today, w)?;
        }
        let w = Wish {
            id: match &before {
                Some(w) => w.id.clone(),
                None => new_id(),
            },
            tier,
            name: x.name.trim().into(),
            place: if tier == Tier::Day {
                x.place
            } else {
                Place::Any
            },
            timer_minutes: x.timer_minutes,
            once: x.once,
            position: match &before {
                Some(w) if w.tier == tier => w.position,
                _ => next_position(&old, tier),
            },
            enjoyed: None,
        };
        self.write_wishes(today, &old, &[w], false)
    }

    pub fn delete_wish(&mut self, today: Day, id: &str) -> Result<()> {
        let w = self.live_wish(id)?;
        self.check_free(today, &w)?;
        self.write_wishes(today, &self.all::<Wish>()?, &[w], true)
    }

    pub fn move_wish(&mut self, today: Day, id: &str, up: bool) -> Result<()> {
        let w = self.live_wish(id)?;
        let old: Vec<Wish> = self.all()?;
        let mut l = Vec::new();
        let mut k = 0;
        for x in live_wishes(&old, w.tier) {
            if x.id == id {
                k = l.len();
            }
            l.push(x.clone());
        }
        let n = if up { k.saturating_sub(1) } else { k + 1 };
        if n < l.len() {
            l.swap(k, n);
        }
        for (k, x) in l.iter_mut().enumerate() {
            x.position = k as u32;
        }
        self.write_wishes(today, &old, &l, false)
    }

    pub fn pick_wish(&mut self, today: Day, id: &str) -> Result<()> {
        let w = self.live_wish(id)?;
        if self.is_locked(today, w.tier)? {
            return invalid("That bottle is full. Open it first.");
        }
        let t = self.c.transaction()?;
        for slot in SLOTS {
            if suits(&w, slot) {
                let r = WishPick {
                    slot,
                    since: today,
                    wish_id: w.id.clone(),
                };
                write(&t, &self.device, &r, false)?;
            }
        }
        t.commit()?;
        Ok(())
    }

    fn write_wishes(&mut self, today: Day, old: &[Wish], l: &[Wish], deleted: bool) -> Result<()> {
        let t = self.c.transaction()?;
        for w in l {
            write(&t, &self.device, w, deleted)?;
        }
        mend_picks(&t, &self.device, old, today)?;
        t.commit()?;
        Ok(())
    }

    pub fn set_rewards(&mut self, today: Day, l: &[RewardRow]) -> Result<()> {
        let old: Vec<Wish> = self.all()?;
        let p: Vec<WishPick> = self.all()?;
        let t = self.c.transaction()?;
        for r in l {
            let now = named_reward(&old, &p, r.tier, today);
            if r.name.trim().is_empty() {
                if let Some(w) = now {
                    write(&t, &self.device, w, true)?;
                }
                continue;
            }
            let place = place_for(r.tier, keeps_home(l, &old));
            let own: Vec<Wish> = read_all(&t)?;
            let mut n = wish_from(r, place, next_position(&own, r.tier));
            if let Some(w) = now {
                if w.name == n.name && r.timer_minutes.is_none() {
                    n.timer_minutes = w.timer_minutes;
                }
                n.id = w.id.clone();
                n.position = w.position;
                n.once = w.once;
            }
            write(&t, &self.device, &n, false)?;
        }
        mend_picks(&t, &self.device, &old, today)?;
        t.commit()?;
        Ok(())
    }
}

fn find_claim_now(s: &Store, t: Tier, d: Day) -> Result<bool> {
    Ok(super::find_claim(&s.all()?, t, d).is_some())
}

fn keeps_home(l: &[RewardRow], old: &[Wish]) -> bool {
    for r in l {
        if r.tier == Tier::DayHome {
            return !r.name.trim().is_empty();
        }
    }
    for w in live_wishes(old, Tier::Day) {
        if w.place == Place::Home {
            return true;
        }
    }
    false
}

pub fn named_reward<'a>(l: &'a [Wish], p: &[WishPick], slot: Tier, d: Day) -> Option<&'a Wish> {
    let w = find_wish(l, p, slot, d)?;
    (slot != Tier::DayHome || w.place == Place::Home).then_some(w)
}
