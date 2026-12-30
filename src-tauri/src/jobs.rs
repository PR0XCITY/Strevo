#[cfg(windows)]
use serde::Serialize;
#[cfg(windows)]
use tauri::Rect;

#[cfg(windows)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Ask {
    Add,
    Today,
    Focus { task: String },
}

#[cfg(windows)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    Start,
    Later,
    Today,
    Open,
}

#[derive(Clone, Debug)]
pub enum Job {
    Look,
    #[cfg(target_os = "android")]
    Sync,
    #[cfg(windows)]
    Open(Option<Ask>),
    #[cfg(windows)]
    Panel(Rect),
    #[cfg(windows)]
    Answer(Answer),
    #[cfg(windows)]
    Pause,
}
