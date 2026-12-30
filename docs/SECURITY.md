# Security

Personal data on personal devices. The realistic risks are other people on the same Wi-Fi, a hostile file or message, a bad dependency, and losing the data.

## Threat model (STRIDE)
| threat | example | control | checked by |
|---|---|---|---|
| Spoofing | a stranger's phone tries to sync | key from QR, code confirmed on the PC, revoke per device | `tests/sync.rs`: stranger, turned down, expired |
| Tampering | changed or replayed sync traffic | Noise channel, fresh handshake, idempotent changes | `sync/channel.rs`, `merge_tests.rs`: any order and any repeat |
| Tampering | hostile inbox file, profile or class pack | size limit, strict schema, plain text rendering, all or nothing import | `inbox.rs`, `profile.rs`, `public.rs`, `locked-down.test.ts` |
| Information disclosure | personal data in a shared class pack | built from an allow list of fields, shown in full before saving, extra fields refused on import | `public.rs`: a pack holds only the timetable |
| Repudiation | which device changed this | device id and clock on every change | `store/tests.rs`: every shared write is a change |
| Information disclosure | hotel or college Wi-Fi watcher | encrypted sync, silent discovery, listener only when paired | `sync/channel.rs`, `sync/find.rs` |
| Information disclosure | logs or exports | no task text or keys in logs, export only on request to a chosen file | `error.rs`: a log line never holds the user's words |
| Information disclosure | body weight seen by others | never in logs, notifications, error text or the tray panel, tested in core. It leaves the devices only in an export, or when Claude asks while its switch is on | `body.rs`: weight never reaches the tray or an error |
| Information disclosure | what someone ate, seen by others | same rules as body weight | `food.rs`: food never reaches the tray |
| Tampering | hostile or broken food text | 1 MB limit, strict fields, ranges, shown before saving, one transaction | `food.rs`: mistakes save nothing, any text is safe |
| Information disclosure | personal data in the repo | personal/ ignored, pre-commit guard, gitleaks over the whole history | CI, and a search of the history for every word of the owner's file, 30 Dec 2026 |
| Information disclosure | the weekly count says too much, or counts someone who said no | fixed list of facts, no id, off by default, shown word for word in Settings | `count.rs`, `counter.test.ts` |
| Tampering | made up or huge messages to the counter | strict shape, 1 KB limit, rate limit, capped number of rows, totals only | `counter.test.ts` |
| Spoofing | a stranger opens the owner's numbers | long token compared by hash in constant time, rate limit, small groups hidden | `counter.test.ts` |
| Denial of service | flood on the sync port | frame, round and rate limits, timeouts | `sync/guard.rs`, `sync/channel.rs` |
| Tampering | fake update or installer | signed updater that also checks the signed version, SHA-256 published, keys only in the release job | `locked-down.test.ts`, by hand with a changed installer and a false version number, 30 Dec 2026 |
| Elevation | text runs as code in the webview | strict CSP, no remote origin, no raw HTML, minimal Tauri capabilities | `locked-down.test.ts` |
| Elevation | Claude or a file changes the plan | proposals only, core enforces it, not the UI | `claude.rs`, `mcp/server/tests.rs` |

Accepted: someone logged in as the user on the PC can read the database. Strevo does not encrypt its database. The README says so and suggests disk encryption.

## Required settings
- CSP: `default-src 'none'`, then only own scripts, styles and fonts, and the bridge to Rust. No `unsafe-eval`, no remote sources. Use `'unsafe-inline'` for styles only if there is no other way, and note it in STATUS.md.
- Tauri capabilities per window. The tray panel gets only the commands it uses. Names in a Windows notification are added as text nodes, and only four fixed words are accepted back from a click. No shell plugin. The webview opens a link only by the id of a find, core checks again that it is a plain https address. File access only through the system file picker, and the chosen inbox folder.
- Every command validates its input in Rust. Every query uses parameters.
- Android: `allowBackup=false`, no cleartext web traffic, no exported components except the launcher, only the permissions in use (network, camera at pairing, notifications, start at boot so reminders survive a restart).
- Errors show a short sentence. Details go to a rotating local log, 5 files of 1 MB.
- Lock files committed. `cargo deny` (rules in `deny.toml`) and `npm audit` in CI. Known exception: `chrono` has no maintainer any more, but no known hole. It is used in one file.
- The webview opens a web page only by one of three fixed words. Rust holds the addresses.

## CI
On every push and pull request: `npm run check`, Windows build, Android build, Semgrep, Trivy, gitleaks. Dependabot weekly for cargo, npm and actions. Actions pinned by commit hash, token read only.

## Before 1.0
- Every row above has a test or a written manual check.
- Database upgrade tested from the first released version.
- Fresh install with no profile shows nothing personal.
- Installer and APK are not signed by a paid certificate, so Windows will warn on first run. Say so in the README and on the download page.
