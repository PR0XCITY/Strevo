use super::rows::Setting;
use super::Store;
use crate::{Day, Result};

const WEEKLY: &str = "update_weekly";
const CHECKED: &str = "update_checked";
const FOUND: &str = "update_found";
const DAYS_BETWEEN: i64 = 7;

impl Store {
    pub fn checks_weekly(&self) -> Result<bool> {
        self.flag(WEEKLY)
    }

    pub fn set_weekly_check(&mut self, on: bool) -> Result<()> {
        self.set_flag(WEEKLY, on, true)
    }

    pub fn take_update_check(&mut self, today: Day) -> Result<bool> {
        if !self.checks_weekly()? {
            return Ok(false);
        }
        if let Some(s) = self.find::<Setting>(&[CHECKED])? {
            if let Ok(d) = Day::try_from(s.value) {
                if (0..DAYS_BETWEEN).contains(&today.days_since(d)) {
                    return Ok(false);
                }
            }
        }
        self.save_local(CHECKED, today.to_string())?;
        Ok(true)
    }

    pub fn update_found(&self, current: &str) -> Result<Option<String>> {
        let Some(s) = self.find::<Setting>(&[FOUND])? else {
            return Ok(None);
        };
        Ok(is_newer(&s.value, current).then_some(s.value))
    }

    pub fn set_update_found(&mut self, v: &str) -> Result<()> {
        self.save_local(FOUND, v.into())
    }
}

fn read_version(s: &str) -> Option<[u32; 3]> {
    let mut r = [0; 3];
    let mut l = s.split('.');
    for x in &mut r {
        *x = l.next()?.parse().ok()?;
    }
    l.next().is_none().then_some(r)
}

fn is_newer(a: &str, b: &str) -> bool {
    match (read_version(a), read_version(b)) {
        (Some(a), Some(b)) => a > b,
        _ => false,
    }
}
