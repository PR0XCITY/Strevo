use super::rows::Setting;
use super::Store;
use crate::nudge::NudgeState;
use crate::remind::REMINDER_CHOICES;
use crate::{Day, Error, Result};

pub const STARTUP: &str = "startup";
pub const NUDGE_CHOICES: [u32; 3] = [5, 10, 15];
pub const COLOURS: [&str; 4] = ["amber", "sage", "blue", "rose"];
const USUAL_MINUTES: u32 = 10;
const MINUTES: &str = "nudge_minutes";
const COLOUR: &str = "colour";
const REMINDER: &str = "reminder";
const USUAL_REMINDER: &str = "Evening";
const STATE: &str = "nudge_state";

impl Store {
    pub fn nudge_minutes(&self) -> Result<u32> {
        let Some(s) = self.find::<Setting>(&[MINUTES])? else {
            return Ok(USUAL_MINUTES);
        };
        Ok(s.value.parse().unwrap_or(USUAL_MINUTES))
    }

    pub fn set_nudge_minutes(&mut self, m: u32) -> Result<()> {
        if !NUDGE_CHOICES.contains(&m) {
            return Err(Error::Invalid("Pick 5, 10 or 15 minutes.".into()));
        }
        self.save_local(MINUTES, m.to_string())
    }

    pub fn colour(&self) -> Result<String> {
        if let Some(s) = self.find::<Setting>(&[COLOUR])? {
            if COLOURS.contains(&s.value.as_str()) {
                return Ok(s.value);
            }
        }
        Ok(COLOURS[0].into())
    }

    pub fn set_colour(&mut self, c: &str) -> Result<()> {
        if !COLOURS.contains(&c) {
            return Err(Error::Invalid("Pick one of the four colours.".into()));
        }
        self.save_local(COLOUR, c.into())
    }

    pub fn reminder(&self) -> Result<String> {
        if let Some(s) = self.find::<Setting>(&[REMINDER])? {
            if REMINDER_CHOICES.contains(&s.value.as_str()) {
                return Ok(s.value);
            }
        }
        Ok(USUAL_REMINDER.into())
    }

    pub fn set_reminder(&mut self, c: &str) -> Result<()> {
        if !REMINDER_CHOICES.contains(&c) {
            return Err(Error::Invalid("Pick one of the times.".into()));
        }
        self.save_local(REMINDER, c.into())
    }

    pub fn nudge_state(&self, today: Day) -> Result<NudgeState> {
        if let Some(s) = self.find::<Setting>(&[STATE])? {
            if let Ok(n) = serde_json::from_str::<NudgeState>(&s.value) {
                if n.day == today {
                    return Ok(n);
                }
            }
        }
        Ok(NudgeState::new(today))
    }

    pub fn save_nudge_state(&mut self, n: &NudgeState) -> Result<()> {
        self.save_local(STATE, serde_json::to_string(n)?)
    }

    pub fn wants_startup(&self) -> Result<bool> {
        Ok(self.find::<Setting>(&[STARTUP])?.is_none() || self.flag(STARTUP)?)
    }

    pub(crate) fn save_local(&mut self, k: &str, value: String) -> Result<()> {
        self.save(&Setting {
            key: k.into(),
            value,
            local: true,
        })
    }
}
