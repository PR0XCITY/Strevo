mod common;
mod kinds;
mod plain;
mod share;
mod suggest;
mod update;
mod view;
mod words;

pub use common::common_foods;
pub use kinds::*;
pub use share::{food_format, share_text, SHARE_DAYS};
pub use suggest::{suggest_meals, Idea, Question};
pub(crate) use update::{meal_with, note_food, note_log, note_meal, setting};
pub use update::{
    plan_update, read_food_file, ChangeKind, ChangeLine, FoodFile, Part, Put, Row, Update,
    MOST_FILE_BYTES,
};
pub use view::{food_view, judge_meal, report_food, FoodReport, FoodView, FoundView, MealVerdict};

pub const FOOD_ON: &str = "food_on";
pub const TARGETS: &str = "food_targets";
pub const RULES: &str = "food_rules";
pub const HOME_UNTIL: &str = "food_home_until";
pub const NOTE: &str = "food_note";
pub const FOOD_LOG: &str = "food_log";
pub const FOOD_MEALS: &str = "food_meals";
