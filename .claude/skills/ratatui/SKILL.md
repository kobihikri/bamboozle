---
name: ratatui
description: How this repository draws its guided full-screen interface with the ratatui crate — the pinned version and features, the rules for drawing, resizing, restoring the terminal and testing a screen without one, and the one crate allowed to call it. Use before touching crates/bamboozle-tui or the ratatui dependency.
---
# ratatui — the guided screen, drawn from state

`ratatui` lays out and draws a terminal screen from widgets. It draws; it reads no input.
The command uses it for the guided screen designed in `docs/design/ui-committee.md`, whose every screen is one `Page`
(`docs/contracts/pages.md`). What a
screen says is decided by the state machine in `docs/design/algorithm.md`; the ratatui crate
of this repository only turns a state into a frame. Keys still arrive through `crossterm`
(see the `crossterm` skill).

**Pinned:** `ratatui` `=0.30.2`, `default-features = false`, `features = ["crossterm_0_29"]`.
Licence MIT. It needs Rust 1.88 or newer. The default feature set names `crossterm` without a
version, so the 0.29 backend is asked for by name, matching this repository's crossterm pin.
Leaving the defaults out drops `layout-cache`, `macros`, `underline-color` and the calendar
widget; none is used here. Since 0.30 the project is several crates; applications depend on
`ratatui` alone, which re-exports them.

## Rules

1. **Every frame is drawn whole from state.** Rendering is immediate-mode: all widgets are
   drawn inside `Terminal::draw` each time and the library sends only what changed. No widget
   is kept and patched.
2. **The size is read from the frame, every frame.** Full-screen viewports resize by
   themselves during `draw`, but ratatui "does not redraw automatically when a resize event
   arrives": the loop keeps running and calls `draw` again on a resize event, treating the
   event as a signal to draw, not as the size. No width or height is stored between frames.
   This is the owner's "auto resize, same as k9s".
3. **The terminal is always given back.** Enter through `ratatui::init` or `ratatui::run`,
   which set raw mode and the alternate screen and restore them on exit and on panic; leave
   through `ratatui::restore`. A panic hook of our own is installed before them.
4. **Act on key presses alone.** On Windows crossterm sends each key twice, for press and
   release; match `KeyEventKind::Press`.
5. **Work never blocks the loop.** ratatui is not an async library. The loop polls for a key
   with a timeout, takes what the worker has reported, and draws; a strategy's work runs off
   the loop and reports through a channel. (The channel is this repository's choice; the
   documentation prescribes none.)
6. **A screen is tested without a terminal.** `Terminal::new(TestBackend::new(width, height))`,
   draw, then `assert_buffer_lines` or the backend's `Display` text. `TestBackend::resize`
   proves a layout follows the window. Every acceptance criterion of the design is such a test.
7. **Named colours only.** True colour may glitch where a terminal lacks it; the design uses
   the sixteen named colours and never sets a background.
8. **There is no checkbox or grouped-list widget.** Ticks and family headings are rows this
   repository composes from `List` or `Paragraph` lines; marks come from the one glyph table.
9. **Room is given by constraints, never by counted columns.** `Fill` shares what is left,
   `Min` "will never shrink below the specified minimum size", `Max` "will never exceed the
   specified maximum size"; a `Length` "is not responsive to the overall terminal window size",
   so it is for single rows and rules. Layouts are nested: the frame first, then the list and
   the details inside it (`page_window.rs`).
10. **The one state drawing may change is the list's scroll.** The view stays "a pure function"
   of the page; a `StatefulWidget` is the documented exception, "which require a mutable
   reference to state during render". Its `ListState` "should be stored outside of the function
   in your application state": `Canvas` keeps it, so the list stands still between frames.
11. **The row under the cursor has a symbol, not a colour alone:** `highlight_symbol`, with
   `HighlightSpacing::Always` so that rows do not shift.

## Anti-patterns

- Naming `ratatui::` outside `crates/bamboozle-tui/`.
- Deciding what happens next inside a draw function: the state machine decides, drawing shows.
- Remembering the terminal's size, or handling a resize by anything but drawing again.
- Calling a strategy from the loop's thread.
- Returning from the screen without the terminal restored.

## The seam

`crates/bamboozle-tui/` is the only place that names `ratatui::`. `scripts/check-ratatui.sh` holds
the measurable rules: the manifest's pin and features, the seam, and that the file entering
the screen also restores it and filters on key presses.

## Sources

- https://docs.rs/crate/ratatui/0.30.2/source/Cargo.toml.orig
- https://docs.rs/crate/ratatui/0.30.2/source/Cargo.toml
- https://docs.rs/ratatui/0.30.2/ratatui/
- https://docs.rs/ratatui/0.30.2/ratatui/struct.Terminal.html
- https://docs.rs/ratatui/0.30.2/ratatui/backend/struct.TestBackend.html
- https://docs.rs/ratatui/0.30.2/ratatui/fn.init.html
- https://docs.rs/ratatui/0.30.2/ratatui/widgets/index.html
- https://ratatui.rs/installation/
- https://ratatui.rs/faq/
- https://ratatui.rs/recipes/apps/panic-hooks/
- https://ratatui.rs/recipes/testing/snapshots/
- https://ratatui.rs/concepts/application-patterns/the-elm-architecture/
- https://ratatui.rs/concepts/layout/
- https://docs.rs/ratatui/0.30.2/ratatui/widgets/struct.List.html
