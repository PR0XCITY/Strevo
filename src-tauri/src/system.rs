use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::System::Registry::{
    RegGetValueW, HKEY_CURRENT_USER, REG_ROUTINE_FLAGS, RRF_RT_ANY, RRF_RT_REG_DWORD,
};
use windows::Win32::System::SystemInformation::GetTickCount;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
use windows::Win32::UI::Shell::{
    SHQueryUserNotificationState, QUNS_BUSY, QUNS_NOT_PRESENT, QUNS_PRESENTATION_MODE,
    QUNS_RUNNING_D3D_FULL_SCREEN,
};

const THEME: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize");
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

fn read_value(key: PCWSTR, name: PCWSTR, kind: REG_ROUTINE_FLAGS, out: Option<&mut u32>) -> bool {
    let mut n = size_of::<u32>() as u32;
    let (p, size) = match out {
        Some(v) => (Some(std::ptr::from_mut(v).cast()), Some(&raw mut n)),
        None => (None, None),
    };
    let r = unsafe { RegGetValueW(HKEY_CURRENT_USER, key, name, kind, None, p, size) };
    r == ERROR_SUCCESS
}
