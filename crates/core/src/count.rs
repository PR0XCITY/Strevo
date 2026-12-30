use crate::store::{DeadlineRow, FocusSession, Setting, Store};
use crate::sync::Side;
use crate::{current_day_at, Day, Moment, Result};
use serde::{Deserialize, Serialize};

const COUNT: &str = "count";
const ASKED: &str = "count_asked";
const SENT: &str = "count_sent";
const USE: &str = "count_use";
const PACK: &str = "used_pack";
const ASK_AFTER: u32 = 7;
const WEEK: i64 = 7;

#[derive(Clone, Copy)]
pub struct App<'a> {
    pub version: &'a str,
    pub system: &'a str,
    pub side: Side,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CountView {
    pub is_on: bool,
    pub message: String,
}

#[derive(Serialize)]
struct Message<'a> {
    version: &'a str,
    system: &'a str,
    installed: Day,
    days: usize,
    deadlines: bool,
    focus: bool,
    sync: bool,
    pack: bool,
}

#[derive(Default, Deserialize, Serialize)]
struct Use {
    total: u32,
    days: Vec<Day>,
}

impl Store {
    pub fn note_use(&mut self, today: Day) -> Result<()> {
        let mut u = self.read_use()?;
        if u.days.contains(&today) {
            return Ok(());
        }
        let mut l = Vec::new();
        for d in u.days {
            if is_recent(d, today) {
                l.push(d);
            }
        }
        l.push(today);
        u.days = l;
        u.total += 1;
        self.save_local(USE, serde_json::to_string(&u)?)
    }

    pub fn note_pack(&mut self) -> Result<()> {
        self.set_flag(PACK, true, true)
    }

    pub fn take_count_question(&mut self, side: Side) -> Result<bool> {
        if self.is_counted_elsewhere(side)?
            || self.flag(ASKED)?
            || self.read_use()?.total < ASK_AFTER
        {
            return Ok(false);
        }
        self.set_flag(ASKED, true, true)?;
        Ok(true)
    }

    pub fn set_counting(&mut self, on: bool) -> Result<()> {
        self.set_flag(ASKED, true, true)?;
        self.set_flag(COUNT, on, true)
    }

    pub fn count_view(&self, today: Day, a: App) -> Result<Option<CountView>> {
        if self.is_counted_elsewhere(a.side)? {
            return Ok(None);
        }
        Ok(Some(CountView {
            is_on: self.flag(COUNT)?,
            message: self.count_message(today, a)?,
        }))
    }

    pub fn take_count_message(&mut self, today: Day, a: App) -> Result<Option<String>> {
        if !self.flag(COUNT)? || self.is_counted_elsewhere(a.side)? {
            return Ok(None);
        }
        let w = today.week_start().to_string();
        if let Some(s) = self.find::<Setting>(&[SENT])? {
            if s.value == w {
                return Ok(None);
            }
        }
        let m = self.count_message(today, a)?;
        self.save_local(SENT, w)?;
        Ok(Some(m))
    }

    fn is_counted_elsewhere(&self, side: Side) -> Result<bool> {
        Ok(matches!(side, Side::Phone) && !self.peers()?.is_empty())
    }

    fn count_message(&self, today: Day, a: App) -> Result<String> {
        let mut days = 0;
        for d in self.read_use()?.days {
            days += usize::from(is_recent(d, today));
        }
        Ok(serde_json::to_string(&Message {
            version: a.version,
            system: a.system,
            installed: self.first_day(today).week_start(),
            days,
            deadlines: !self.all::<DeadlineRow>()?.is_empty(),
            focus: !self.all::<FocusSession>()?.is_empty(),
            sync: !self.peers()?.is_empty(),
            pack: self.flag(PACK)?,
        })?)
    }

    fn first_day(&self, today: Day) -> Day {
        match made_at(self.device()) {
            Some(t) => current_day_at(t).min(today),
            None => today,
        }
    }

    fn read_use(&self) -> Result<Use> {
        let Some(s) = self.find::<Setting>(&[USE])? else {
            return Ok(Use::default());
        };
        Ok(serde_json::from_str(&s.value).unwrap_or_default())
    }
}

fn is_recent(d: Day, today: Day) -> bool {
    (0..WEEK).contains(&today.days_since(d))
}

fn made_at(id: &str) -> Option<Moment> {
    let (n, _) = uuid::Uuid::parse_str(id).ok()?.get_timestamp()?.to_unix();
    Some(Moment::from_millis(i64::try_from(n).ok()? * 1000))
}
