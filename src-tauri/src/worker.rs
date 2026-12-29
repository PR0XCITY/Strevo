use crate::jobs::{Answer, Ask, Job};
use crate::popups::{open_main, toggle_panel, MAIN};
use crate::startup;
use crate::state::{today, Desk, Reply};
use crate::system::toast::{self, Kind};
use crate::system::{idle_millis, is_screen_busy};
use crate::tray::Tray;
use std::fmt::Debug;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::Duration;
use strevo_core::glance::{Alarm, Glance};
use strevo_core::nudge::{is_nudge_due, Facts, NudgeState, Presence};
use strevo_core::{minute_now, Day, Moment};
use tauri::{AppHandle, Manager};

const TICK: Duration = Duration::from_secs(20);
const SOONEST: Duration = Duration::from_millis(50);
const QUIET_MINUTES: u32 = 2;

pub struct Worker {
    app: AppHandle,
    jobs: Receiver<Job>,
    tray: Tray,
    born: Moment,
    presence: Presence,
    rung: Vec<(String, Moment)>,
    quiet: Option<Moment>,
    nudged: Option<Day>,
    ended: Option<(Day, Alarm)>,
}

impl Worker {
    pub fn new(app: AppHandle, jobs: Receiver<Job>, tray: Tray) -> Worker {
        let now = Moment::now();
        Worker {
            app,
            jobs,
            tray,
            born: now,
            presence: Presence::new(now),
            rung: Vec::new(),
            quiet: None,
            nudged: None,
            ended: None,
        }
    }

    pub fn run(mut self) {
        self.note(toast::register(&self.app));
        let mut wait = SOONEST;
        loop {
            match self.jobs.recv_timeout(wait) {
                Ok(j) => {
                    let r = self.work(j);
                    self.note(r);
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return,
            }
            wait = match self.look() {
                Ok(d) => d,
                Err(_) => TICK,
            };
        }
    }

    fn note<E: Debug>(&self, r: Result<(), E>) {
        if let Err(e) = r {
            self.app.state::<Desk>().note(&format!("{e:?}"));
        }
    }

    fn work(&mut self, j: Job) -> tauri::Result<()> {
        match j {
            Job::Look => Ok(()),
            Job::Open(x) => open_main(&self.app, x),
            Job::Panel(r) => toggle_panel(&self.app, r),
            Job::Pause => {
                let _ = self.change_state(flip_pause);
                self.hide_nudge();
                Ok(())
            }
            Job::Answer(x) => {
                if x == Answer::Open {
                    self.hide_ended();
                } else {
                    self.hide_nudge();
                }
                match x {
                    Answer::Later => {
                        let _ = self.change_state(snooze);
                        Ok(())
                    }
                    Answer::Open => open_main(&self.app, None),
                    Answer::Today => {
                        let _ = self.change_state(NudgeState::answer);
                        open_main(&self.app, Some(Ask::Today))
                    }
                    Answer::Start => {
                        let _ = self.change_state(NudgeState::answer);
                        let x = self.find_first().map_or(Ask::Today, focus_on);
                        open_main(&self.app, Some(x))
                    }
                }
            }
        }
    }

    fn change_state(&self, f: fn(&mut NudgeState)) -> Reply<()> {
        let k = self.app.state::<Desk>();
        let mut o = k.open()?;
        let s = o.store()?;
        let mut n = k.check(s.nudge_state(today()))?;
        f(&mut n);
        k.check(s.save_nudge_state(&n))
    }

    fn find_first(&self) -> Option<String> {
        self.read(today(), Moment::now()).ok()?.0.first
    }

    fn hide_nudge(&mut self) {
        if self.nudged.take().is_some() {
            self.note(toast::hide(&self.app, Kind::Work));
        }
    }

    fn hide_ended(&mut self) {
        if self.ended.take().is_some() {
            self.note(toast::hide(&self.app, Kind::Time));
        }
    }

    fn hide_stale(&mut self, g: &Glance, d: Day) {
        if self.nudged.is_some() && (self.nudged != Some(d) || !has_work(g)) {
            self.hide_nudge();
        }
        if let Some((t, x)) = &self.ended {
            if *t != d || !g.alarms.contains(x) {
                self.hide_ended();
            }
        }
    }

    fn look(&mut self) -> Reply<Duration> {
        let now = Moment::now();
        let d = today();
        self.presence
            .see(Moment::from_millis(now.millis() - idle_millis()));
        let (g, s, delay) = self.read(d, now)?;
        let r = self.tray.update(&self.app, &g, s.paused);
        self.note(r);
        self.hide_stale(&g, d);
        if g.is_ready {
            startup::keep_wish(&self.app);
            let r = self.speak(&g, &s, delay, d, now);
            self.note(r);
        }
        Ok(self.next_wait(&g.alarms, now))
    }

    fn read(&self, d: Day, now: Moment) -> Reply<(Glance, NudgeState, u32)> {
        let k = self.app.state::<Desk>();
        let mut o = k.open()?;
        let s = o.store()?;
        let g = k.glance(s, d, now)?;
        let n = k.check(s.nudge_state(d))?;
        let m = k.check(s.nudge_minutes())?;
        Ok((g, n, startup::test_delay().unwrap_or(m)))
    }

    fn speak(
        &mut self,
        g: &Glance,
        s: &NudgeState,
        delay: u32,
        d: Day,
        now: Moment,
    ) -> tauri::Result<()> {
        let is_seen = match self.app.get_webview_window(MAIN) {
            Some(w) => w.is_focused()?,
            None => false,
        };
        let is_held = is_screen_busy();
        for x in &g.alarms {
            let id = (x.id.clone(), x.ends);
            if x.ends > now || x.ends < self.born || self.rung.contains(&id) {
                continue;
            }
            if is_seen {
                self.rung.push(id);
            } else if !is_held {
                self.rung.push(id);
                self.ended = Some((d, x.clone()));
                self.show(Kind::Time, "Time's up", &x.text, now);
                return Ok(());
            }
        }
        let f = Facts {
            now,
            minute: minute_now(),
            arrived: self.presence.arrived,
            delay,
            classes_end: g.classes_end,
            has_work: has_work(g),
            is_held: is_held
                || is_seen
                || is_ahead(self.quiet, now)
                || self.presence.is_away(now)
                || is_running(&g.alarms, now)
                || toast::is_off(&self.app),
        };
        if !is_nudge_due(s, &f) {
            return Ok(());
        }
        if self.change_state(mark_shown).is_err() {
            return Ok(());
        }
        self.nudged = Some(d);
        self.show(Kind::Work, &g.title, &g.text, now);
        Ok(())
    }

    fn show(&mut self, k: Kind, title: &str, text: &str, now: Moment) {
        self.quiet = Some(now.plus_minutes(QUIET_MINUTES));
        self.note(toast::show(&self.app, k, title, text));
    }

    fn next_wait(&self, l: &[Alarm], now: Moment) -> Duration {
        let mut d = TICK;
        for t in l.iter().map(alarm_end) {
            if t > now {
                let n = (t.millis() - now.millis()) as u64;
                d = d.min(Duration::from_millis(n)).max(SOONEST);
            }
        }
        d
    }
}

fn alarm_end(a: &Alarm) -> Moment {
    a.ends
}

fn is_running(l: &[Alarm], now: Moment) -> bool {
    for a in l {
        if a.ends > now {
            return true;
        }
    }
    false
}

fn flip_pause(s: &mut NudgeState) {
    s.paused = !s.paused;
}

fn snooze(s: &mut NudgeState) {
    s.snooze(Moment::now());
}

fn mark_shown(s: &mut NudgeState) {
    s.show(Moment::now());
}

fn has_work(g: &Glance) -> bool {
    g.total > 0 && !g.is_full
}

fn is_ahead(t: Option<Moment>, now: Moment) -> bool {
    match t {
        Some(t) => t > now,
        None => false,
    }
}

fn focus_on(task: String) -> Ask {
    Ask::Focus { task }
}
