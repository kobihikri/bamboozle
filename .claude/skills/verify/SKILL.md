---
name: verify
description: Run the deterministic project done-gate.
allowed-tools: Bash(karma verify)
---
Run `karma verify`. It runs the composed done-gate — the configured or inferred verification commands — and its exit mirrors the verdict. Treat failures as authoritative within the verifier's competence. Do not claim completion until required checks pass.

This is the DONE-gate, not the PUSH-gate. `sh scripts/local-ci.sh` is the gate a push or tag is refused without: it runs the tree-alone preflight, then this same composed gate, and records the tree's verdict for the wall to check. Verifying and then pushing is refused unless the gate ran last, on the tree that leaves the machine — see `/local-ci`.
