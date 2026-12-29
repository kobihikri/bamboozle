---
paths:
  - "**/*.rs"
---
# Authoring pre-flight

Run this list BEFORE the first gate run, not after it — every line below is a
guardrail that WILL fail the workspace, and pre-complying saves the iteration.

- **Files ≤ 200 lines.** A module about to grow splits FIRST: a `#[path]` sibling
  (`*_tests.rs`, a `_reading`/`_lossy` half), never a squeezed comment afterwards.
- **Functions ≤ 20 lines, ≤ 3 parameters (tuples group), cognitive depth low.**
  Extract before writing the long body, not after clippy names it.
- **Every literal carries a name.** No bare integers (`0`/`1` included) and no bare
  strings at call sites — a `const` above the function, or the shared spelling from
  `karma-contracts` when another crate reads the same key.
- **A meaning is written once.** Before typing a string that exists anywhere else,
  import the const that owns it (`layout`, `leak_record`, `ledger_keys`, module
  keys made `pub(crate)`); assert-message wording counts too.
- **rustfmt decides the mutation spelling.** Register mutation `from` texts AFTER
  `cargo fmt`, copied from the formatted file — a pre-format spelling goes stale
  the moment the formatter runs.
- **A new capability lands whole.** Registry entry, argument roster, matrix row
  (base register, not the options register), logging-coverage name AND count, the
  generated table row in BOTH mirrored harness-usage skill copies — in one commit, or the
  completeness meters enumerate the gaps one gate run at a time.
- **Templates are byte mirrors under a byte ceiling.** An edit to an installed
  file edits its `templates/` twin in the same commit, and the shipped contract's
  ceiling is paid for by trimming elsewhere, never by weakening the ceiling.
- **Comments describe code, never process.** No dates, session references, or
  gap numbers in `///` lines — the register carries history.

## The injected block

The same law reaches the generating agent at the session's first Rust write, as one
cache-stable injected block — quoted here verbatim under a coherence fixture, so the
injected law and this written law can never diverge:

Authoring preflight, applied BEFORE generating code so the gate never has to teach it back: split a module before it meets the line ceiling — a path-sibling test or half, never a squeezed comment; extract before a function outgrows its length or parameter limits; every literal carries a name — no bare integers or strings at a call site, and a meaning already spelled elsewhere is imported, never retyped; mutation spellings are copied from the FORMATTED file after the formatter runs; a capability lands whole — registry, roster, matrix row, coverage row, both rules mirrors, one commit; an installed template edits its shipped twin the same commit; comments describe code, never process.

The design laws ride the standards card beside the resolved numbers — spoken at SessionStart and
SubagentStart, never per turn — quoted here verbatim under the same coherence fixture:

Design laws, applied before the first line: an algorithm is declared and analysed before it is coded — its steps named, its complexity stated, its lower bound named — never a pile of scripts, because a bound never stated is never met; every phase of an algorithm or pipeline is a strategy behind a port, selected at one composition site, never an inline branch, because a branch cannot be replaced, tested alone or observed alone; logging, instrumentation and auditing live in the base strategy every concrete strategy extends, so an un-instrumented phase is inexpressible — adding a stage yields its instrumented form with no further human edit; every decision, strategy selection and configuration read leaves one structured record through the one logging port, because a flow nobody can read back never happened.

## The testing laws

The contract's own trim moved these here, beside the laws a fixture is written under, because
a verifier is authored at the same keyboard as the code it judges:

- **No promise without its failing verifier in the same commit.** Quote the red before the green.
  A promise whose test cannot fail is a promise to delete.
- **Detectors need both polarities:** fires, and does not over-fire.
- **Mutation-verify each fixture:** reintroduce the bug, show the fixture fail — a fixture
  written by the mind that wrote the bug agrees with it.
- **Closures carry their pair in `TRACEABILITY.md`,** whose open count the doctor reads.
