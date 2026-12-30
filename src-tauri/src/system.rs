pub mod toast;
pub mod vault;

use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::System::Registry::{
    RegGetValueW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_ROUTINE_FLAGS, REG_SZ, RRF_RT_ANY,
    RRF_RT_REG_DWORD,
};
use windows::Win32::System::SystemInformation::GetTickCount;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
use windows::Win32::UI::Shell::{
    SHQueryUserNotificationState, ShellExecuteW, QUNS_BUSY, QUNS_NOT_PRESENT,
    QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN,
};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

const THEME: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize");
const LAUNCHED: usize = 32;
const RUN: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");

pub fn is_screen_busy() -> bool {
    let Ok(s) = (unsafe { SHQueryUserNotificationState() }) else {
        return false;
    };
    [
        QUNS_NOT_PRESENT,
        QUNS_BUSY,
        QUNS_RUNNING_D3D_FULL_SCREEN,
        QUNS_PRESENTATION_MODE,
    ]
    .contains(&s)
}

pub fn idle_millis() -> i64 {
    let mut l = LASTINPUTINFO {
        cbSize: size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    if !unsafe { GetLastInputInfo(&mut l) }.as_bool() {
        return 0;
    }
    i64::from(unsafe { GetTickCount() }.wrapping_sub(l.dwTime))
}

pub fn is_taskbar_light() -> bool {
    let mut v = 0u32;
    read_value(
        THEME,
        w!("SystemUsesLightTheme"),
        RRF_RT_REG_DWORD,
        Some(&mut v),
    ) && v == 1
}

pub fn has_startup_entry(name: &str) -> bool {
    let mut n: Vec<u16> = name.encode_utf16().collect();
    n.push(0);
    read_value(RUN, PCWSTR(n.as_ptr()), RRF_RT_ANY, None)
}

pub fn open_notification_page() -> bool {
    let r = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            w!("ms-settings:notifications"),
            None,
            None,
            SW_SHOWNORMAL,
        )
    };
    r.0 as usize > LAUNCHED
}

fn write_text(key: &HSTRING, name: PCWSTR, text: &str) -> windows::core::Result<()> {
    let mut l: Vec<u16> = text.encode_utf16().collect();
    l.push(0);
    let n = size_of_val(l.as_slice()) as u32;
    let p = Some(l.as_ptr().cast());
    unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, key, name, REG_SZ.0, p, n) }.ok()
}

fn read_value(key: PCWSTR, name: PCWSTR, kind: REG_ROUTINE_FLAGS, out: Option<&mut u32>) -> bool {
    let mut n = size_of::<u32>() as u32;
    let (p, size) = match out {
        Some(v) => (Some(std::ptr::from_mut(v).cast()), Some(&raw mut n)),
        None => (None, None),
    };
    let r = unsafe { RegGetValueW(HKEY_CURRENT_USER, key, name, kind, None, p, size) };
    r == ERROR_SUCCESS
}
