---
name: slice-scaffold
description: Author a ledger slice or scaffold its next step under the ledger laws, in propose mode. Use when the user says "/slice-scaffold", starts a new slice, drafts a ledger, or adds ledger steps.
---
Propose (never write without approval) the slice's ledger and each step's scaffold: every file and every ledger edit is presented as a proposal diff; the user's approval is the write gate.

A ledger authored here obeys the laws below.

The laws are never numbered: a numbered law is renumbered by the next one, every reference to it goes stale in silence, and prose that counts them is wrong the same day. Each is marked **enforced** where a verb or hook refuses a plan that breaks it, and **judgment** where nothing can decide it and it rests on the author and the reviewer — a reader who cannot tell those apart relaxes in the wrong place.

| Law | How it binds | Owner |
|---|---|---|
| a step closes only through prove — its own proof exiting 0 in that run | enforced | prove |
| the red is recorded before the work — a proof that cannot fail proves nothing, and a green whose surface never moved is refused | enforced | ledger |
| every turn records its movement, NO MOVEMENT included | enforced | Stop |
| the quality delta since the red is rendered at the close and refused under a block gate | enforced | prove |
| every fixture is mutation-verified — the bug reintroduced, the fixture seen to fail | enforced | mutation |
| an edit off the declared surface is a detour — landed, shelved, or the surface widened | judgment | PostToolUse |
| a step's surface keeps its crate files under the ceiling, in one crate — a step past either is refused at the request | enforced | ledger |
| one atomic obligation per step, with a deterministic definition of done | judgment | review |
| a plan's phases are the ledger's phases, and a phase opens with the skeleton it names | enforced | ledger |
| the facades the register carries are used, not rebuilt — a step naming one the register does not carry is refused | enforced | ledger |
| shared behaviour is one injected strategy, declared where the gate can refuse the second copy | enforced | verify |
| every surface a step adds carries its own built-in probe, and a waiver promotes another in the same commit | enforced | bit |
| every decision, strategy selection and configuration read leaves one structured row through the one logging port | enforced | ledger |

The paragraphs below elaborate the same laws for the author's hand; the table is the list, and a fixture holds it equal to the table the standards card renders from, so the laws an agent is told and the laws the gates hold can never be two lists.

**Open with the register.** Before the first step, render the facade register — `karma invoke repo.facades` — and read `docs/facades/FACADES.md`: it answers FROM THE TREE what this repository already provides, and a register the tree has overtaken is refreshed first, because a plan checked against a stale one is checked against a repository nobody has. Every step then declares what it `uses` and what it `extends`; the request judge refuses a use the register does not carry and an extension whose owning territory the step's surface does not reach, so a step that would hand-roll a registered facade is a step to delete.

**Atomic.** Every step is one atomic obligation — SMALL, a single change a reader can hold whole — and DONE has exactly one meaning, a deterministic definition of done: the step's own proof command exiting 0 through /prove in that run. Narration never moves the ledger.

**Red first.** Every step's implementation runs red test first: the failing fixture is written and its failure quoted before any implementation, and the same fixture turning green is what the proof runs. A step whose test cannot first fail is a step to delete.

**Fast proof.** A proof is simple, deterministic, and fast — seconds, not minutes: the step's own filtered fixtures plus at most one live probe. The composed gate (format, lint, the full suite) belongs to landing, not to every proof; a step whose proof needs the whole gate is not atomic — split it.

**Local first.** Everything provable locally is proven locally before anything reaches a remote: fast tests, lint, and build pass on this machine before a push, a PR, or any CI trigger — remote runners confirm, never discover. A failure first seen in CI spent runners and minutes on what the local gate owed.

**Warnings are errors.** Every step's scaffold and proof run with all guardrails enforced: every warning, at every level, is an error — compiler, linter, formatter, test harness, schema, and quality dials alike. A gate weakened, silenced, or suppressed to obtain a pass is a red gate, and a step that needs a warning tolerated is naming work it still owes.

**Goal-proven.** Every plan ships its quality goal prompt: a GOAL-PROMPT file whose completion one deterministic check command detects — red at authoring, exit 0 only when the work is done — registered by reference with goal set --check and --from, hash-verified on every read. The check binds the REQUEST, never the plan: it names an artifact per thing the requester asked for, so a plan that scoped less than was asked goes red instead of certifying itself. A goal that can pass while the request stands unmet is a false verifier, and prose binds nothing.

**Shared behaviour is injected, never re-implemented.** Logging, auditing, instrumentation, health checks — every cross-cutting behaviour — is one strategy behind a port, injected into the services that use it, and declared in `quality.sharedBehaviour.map` so the gate refuses the second copy. A step that would hand-roll behaviour the tree already has is a step to delete.

**Observed.** Every code flow, decision, strategy selection and configuration read a step adds is logged and instrumented through the one injected logging strategy — a row the session report can quote, never a println or a second journal. A step that adds a decision names the row it writes and the fixture that proves the row, or it is not yet a step.

**Short cycles.** Order steps for demonstrable progress: each step leaves the demo measurably nearer, the earliest steps ship observable value, and no step depends on a later one. A step that cannot state what it demonstrates is not yet a step.

**Proof-first decomposition.** Cut the slice proof-first — from its fixtures, never from its files — in this order:

1. Walk the feature into fixture pairs. For each defect it must catch, name the fixture, the case it `fires` on, and the clean case it `spares`.
2. Cut one step per pair — one to three fixtures a step — and give it one proof: a test filter that resolves to exactly those fixtures.
3. Let the surface follow from the fixtures: at most four crate files, all in one crate. A step that reaches a second crate is split before it is declared.
4. Fill the step card. Once the ledger declares `stepTemplate: required`, every open step carries `fixtures` (each with `name`, `fires`, `spares`), `expectedRed` (the assertion the red run will show) and `mutationsPlanned` (at least one per fixture: the `file` and the `from` text the mutation weakens):

```json
{
  "id": "wall-refuses-bare-sleep",
  "proof": "cargo test -p app-hooks --quiet wall_bare_sleep",
  "surface": ["crates/app-hooks/src/wall_sleep.rs", "crates/app-hooks/src/wall_sleep_tests.rs"],
  "fixtures": [
    {"name": "wall_bare_sleep_is_refused", "fires": "sleep 5 outside a poll", "spares": "sleep 1 inside an until loop"}
  ],
  "expectedRed": "assertion failed: refusal.is_some()",
  "mutationsPlanned": [{"file": "crates/app-hooks/src/wall_sleep.rs", "from": "!inside_poll(line)"}]
}
```

5. Judge the draft before declaring it: write the ledger to a file, run `karma ledger check --file <draft>`, and quote its output. Only a verdict naming no violation goes on to `karma ledger add` or `karma ledger phase declare`; a violation is fixed in the draft, never argued past.

The scaffold states this contract at the top of each proposed file: red first, smallest complete change, green on the step's own proof with exit codes checked, one commit per item.
