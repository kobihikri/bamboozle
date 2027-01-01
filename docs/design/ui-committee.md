# The interface, as the design committee settled it

Convened 2026-12-30 at the owner's request, after the owner judged the 0.4.1
screen "amateur and a mess" with "no progress report, nor audit info". The
owner's direction, binding on every seat: elegant and minimal, giving the
feeling of "let's make it simpler, bamboozle is your guide".

Three seats reported independently, each applying the public
`ui-ux-pro-max` skill's written rule tables (its search script could not be
run here: no interpreter runs in this repository). The chair's rulings
follow; where seats disagreed, the disagreement is named.

## What was wrong (trust and critique seat, most serious first)

1. It writes and deletes in Bambu Studio's folder with no review step.
2. The screen vanishes on Enter; no sense of where you are.
3. Nothing records what was fetched, written or removed.
4. No undo, and no stated way back.
5. A refusal names its cause but not the fix.
6. The network is contacted before the user learns which host.
7. No size, count or elapsed time, so a stall looks like a hang.
8. "Done: 1 installed" cannot express a partial failure.
9. 61 flat rows repeat the printer on every row under a five-line header.
10. No plain, no-colour or small-terminal path.

## The shape (unanimous)

One column, at most 76 cells wide, one question per screen in a guide's
voice, no side panes, one hairline rule above the footer and no other
border. Everything powerful is one key away and off screen until asked.

| State of the machine | Screen | What bamboozle says |
|---|---|---|
| start, two or more tasks exist | Home | "What shall we do today?" |
| detecting, fetching | Look | "Let me look around..." and the hosts it will contact |
| choosing | Choose | "Which Polymaker filaments do you want on your Bambu Lab H2C?" |
| reviewing | Review | "Here is what I will do." |
| applying | Apply | "Updating Bambu Studio. You can leave this running." |
| done, failed | Result | "Done." or "Two things did not work." |

Row 1 carries the wordmark and the step ("Choose · 2 of 4"). The question
is the only bold line. The footer shows what will change on the left and
at most four keys on the right.

```
  bamboozle                                                    Choose · 2 of 4

  Which Polymaker filaments do you want on your Bambu Lab H2C?
  Tick what you print with. Untick what you no longer need.

    PLA                                                              2 of 24
  › ■ PolyLite PLA               ■ 0.4  □ 0.6                       + add
    ■ PolyTerra PLA              ■ 0.4
    □ PolyLite PLA Galaxy
    PETG                                                             0 of 9
    PC                                                               0 of 6
  ────────────────────────────────────────────────────────────────────────────
  1 to add · 0 to remove           space tick  enter review  / find  ? keys
```

```
  bamboozle                                                     Apply · 4 of 4

  Updating Bambu Studio. You can leave this running.
  ██████████████░░░░░░░░░░  2 of 3 changes

  ● Found Bambu Studio and 1 printer                              4 kB    18 ms
  ● Fetched the Polymaker catalogue                             412 kB   380 ms
  ● Added PolyLite PLA, 0.4 nozzle                                2 kB    12 ms
  › Removing PolyTerra PLA, 0.4 nozzle …
  ○ Checking the result
  ────────────────────────────────────────────────────────────────────────────
  Nothing is lost if you stop now.                       d details   esc stop
```

## Rulings

- **Scope, not rows.** Vendor and printer sit in the question; `v` and `p`
  open a picker only when there is more than one. No row repeats them.
- **Families.** Material families are muted headings with counts that open
  and close; those holding a tick open by themselves. (Interaction seat:
  collapsible groups. Visual seat: plain headings. Ruled: both.)
- **Nozzle sizes** appear only on a ticked row, 0.4 already on, and only
  the sizes the vendor publishes.
- **Rows open showing the truth:** what bamboozle installed arrives ticked.
- **Review is the only door to a write.** It names each addition and
  removal, the folder, and "Nothing else in Bambu Studio is touched."
  Enter goes ahead. (Trust seat dissented: focus should rest on Back.
  Ruled against, because the screen itself is the confirmation; revisit if
  a user ever removes something by reflex.)
- **Bambu Studio open** is a waiting state on Review that re-checks, with
  the sentence "Please close it and I will carry on", never an exit.
- **Whose files** (owner, 2026-12-30). Before any vendor's files move,
  Look says one sentence, the same for every vendor: they are downloaded
  from the manufacturer's own site and belong to the manufacturer. The
  user picks whether bamboozle fetches them or they download the package
  themselves and bamboozle imports it.
- **Hosts before contact.** Look shows "bamboozle will contact: <hosts>.
  No account, no telemetry." Contacting an unlisted host is a failure.
- **Progress.** A step under 150 ms shows only its finished sentence; a
  longer one shows an active sentence with elapsed seconds, bytes so far,
  and totals when known; after 10 s it adds "still working". The screen
  repaints at least once a second and Esc is live in every state.
- **Audit.** Each finished step keeps one past-tense sentence with bytes
  and milliseconds dim at the right edge. `d` replaces the body with the
  full record: time, action, source host and address, destination path,
  bytes, milliseconds, files created, changed and removed, the vendor's
  licence, and a "Not touched" line. (Trust and visual seats proposed `a`;
  ruled `d`, leaving `a` for "all in this group".)
- **Result.** Planned, done and failed counts that reconcile; total bytes
  and time; the audit file's full path; how to undo (open again, untick).
  A partial failure uses the same screen, never the bare word "Done", and
  `r` retries only what failed.
- **One record, three views.** The apply list, the result and the audit
  file are drawn from the same strategy records, so they cannot disagree.
- **Keys.** Arrows or `j` `k` move; space ticks; left and right step
  through a ticked row's nozzle sizes or close and open a family; `a` all
  in this family; `/` find; Enter continue; Esc back one step, ticks kept;
  `d` details; `?` all keys; `q` quit.
- **Colour** (16 named colours only, never a background, never white,
  black or bright black): cyan for the wordmark and current step, green
  success, yellow warning, red danger, dim for quiet detail. Every state
  also has a glyph and a word; `NO_COLOR` loses nothing.
- **Glyphs.** Thirteen, all single-width: `● ○ ■ □ › × + − … ─ █ ░ ·`,
  with an ASCII twin (`[x] [ ] > x + - ... - # .`, "ok", "FAILED") chosen
  once at start-up and injected as one table. No emoji, no spinner frames.
- **Resizing** (owner, 2026-12-30: "support auto resize, same as k9s").
  The screen is laid out afresh from the terminal's size on every frame
  and redraws at once when the window changes, in any state, work in
  flight included. The column stays at most 76 cells and keeps its margin;
  the list takes whatever height is left; the cursor's row stays in view;
  what collapses, in order: the helper sentence, the change words, the
  margins, the unticked nozzle sizes.
- **Small and plain.** Usable at 60x16; smaller shows one sentence. Output
  that is not a terminal, or `--plain`, prints the same sentences line by
  line; choices then come from flags and nothing is written without
  `--yes`. `--dry-run` runs everything but the writes and says so on every
  screen.
- **Voice.** One table of sentences; no "preset", no "bbsflmt"; human
  units; the same key order in every footer.

## Acceptance criteria (to become tests on the rendered text)

1. Every state shows its step and exactly one question or status sentence.
2. No state shows more than four key hints or any side pane.
3. Before any request is made, the hosts to be contacted are on screen.
4. A 50 ms step never shows an active line.
5. A half-received fetch of known length shows totals and elapsed time.
6. Review shows the folder, the add and remove counts, and each removal.
7. Enter on Choose runs no write; only Review's Enter does.
8. On the result, the audit path is shown and `d` reaches bytes,
   milliseconds and "Not touched".
9. With two of three changes failed, the counts and a retry hint show and
   "Done" does not stand alone.
10. With Bambu Studio running, Review waits and says how to continue.
11. Under `NO_COLOR` every cell has the default colours and the state
    words remain.
12. At 60x16 no line is clipped; under `--dry-run` every state says so.

## Not verified

- Which of the thirteen glyphs every Windows console font carries, and how
  the colours read in each terminal theme: from the seats' recall, untested.
- The 150 ms and 10 s thresholds, the audit file's place and the
  `bamboozle log --last` command are proposals.
- No seat read this repository's code.

## The flow, as the owner ruled it on 2026-12-31

The owner, using the screen: "Where is the action choice? the vendor
choice? the progress view?" The Home screen and the vendor picker above had
not been built, and one list mixed the vendors. This section replaces the
`v` picker and the separate Apply and Result pages.

One question per screen; Esc goes back one; a question with one possible
answer is skipped.

| Step | Screen | What bamboozle says |
|---|---|---|
| 1 of 5 | Start | "What shall we do today?" Add filaments, Remove filaments, Use a file I downloaded |
| 2 of 5 | Maker | "Whose filaments?" one row a manufacturer |
| — | Look | "Let me look around..." for that manufacturer alone |
| 3 of 5 | Choose | "Which Polymaker filaments do you want?" or "Which do you want to remove?" |
| 4 of 5 | Review | "Here is what I will do." |
| 5 of 5 | Work | one bar, one line a filament, until a key ends it |

```
  bamboozle                                                     Start · 1 of 5

  What shall we do today?

  › Add filaments                  to Bambu Studio, from their manufacturer
    Remove filaments               that I added before
    Use a file I downloaded        when the manufacturer wants you to fetch it
  ────────────────────────────────────────────────────────────────────────────
                                                          enter choose  q quit
```

```
  bamboozle                                                      Work · 5 of 5

  Adding 3 filaments. You can leave this running.
  ████████████████████░░░░░░░░░░  2 of 3

  ● PolyLite PLA                   added                          2 kB  505 ms
  ● PolyTerra PLA                  added                          2 kB  260 ms
  › PolyMax PLA                    downloading…
  ────────────────────────────────────────────────────────────────────────────
  Nothing is lost if you stop now.                                    esc stop
```

- **Asking first, looking after.** The action and the manufacturer are asked
  before anything is fetched, so only the chosen manufacturer is contacted.
- **Add never removes.** While adding, what is installed is shown as there
  and cannot be unticked; removing has its own action, which lists only what
  is installed and removes what is ticked.
- **Files are had while working**, after the approval, as the algorithm says
  (step 10.1). The review names each filament before its file is had.
- **The work screen stays** as the result, with failures and their reasons,
  until a key.

## Layers, as the owner ruled them later on 2026-12-31

The owner, using the five questions: "completely unusable and not designed
standardly. The system has several layers but it chooses to go directly into
filament importing which is a sub action." This section replaces the flow
above, "One question per screen" and "One column, no side panes" with it. The
review before any write and the work screen of one line a filament stay.

```
Home
├── Filaments
│   ├── Import ── manufacturer ── filament ── nozzle sizes
│   │                  └── review ── work and its result
│   └── Installed ── review ── work and its result
├── Printers
└── History
```

```
bamboozle                                       Studio closed · Bambu Lab H2C
Home › Filaments › Import › Polymaker
──────────────────────────────────┬─────────────────────────────────────────
PLA                           24  │ PolyTerra PLA
› ■ PolyTerra PLA                 │ Printer  Bambu Lab H2C
  □ PolyLite PLA                  │ Nozzle   ■ 0.4  □ 0.6  □ 0.8
  ● PolyMax PLA        installed  │ Status   selected, not installed
──────────────────────────────────┴─────────────────────────────────────────
1 selected   space select   enter review   right sizes   / find   esc back
```

- **One frame, everywhere.** Context, path, list, details, keys: each always
  in the same place, so nothing has to be found again.
- **One meaning a key**, as the owner ruled on 2027-01-01. Up and Down move,
  Right goes one level in, Left and Esc go one level back, Space ticks, and
  Enter does what the page is for: opens a place, goes on with what is ticked
  (or the row under the cursor where nothing is), approves, tries again. The
  place and the selection are kept. Only `q` leaves.
- **Nozzle sizes are a level of their own** below a filament. The filament's
  box stands for them all: ticked, partly ticked or not.
- **Bringing a file** belongs to the manufacturer that needs it, in its
  details, and is no action of its own. Removing belongs to Installed.
- **Responsive.** Nested layouts from the frame's own size, by ratatui's
  guidance: fixed rows for the frame, `Min` and `Fill` for what grows, and
  never a percentage beside a fixed size in one layout.

| Window | List and details |
|---|---|
| 100 columns and more | side by side, the details wider |
| 76 to 99 | side by side, even |
| 60 to 75, 20 rows and more | the details under the list |
| 60 to 75, 16 to 19 rows | the list alone |
| smaller | asks for a larger window |

- **Model, update, view.** One model of where the person is; a key makes a
  message; an update answers the next model; the drawing reads the model and
  changes nothing but the list's scroll, which ratatui keeps in `ListState`.
- **The screen is the test.** A step begins with keys pressed and the screen
  that must follow, at every size of the table.
