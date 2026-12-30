use super::{
    check, plain, Calendar, Class, DayOff, Exam, LabExams, Profile, Rewards, RunsAs, Semester,
    Settings, MAX_BYTES, SCHEMA,
};
use crate::{Day, Error, Result, Weekday};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

const FORMAT: &str = "strevo-class-pack";
const VERSION: u32 = 1;
const PARTS: [&str; 7] = [
    "format",
    "version",
    "semester",
    "timetable",
    "calendar",
    "exams",
    "labExams",
];

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ClassPack {
    format: String,
    version: u32,
    semester: PackSemester,
    timetable: BTreeMap<Weekday, Vec<Class>>,
    #[serde(default)]
    calendar: PackCalendar,
    #[serde(default)]
    exams: Vec<Exam>,
    #[serde(default)]
    lab_exams: Option<LabExams>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct PackSemester {
    name: String,
    first_class_day: Day,
    last_class_day: Day,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct PackCalendar {
    #[serde(default)]
    off: Vec<DayOff>,
    #[serde(default)]
    runs_as: Vec<RunsAs>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Section {
    pub title: String,
    pub lines: Vec<Line>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Line {
    pub when: String,
    pub what: String,
}

pub fn pack_of(p: &Profile) -> ClassPack {
    ClassPack {
        format: FORMAT.into(),
        version: VERSION,
        semester: PackSemester {
            name: p.semester.name.clone(),
            first_class_day: p.semester.first_class_day,
            last_class_day: p.semester.last_class_day,
        },
        timetable: p.timetable.clone(),
        calendar: PackCalendar {
            off: p.calendar.off.clone(),
            runs_as: p.calendar.runs_as.clone(),
        },
        exams: p.exams.clone(),
        lab_exams: p.lab_exams.clone(),
    }
}

impl From<ClassPack> for Profile {
    fn from(k: ClassPack) -> Profile {
        Profile {
            schema: SCHEMA,
            name: String::new(),
            year: None,
            semester: Semester {
                name: k.semester.name,
                first_class_day: k.semester.first_class_day,
                last_class_day: k.semester.last_class_day,
                before_start: None,
                after_end: None,
            },
            timetable: k.timetable,
            calendar: Calendar {
                off: k.calendar.off,
                runs_as: k.calendar.runs_as,
                notes: Vec::new(),
            },
            exams: k.exams,
            lab_exams: k.lab_exams,
            habits: Vec::new(),
            workout: None,
            goals: Vec::new(),
            marks: Vec::new(),
            enjoy: Vec::new(),
            rewards: Rewards::default(),
            ideas_until: None,
            ideas: Vec::new(),
            settings: Settings::default(),
        }
    }
}

pub fn read_pack(b: &[u8]) -> Result<Option<ClassPack>> {
    if b.len() >= MAX_BYTES {
        return Ok(None);
    }
    let Ok(v) = serde_json::from_slice::<Value>(b) else {
        return Ok(None);
    };
    if v.get("format").and_then(Value::as_str) != Some(FORMAT) {
        return Ok(None);
    }
    if v.get("version").and_then(Value::as_u64) > Some(u64::from(VERSION)) {
        return Err(Error::Newer);
    }
    for k in v.as_object().into_iter().flat_map(serde_json::Map::keys) {
        if !PARTS.contains(&k.as_str()) {
            return Err(Error::Profile(format!(
                "This class pack also holds \"{k}\". A pack may only hold classes, holidays and exams."
            )));
        }
    }
    let k: ClassPack = match serde_path_to_error::deserialize(&v) {
        Ok(k) => k,
        Err(e) => {
            let at = e.path().to_string();
            return Err(Error::Profile(plain::explain(&at, &e.inner().to_string())));
        }
    };
    match check::find_first_problem(&k.clone().into(), &v) {
        Some(m) => Err(Error::Profile(m)),
        None => Ok(Some(k)),
    }
}

fn dated(d: Day) -> String {
    d.label()
}

pub fn describe(k: &ClassPack) -> Vec<Section> {
    let mut r = describe_dates(k);
    let rest = r.split_off(1);
    r.extend(describe_week(k));
    r.extend(rest);
    r
}

fn describe_week(k: &ClassPack) -> Vec<Section> {
    let mut r = Vec::new();
    for (w, l) in &k.timetable {
        let mut lines = Vec::new();
        for c in l {
            lines.push(Line {
                when: format!("{} to {}", c.start, c.end),
                what: joined(&c.course, &c.room),
            });
        }
        r.push(Section {
            title: w.long_name().into(),
            lines,
        });
    }
    r.retain(has_lines);
    r
}

fn describe_run(a: Day, b: Day) -> String {
    let y = if a.year() == b.year() {
        String::new()
    } else {
        format!(" {}", a.year())
    };
    format!("{}{y} to {} {}", a.long_label(), b.long_label(), b.year())
}

pub fn describe_dates(k: &ClassPack) -> Vec<Section> {
    let s = &k.semester;
    let mut r = vec![Section {
        title: s.name.clone(),
        lines: vec![Line {
            when: "Classes run".into(),
            what: describe_run(s.first_class_day, s.last_class_day),
        }],
    }];
    let mut off = Vec::new();
    for x in &k.calendar.off {
        off.push(Line {
            when: dated(x.date),
            what: x.name.clone(),
        });
    }
    r.push(Section {
        title: "Days off".into(),
        lines: off,
    });
    let mut runs = Vec::new();
    for x in &k.calendar.runs_as {
        runs.push(Line {
            when: dated(x.date),
            what: format!("{} timetable", x.day.long_name()),
        });
    }
    r.push(Section {
        title: "Days that follow another day".into(),
        lines: runs,
    });
    for x in &k.exams {
        let mut lines = Vec::new();
        for q in &x.papers {
            let n = match &q.course {
                Some(c) if q.has_paper => c.as_str(),
                Some(c) => &format!("{c}, no paper"),
                None => "No paper",
            };
            let slot = if q.slot.is_empty() {
                String::new()
            } else {
                format!("slot {}", q.slot)
            };
            lines.push(Line {
                when: dated(q.date),
                what: joined(n, &slot),
            });
        }
        r.push(Section {
            title: x.name.clone(),
            lines,
        });
    }
    if let Some(l) = &k.lab_exams {
        let mut lines = Vec::new();
        for x in &l.days {
            lines.push(Line {
                when: dated(x.date),
                what: x.course.clone(),
            });
        }
        r.push(Section {
            title: l.label.clone(),
            lines,
        });
    }
    r.retain(has_lines);
    r
}

fn has_lines(s: &Section) -> bool {
    !s.lines.is_empty()
}

fn joined(a: &str, b: &str) -> String {
    if b.is_empty() {
        a.into()
    } else {
        format!("{a}, {b}")
    }
}
