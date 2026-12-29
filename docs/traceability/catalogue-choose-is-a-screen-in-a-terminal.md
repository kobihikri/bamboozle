# catalogue-choose-is-a-screen-in-a-terminal

**Promise.** In a terminal, `bamboozle` and `bamboozle catalogue choose` show a checkbox screen driven by keys: up and down move between filaments, left and right between a filament's nozzle sizes, space toggles the box under the cursor, enter carries the ticks out, and q, Esc or Ctrl-C leave with nothing changed. Where standard input or output is not a terminal, or nothing is offered, the printed list and typed row numbers stand as before.

**Verifier.** `karma proof-filter cli_screen`. The command runs inside a pseudo-terminal from the system's `script` tool; the fixtures are compiled on macOS alone.

| Fixture | Fires | Spares |
|---|---|---|
| `cli_screen_installs_what_space_ticked_when_enter_is_pressed` | a filament ticked with space not installed when enter is pressed | filaments never ticked |
| `cli_screen_changes_nothing_when_left_with_q` | a filament installed though the screen was left with q | ticks applied with enter |

**Red.** `test result: FAILED. 0 passed; 2 failed`, against the command that knew typed lines alone.

**Mutations.** `data/mutations/catalogue-choose-is-a-screen-in-a-terminal.json`: space changing nothing; q applying the ticks.

**Technology.** `crossterm` 0.29 enters here with default features off and `events` and `windows` alone, through `.claude/skills/crossterm/SKILL.md`. `crates/bfi-cli/src/terminal*.rs` is the one surface that names it (`quality.sharedBehaviour.map`), and `scripts/check-crossterm.sh` holds the manifest's features, the seam, and that the seam undoes raw mode in a `Drop`, acts on key presses alone and asks whether it has a terminal.

**Bound.** The arrow keys, Esc, Ctrl-C and a resize have no fixture; neither has the Windows console, where the screen has not been run. A line wider than the terminal wraps. The screen shows no count of pages. A panic inside the screen relies on unwinding to put the terminal back.
