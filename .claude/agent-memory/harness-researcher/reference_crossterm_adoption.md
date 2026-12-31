---
name: crossterm-adoption-facts
description: crossterm 0.29.0 facts checked 2026-12-29 for the checkbox screen — features, MSRV, Windows key-release trap, where the primary sources live
metadata:
  type: reference
---

Checked 2026-12-29 against crossterm 0.29.0 (released 2025-04-05, still newest on crates.io; MIT; rust-version 1.63.0).

- Per-version source is readable at `https://docs.rs/crate/crossterm/0.29.0/source/<path>` (e.g. `src/event/sys/windows/parse.rs`, `src/terminal/sys/unix.rs`). Use this rather than GitHub master: master's CHANGELOG "Unreleased" section already raises MSRV to 1.85, removes the `derive-more` and `libc` features and removes `tty::IsTty` in favour of `std::io::IsTerminal`.
- Default features: `bracketed-paste`, `events`, `windows`, `derive-more`. Only `events` + `windows` are needed for a key-reading screen.
- Non-obvious trap: on Windows the 0.29.0 parser emits `KeyEventKind::Release` events to the caller (a source comment claiming releases are ignored is stale), and the docs do not warn about it. A reader must act only on `KeyEventKind::Press`. `Repeat` is never produced on Windows.
- Unix `enable_raw_mode` and the event source use stdin if it is a tty, otherwise open `/dev/tty` — so piped stdin does not by itself make them fail.
- The docs contain no panic/Drop guidance; restoring the terminal is entirely the caller's job.

Re-verify the version before relying on this: a 0.30 release would change the feature list and MSRV.
