use serde_json::{Map, Value};

const SHAPE: &str = include_str!("../../../../docs/profile.schema.json");
const PARTS: [&str; 6] = [
    "schema",
    "semester",
    "timetable",
    "calendar",
    "exams",
    "labExams",
];
const KINDS: [&str; 5] = ["name", "text", "date", "time", "class"];
const EXAMPLE: &str = r#"{
  "schema": 1,
  "semester": { "name": "Autumn", "firstClassDay": "2030-09-02", "lastClassDay": "2030-12-13" },
  "timetable": {
    "mon": [{ "start": "09:00", "end": "10:00", "course": "Maths", "room": "101" }],
    "tue": []
  },
  "calendar": {
    "off": [{ "date": "2030-09-18", "name": "Founders Day", "kind": "holiday" }],
    "runsAs": [{ "date": "2030-09-21", "day": "wed" }]
  },
  "exams": [{ "name": "Midterm", "papers": [{ "date": "2030-10-15", "course": "Maths", "hasPaper": true }] }],
  "labExams": { "label": "Lab exam", "days": [{ "date": "2030-12-10", "course": "Physics lab" }] }
}"#;

pub fn timetable_prompt() -> String {
    format!(
        "I am adding photos of my timetable and my exam calendar. Turn them into one JSON file for an app called Strevo.

Rules:
1. Read every class, holiday and exam from the photos. Never guess. If something is unreadable or missing, such as the first and last class day, ask me before you write the file.
2. Dates are YYYY-MM-DD and times are HH:MM in 24 hours, such as 09:00 or 14:30.
3. The timetable has only mon, tue, wed, thu and fri. List classes in time order, and they must not overlap. Join classes that run back to back only if they are the same course in the same room.
4. In calendar, off lists the days without classes. Use kind holiday, or event for a college event. runsAs lists dates that follow another weekday's classes.
5. List the papers of each exam by date, one paper a day. Add slot only if my calendar uses slots, such as A or B. If a date is in the exam but I have no paper on it, set hasPaper to false and leave course out.
6. Leave out labExams, exams or calendar if I have none.
7. Use only the fields below. Add nothing else, no comments and no personal details.
8. Give me the result as a file named strevo-timetable.json that I can download. If you cannot make files, give only the JSON.

An example, with made up data:
{EXAMPLE}

The exact shape, as a JSON Schema:
{}",
        shape_of_timetable()
    )
}

fn shape_of_timetable() -> Value {
    let v: Value = serde_json::from_str(SHAPE).unwrap_or_default();
    let mut r = Map::new();
    for k in ["type", "additionalProperties", "required"] {
        r.insert(k.into(), v[k].clone());
    }
    r.insert("properties".into(), picked(&v["properties"], &PARTS));
    r.insert("$defs".into(), picked(&v["$defs"], &KINDS));
    Value::Object(r)
}

fn picked(v: &Value, l: &[&str]) -> Value {
    let mut r = Map::new();
    for k in l {
        r.insert((*k).into(), v[*k].clone());
    }
    Value::Object(r)
}
