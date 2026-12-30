---
name: crossterm
description: How this repository draws its one interactive terminal screen and reads its keys with the crossterm crate — the pinned version and features, the rules for raw mode and for Windows key events, and the one module allowed to call it. Use before touching crates/bamboozle-cli/src/terminal*.rs or the crossterm dependency.
---
# crossterm — one checkbox screen, and nothing else

`crossterm` moves the cursor, clears the screen and reads keys on macOS, Linux and Windows.
The command uses it for one thing: the checkbox screen of `bamboozle catalogue choose`. What
the screen holds, how its cursor moves and what a toggle does are pure logic in
`bamboozle-preset` (`Screen`); the terminal module only turns keys into calls and lines into output.

**Pinned:** `crossterm` 0.29, `default-features = false`, `features = ["events", "windows"]`.
Its manifest states `rust-version = "1.63.0"`. `events` is needed to read keys and `windows`
for the Windows console; `bracketed-paste` and `derive-more` are left out because nothing here
pastes or uses the `is_*` helpers. The unreleased changelog raises the MSRV to 1.85 and removes
the `derive-more` feature and the `IsTty` trait, so the next version is read before it is taken.

## Rules

1. **Only a terminal gets the screen.** Check `std::io::IsTerminal` on standard input and
   output before entering; otherwise the typed list is used. On Unix crossterm opens `/dev/tty`
   when standard input is not a terminal, and a read on a closed input may never return.
2. **Raw mode is always undone.** `enable_raw_mode` is paired with `disable_raw_mode` in a
   guard's `Drop`, so an error or a panic leaves the user a working terminal. The same guard
   leaves the alternate screen and shows the cursor. The documentation offers no automatic
   restore.
3. **Act on key presses alone.** On Windows every key arrives twice, as a press and a
   release; match `KeyEventKind::Press`. On Unix every key is a press, so the filter costs
   nothing.
4. **Ctrl-C is a key.** Raw mode stops the terminal from raising an interrupt, so `c` with
   `CONTROL` is handled as cancel, like Esc and `q`.
5. **Lines end with a carriage return and a line feed** in raw mode; `println!` is not used.
6. **Queue a frame, flush once.** `queue!` the clear, the moves and the lines, then `flush`;
   a flush is a system call.
7. **A resize redraws.** `Event::Resize` arrives in batches; the page height is read again
   from `terminal::size()` and the whole frame is drawn.
8. **One thread reads.** `event::read` blocks and must stay on one thread; nothing here polls.

## Anti-patterns

- Calling `crossterm::` outside `crates/bamboozle-cli/src/terminal*.rs`.
- Putting cursor logic in the terminal module: it cannot be tested there.
- Returning from the screen on an error path without the guard having run.

## The seam

`crates/bamboozle-cli/src/terminal*.rs` is the only place that names `crossterm::`.
`scripts/check-crossterm.sh` holds the measurable rules: the manifest's features, the seam,
and that the seam pairs raw mode with its undoing, filters on presses and asks whether it has
a terminal.

## Sources

- https://docs.rs/crossterm/0.29.0/crossterm/index.html
- https://docs.rs/crate/crossterm/latest/source/Cargo.toml.orig
- https://docs.rs/crossterm/0.29.0/crossterm/terminal/fn.enable_raw_mode.html
- https://docs.rs/crossterm/0.29.0/crossterm/event/fn.read.html
- https://docs.rs/crossterm/0.29.0/crossterm/event/enum.KeyEventKind.html
- https://docs.rs/crossterm/0.29.0/crossterm/macro.queue.html
- https://docs.rs/crate/crossterm/0.29.0/source/src/event/sys/windows/parse.rs
- https://docs.rs/crate/crossterm/0.29.0/source/src/terminal/sys/unix.rs
- https://raw.githubusercontent.com/crossterm-rs/crossterm/master/CHANGELOG.md
- https://raw.githubusercontent.com/crossterm-rs/crossterm/0.29/examples/event-read.rs
