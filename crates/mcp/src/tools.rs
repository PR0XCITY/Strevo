use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::Path;
use strevo_core::claude::{report_today, report_week, report_workouts, MOST_SESSIONS};
use strevo_core::inbox::{
    new_find, Found, IDEA, KINDS, LEAST_HOURS, MOST_DETAIL, MOST_HOURS, MOST_LINK, MOST_TITLE,
};
use strevo_core::store::{
    Kept, PlannedExercise, Store, WorkoutPlan, CLAUDE, MOST_EXERCISES, MOST_EXERCISE_NAME, MOST_KG,
    MOST_REPS, MOST_SETS,
};
use strevo_core::{today, Day, Error, Moment, Weekday};

const OFF: &str = "Turned off in Strevo";
const MOST_SESSION_TEXT: usize = 200;

pub enum Answer {
    Text(String),
    Refused(String),
    Unknown,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Nothing {}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Week {
    sessions: Vec<Session>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Session {
    weekday: Weekday,
    name: String,
    #[serde(default)]
    detail: String,
    #[serde(default)]
    exercises: Vec<PlannedExercise>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NewDeadline {
    kind: String,
    title: String,
    #[serde(default)]
    detail: String,
    link: Option<String>,
    due: Option<Day>,
    hours: Option<f64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NewIdea {
    title: String,
    #[serde(default)]
    detail: String,
}

type Tried<T> = Result<T, String>;
type Tool = fn(&mut Store, Value) -> Tried<String>;

pub fn run_tool(data: &Path, name: &str, a: Value) -> Answer {
    let f: Tool = match name {
        "get_today" => get_today,
        "get_week" => get_week,
        "get_workouts" => get_workouts,
        "propose_workout_week" => propose_workout_week,
        "propose_deadline" => propose_deadline,
        "propose_idea" => propose_idea,
        _ => return Answer::Unknown,
    };
    match open_and_run(data, f, a) {
        Ok(s) => Answer::Text(s),
        Err(s) => Answer::Refused(s),
    }
}

fn open_and_run(data: &Path, f: Tool, a: Value) -> Tried<String> {
    f(&mut open_store(data)?, a)
}

fn open_store(p: &Path) -> Tried<Store> {
    if !p.is_file() {
        return Err("Open Strevo once first.".into());
    }
    let s = Store::open_existing(p).map_err(say)?;
    if !s.is_claude_on().map_err(say)? {
        return Err(OFF.into());
    }
    Ok(s)
}

fn say(e: Error) -> String {
    eprintln!("{e:?}");
    e.to_string()
}

fn read<T: DeserializeOwned>(a: Value) -> Tried<T> {
    match serde_json::from_value(a) {
        Ok(x) => Ok(x),
        Err(e) => Err(format!("Those arguments do not fit this tool: {e}.")),
    }
}

fn write(v: &impl Serialize) -> Tried<String> {
    match serde_json::to_string(v) {
        Ok(s) => Ok(s),
        Err(e) => Err(say(e.into())),
    }
}

fn get_today(s: &mut Store, a: Value) -> Tried<String> {
    read::<Nothing>(a)?;
    write(&report_today(s, today(), Moment::now()).map_err(say)?)
}

fn get_week(s: &mut Store, a: Value) -> Tried<String> {
    read::<Nothing>(a)?;
    write(&report_week(s, today(), Moment::now()).map_err(say)?)
}

fn get_workouts(s: &mut Store, a: Value) -> Tried<String> {
    read::<Nothing>(a)?;
    write(&report_workouts(s, today(), Moment::now()).map_err(say)?)
}

fn propose_workout_week(s: &mut Store, a: Value) -> Tried<String> {
    let w: Week = read(a)?;
    let mut l = Vec::new();
    for mut x in w.sessions {
        for e in &mut x.exercises {
            e.name = e.name.trim().into();
        }
        l.push(WorkoutPlan {
            weekday: x.weekday,
            name: x.name.trim().into(),
            detail: x.detail.trim().into(),
            exercises: x.exercises,
        });
    }
    s.propose_week(&l).map_err(say)?;
    Ok("Saved as a suggestion. Nothing changed yet. The user can accept it in Strevo, under Workout.".into())
}

fn propose_deadline(s: &mut Store, a: Value) -> Tried<String> {
    let x: NewDeadline = read(a)?;
    if x.kind == IDEA {
        return Err("Use propose_idea for ideas.".into());
    }
    keep(
        s,
        Found {
            kind: x.kind,
            title: x.title,
            detail: x.detail,
            link: x.link,
            due: x.due,
            hours: x.hours,
            source: CLAUDE.into(),
        },
    )
}

fn propose_idea(s: &mut Store, a: Value) -> Tried<String> {
    let x: NewIdea = read(a)?;
    keep(
        s,
        Found {
            kind: IDEA.into(),
            title: x.title,
            detail: x.detail,
            link: None,
            due: None,
            hours: None,
            source: CLAUDE.into(),
        },
    )
}

fn keep(s: &mut Store, f: Found) -> Tried<String> {
    let f = new_find(f).map_err(say)?;
    let t = match s.propose_find(today(), &f).map_err(say)? {
        Kept::New => {
            "Saved in the inbox. Nothing changed in the plan. The user can add it in Strevo."
        }
        Kept::Waiting => "That one is already waiting in the inbox.",
        Kept::Added => "The user already added that one.",
        Kept::Hidden => "The user said that one is not for them.",
    };
    Ok(t.into())
}

pub fn list_tools() -> Value {
    json!([
        describe(
            "get_today",
            "What is left today",
            "Read today's plan in Strevo: what is poured, what is left and what is still due.",
            json!({ "type": "object", "additionalProperties": false }),
            true,
        ),
        describe(
            "get_week",
            "This week",
            "Read the seven days of this week in Strevo, with the workout and what was done on each.",
            json!({ "type": "object", "additionalProperties": false }),
            true,
        ),
        describe(
            "get_workouts",
            "Workout plan and logs",
            "Read the weekly workout plan, the last 8 weeks of workout logs, body weight in kg and gym sets, the user's exercise list, and whether weights are locked. Read this before proposing a week.",
            json!({ "type": "object", "additionalProperties": false }),
            true,
        ),
        describe(
            "propose_workout_week",
            "Suggest a workout week",
            "Leave a suggested workout week for the user to accept or turn down in Strevo. Weekdays you leave out stay as they are. Use the name Rest for a rest day. A day can list exercises with a weight, sets and reps. While weights are locked, a week with any lifting or any exercises in it is refused.",
            json!({
                "type": "object",
                "additionalProperties": false,
                "required": ["sessions"],
                "properties": { "sessions": {
                    "type": "array",
                    "minItems": 1,
                    "maxItems": MOST_SESSIONS,
                    "items": {
                        "type": "object",
                        "additionalProperties": false,
                        "required": ["weekday", "name"],
                        "properties": {
                            "weekday": { "type": "string", "enum": Weekday::ALL },
                            "name": { "type": "string", "maxLength": MOST_SESSION_TEXT, "description": "Short, such as Easy run" },
                            "detail": { "type": "string", "maxLength": MOST_SESSION_TEXT, "description": "Short, such as 2 km" },
                            "exercises": {
                                "type": "array",
                                "maxItems": MOST_EXERCISES,
                                "description": "Only while weights are unlocked. Use the names from the user's own list where they fit.",
                                "items": {
                                    "type": "object",
                                    "additionalProperties": false,
                                    "required": ["name"],
                                    "properties": {
                                        "name": { "type": "string", "maxLength": MOST_EXERCISE_NAME },
                                        "kg": { "type": "number", "minimum": 0, "maximum": MOST_KG },
                                        "sets": { "type": "integer", "minimum": 1, "maximum": MOST_SETS },
                                        "reps": { "type": "integer", "minimum": 1, "maximum": MOST_REPS },
                                    },
                                },
                            },
                        },
                    },
                } },
            }),
            false,
        ),
        describe(
            "propose_deadline",
            "Suggest a deadline",
            "Leave something with a date in the user's Strevo inbox, such as an application or a mail to answer. It enters the plan only if the user adds it.",
            json!({
                "type": "object",
                "additionalProperties": false,
                "required": ["kind", "title"],
                "properties": {
                    "kind": { "type": "string", "enum": KINDS },
                    "title": { "type": "string", "maxLength": MOST_TITLE },
                    "detail": { "type": "string", "maxLength": MOST_DETAIL },
                    "link": { "type": "string", "maxLength": MOST_LINK, "description": "A plain https address" },
                    "due": { "type": "string", "format": "date", "description": "YYYY-MM-DD, today to one year ahead" },
                    "hours": { "type": "number", "minimum": LEAST_HOURS, "maximum": MOST_HOURS, "description": "How long it will take" },
                },
            }),
            false,
        ),
        describe(
            "propose_idea",
            "Suggest an idea",
            "Leave an idea without a date in the user's Strevo inbox. The user can park it for later or turn it down.",
            json!({
                "type": "object",
                "additionalProperties": false,
                "required": ["title"],
                "properties": {
                    "title": { "type": "string", "maxLength": MOST_TITLE },
                    "detail": { "type": "string", "maxLength": MOST_DETAIL },
                },
            }),
            false,
        ),
    ])
}

fn describe(name: &str, title: &str, about: &str, input: Value, reads: bool) -> Value {
    json!({
        "name": name,
        "title": title,
        "description": about,
        "inputSchema": input,
        "annotations": {
            "title": title,
            "readOnlyHint": reads,
            "destructiveHint": false,
            "openWorldHint": false,
        },
    })
}
