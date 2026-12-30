# Phone and PC sync

Both devices hold everything and work alone. When both are awake on the same network they exchange what the other has not seen. Nothing goes through a server.

## Finding each other
- College Wi-Fi often blocks devices from seeing each other. The normal case for this user is the laptop on the phone's hotspot. Support both.
- The phone looks for the PC: last known address first, then a UDP broadcast on each active interface that the PC answers directly. The probe carries a random value and a keyed hash, so outsiders learn nothing. If both fail, let the user type an address in Settings.
- The PC listens on one TCP port, only while a phone is paired or pairing. Port 47613, TCP and UDP. Windows asks about the firewall itself the first time, and the pairing sheet says to allow it. The installer has no admin rights, so it adds no rule.
- The phone syncs on open, on resume, after a log, and every 30 seconds while open. No constant background service.
- Android 17 asks permission for local network access (`ACCESS_LOCAL_NETWORK`). It is asked only when pairing, with one sentence that says why.

## Pairing
1. PC, Settings, Add phone: shows a QR for 2 minutes with device id, addresses, port and a random 32 byte key.
2. Phone scans it with the camera. The camera is asked for only here, and the code is read on the phone by Strevo itself.
3. Both derive the session from that key. Both show the same 6 digit code, the user confirms on the PC. Only then does the PC send a new long-term key. The key in the QR works once.
4. Each device has its own key. Remove a device in Settings and its key is gone at once.

Keys: Windows Credential Manager on the PC, Android Keystore on the phone. Never in SQLite, logs or exports.

## Channel
Noise protocol through a maintained crate, pattern `NNpsk0` with X25519, ChaCha20-Poly1305 and BLAKE2s, new handshake per connection. Do not design any cryptography. Frames are length prefixed, at most 64 KB, a sync round at most 8 MB, 10 second timeouts, 5 failed handshakes per minute per address and then ignore it for 10 minutes.

Messages, all versioned and schema checked: `hello(version, device, clock)`, `changes(list)`, `ack(clock)`, `bye`. Different major version: stop and say which app needs an update.

## Merge
- Every write adds a row to `change` with a hybrid logical clock: wall time, counter, device id. Apply changes in one transaction. Applying the same change twice does nothing.
- Default: for each row the newest clock wins. Ties go to the higher device id. Deletes are rows too. Change rows are never removed for now, so a device that was away for long still merges right.
- `task_skip`, `task_change`, `wish`, `wish_pick`: the default. A task edited on both sides keeps the newer edit whole, the two are never mixed.
- `weight`: the default, so the newest entry for a day wins. `exercise`: the default, and the same name added on both devices is one row.
- `gym_set`: every set is its own row, so sets logged on both devices on one day are all kept. An edited or deleted set follows the default.
- Sets and weights that arrive from the other device are saved even while weights are locked here. The lock stops new input, never a log.
- `food` and `meal`: the default. `food_log`: one meal of one day is one row and the newest wins, but taking a meal back wins only over a log it had seen. A meal logged on the other device meanwhile stays.
- `log` and `workout_log`: **done stays done.** Each log change also stores the clock of the value it replaced. A lower value wins only if it was made after seeing the higher one, meaning a real undo. Otherwise the higher value wins.
- `focus_session`: a running focus shows only on the device that started it. The log it makes syncs like any other.
- A new phone that joins gives way: the profile, habit progress, settings and wish picks of the PC win the first time, the foods and meals of the PC win, and wishes and ideas it already has are not doubled. Logs from the phone are kept.
- `deadline.minutes_done` is the sum of its logs, never a synced number.
- `reward_claim`: first claim wins, so a reward opens once.
- A clock more than 10 minutes ahead of local time is refused, with a line telling the user to check the date on that device.

## What the user sees
`Synced with your PC`, `2 logs waiting for your PC` (tasks, weights, sets and meals), or `Connect to the same network to sync`. No popups.

## Tests
Property tests: random changes on two devices, delivered in random order, duplicated and cut off half way, always end equal. Then real devices: log offline, wake the PC, count goes to zero.
