---
argument-hint: [no arguments — gates the whole tree and records its verdict]
name: local-ci
description: Run the local CI gate and record the tree's verdict — the gate a push or tag is refused without. Use when the user says "/local-ci", before pushing or tagging, when the wall turned a push away, or when CI would otherwise discover what this machine owed.
allowed-tools: Bash(sh scripts/local-ci.sh), Bash(sh scripts/local-ci.sh --preflight-from-the-tree-alone), Bash(git status *)
---

Run `sh scripts/local-ci.sh`. It is the whole local gate: the tree-alone
preflight, then the composed done-gate through the harness itself. A green run
records the working tree's content address in
`.proof-workbench/local-ci-verdict`.

**Why a verdict and not just a green run.** The push wall — the harness's own
pre-tool rung behind `capabilities.walls.localCi` — refuses a push or a tag whose tree carries no
MATCHING verdict. Any edit since the gate ran moves the address and voids it —
including a commit, which is the case that surprises people: gate, then commit,
then push is refused, because committing changed the tree. Gate LAST, on exactly
the tree that will leave the machine.

The rule this serves: a remote run exists to CONFIRM a green already seen
locally, never to discover a red. A red discovered remotely was paid for twice —
once in runner minutes, once in the round-trip.

`sh scripts/local-ci.sh --preflight-from-the-tree-alone` runs only the checks the
tree itself answers — no toolchain, no daemon, no network. That is the SAME
spelling the release workflow's first step calls, so the two worlds cannot drift.

Report the outcome first. On red, quote the failing check verbatim; it is the
work queue. On green, quote the recorded verdict line. When the wall has turned a
push away, the remedy is to rerun this gate — never to edit the wall.
