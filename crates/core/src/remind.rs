use crate::glance::{greeting_title, open_tasks, work_text};
use crate::planner::{day_fill, list_due, plan_day};
use crate::store::{Store, SETUP_DONE};
use crate::{Day, Moment, Result};
use serde::Serialize;

pub const REMINDER_CHOICES: [&str; 4] = ["Off", "Morning", "Afternoon", "Evening"];
const DAYS_AHEAD: i64 = 14;
const DEADLINE_MINUTE: u32 = 19 * 60;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Reminder {
    pub id: String,
    pub at: i64,
    pub title: String,
    pub text: String,
}

fn minute_for(choice: &str) -> Option<u32> {
    match choice {
        "Morning" => Some(9 * 60),
        "Afternoon" => Some(14 * 60),
        "Evening" => Some(18 * 60),
        _ => None,
    }
}

pub fn list_reminders(s: &Store, today: Day, now: Moment) -> Result<Vec<Reminder>> {
    let mut l = Vec::new();
    let profile = s.profile()?;
    if profile.is_none() || !s.flag(SETUP_DONE)? {
        return Ok(l);
    }
    let i = s.planner_input(today)?;
    let title = greeting_title(profile.as_ref());
    let minute = minute_for(&s.reminder()?);
    for n in 0..DAYS_AHEAD {
        let d = today.plus(n);
        if let Some(m) = minute {
            let p = plan_day(&i, d);
            let text = work_text(&open_tasks(&i, &p));
            if !text.is_empty() && !day_fill(&i, d).is_full() {
                l.push(Reminder {
                    id: format!("day {d}"),
                    at: d.moment_at(m).millis(),
                    title: title.clone(),
                    text,
                });
            }
        }
        for q in list_due(&i, d) {
            if q.days == 1 {
                l.push(Reminder {
                    id: format!("due {}", q.id),
                    at: d.moment_at(DEADLINE_MINUTE).millis(),
                    title: format!("{} is due tomorrow", q.name),
                    text: format!("{}. A little tonight makes tomorrow easy.", q.left),
                });
            }
        }
    }
    let mut r = Vec::new();
    for x in l {
        if x.at > now.millis() {
            r.push(x);
        }
    }
    r.sort_by_key(reminder_time);
    Ok(r)
}

fn reminder_time(r: &Reminder) -> i64 {
    r.at
}
