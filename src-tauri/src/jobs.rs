use serde::{Deserialize, Serialize};
use tauri::Rect;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Ask {
    Add,
    Focus { task: String },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Answer {
    Start,
    Later,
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
