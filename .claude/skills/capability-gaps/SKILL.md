---
name: capability-gaps
description: Show which deterministic work this project is still doing by hand, ranked by how much it costs, and what the capabilities that exist have actually saved. Use when asked about capability gaps, what the harness is saving, or which capability to build next.
allowed-tools: Bash(karma invoke capability.discover *), Bash(karma invoke capability.savings *)
---

Run both halves and report them as one picture:

1. `karma invoke capability.discover '{}'` — deterministic work still done by
   hand, ranked by frequency × estimated bytes, plus commands no capability covers.
2. `karma invoke capability.savings '{}'` — what the capabilities that exist
   have emitted versus what they read.

Report in plain English. Carry both caveats rather than dropping them: the gap figure is
estimated from measured per-use averages and not from this project's actual output, and the
ledger measures bytes a capability did not emit — **not** tokens the harness saved overall,
which no documented surface can compute.

Offer to register the top uncovered candidates as obligations. Do not register them unasked.
