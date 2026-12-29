use serde::Serialize;
use tauri::Rect;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Ask {
    Add,
    Today,
    Focus { task: String },
}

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
    Open(Option<Ask>),
    Panel(Rect),
    Answer(Answer),
    Pause,
}
