use crate::planner::{leetcode_task, plan_day, LogSource, Pour};
use crate::store::{FocusSession, Setting, Store};
use crate::{current_day_at, Day, Error, Moment, Result};
use serde::{Deserialize, Serialize};
use serde_json::json;

pub const ADDRESS: &str = "https://leetcode.com/graphql";
pub const MOST_REPLY_BYTES: usize = 64 * 1024;
const USERNAME: &str = "leetcode_user";
const SEEN: &str = "leetcode_seen";
const STATE: &str = "leetcode_state";
const MOST_USERNAME: usize = 60;
const MOST_SOLVES: usize = 20;
const MOST_TITLE: usize = 200;
const WAIT_MINUTES: u32 = 15;
const MOST_WAIT_MINUTES: u32 = 360;
const DAYS_BACK: i64 = 7;
const ROLLOVER_MINUTE: u32 = 180;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Solve {
    pub title: String,
    pub slug: String,
    pub at: Moment,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Last {
    title: String,
    slug: String,
    level: Option<String>,
    day: Day,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
struct State {
    username: String,
    next: Option<Moment>,
    failures: u32,
    is_empty: bool,
    last: Option<Last>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct LeetCodeView {
    pub username: Option<String>,
    pub line: String,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Taken {
    pub has_poured: bool,
    pub level_of: Option<String>,
}

#[derive(Deserialize)]
struct Reply<T> {
    data: T,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SolveList {
    recent_ac_submission_list: Vec<SolveRow>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SolveRow {
    title: String,
    title_slug: String,
    timestamp: String,
}

#[derive(Deserialize)]
struct QuestionRow {
    question: LevelRow,
}

#[derive(Deserialize)]
struct LevelRow {
    difficulty: String,
}

pub fn solves_query(username: &str) -> String {
    json!({
        "query": "query($username: String!, $limit: Int!) { recentAcSubmissionList(username: $username, limit: $limit) { id title titleSlug timestamp } }",
        "variables": { "username": username, "limit": MOST_SOLVES },
    })
    .to_string()
}

pub fn level_query(slug: &str) -> String {
    json!({
        "query": "query($titleSlug: String!) { question(titleSlug: $titleSlug) { difficulty } }",
        "variables": { "titleSlug": slug },
    })
    .to_string()
}

pub fn read_solves(b: &[u8]) -> Option<Vec<Solve>> {
    if b.len() > MOST_REPLY_BYTES {
        return None;
    }
    let l: Reply<SolveList> = serde_json::from_slice(b).ok()?;
    let l = l.data.recent_ac_submission_list;
    if l.len() > MOST_SOLVES {
        return None;
    }
    let mut r = Vec::new();
    for x in l {
        let t: i64 = x.timestamp.parse().ok()?;
        if !is_slug(&x.title_slug) || !is_title(&x.title) || t < 0 {
            return None;
        }
        r.push(Solve {
            title: x.title,
            slug: x.title_slug,
            at: Moment::from_millis(t.checked_mul(1000)?),
        });
    }
    r.sort_by_key(solved_at);
    Some(r)
}

pub fn read_level(b: &[u8]) -> Option<&'static str> {
    if b.len() > MOST_REPLY_BYTES {
        return None;
    }
    let q: Reply<QuestionRow> = serde_json::from_slice(b).ok()?;
    match q.data.question.difficulty.as_str() {
        "Easy" => Some("easy"),
        "Medium" => Some("medium"),
        "Hard" => Some("hard"),
        _ => None,
    }
}

fn solved_at(s: &Solve) -> Moment {
    s.at
}

fn is_slug(s: &str) -> bool {
    !s.is_empty() && s.len() <= MOST_TITLE && s.bytes().all(is_slug_byte)
}

fn is_slug_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'-' || b == b'_'
}

fn is_title(s: &str) -> bool {
    !s.is_empty() && s.chars().count() <= MOST_TITLE && !s.contains(char::is_control)
}

fn read_username(s: &str) -> Result<String> {
    let s = s.trim();
    if s.is_empty() || s.len() > MOST_USERNAME || !s.bytes().all(is_name_byte) {
        return Err(Error::Invalid(
            "Type only your LeetCode username, not the link.".into(),
        ));
    }
    Ok(s.into())
}

fn is_name_byte(b: u8) -> bool {
    is_slug_byte(b) || b == b'.'
}

impl Store {
    pub fn leetcode_username(&self) -> Result<Option<String>> {
        match self.find::<Setting>(&[USERNAME])? {
            Some(s) => Ok(read_username(&s.value).ok()),
            None => Ok(None),
        }
    }

    pub fn connect_leetcode(&mut self, today: Day, username: &str) -> Result<()> {
        let n = read_username(username)?;
        let a = today.moment_at(ROLLOVER_MINUTE).millis() - 1;
        self.save_all(&[shared(USERNAME, n), shared(SEEN, a.to_string())])
    }

    pub fn disconnect_leetcode(&mut self) -> Result<()> {
        self.save(&shared(USERNAME, String::new()))
    }

    pub fn leetcode_to_check(&self, now: Moment, is_asked: bool) -> Result<Option<String>> {
        let Some(n) = self.leetcode_username()? else {
            return Ok(None);
        };
        let s = self.leetcode_state(&n)?;
        let is_due = match s.next {
            Some(t) => now >= t || t > now.plus_minutes(MOST_WAIT_MINUTES),
            None => true,
        };
        Ok((is_due || (is_asked && s.failures == 0)).then_some(n))
    }

    pub fn take_solves(
        &mut self,
        today: Day,
        now: Moment,
        username: &str,
        l: Option<Vec<Solve>>,
    ) -> Result<Taken> {
        if self.leetcode_username()?.as_deref() != Some(username) {
            return Ok(Taken::default());
        }
        let mut s = self.leetcode_state(username)?;
        let Some(l) = l else {
            s.failures = s.failures.saturating_add(1);
            s.next = Some(now.plus_minutes(wait_after(s.failures)));
            self.save_leetcode_state(&s)?;
            return Ok(Taken::default());
        };
        s.failures = 0;
        s.next = Some(now.plus_minutes(WAIT_MINUTES));
        s.is_empty = l.is_empty();
        let seen = self.leetcode_seen(today)?;
        let mut newest = seen;
        let mut has_poured = false;
        for x in l {
            let d = current_day_at(x.at);
            if x.at <= seen || x.at > now.plus_minutes(WAIT_MINUTES) || d > today {
                continue;
            }
            newest = newest.max(x.at);
            if today.days_since(d) > DAYS_BACK {
                continue;
            }
            has_poured |= self.pour_solve(today, d)?;
            s.last = Some(Last {
                level: known_level(s.last.as_ref(), &x.slug),
                title: x.title,
                slug: x.slug,
                day: d,
            });
        }
        if newest > seen {
            self.save(&shared(SEEN, newest.millis().to_string()))?;
        }
        self.save_leetcode_state(&s)?;
        Ok(Taken {
            has_poured,
            level_of: s.last.as_ref().and_then(slug_without_level),
        })
    }

    pub fn take_level(&mut self, slug: &str, level: &str) -> Result<()> {
        let Some(n) = self.leetcode_username()? else {
            return Ok(());
        };
        let mut s = self.leetcode_state(&n)?;
        if let Some(l) = &mut s.last {
            if l.slug == slug {
                l.level = Some(level.into());
                self.save_leetcode_state(&s)?;
            }
        }
        Ok(())
    }

    pub fn leetcode_view(&self, today: Day) -> Result<LeetCodeView> {
        let Some(n) = self.leetcode_username()? else {
            return Ok(LeetCodeView {
                username: None,
                line: "Pours by itself when you solve one.".into(),
            });
        };
        let s = self.leetcode_state(&n)?;
        Ok(LeetCodeView {
            line: state_line(&s, today),
            username: Some(n),
        })
    }

    pub fn is_leetcode_focus(&self, today: Day, id: &str) -> Result<bool> {
        let Some(f) = self.find::<FocusSession>(&[id])? else {
            return Ok(false);
        };
        let i = self.planner_input(today)?;
        Ok(leetcode_task(&i, &plan_day(&i, f.date)) == Some(f.task_id))
    }

    fn pour_solve(&mut self, today: Day, d: Day) -> Result<bool> {
        let i = self.planner_input(today)?;
        let Some(t) = leetcode_task(&i, &plan_day(&i, d)) else {
            return Ok(false);
        };
        if i.log(d, &t).is_some_and(is_poured) {
            return Ok(false);
        }
        self.pour_from(today, d, &t, Pour::Full, LogSource::Leetcode)?;
        Ok(true)
    }

    fn leetcode_seen(&self, today: Day) -> Result<Moment> {
        if let Some(s) = self.find::<Setting>(&[SEEN])? {
            if let Ok(n) = s.value.parse() {
                return Ok(Moment::from_millis(n));
            }
        }
        Ok(Moment::from_millis(
            today.moment_at(ROLLOVER_MINUTE).millis() - 1,
        ))
    }

    fn leetcode_state(&self, username: &str) -> Result<State> {
        if let Some(s) = self.find::<Setting>(&[STATE])? {
            if let Ok(x) = serde_json::from_str::<State>(&s.value) {
                if x.username == username {
                    return Ok(x);
                }
            }
        }
        Ok(State {
            username: username.into(),
            ..State::default()
        })
    }

    fn save_leetcode_state(&mut self, s: &State) -> Result<()> {
        self.save(&Setting {
            key: STATE.into(),
            value: serde_json::to_string(s)?,
            local: true,
        })
    }
}

fn shared(k: &str, value: String) -> Setting {
    Setting {
        key: k.into(),
        value,
        local: false,
    }
}

fn is_poured(l: &crate::planner::Log) -> bool {
    l.value == Pour::Full
}

fn wait_after(failures: u32) -> u32 {
    (WAIT_MINUTES << failures.saturating_sub(1).min(5)).min(MOST_WAIT_MINUTES)
}

fn known_level(l: Option<&Last>, slug: &str) -> Option<String> {
    let l = l?;
    if l.slug != slug {
        return None;
    }
    l.level.clone()
}

fn slug_without_level(l: &Last) -> Option<String> {
    match l.level {
        Some(_) => None,
        None => Some(l.slug.clone()),
    }
}

fn state_line(s: &State, today: Day) -> String {
    if s.failures > 0 {
        return "Could not check just now. Tick it yourself, it counts the same.".into();
    }
    if let Some(l) = &s.last {
        if l.day == today {
            return match &l.level {
                Some(k) => format!("Solved today: {}, {k}.", l.title),
                None => format!("Solved today: {}.", l.title),
            };
        }
    }
    if s.next.is_none() {
        return "Checking now.".into();
    }
    if s.is_empty {
        return "No solved problems under this name yet. Check the spelling.".into();
    }
    "Connected. Nothing solved today yet.".into()
}
