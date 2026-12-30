# Connections

Strevo works fully with all of these off.

## LeetCode
- Needs only the public username. Never a password or cookie.
- POST `https://leetcode.com/graphql`, query `recentAcSubmissionList(username, limit)` for id, title, titleSlug, timestamp, limit 20. Level: `question(titleSlug) { difficulty }`, cached per slug.
- This interface is not official and can change or block requests at any time. Treat every failure as "could not check" and leave the manual tick.
- Check on start, after a LeetCode focus ends, and every 15 minutes while the app runs. Back off up to 6 hours after failures.
- A solve counts for the day its timestamp falls in, after the 03:00 rollover. First accepted problem of the day pours the LeetCode task with source `leetcode`. On exam days any level counts.
- It never un-pours anything. The time of the newest counted solve is a shared setting, so a pour the user takes back stays back until a newer solve.
- Connecting counts solves from the start of that day. Later solves count up to 7 days back, so a laptop that was off catches up.
- The username is shared with a paired phone, which then checks by itself. Request: rustls, https only, no redirects, 20 seconds, reply up to 64 KB.

## Claude, through the desktop app
The app makes no AI calls and needs no API key. It uses the Claude plan the user already has. `strevo-mcp.exe` is a local stdio server that Claude Desktop starts. It opens the same database through `crates/core`. No port, no network.

| tool | does |
|---|---|
| `get_today` | plan, fill, still due |
| `get_week` | seven days, workouts, logs |
| `get_workouts` | plan, exercise list, lock state, and the last 8 weeks of logs, weight and gym sets |
| `get_food` | foods, meals, targets, egg rules, and the meals of the last 14 days |
| `propose_workout_week` | saves a proposal, max 7 sessions, up to 12 exercises each with an optional kg, sets and reps |
| `propose_deadline` | saves a find in the inbox |
| `propose_idea` | saves a find in the inbox |
| `propose_food_log` | saves a proposal for one meal of one day, known foods or new ones with numbers, never a future day |
| `propose_meals` | saves a proposal of 1 to 7 saved meals, known foods only |

- No tool can tick a task, open a reward, unlock weights, delete anything or change settings.
- While weights are locked, core refuses a session that contains lifting, or any exercise at all, and returns why.
- Accepting a week adds exercises the user does not have yet to their list. The sheet says so first.
- Weight and gym sets are read only through `get_workouts`, only while the switch is on, and the switch says so.
- Food proposals show as old and new on the Food tab, like a file, and are checked again on accept. With Food off in Strevo, all three food tools answer that it is off.
- Max 20 open proposals. Same length and type checks as the UI.
- Settings, Connect Claude: a switch, the config block to copy, and which file it goes in. Look up the current file path and format in the Claude Desktop docs when building this. Do not edit Claude's config silently.
- The block names `strevo-mcp.exe` next to the app and the data folder as its only argument. The server opens an existing database only, and refuses one that needs a migration.
- Claude Desktop, checked 30 Dec 2026: Settings, Developer, Edit Config opens `claude_desktop_config.json`, then quit and reopen Claude. The Windows package keeps it in `%LOCALAPPDATA%\Claude-Data\claude_...`, older ones under `Packages\Claude_...\LocalCache\Roaming\Claude` or `%APPDATA%\Claude`. Settings shows the one that exists.
- Programs that the packaged Claude starts run outside its package, so they see the real data folder.
- Protocol: written by hand in `crates/mcp`, one JSON message per line up to 64 KB. Serves 2026-07-28 and, through `initialize`, 2025-11-25 and older.
- A suggested week may leave weekdays out, those stay as they are. Accepting one closes the other open ones. The lock is checked again on accept.
- The switch is off by default. When off, the server answers every call with "Turned off in Strevo".

## Inbox folder, for Claude Duet
Duet runs in the cloud and cannot reach the PC. It saves files to a Google Drive folder, Google Drive for desktop brings them to the laptop, Strevo watches that folder.

One file per find, `strevo-<date>-<slug>.json`:
```json
{
  "schema": 1,
  "kind": "internship",
  "title": "Security intern, Example Ltd",
  "detail": "Asks for Python and network security.",
  "link": "https://example.com/jobs/1",
  "due": "2027-01-15",
  "hours": 2,
  "source": "Duet"
}
```
- `kind`: internship, job, mail, event, other. `title` up to 120 characters, `detail` up to 400, `link` https only, `hours` 0.5 to 20, `due` a real date from today to one year ahead or missing.
- Files over 16 KB, unknown fields, wrong types: skipped and counted in Settings. Read at most 50 files per pass. Wait until a file has stopped changing.
- Strevo only reads the folder. It never deletes or writes there. A find is remembered by a hash of link or title, so it does not return after Not for me.
- Everything shows as plain text. A link opens in the browser only when clicked, after showing its full address.
- The folder is looked at every 20 seconds. A file counts as settled when its size and time are the same twice in a row. Only names like `strevo-*.json` are opened, links and folders are not.
- At most 200 finds wait at once. An idea from Claude is parked instead of becoming a deadline. Finds sync to the phone, the folder is only read on the computer.
