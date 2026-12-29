use crate::jobs::{Answer, Ask, Job};
use crate::popups::{close, open_main, open_nudge, toggle_panel, Popup, PopupKind, MAIN, NUDGE};
use crate::startup;
use crate::state::{today, Desk, Reply};
use crate::system;
use crate::tray::Tray;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::Duration;
use strevo_core::glance::{Alarm, Glance};
use strevo_core::nudge::{is_nudge_due, Facts, NudgeState, Presence};
use strevo_core::{minute_now, Day, Moment};
use tauri::{AppHandle, Manager};

const TICK: Duration = Duration::from_secs(20);
const SOONEST: Duration = Duration::from_millis(50);
const SHOWN_MINUTES: u32 = 2;

pub struct Worker {
    app: AppHandle,
    jobs: Receiver<Job>,
    tray: Tray,
    born: Moment,
    presence: Presence,
    rung: Vec<(String, Moment)>,
    hides: Option<Moment>,
    first: Option<String>,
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
            hides: None,
            first: None,
        }
    }

    pub fn run(mut self) {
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

    fn note(&self, r: tauri::Result<()>) {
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
                self.hide_nudge()
            }
            Job::Answer(x) => {
                self.hide_nudge()?;
                match x {
                    Answer::Later => {
                        let _ = self.change_state(snooze);
                        Ok(())
                    }
                    Answer::Open => open_main(&self.app, None),
                    Answer::Start => {
                        let _ = self.change_state(NudgeState::answer);
                        let x = self.first.take().map(focus_on);
                        open_main(&self.app, x)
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

    fn hide_nudge(&mut self) -> tauri::Result<()> {
        self.hides = None;
        close(&self.app, NUDGE)
    }

    fn look(&mut self) -> Reply<Duration> {
        let now = Moment::now();
        let d = today();
        self.presence
            .see(Moment::from_millis(now.millis() - system::idle_millis()));
        let (g, s, delay) = self.read(d, now)?;
        let r = self.tray.update(&self.app, &g, s.paused);
        self.note(r);
        if is_past(self.hides, now) {
            let r = self.hide_nudge();
            self.note(r);
        }
        if g.is_ready {
            startup::keep_wish(&self.app);
            let r = self.speak(&g, &s, delay, now);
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

    fn speak(&mut self, g: &Glance, s: &NudgeState, delay: u32, now: Moment) -> tauri::Result<()> {
        let is_seen = match self.app.get_webview_window(MAIN) {
            Some(w) => w.is_focused()?,
            None => false,
        };
        let is_held = system::is_screen_busy();
        for x in &g.alarms {
            let id = (x.id.clone(), x.ends);
            if x.ends > now || x.ends < self.born || self.rung.contains(&id) {
                continue;
            }
            if is_seen {
                self.rung.push(id);
            } else if !is_held {
                self.rung.push(id);
                return self.show(PopupKind::Time, "Time's up".into(), x.text.clone(), now);
            }
        }
        let f = Facts {
            now,
            minute: minute_now(),
            arrived: self.presence.arrived,
            delay,
            classes_end: g.classes_end,
            has_work: g.total > 0 && !g.is_full,
            is_held: is_held
                || is_seen
                || self.hides.is_some()
                || self.presence.is_away(now)
                || is_running(&g.alarms, now),
        };
        if !is_nudge_due(s, &f) {
            return Ok(());
        }
        self.first = g.first.clone();
        if self.change_state(mark_shown).is_err() {
            return Ok(());
        }
        self.show(PopupKind::Work, g.title.clone(), g.text.clone(), now)
    }

    fn show(
        &mut self,
        kind: PopupKind,
        title: String,
        text: String,
        now: Moment,
    ) -> tauri::Result<()> {
        self.hides = Some(now.plus_minutes(SHOWN_MINUTES));
        open_nudge(&self.app, Popup { kind, title, text })
    }

    fn next_wait(&self, l: &[Alarm], now: Moment) -> Duration {
        let mut d = TICK;
        for t in l.iter().map(alarm_end).chain(self.hides) {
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

fn is_past(t: Option<Moment>, now: Moment) -> bool {
    match t {
        Some(t) => now >= t,
        None => false,
    }
}

fn focus_on(task: String) -> Ask {
    Ask::Focus { task }
}
