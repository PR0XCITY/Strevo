CREATE TABLE weight (date TEXT PRIMARY KEY, kg REAL NOT NULL, updated TEXT NOT NULL, device TEXT NOT NULL, deleted INTEGER NOT NULL) STRICT;
CREATE TABLE exercise (id TEXT PRIMARY KEY, name TEXT NOT NULL, position INTEGER NOT NULL, updated TEXT NOT NULL, device TEXT NOT NULL, deleted INTEGER NOT NULL) STRICT;
CREATE TABLE gym_set (id TEXT PRIMARY KEY, date TEXT NOT NULL, exercise_id TEXT NOT NULL, position INTEGER NOT NULL, kg REAL NOT NULL, reps INTEGER NOT NULL, updated TEXT NOT NULL, device TEXT NOT NULL, deleted INTEGER NOT NULL) STRICT;
CREATE INDEX gym_set_day ON gym_set (exercise_id, date);
ALTER TABLE workout_plan ADD COLUMN exercises TEXT NOT NULL DEFAULT '[]';
UPDATE change SET json = json_set(json, '$.exercises', '[]') WHERE table_name = 'workout_plan';
