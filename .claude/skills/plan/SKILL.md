---
name: plan
description: Author an implementation plan under the harness's planning laws, in propose mode — every phase carries its own verifier, and shared behaviour is planned as an injected strategy rather than a second copy. Use when the user says "/plan", asks for an implementation plan, or starts work too large for one ledger slice.
---
Propose (never write without approval) the plan: every file and every edit is presented as a
proposal diff; the user's approval is the write gate. A plan authored here obeys the laws below,
and a plan that cannot satisfy one says so instead of quietly dropping it.

**Open with the register.** Before the first phase, render the facade register —
`karma invoke repo.facades` — and read `docs/facades/FACADES.md`: it answers FROM THE
TREE what this repository already provides, and a register the tree has overtaken is refreshed
first, because a plan checked against a stale one is checked against a repository nobody has.
Every phase then names the facades it uses and the ones it extends; a phase that would
hand-roll a registered facade is a phase to delete, and an extension carries the behaviour's
owning territory on the phase's surface.

**A plan's phases are the ledger's phases.** There is no second planning document: the phases
this plan proposes are declared into the ledger with `karma ledger phase declare`, each
phase opens with the skeleton step it names, and a phase closes only when that skeleton's proof
is green. A plan whose phases exist only in prose has named work no verb can move, and every
later reading of "which phase are we in" would answer from memory.

**Verified, not narrated.** Every phase names the one check command that proves it — red before
the work, exit 0 after. Prose binds nothing; a phase whose completion no command can detect is
not a phase. That command is the phase's deterministic definition of done, and a phase is
SMALL: one obligation, one filtered check, seconds.

**Contracts as barriers, small parts.** A step's logic is proven in the LIGHTEST crate (or
package or module) that owns the contract or port it depends on: contract and port crates build
in seconds, and a heavy service crate only composes — it wires the strategy in, and only that
wiring is proven there. So for each step the plan asks which contract or port its logic needs,
and places the logic and its fixture beside it; a step stays small — one obligation, one light
crate, a fixture that builds in seconds. Each integration fixture is named after the step's
proof filter (`crates/<c>/tests/<filter>.rs`), so the proof runs only that fixture's program
(`--test <filter>`, inferred even when the surface lists just the tests directory). Measured:
one step's logic needed only a store port but was proven in a heavy service crate, and every
red, proof and mutation run relinked 141 test programs, eight-plus minutes each; the same
fixture beside the port builds in seconds. Owner ruling, 2026-10-22.

**Shared behaviour is injected, never re-implemented.** Logging, auditing, instrumentation,
metrics, health checks, and every other cross-cutting behaviour is planned ONCE as a strategy
behind a port, injected into the services that use it. A phase that would hand-roll a behaviour
the tree already has is a phase to delete, and the plan says which existing strategy the work
takes instead. Where the plan introduces new shared behaviour it names three things: the
strategy, the port, and the injection site.

**The DRY gate is declared, not hoped for.** A plan touching shared behaviour declares the
concern in `quality.sharedBehaviour.map` — its call prefix and its one owning module — in the
same phase that introduces it, so `quality.check` reports every later copy and `quality.gate`
at block refuses it. An undeclared concern leaves the dimension `unsupported`: a recorded gap,
which the plan states out loud rather than reading as a pass.

**Smallest complete change.** Each phase is the smallest change that satisfies its own
obligation, and no phase weakens a test, type, schema, threshold, or gate to obtain a pass.

**Ordered for demonstrable progress.** The earliest phases ship observable value, each phase
leaves the demo measurably nearer, and no phase depends on a later one.

**Local first.** Everything provable locally is proven locally: the plan's checks run on this
machine through `scripts/local-ci.sh` before anything reaches a remote — remote runners confirm,
never discover.

**Observed, not assumed.** Every code flow, decision, strategy selection and configuration
read a phase introduces is logged and instrumented through the one injected logging strategy,
and the phase names the row it writes beside the fixture that proves it; a decision nobody can
read back afterwards is a phase that did not happen.

**Proof-first decomposition.** Each phase is cut into steps proof-first — from its fixtures,
never from its files — in this order:

1. Walk the phase into fixture pairs. For each defect it must catch, name the fixture, the case
   it `fires` on, and the clean case it `spares`.
2. Cut one step per pair — one to three fixtures a step — and give it one proof: a test filter
   that resolves to exactly those fixtures.
3. Let the surface follow from the fixtures: at most four crate files, all in one crate. A step
   that reaches a second crate is split before it is declared.
4. Fill the step card. Once the ledger declares `stepTemplate: required`, every open step
   carries `fixtures` (each with `name`, `fires`, `spares`), `expectedRed` (the assertion the
   red run will show) and `mutationsPlanned` (at least one per fixture: the `file` and the
   `from` text the mutation weakens):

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

5. Judge the draft before declaring it: write the ledger to a file, run
   `karma ledger check --file <draft>`, and quote its output. Only a verdict naming no
   violation goes on to `karma ledger phase declare`; a violation is fixed in the draft, never
   argued past.

The plan hands off to the ledger: each phase becomes a slice authored through `/slice-scaffold`
under the ledger laws, and each step closes only through `/prove`.
