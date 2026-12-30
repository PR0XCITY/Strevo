# Security

## Report a problem
Please do not open a public issue for a security problem. Use **Report a vulnerability** on the Security tab of this repository. You get an answer within a week. Only the newest version gets fixes.

## What Strevo promises
- Everything stays on your devices. No account, no cloud.
- It goes online only for things you switch on: LeetCode with your public username, an update check when you ask, sync between your own devices on your own network, and the weekly count if you said yes.
- Files, messages and links from outside are checked in Rust and shown as plain text.
- Claude can read and suggest, never change your plan.
- An update without Strevo's signature is refused.

## What it does not protect against
Someone who is logged in as you on your computer can read Strevo's data. The database is not encrypted. Turn on disk encryption, like BitLocker or Device encryption, if that matters to you.

The threat model and its tests are in [docs/SECURITY.md](docs/SECURITY.md).
