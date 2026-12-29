---
paths:
  - "scripts/**"
  - "**/*.sh"
  - ".claude/*.json"
---
# Never wait for a thing to happen — read the fact that it did

No step of any process waits on the clock or polls for a state to appear: no `sleep N`, no
retry loop around a probe, no "check again in a few seconds", no `|| true` that turns a
refusal into narration so the chain can go on. A wait is a guess about when the world will be
ready, and every guess is either too short (a wedge and a slow start look identical until the
number runs out) or too long (paid time spent on nothing). The architecture supplies the
deterministic answer instead: a run answers with its exit and its transcript through `exec.run`;
a background run is started, then WAITED on by its recorded id and its cursor, never by the
clock; a container's readiness is its own health verdict; a daemon's state is `container.ps`'s
row; a tree's proof is the recorded verdict the push wall reads. Where the deterministic
answer does not exist yet, the harness records the gap and grows the capability — it never
covers the hole with a sleep. Ruled by the owner on 2026-09-02, from a session that spent 349
polling commands and 200 `wait-exempt:` tokens waiting for builds the harness could have
answered.

## How it is checked

The blind-wait wall (`capabilities.walls.blindWait`, on by default) denies a bare `sleep N`
outside an `until`/`while` poll and every `|| echo` / `|| true` / `|| :` that swallows an exit;
its fixtures are `cargo run -q -p karma-cli -- proof-filter wall_absorbs`. A genuine hold
passes only with `wait-exempt: <kind> <why>` in the command and its reason journaled to
`.claude/.harness/refusals.jsonl`, where `session.leaks` counts it. The deterministic waits the
law names arrive by ledger: `exec.start` with `exec.wait` and the cursor read
(fr-exec-start), the daemon's owner (fr-container-daemon).
