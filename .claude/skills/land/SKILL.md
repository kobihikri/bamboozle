---
argument-hint: [topic] — the change-set to land, or omit to list them
name: land
description: Partition a dirty working tree into independent change-sets and land them one at a time — commit explicit paths, shelve blocked sets — until the tree is clean. Use when the user says "/land", when a session starts with a dirty tree, or when a verified increment is ready to land. Never stages beyond the named paths and never pushes — by construction (ledger skills stay model-invocable — a recorded decision).
allowed-tools: Bash(karma land), Bash(git add *), Bash(git commit *), Bash(git checkout -b *), Bash(git stash *), Bash(git status *), Bash(git diff *)
---

Run `karma land` to see the change-sets, grouped by topic. Then, one set
at a time:

1. Pick the set closest to finished. Commit it with EXPLICIT paths and a
   plain-English message — never `git add -A`, which sweeps unrelated half-finished
   work into the commit. Landing ends at the commit: pushing is the operator's own
   deliberate act, outside this skill — by construction (ledger skills stay
   model-invocable — a recorded decision).
2. /land verifies nothing — that is `/prove`'s job. Do not run a test or build
   command as part of landing.
3. A genuinely blocked set: shelve it to a named branch and note it, rather than
   holding the whole tree hostage. Never widen a set with a drive-by fix — that is a
   new front.

Finish with the tree clean or every remainder named. Record the turn's
movement through `ledger.movement` (ledger mode).

When the operator does push, the wall checks the tree first: `sh scripts/local-ci.sh`
must have run on exactly the tree being pushed, and a commit made after the gate
voids its verdict. So the order is commit, then gate, then push — see `/local-ci`.
