use crate::jobs::{Ask, Job};
use crate::state::Desk;
use strevo_core::glance::Glance;
use tauri::image::Image;
use tauri::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use tauri::{App, AppHandle, Manager, Wry};

const ICON_POINTS: f64 = 16.0;
const LEVEL_STEP: u32 = 25;
const PAUSE: &str = "Pause until tomorrow";
const RESUME: &str = "Turn nudges back on";

const ON_DARK: [&[u8]; 5] = [
    include_bytes!("../../brand/tray/dark-taskbar-0.ico"),
    include_bytes!("../../brand/tray/dark-taskbar-25.ico"),
    include_bytes!("../../brand/tray/dark-taskbar-50.ico"),
    include_bytes!("../../brand/tray/dark-taskbar-75.ico"),
    include_bytes!("../../brand/tray/dark-taskbar-100.ico"),
];
const ON_LIGHT: [&[u8]; 5] = [
    include_bytes!("../../brand/tray/light-taskbar-0.ico"),
    include_bytes!("../../brand/tray/light-taskbar-25.ico"),
    include_bytes!("../../brand/tray/light-taskbar-50.ico"),
    include_bytes!("../../brand/tray/light-taskbar-75.ico"),
    include_bytes!("../../brand/tray/light-taskbar-100.ico"),
];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Look {
    level: u32,
    is_light: bool,
    size: u32,
    tip: String,
    is_paused: bool,
}

pub struct Tray {
    icon: TrayIcon,
    pause: MenuItem<Wry>,
    shown: Look,
}

impl Tray {
    pub fn build(a: &App) -> tauri::Result<Tray> {
        let pause = MenuItem::with_id(a, "pause", PAUSE, true, None::<&str>)?;
        let m = Menu::with_items(
            a,
            &[
                &MenuItem::with_id(a, "open", "Open", true, None::<&str>)?,
                &MenuItem::with_id(a, "add", "Add", true, None::<&str>)?,
                &pause,
                &PredefinedMenuItem::separator(a)?,
                &MenuItem::with_id(a, "quit", "Quit", true, None::<&str>)?,
            ],
        )?;
        let shown = Look {
            size: icon_size(a.handle()),
            is_light: crate::system::is_taskbar_light(),
            tip: "Strevo".into(),
            ..Look::default()
        };
        let mut b = TrayIconBuilder::with_id("strevo")
            .menu(&m)
            .show_menu_on_left_click(false)
            .tooltip(&shown.tip)
            .on_menu_event(pick_item)
            .on_tray_icon_event(click_icon);
        if let Some(x) = draw_icon(&shown)? {
            b = b.icon(x);
        }
        Ok(Tray {
            icon: b.build(a)?,
            pause,
            shown,
        })
    }

    pub fn update(&mut self, a: &AppHandle, g: &Glance, is_paused: bool) -> tauri::Result<()> {
        let n = Look {
            level: g.level,
            is_light: crate::system::is_taskbar_light(),
            size: icon_size(a),
            tip: tip_text(g, is_paused),
            is_paused,
        };
        if n == self.shown {
            return Ok(());
        }
        if n.is_paused != self.shown.is_paused {
            self.pause
                .set_text(if is_paused { RESUME } else { PAUSE })?;
        }
        self.icon.set_tooltip(Some(&n.tip))?;
        self.icon.set_icon(draw_icon(&n)?)?;
        self.shown = n;
        Ok(())
    }
}

fn tip_text(g: &Glance, is_paused: bool) -> String {
    let s = if !g.is_ready {
        "Strevo".into()
    } else if g.is_full {
        "Strevo, today is full".into()
    } else {
        format!("Strevo, {} of {} ml today", g.poured, g.total)
    };
    if is_paused {
        format!("{s}. Quiet until tomorrow")
    } else {
        s
    }
}

fn icon_size(a: &AppHandle) -> u32 {
    let s = match a.primary_monitor() {
        Ok(Some(m)) => m.scale_factor(),
        _ => 1.0,
    };
    (ICON_POINTS * s).round() as u32
}

fn draw_icon(l: &Look) -> tauri::Result<Option<Image<'static>>> {
    let s = if l.is_light { ON_LIGHT } else { ON_DARK };
    let k = (l.level / LEVEL_STEP) as usize;
    match find_picture(s[k.min(s.len() - 1)], l.size) {
        Some(b) => Ok(Some(Image::from_bytes(b)?)),
        None => Ok(None),
    }
}

fn find_picture(ico: &'static [u8], size: u32) -> Option<&'static [u8]> {
    let n = usize::from(u16::from_le_bytes([*ico.get(4)?, *ico.get(5)?]));
    let mut r = None;
    for e in ico.get(6..6 + n * 16)?.as_chunks::<16>().0 {
        let from = u32::from_le_bytes([e[12], e[13], e[14], e[15]]) as usize;
        let len = u32::from_le_bytes([e[8], e[9], e[10], e[11]]) as usize;
        r = ico.get(from..from + len);
        if u32::from(e[0]) >= size {
            break;
        }
    }
    r
}

fn pick_item(a: &AppHandle, e: MenuEvent) {
    let k = a.state::<Desk>();
    match e.id.as_ref() {
        "open" => k.tell(Job::Open(None)),
        "add" => k.tell(Job::Open(Some(Ask::Add))),
        "pause" => k.tell(Job::Pause),
        "quit" => a.exit(0),
        _ => {}
    }
}

fn click_icon(t: &TrayIcon, e: TrayIconEvent) {
    if let TrayIconEvent::Click {
        rect,
        button: MouseButton::Left,
        button_state: MouseButtonState::Up,
        ..
    } = e
    {
        t.app_handle().state::<Desk>().tell(Job::Panel(rect));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_has_a_picture_for_every_scale() {
        for l in [ON_DARK, ON_LIGHT] {
            for b in l {
                for (size, want) in [(16, 16), (20, 20), (24, 24), (28, 32), (32, 32), (64, 48)] {
                    let x = Image::from_bytes(find_picture(b, size).unwrap()).unwrap();
                    assert_eq!(x.width(), want);
                }
            }
        }
    }
}
