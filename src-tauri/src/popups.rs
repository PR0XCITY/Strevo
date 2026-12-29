use crate::jobs::{Ask, Job};
use crate::state::{own_folder, Desk};
use serde::Serialize;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};
use tauri::utils::config::WindowConfig;
use tauri::{
    AppHandle, Emitter, LogicalSize, Manager, Monitor, PhysicalPosition, PhysicalSize, Rect,
    WebviewUrl, WebviewWindow, WebviewWindowBuilder, Window, WindowEvent, Wry,
};

pub const MAIN: &str = "main";
pub const PANEL: &str = "panel";
pub const NUDGE: &str = "nudge";
const NUDGE_SIZE: (f64, f64) = (380.0, 192.0);
const PANEL_SIZE: (f64, f64) = (338.0, 320.0);
const LEAST_HEIGHT: f64 = 80.0;
const MOST_HEIGHT: f64 = 640.0;
const MARGIN: f64 = 12.0;
const REOPEN_PAUSE: Duration = Duration::from_millis(400);

#[derive(Clone, Debug, Serialize)]
pub struct Popup {
    pub kind: PopupKind,
    pub title: String,
    pub text: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PopupKind {
    Work,
    Time,
}

#[derive(Clone, Copy)]
enum Place {
    Maximized,
    At(PhysicalPosition<i32>, PhysicalSize<u32>),
}

#[derive(Default)]
pub struct Shell {
    ask: Mutex<Option<Ask>>,
    popup: Mutex<Option<Popup>>,
    place: Mutex<Option<Place>>,
    anchor: Mutex<Option<Rect>>,
    panel_closed: Mutex<Option<Instant>>,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Shell {
    pub fn take_ask(&self) -> Option<Ask> {
        lock(&self.ask).take()
    }

    pub fn popup(&self) -> Option<Popup> {
        lock(&self.popup).clone()
    }
}

pub fn open_main(a: &AppHandle, ask: Option<Ask>) -> tauri::Result<()> {
    let s = a.state::<Shell>();
    let has_ask = ask.is_some();
    *lock(&s.ask) = ask;
    if let Some(w) = a.get_webview_window(MAIN) {
        w.unminimize()?;
        w.show()?;
        w.set_focus()?;
        if has_ask {
            w.emit_to(MAIN, "asked", ())?;
        }
        return Ok(());
    }
    let Some(c) = a.config().app.windows.first() else {
        return Ok(());
    };
    let c = WindowConfig {
        visible: false,
        ..c.clone()
    };
    let w = with_own_folder(WebviewWindowBuilder::from_config(a, &c)?).build()?;
    match *lock(&s.place) {
        Some(Place::Maximized) => w.maximize()?,
        Some(Place::At(p, z)) if is_on_screen(a, p, z)? => {
            w.set_position(p)?;
            w.set_size(z)?;
        }
        _ => {}
    }
    w.show()?;
    w.set_focus()
}

fn is_on_screen(
    a: &AppHandle,
    p: PhysicalPosition<i32>,
    z: PhysicalSize<u32>,
) -> tauri::Result<bool> {
    let x = f64::from(p.x) + f64::from(z.width) / 2.0;
    Ok(a.monitor_from_point(x, f64::from(p.y.max(0)))?.is_some())
}

pub fn toggle_panel(a: &AppHandle, r: Rect) -> tauri::Result<()> {
    if let Some(w) = a.get_webview_window(PANEL) {
        return w.close();
    }
    let s = a.state::<Shell>();
    if let Some(t) = *lock(&s.panel_closed) {
        if t.elapsed() < REOPEN_PAUSE {
            return Ok(());
        }
    }
    *lock(&s.anchor) = Some(r);
    build_popup(a, PANEL, PANEL_SIZE)?
        .visible(false)
        .focused(false)
        .build()?;
    Ok(())
}

pub fn open_nudge(a: &AppHandle, p: Popup) -> tauri::Result<()> {
    close(a, NUDGE)?;
    *lock(&a.state::<Shell>().popup) = Some(p);
    let mut b = build_popup(a, NUDGE, NUDGE_SIZE)?
        .focused(false)
        .focusable(false);
    if let Some(m) = a.primary_monitor()? {
        let k = m.scale_factor();
        let p =
            corner_of(&m, LogicalSize::<f64>::from(NUDGE_SIZE).to_physical(k)).to_logical::<f64>(k);
        b = b.position(p.x, p.y);
    }
    b.build()?;
    Ok(())
}

pub fn close(a: &AppHandle, label: &str) -> tauri::Result<()> {
    match a.get_webview_window(label) {
        Some(w) => w.destroy(),
        None => Ok(()),
    }
}

fn build_popup<'a>(
    a: &'a AppHandle,
    label: &str,
    size: (f64, f64),
) -> tauri::Result<WebviewWindowBuilder<'a, Wry, AppHandle>> {
    let b = WebviewWindowBuilder::new(a, label, WebviewUrl::default())
        .title("Strevo")
        .inner_size(size.0, size.1)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .decorations(false)
        .shadow(false)
        .transparent(true)
        .skip_taskbar(true)
        .always_on_top(true);
    Ok(with_own_folder(b))
}

fn with_own_folder(
    b: WebviewWindowBuilder<Wry, AppHandle>,
) -> WebviewWindowBuilder<Wry, AppHandle> {
    match own_folder() {
        Some(d) => b.data_directory(d.join("webview")),
        None => b,
    }
}

pub fn fit_popup(w: &WebviewWindow, height: f64) -> tauri::Result<()> {
    let a = w.app_handle();
    let h = height.clamp(LEAST_HEIGHT, MOST_HEIGHT);
    if w.label() == PANEL {
        let r = *lock(&a.state::<Shell>().anchor);
        if let Some((m, r)) = find_anchor(a, r)? {
            let z = LogicalSize::new(PANEL_SIZE.0, h).to_physical(m.scale_factor());
            w.set_size(z)?;
            w.set_position(above_icon(&m, r, z))?;
        }
        w.show()?;
        return w.set_focus();
    }
    if let Some(m) = a.primary_monitor()? {
        let z = LogicalSize::new(NUDGE_SIZE.0, h).to_physical(m.scale_factor());
        w.set_size(z)?;
        w.set_position(corner_of(&m, z))?;
    }
    Ok(())
}

type IconPlace = (PhysicalPosition<f64>, PhysicalSize<f64>);

fn find_anchor(a: &AppHandle, r: Option<Rect>) -> tauri::Result<Option<(Monitor, IconPlace)>> {
    let Some(r) = r else {
        return Ok(None);
    };
    let p = r.position.to_physical::<f64>(1.0);
    let z = r.size.to_physical::<f64>(1.0);
    let mut m = a.monitor_from_point(p.x, p.y)?;
    if m.is_none() {
        m = a.primary_monitor()?;
    }
    let Some(m) = m else {
        return Ok(None);
    };
    Ok(Some((m, (p, z))))
}

fn corner_of(m: &Monitor, z: PhysicalSize<u32>) -> PhysicalPosition<i32> {
    let r = m.work_area();
    let g = (MARGIN * m.scale_factor()) as i32;
    PhysicalPosition::new(
        r.position.x + r.size.width as i32 - z.width as i32 - g,
        r.position.y + r.size.height as i32 - z.height as i32 - g,
    )
}

fn above_icon(m: &Monitor, (p, i): IconPlace, z: PhysicalSize<u32>) -> PhysicalPosition<i32> {
    let r = m.work_area();
    let g = (MARGIN * m.scale_factor()) as i32;
    let c = corner_of(m, z);
    let left = r.position.x + g;
    let x = (p.x + i.width / 2.0) as i32 - z.width as i32 / 2;
    let is_low = p.y as i32 > r.position.y + r.size.height as i32 / 2;
    PhysicalPosition::new(
        x.clamp(left, c.x.max(left)),
        if is_low { c.y } else { r.position.y + g },
    )
}

pub fn watch_window(w: &Window, e: &WindowEvent) {
    let s = w.state::<Shell>();
    match (w.label(), e) {
        (MAIN, WindowEvent::CloseRequested { .. }) => {
            if let Some(p) = read_place(w) {
                *lock(&s.place) = Some(p);
            }
        }
        (MAIN, WindowEvent::Destroyed) => w.state::<Desk>().tell(Job::Look),
        (PANEL, WindowEvent::Focused(false)) if w.is_visible().unwrap_or(false) => {
            *lock(&s.panel_closed) = Some(Instant::now());
            let _ = w.destroy();
        }
        _ => {}
    }
}

fn read_place(w: &Window) -> Option<Place> {
    if w.is_minimized().ok()? {
        return None;
    }
    if w.is_maximized().ok()? {
        return Some(Place::Maximized);
    }
    Some(Place::At(w.outer_position().ok()?, w.inner_size().ok()?))
}
