# Strevo product spec

## Why it exists
The user forgets things and pushes them to tomorrow. Strevo shows a short list for today, says what leaving it costs, and makes the reward wait for the work. It must feel calm, quick and never like punishment.

## Principles
- Today first. The next thing to do is one button.
- Honest, short sentences. No guilt, no exclamation marks, no emoji.
- The app plans, the user decides. It never hides or deletes something without saying so.
- No clock times on tasks. Class times are shown, because classes have times.
- Works offline, always.

## Two versions, one app
With a profile imported it knows classes, holidays, exams and personal habits. Without one it is the public version: setup asks what the user enjoys, what they get, which habits they want and which days are busy. The code has no special build for the owner.

## Features
**Setup.** What do you enjoy, what do you get for it, then either habits and week (public) or a check of the imported timetable. A file without habits asks for them too. Everything is editable later.

**Made for you.** Offered next to the normal setup and under Settings. A copy button gives a request that any AI chat can follow with photos of a timetable and an exam calendar. The file it returns goes through the normal check and preview. The screen says that the photos go to the AI the user picks, not to Strevo. A wrong file names its first problem in plain words, with a Copy the problem button.

**Kind of day (no timetable).** Each day is Busy, Free or Light. Today and later days can be changed on Today and Week. What is poured already stays.

**Class pack.** A file with only the timetable, holidays and exams (`format: strevo-class-pack`, version 1). Any other field is refused by name. Everything inside is shown before it is saved. Importing one changes only the timetable, holidays and exams.

**Adding and removing a timetable.** Settings adds one to the public version and removes one again. Both keep every log, reward and goal, and a day that is full stays full. Removing asks for habits, busy days and the free hour, makes a backup first and can be undone.

**Today.** Headline, task list, bottle, next button, classes or kind of day, Still due, cost of leaving the next thing, 365 day strip, goals. Exam days show the paper and a "No paper for this one" button.

Every task row has a small menu, on the dots or a right click. "Not today" hides it for that date, with Undo and Bring back. "Edit" changes name, detail, ml and minutes from today on. "Remove from my plan" asks once, then stops it from today on, and a series says how many parts are left and when it is due. Past days and logs never change. Skipped and removed tasks are not missed and not in the look back. Rules are in PLANNER.md.

**Your habits (Settings).** Each habit and repeating task can be on or off and edited. Removed ones are listed with Bring back. Importing the profile again keeps all of this.

**Timetable.** Week view with each class. Tap a class to cancel it, Holiday to clear a day, "This day runs as" to follow another weekday, on any date. New tasks fill freed time and are tagged New. Semester view shows classes, papers and lab exams.

**+ Add.** Deadline, Task, Goal, Reward, Idea.

**Deadlines.** See PLANNER.md. One reminder a day until done.

**Focus.** The user picks the length. LeetCode: Easy 20, Medium 40, Hard 60. Others: 15, 25, 45, 60. Adjustable by 5 minutes, 5 to 180. The last level is remembered. The bottle fills with time. "Stop, count it as half" unlocks at half the chosen time, "Solved it" or "Finished it" is always there. Leaving early changes nothing. The end is a stored time, so sleep, a hidden window or a restart cannot shift it. A focus counts for the day it started on, and is forgotten 12 hours after its end.

**Shelf.** Three bottles: after a full day, after 5 full days in a week, after 20 full days in a month. Each bottle holds a list of wishes and fills for the picked one, which shows on the Shelf and on Today. Tap a bottle to see its list, add, edit, delete, reorder and pick.
- A wish has a name, a bottle, every time or just once, and an optional timer. Day wishes can be anywhere, away from home or at home, and each place has its own pick.
- The first wish in a list is picked by itself. The pick can change until the bottle is full, then the picked wish is fixed until the bottle is opened. A bottle filled on an earlier day keeps the pick of that day.
- One full bottle opens one wish. "Every time" stays in the list. "Just once" moves to Enjoyed with its date and the next wish in the list is picked.
- An empty list shows "Add something worth filling this for". The plan and the filling go on as usual, only opening waits for a wish.
- Importing the profile again never changes wishes. It fills a bottle only when that bottle never had one.

A full bottle can be opened once. Home and away share the day bottle, so only one of them can be opened. A reward with minutes starts a countdown and says when time is up. The minutes come from the profile, or from the name, like "Reels, 30 minutes".

**Workout.** Seven day plan, log with one tap. Weights stay locked until the user unlocks them, after a confirm that says the doctor should have cleared it. Nothing else, Claude included, can unlock them.
- **Weight.** One entry a day in kg, one decimal, 20 to 400, for any day up to today. It can be edited and deleted. Two entries draw a line, with the goal line from `target` in the profile when its unit is kg. The goal line runs from the first entry day and the starting weight to the target date, then stays flat. The pace uses the last 8 weeks and needs 7 days. Weight is private: never in logs, notifications, error text or the tray panel.
- **Gym log.** The user's own exercise list, then sets of weight and reps per day. 0 kg means no weight. Logging shows the sets of the last day before. The list can be made ready while weights are locked, but no set can be added, changed or deleted until the user unlocks them. History stays readable. Removing an exercise keeps its sets, and adding the same name again brings them back.
- A day in the week can hold exercises with an optional weight, sets and reps. They come only from a suggestion the user accepted, and show in the gym log on that day while weights are open. Renaming the session drops them.

**Food.** For eating enough of the right things. It is not a calorie police. Off until switched on in Settings, and on by itself with a profile that has habits.
- Five meals a day: breakfast, lunch, snack, dinner, night. A meal is logged or not, never red. Any past day can be fixed. A log keeps a copy of the numbers, so editing a food never changes a past day.
- **Suggestions** are one pure function, `food/suggest.rs`. In this order: only meals for this slot and place, then drop what breaks an egg rule with what was already eaten, then rank by how far the meal plus the usual meals still open reach the protein and energy targets (in steps of 2 percent), then by fibre, then a meal of yesterday or a second fried food on one day goes last. A usual meal comes first in its own slot. All that fit are returned, three are shown at a time. A rule is never broken to fill the three.
- A usual meal has an id that starts with `usual-`. A food with the tag `egg` counts one yolk per 5 g of fat in a unit and at least one. With `lean` as well it counts as a white. `fried` marks a fried food.
- **Place.** Home until the date in `homeUntil`, or while the At home switch is on. Home has its own targets.
- **Targets** come from the user or their file, Strevo works none out. A daily target or a lowest amount under 1500 kcal cannot be saved.
- After dinner, if the day would end under `least` with the usual night meal counted, one calm line offers the snack or night meal that closes the gap.
- **Words.** Never good, bad, cheat, burn, earned or over. Nothing special happens past a target. No deficit, no countdown of calories, no streak, no calories against steps. Food gives no ml.
- **Update with JSON**, on the Food tab and in Settings. Any part of the file can be given: `targets`, `rules`, `homeUntil`, `note`, `foods`, `meals`, `logs`. What is missing stays. A known id changes only the fields given, a new id adds, `"remove": true` removes, `null` clears a setting that may be empty. `logs` replaces one meal of one day, never in the future. Every change is shown as old and new first, then all of it is saved in one step, with undo. A mistake names its line. What the app gives out goes back in and changes nothing. The shape is `docs/food.schema.json`.
- Without a file it starts with a short list of common foods, all marked as estimates.
- Food is private like weight: never in logs, notifications or the tray panel.

**Missed.** What is open today and what leaving it does. Did half and Did it. Never miss twice. The week in small bottles.

**Sunday look back.** Full days, the most skipped thing, one question (what got in the way), one change for next week.

**Parked.** New ideas wait here until a date the user sets, so they do not eat the current plan.

**Inbox.** Finds from Claude or Duet. Nothing enters the plan until the user adds it. See CONNECTIONS.md.

**Start-up (Windows).** Starts with Windows in the tray with no window. First nudge 5, 10 or 15 minutes after login: "Hi {name}, we have work to do", the first task already picked, Start and In 30 min. If ignored, once more in the evening after the last class, then silent. Waits while something is full screen. No nudge after a full day. Pause until tomorrow in the tray menu.
- Coming back after 30 minutes away, sleep included, counts as a login. Working on past 03:00 does not.
- Evening is from 18:00 or the end of the last class, whichever is later, until 23:00, and at least 2 hours after the first nudge.
- The nudge is a real Windows notification with the Strevo name and icon. Start opens the first open task's focus screen, a click on the text opens Today.
- In 30 min brings the nudge back once and does not use up the evening one. Start, or a click on the text, makes the rest of the day silent.
- An unanswered nudge moves to the Windows notification panel and its buttons keep working there while Strevo runs. A new nudge replaces the old one. It is removed once the day is full, the day changes, nudges are paused or Strevo quits.
- It also waits while the Strevo window is in use, while a timer runs, for 2 minutes after another Strevo notification, and while nobody has touched the PC for 5 minutes.
- When notifications for Strevo are off in Windows, nudges wait and Settings says so, with a button to the Windows page.
- When a focus or reward timer ends and Strevo is not in front, the same kind of notification says so, with one button, Open Strevo. It is removed once the timer is dealt with.
- Closing the window keeps Strevo in the tray and frees the webview. Quit is in the tray menu.

**Phone.** Same data, own database, works alone. Syncs when both are on the same network. See SYNC.md.

**Phone reminders.** One a day at the time the user picked (Off, Morning, Afternoon, Evening), only if something is still empty. One more at 19:00 the evening before a deadline. Both are planned on the phone and need no network.

**Your data.** Export to one JSON file, import it, automatic daily backup of the database keeping the last 7. Delete everything asks once, offers to save a copy first, then removes the database, every backup, the log and the pairing keys, and starts setup again. A paired device keeps its own copy.

**Updates (Windows).** Settings shows the version and Check for updates. Nothing is checked unless it is pressed or the weekly check is switched on. A found version is installed only when the user presses Install, after a backup. The phone opens the download page instead.

**Count me.** Off by default. Asked once, after 7 days of use: "Can Strevo count you? Once a week it sends five facts, never your tasks." Yes and No have the same size, and closing means no. It is never asked again. A switch in Settings shows the exact message.
- Sent once a calendar week, one try: app version, system, the Monday of the install week, days used in the last 7, and yes or no for deadlines, focus, phone sync and class pack.
- Never sent: names, tasks, courses, goals, times, location, any id.
- A paired phone never asks and never sends, its PC does.
- A build without a counter address has no question, no switch and records nothing. Version 1.0.0 is such a build.

**Feedback.** Opens the GitHub issues page. Copy details shows the version and the last 40 log lines first, and only copies them.

**Licences.** Every bundled part with its licence text, made from the lock files by `npm run licences`.

## Out of scope
Attendance, college portal login, calendar sync, social features, accounts, cloud, AI calls from the app, a Focus mode that blocks other apps.

## Data model (SQLite)
All ids are UUIDv7 text. All rows that sync have `updated` (hybrid logical clock text), `device`, `deleted`.

| table | key columns |
|---|---|
| meta | key, value (schema version, device id, clock) |
| profile_doc | id, json, imported_at |
| day_override | date, runs_as (`off`, mon to fri) or kind (busy, free, light) |
| class_cancel | date, start, course |
| paper_override | date, has_paper |
| task_custom | id, name, ml, minutes, when, date |
| task_skip | date, task_id |
| task_change | task_key, since, state (on, off, removed), name, detail, ml, minutes |
| habit_state | habit_id, done_count, paused |
| deadline | id, name, type, start, due, minutes_needed, minutes_done, status |
| log | date, task_id, value (0, 0.5, 1), minutes, day_total, source (user, focus, leetcode), parts (series parts this log added) |
| focus_session | id, date, task_id, minutes, started, ends, result (full, half, left) |
| workout_plan | weekday, name, detail, exercises (list of name, kg, sets, reps) |
| workout_log | date, name, value, km, minutes, note |
| weight | date, kg |
| exercise | id (the name in small letters when it was added), name, position |
| gym_set | id, date, exercise_id, position, kg, reps |
| food | id, name, aka, unit, step, kcal, protein, fat, carb, fibre, tags, had |
| meal | id, name, slot, place (any, college, home), items (food, qty) |
| food_log | date, slot, items (a copy of each food with its numbers and qty) |
| wish | id, tier (day, week, month), name, place (any, away, home), timer_minutes, once, position, enjoyed (date) |
| wish_pick | slot (day, day_home, week, month), since, wish_id |
| reward | old rewards, only read to move them into `wish` |
| reward_claim | tier, period, claimed_at, name, ends (while its countdown runs), wish_id |
| goal | id, name, value, track, due |
| idea | id, name, detail, parked_at |
| find | id, kind, title, detail, source, link, due, hours, state (new, added, hidden) |
| proposal | id, kind (workout_week, food_log, food_meals), json, state (open, accepted, rejected) |
| review | week, why |
| setting | key, value |
| change | seq, hlc, device, table_name, row_id, json |
| peer | device_id, name, key_ref, last_seen_hlc |

Primary keys: `log` and `task_skip` are (date, task_id), `task_change` is (task_key, since) and the newest row up to a day holds for that day, `reward_claim` is (tier, period), `wish_pick` is (slot, since) and the newest row up to the end of the period holds, `food_log` is (date, slot), day tables use date. The food targets, rules, `homeUntil`, note and switch are rows in `setting` that sync. Settings such as nudge delay, start with Windows and paired devices stay on the device and never sync. Rows in `setting` carry a `local` flag for this.

## Profile file
`personal/seed.json` is the shape. Validate it fully before writing anything: known schema number, real dates, times in order, unique ids, text lengths, file under 1 MB. A bad file changes nothing and names the first problem. On import, ask how many parts of a series are already done, starting from the value in the file. Importing again replaces the profile, never the logs.
