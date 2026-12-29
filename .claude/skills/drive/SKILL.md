---
name: drive
description: Start or stop the scheduled drive — the host cron that sends one composed tick prompt per firing, so the ledger advances without a person retyping the target. Use for "drive start", "drive stop", "schedule the drive", "stop the scheduled drive".
---
The drive is a cron on the HOST that fires one prompt. The prompt is not
written by hand and never repeated from memory: `karma drive tick`
composes it from the ledger as it stands and records its digest, so the
prompt envelope recognises the firing and answers with the delta alone.
The tick also names the walk's stage and next command — the same words
`karma ledger walk` answers — so a firing knows what to do next
without re-deriving where the step stands.

1. `drive start` — run `karma drive tick` once and read what it
   composed. If it says the ledger has no step in flight, STOP: there is
   nothing to drive. Otherwise run `karma drive start --every '<cron>'`:
   the verb writes this project's line into the host crontab through `shell.run`
   argv, names the project directory in it so a firing from any working
   directory reaches the right ledger, and refuses a second line for a project
   that already has one. Say the schedule and the prompt back to the operator.
   A schedule nobody was told about is a schedule nobody can stop.
2. `drive stop` — run `karma drive stop`; it removes this project's
   line and says so. A line that is not there is not an error; the verb says
   so plainly.
3. A host without crontab answers `unsupported` with the remedy. Say what the
   verb said; never stand a scheduler up by hand in its place.

The drive does not make the decisions. A step that cannot honestly proceed is
PARKED with `karma ledger park --question '<what only a person can
answer>'`, and every following tick then carries that one question and its age
instead of asking for work. A parked question is answered with
`karma ledger decide --answer '<the answer>'`.

`process.drive` in `.claude/harness.json` is a different dial: it holds a stop
while open steps remain. The cron sends turns; the dial keeps one going.
