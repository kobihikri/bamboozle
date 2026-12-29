---
argument-hint: [no arguments — proves the ledger's current step]
name: prove
description: Run the current ledger step's proof command, quote its output verbatim, and move the ledger's measured fields only from that output. Use when the user says "/prove", at session start on an open slice, or when a fix awaits re-measure. The ledger moves ONLY on the proof's own exit-0 — enforced by construction, whoever invokes it (ledger skills stay model-invocable — a recorded decision).
allowed-tools: Bash(karma prove), Bash(karma ledger walk)
---

Before it, run `karma ledger walk`: it names the stage the step
stands at — authored, red, implementing, green, verified, landed — and the ONE
next command. When that command is not `prove`, do that instead; a proof run
before the red is recorded is refused by the verb, never argued with.

Run `karma prove`. It runs the current step's `proof` command with its
output streaming straight to your terminal — the run itself lands one recorded
line in the harness log — and moves the ledger's measured fields ONLY from that
run's exit:

- exit 0 → the step closes, its evidence is recorded, the next open step becomes
  current.
- any other exit → nothing moves. Quote the refusal verbatim; it is the work queue,
  not a failure of the procedure.

Never close a step on anything but its own proof command's output in this run.
Never edit the ledger's measured fields by hand — that is the "true in the log,
false in the artifact" defect this skill exists to prevent.
