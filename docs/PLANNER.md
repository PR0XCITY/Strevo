# Planner rules

Pure functions in `crates/core`. Input: profile, day overrides, cancelled classes, deadlines, logs, date. Output: day plan. These rules were checked against every row of the golden data, so follow them literally, then make the tests pass.

Exact sentences for headlines and "if you leave it" costs are in `personal/reference/logic.js` and `reference/logic.js`, functions `basePlan`, `head0`, `dlTask` and `verdict`. Generic wording goes in core. Wording that names something personal comes from the profile.

## 1. What a day is
In this order:
1. A date in `exams[].papers` is an exam date. No classes run. Note: `Midterm 1, slot B`, plus `, no paper` when `hasPaper` is false. `slot` is optional. Without one no text mentions a slot.
2. `autoDay(date)`: the `runsAs` weekday if listed; else its own weekday if Mon to Fri, inside the semester and not in `calendar.off`; else none.
3. A user override replaces it: `off` or any weekday Mon to Fri, on any date.
4. Live classes are that weekday's classes minus the ones cancelled for that date. Changing a day's override clears its cancelled classes.
5. A day with no live classes is free.

Notes: `Holiday` when the user turned off a class day; `Friday timetable` when it runs as another weekday (add `, lab final` if one falls there); `Lab final, Physics lab`; the holiday name; the before and after semester notes; otherwise `No classes`, or empty on a normal class day.

## 2. Tasks for a day, profile with a timetable
Each task has id, name, detail, ml, minutes, order, dropRank, cost, isNew. Add them in this sequence, then sort by `order`, keeping insertion order on ties.

**A. Exam window**, from the first to the last date with a paper, gaps included. Only these, then stop:
| task | when | ml | min | order |
|---|---|---|---|---|
| `ppr` "{course} paper" | paper today | 30 | 0 | 0 |
| `rev` "Revise {next course}" | a later paper exists in this set | 40 | 180 | 2 |
| `lcm` exam version of the LeetCode habit | always | 10 | 20 | 6 |
| `wrk` exam day walk | always | 10 | 20 | 8 |

**B. Every other day**, in this sequence:
1. Series habit (`lit`), until every part is done. Next part = parts done + 1, shown as `{group}.{part}`. Golden data assumes one part finished per day. In the app use the real count, and when parts left is more than days left, today asks for parts left / days left, rounded up, never more than are left.
   - The row names them: `3.3 and 3.4` for two, `3.3 to 4.1` for more, with "2 parts today" in the detail.
   - A tick counts all the parts the row asked for. Did half counts half of them, rounded down.
   - The number is saved on the log as `parts`. Progress is the sum of saved numbers, so changing the plan never changes past days, and unticking removes exactly what that log added.
   - Logs from before `parts` existed count 1 when full and 0 when half.
   - Days ahead assume each day is done in full.
2. Workout for the weekday, 20 ml, 45 min, order 8. Skip if Rest.
3. LeetCode, 30 ml, 40 min, order 3.
4. **Exam preparation.** If the first real paper is N days away and N is at most the number of real papers: revise paper `(N - 1) mod count`, so papers are covered backwards and the first paper is revised the night before. 40 ml, 180 min on a free day, 120 on a class day, order 2. Stop.
5. Lab exam today and classes run: `fat` "Lab final, {course}", 30 ml, 0 min, order 0. Continue.
6. A lab exam within the next 3 days: `lab` "Practise for {nearest} Final", 30 ml, 90 min, order 3. Stop.
7. A date whose `off` kind is `event`: stop, keep it light.
8. Free day: every `freeDay` habit whose from and to dates include today. `isNew` when the day would have had classes, except `mod`. Stop.
9. Class day: if any class was cancelled, add the `cancelledClassVersion` of the first habit that has one, `isNew`. Then the review habit.

User tasks (Every day, Class days, Free days, Just this day) are added after this with order 5. Inside an exam window only "Just this day" tasks appear.

**Changes by the user.** They come after the tasks above and the user's own tasks, and before deadlines are placed.
- Skipped, "Not today": the task leaves that date only. Its minutes are free for deadlines.
- Edited: name, detail, ml and minutes hold from the day of the edit on. Earlier days keep what they had. A series and exam revision keep their part number or subject after the new name, and write their own detail line while it is empty.
- Off or removed: the task leaves from that day on, until it is switched on again. Earlier days keep it. A habit that is off takes its exam version and cancelled class version with it. An exam version can also be removed alone.
- A task that is already poured on a day stays on that day, whatever was changed.
- A skipped, off or removed series day counts no parts, so the next day asks for them.
- Deadlines, the exam paper and the lab exam cannot be skipped or changed here. The workout can only be skipped.
- Skips are for today and later days. Past days never change.

## 3. Tasks for a day, public version
No timetable. Each day is Busy, Free or Light. Busy weekdays and the hour the user is free from come from setup.
- Light: first two habits as 10 minute versions, 10 ml each, plus a 10 minute walk. Nothing else.
- Busy: every chosen habit, plus the workout for the weekday.
- Free: the same, plus "A longer session: {first habit}" (30 ml, 120 min) and "One thing you keep putting off" (20 ml, 45 min). Both `isNew` when a normally busy day was set free.
Habit table, minutes, drop ranks and order are `HAB`, `minOf`, `RANK` and `prio` in `reference/logic.js`.

### Own habits with a timetable
A profile without `habits` and without `workout` (a class pack, or a file made from photos) takes both from setup.
- Class day: every chosen habit, plus the workout for the weekday, as on a Busy day.
- Day without classes: the extras of a Free day are added.
- Exam window: the exam tasks of section 2, plus the tiny versions of a Light day.
- Task ids are the habit names, as in the public version, so logs carry over in both directions.

A pack imported over a profile that has habits or a workout keeps those, and everything else outside the timetable, holidays and exams.

### Changing the plan during a day
When the kind of day, the habits or the timetable change, a task that is poured today and would leave the plan stays for today only, and the total of today's bottle is worked out again. Past days keep their logged totals.

## 4. Capacity in minutes
| day | with timetable | public |
|---|---|---|
| paper today | 330 | |
| classes | 22:30 minus last live class end minus 120 | |
| free | 570 | 570 |
| busy | | 22:30 minus free-from minus 90, at least 60 |
| light | | 60 |

Spare = capacity minus the minutes of that day's tasks. It can be negative.

## 5. Deadlines
Work happens from `max(today, start)` up to the day before it is due. If that is empty, use today.

Take deadlines by due date, earliest first. `R` = hours left x 60, rounded up to 15. All amounts are multiples of 15 and never under 15.
1. **Even pass**, day by day: give `min(R, max(30, roundUp15(R / days left in range)), spare)`, rounded down to 15.
2. **Top up pass**, day by day: give `min(R, spare)`, rounded down.
3. **Make room.** For dropRank 1, 2, 3, 4, and for each day in the range: if that day has a task of that rank, not done, not already dropped, and spare plus its minutes is at least 15, drop it and give `min(R, spare)`. Stop when R is 0.
4. What remains in R is the shortfall.

Tasks with dropRank 0 are never dropped. Later deadlines see what earlier ones already used.

A deadline's daily task has order 1, ml = minutes / 30 rounded, times 10, between 10 and 40.

**Verdict** for a new deadline, computed with the existing ones:
- Allocate without it and with it. Added shortage = total short after minus total short before, never below 0. When editing, "without it" leaves out the deadline being edited.
- added shortage above 0: `Doesn't fit`, say only that amount. If the new one gets all its time and an older one loses some, name the older one: `This leaves DA, Physics 1h short.`
- any task dropped that was not already dropped: `Fits, if something moves`, list up to 3 drops.
- else `Fits`, list minutes per day.
- Deadlines that were short before get one separate line under the verdict, `Already short: Lab report, Maths, 4h.` It never changes the verdict. Still due shows each deadline's own full shortage.

It never blocks. The user can add it anyway. Unfinished minutes roll forward because the plan is computed again from what is left. A tick or a focus logs that day's share, half logs half of it. Editing judges the deadline without its old self. The deadline stays in Still due every day until its hours are logged or it is marked done.

## 6. Pouring
- Done = full ml, half = half ml, undone = 0. Day fill = poured / total.
- Skips: the first skip of a day also takes its ml out of the total. Every further skip keeps its ml in the total, so that day cannot fill up. When the first one is brought back, the next one is the first. A day needs at least one finished task to be full.
- After a skip, an edit or a removal, today's logs get the new ml and total, so a full day stays full tomorrow.
- A finished day keeps the total it had, stored on the day's last log, so later plan changes never rewrite the past.
- Full day = 100 percent. Week reward = 5 full days Monday to Sunday. Month reward = 20 full days in the calendar month. Which wish a bottle opens never changes how it fills.
- Streak counts days with at least one half pour. One dry day does not break it, two in a row do.
