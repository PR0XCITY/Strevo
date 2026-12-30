<p align="center"><img src="brand/mark.svg" width="72" alt=""></p>

# Strevo

Do the work, fill the bottle, open the reward: a calm planner for Windows and Android that keeps everything on your devices.

![Today: four task bottles on a wooden shelf and three reward bottles below](site/img/today.webp)

Each task for today is a small bottle. Finishing it pours into a reward you picked yourself. Deadlines are spread over your free days, and Strevo says plainly when they do not fit. It works with a class timetable, or without one.

| Shelf | Workout |
|---|---|
| ![Shelf](site/img/shelf.webp) | ![Workout](site/img/workout.webp) |

<p align="center"><img src="site/img/phone-today.webp" width="230" alt="Today on a phone"> <img src="site/img/phone-shelf.webp" width="230" alt="Shelf on a phone"></p>

All pictures show made up data.

## Download
The installer and the APK are on the [releases page](https://github.com/PR0XCITY/Strevo/releases), with their SHA-256 next to them.

- **The installer is not signed with a paid certificate**, so Windows warns about it. Compare the SHA-256, then choose More info, Run anyway. It installs for you only and needs no administrator.
- **The database is not encrypted.** Someone logged in as you can read it. Turn on disk encryption, like BitLocker or Device encryption, if that matters to you.

## How it is built
```mermaid
flowchart LR
  subgraph PC
    W[React webview] -->|Tauri commands| S[src-tauri<br>tray, nudges, updates]
    S --> C[crates/core<br>planner, storage, merge]
    M[crates/mcp<br>reads and suggests] --> C
    C --> D[(SQLite)]
  end
  subgraph Phone
    P[Same app] --> E[(SQLite)]
  end
  S <-->|encrypted, own network| P
  A[Claude app] -->|only if switched on| M
```
The planner exists once, in Rust. The windows, the nudges, the phone and Claude all ask the same code, and the webview never sees the database. [docs/SPEC.md](docs/SPEC.md) has the rules, [docs/SECURITY.md](docs/SECURITY.md) the threat model.

## Build it yourself
[SETUP.md](SETUP.md) lists the tools. Then:
```powershell
git clone https://github.com/PR0XCITY/Strevo
cd Strevo
npm ci
npm run tauri dev
```
`npm run check` runs every test. `npm run tauri build` makes an installer.

## Measured
Version 1.0.0 on a Ryzen AI 9 465 laptop with 32 GB and Windows 11, 30 December 2026.

| | |
|---|---|
| Start to first content | 0.4 s (the very first start shows its window after 1.4 s) |
| Memory in the tray, after starting with Windows | 4 MB |
| Memory with the window open | 200 MB, nearly all of it the Windows web view |
| Processor when idle | 0% in the tray, 0.25% of one core with the window open |
| Installer | 6.0 MB for Windows, 14 MB for Android |
| Planning a whole year | 1.7 ms |

After the window was opened once, the web view stays loaded and memory stays near 200 MB until Strevo is quit.

## Counting users
Off by default, and version 1.0.0 is built without it.
Where it is built in, Strevo asks once after 7 days of use. After a Yes it sends five facts once a week: version, system, week installed, days used that week, and which of four features are used.
Never your tasks, names or an id. Settings shows the exact message, and the server in [counter/](counter/) keeps only weekly totals.

## Licence
[MIT](LICENSE). The parts it is built from are listed in the app under Settings, Licences.

Strevo is not affiliated with LeetCode or Anthropic.
