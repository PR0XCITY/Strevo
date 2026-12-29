# Connections

Strevo works fully with all of these off.

## LeetCode
- Needs only the public username. Never a password or cookie.
- POST `https://leetcode.com/graphql`, query `recentAcSubmissionList(username, limit)` for id, title, titleSlug, timestamp, limit 20. Level: `question(titleSlug) { difficulty }`, cached per slug.
- This interface is not official and can change or block requests at any time. Treat every failure as "could not check" and leave the manual tick.
- Check on start, after a LeetCode focus ends, and every 15 minutes while the app runs. Back off up to 6 hours after failures.
- A solve counts for the day its timestamp falls in, after the 03:00 rollover. First accepted problem of the day pours the LeetCode task with source `leetcode`. On exam days any level counts.
- It never un-pours anything.

## Claude, through the desktop app
The app makes no AI calls and needs no API key. It uses the Claude plan the user already has. `strevo-mcp.exe` is a local stdio server that Claude Desktop starts. It opens the same database through `crates/core`. No port, no network.

| tool | does |
|---|---|
| `get_today` | plan, fill, still due |
| `get_week` | seven days, workouts, logs |
| `get_workouts` | plan and last 8 weeks of logs, lock state |
| `propose_workout_week` | saves a proposal, max 7 sessions |
| `propose_deadline` | saves a find in the inbox |
| `propose_idea` | saves a find in the inbox |

- No tool can tick a task, open a reward, unlock weights, delete anything or change settings.
- While weights are locked, core refuses a session that contains lifting and returns why.
- Max 20 open proposals. Same length and type checks as the UI.
- Settings, Connect Claude: a switch, the config block to copy, and which file it goes in. Look up the current file path and format in the Claude Desktop docs when building this. Do not edit Claude's config silently.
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
