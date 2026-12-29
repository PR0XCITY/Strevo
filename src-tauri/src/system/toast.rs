use super::{read_value, write_text};
use crate::jobs::{Answer, Job};
use crate::state::Desk;
use std::ffi::c_void;
use tauri::path::BaseDirectory;
use tauri::{AppHandle, Manager};
use windows::core::{w, Interface, Ref, Result, BOOL, GUID, HSTRING, PCWSTR};
use windows::Data::Xml::Dom::XmlDocument;
use windows::Win32::Foundation::CLASS_E_NOAGGREGATION;
use windows::Win32::System::Com::{
    CoInitializeEx, CoRegisterClassObject, IClassFactory, IClassFactory_Impl, CLSCTX_LOCAL_SERVER,
    COINIT_MULTITHREADED, REGCLS_MULTIPLEUSE,
};
use windows::Win32::System::Registry::RRF_RT_REG_DWORD;
use windows::Win32::UI::Notifications::{
    INotificationActivationCallback, INotificationActivationCallback_Impl,
    NOTIFICATION_USER_INPUT_DATA,
};
use windows::UI::Notifications::{
    NotificationSetting, ToastNotification, ToastNotificationManager, ToastNotifier,
};
use windows_core::{implement, IUnknown};

#[cfg(debug_assertions)]
const NAME: &str = "Strevo dev";
#[cfg(not(debug_assertions))]
const NAME: &str = "Strevo";

#[cfg(debug_assertions)]
const CLICKED: GUID = GUID::from_u128(0x4b1f2a86_93d7_4c0e_8a55_6e0d7c1b92f3);
#[cfg(not(debug_assertions))]
const CLICKED: GUID = GUID::from_u128(0xc2e95d10_7f34_4e6b_b1a8_35d90f4c6e27);

const APPS: &str = "Software\\Classes\\AppUserModelId";
const ALL_APPS: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\PushNotifications");
const LONG_PATH: &str = r"\\?\";
const GROUP: &str = "strevo";

const WORK: &str = r#"<toast duration="long" launch="today"><visual><binding template="ToastGeneric"><text/><text/></binding></visual><actions><action content="Start" arguments="start"/><action content="In 30 min" arguments="later"/></actions><audio src="ms-winsoundevent:Notification.Default"/></toast>"#;
const TIME: &str = r#"<toast duration="long" launch="open"><visual><binding template="ToastGeneric"><text/><text/></binding></visual><actions><action content="Open Strevo" arguments="open"/></actions><audio src="ms-winsoundevent:Notification.Default"/></toast>"#;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Work,
    Time,
}

impl Kind {
    fn tag(self) -> HSTRING {
        HSTRING::from(match self {
            Kind::Work => "work",
            Kind::Time => "time",
        })
    }

    fn layout(self) -> &'static str {
        match self {
            Kind::Work => WORK,
            Kind::Time => TIME,
        }
    }
}

#[implement(INotificationActivationCallback)]
struct Click(AppHandle);

impl INotificationActivationCallback_Impl for Click_Impl {
    fn Activate(
        &self,
        _app: &PCWSTR,
        picked: &PCWSTR,
        _typed: *const NOTIFICATION_USER_INPUT_DATA,
        _count: u32,
    ) -> Result<()> {
        if picked.is_null() {
            return Ok(());
        }
        let s = unsafe { picked.to_string() }.unwrap_or_default();
        if let Some(x) = read_answer(&s) {
            self.0.state::<Desk>().tell(Job::Answer(x));
        }
        Ok(())
    }
}

#[implement(IClassFactory)]
struct Clicks(AppHandle);

impl IClassFactory_Impl for Clicks_Impl {
    fn CreateInstance(
        &self,
        outer: Ref<IUnknown>,
        id: *const GUID,
        out: *mut *mut c_void,
    ) -> Result<()> {
        if !outer.is_null() {
            return Err(CLASS_E_NOAGGREGATION.into());
        }
        let c: IUnknown = Click(self.0.clone()).into();
        unsafe { c.query(id, out).ok() }
    }

    fn LockServer(&self, _lock: BOOL) -> Result<()> {
        Ok(())
    }
}

fn read_answer(s: &str) -> Option<Answer> {
    match s {
        "start" => Some(Answer::Start),
        "later" => Some(Answer::Later),
        "today" => Some(Answer::Today),
        "open" => Some(Answer::Open),
        _ => None,
    }
}

pub fn register(a: &AppHandle) -> Result<()> {
    let k = HSTRING::from(format!("{APPS}\\{}", app_id(a)));
    write_text(&k, w!("DisplayName"), NAME)?;
    write_text(&k, w!("CustomActivator"), &format!("{{{CLICKED:?}}}"))?;
    if let Ok(p) = a.path().resolve("icon.png", BaseDirectory::Resource) {
        let s = p.to_string_lossy();
        write_text(&k, w!("IconUri"), s.strip_prefix(LONG_PATH).unwrap_or(&s))?;
    }
    let f: IClassFactory = Clicks(a.clone()).into();
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;
        CoRegisterClassObject(&CLICKED, &f, CLSCTX_LOCAL_SERVER, REGCLS_MULTIPLEUSE)?;
    }
    clear(a)
}

pub fn show(a: &AppHandle, k: Kind, title: &str, text: &str) -> Result<()> {
    let t = ToastNotification::CreateToastNotification(&fill_layout(k, title, text)?)?;
    t.SetTag(&k.tag())?;
    t.SetGroup(&GROUP.into())?;
    find_notifier(a)?.Show(&t)
}

pub fn hide(a: &AppHandle, k: Kind) -> Result<()> {
    ToastNotificationManager::History()?.RemoveGroupedTagWithId(&k.tag(), &GROUP.into(), &app_id(a))
}

pub fn clear(a: &AppHandle) -> Result<()> {
    ToastNotificationManager::History()?.ClearWithId(&app_id(a))
}

pub fn is_off(a: &AppHandle) -> bool {
    if let Ok(n) = find_notifier(a) {
        if let Ok(s) = n.Setting() {
            return s != NotificationSetting::Enabled;
        }
    }
    let mut v = 1;
    read_value(ALL_APPS, w!("ToastEnabled"), RRF_RT_REG_DWORD, Some(&mut v)) && v == 0
}

fn find_notifier(a: &AppHandle) -> Result<ToastNotifier> {
    ToastNotificationManager::CreateToastNotifierWithId(&app_id(a))
}

fn app_id(a: &AppHandle) -> HSTRING {
    let s = &a.config().identifier;
    if cfg!(debug_assertions) {
        return format!("{s}.dev").into();
    }
    s.into()
}

fn fill_layout(k: Kind, title: &str, text: &str) -> Result<XmlDocument> {
    let x = XmlDocument::new()?;
    x.LoadXml(&k.layout().into())?;
    let l = x.GetElementsByTagName(&"text".into())?;
    for (i, s) in [title, text].into_iter().enumerate() {
        let n = x.CreateTextNode(&s.replace(char::is_control, " ").into())?;
        l.Item(i as u32)?.AppendChild(&n)?;
    }
    Ok(x)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_text_and_never_markup() {
        let s = "A & <b>\"quiz\"</b>\u{0}\n";
        for k in [Kind::Work, Kind::Time] {
            let x = fill_layout(k, s, "Ready?").unwrap();
            let l = x.GetElementsByTagName(&"text".into()).unwrap();
            assert_eq!(
                l.Item(0).unwrap().InnerText().unwrap(),
                "A & <b>\"quiz\"</b>  "
            );
            assert_eq!(l.Item(1).unwrap().InnerText().unwrap(), "Ready?");
            assert_eq!(x.GetElementsByTagName(&"b".into()).unwrap().Length(), Ok(0));
            XmlDocument::new()
                .unwrap()
                .LoadXml(&x.GetXml().unwrap())
                .unwrap();
        }
    }

    #[test]
    fn every_click_has_an_answer() {
        for k in [Kind::Work, Kind::Time] {
            let x = fill_layout(k, "", "").unwrap();
            let r = x.DocumentElement().unwrap();
            let s = r.GetAttribute(&"launch".into()).unwrap();
            assert!(read_answer(&s.to_string()).is_some());
            let l = x.GetElementsByTagName(&"action".into()).unwrap();
            for i in 0..l.Length().unwrap() {
                let b = l.Item(i).unwrap().Attributes().unwrap();
                let s = b.GetNamedItem(&"arguments".into()).unwrap().InnerText();
                assert!(read_answer(&s.unwrap().to_string()).is_some());
            }
        }
        assert_eq!(read_answer("start "), None);
    }
}
