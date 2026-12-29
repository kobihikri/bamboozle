---
name: karma-cli-shapes
description: The argument shapes of the karma verbs a session drives the ledger and the install with — ledger add, request (every kind), park, decide, red, phase declare, reconcile, new, mutation verify, prove, update, authoring, bit — quoted from the binary's own help, with the request judge's caps and refusals. Load before writing a ledger request file, before any `karma ledger` verb, and when a request is refused.
---

Every usage line below is quoted from `karma <verb> --help` (karma 3.1.0). When the installed
binary disagrees with this page, the binary wins: run the same `--help` and trust its answer.
The table under "Every usage line" is generated from the parser by `karma rules shapes`, so it
cannot drift from the binary that rendered it.

## The ledger verbs

| Verb | Usage (quoted) | What it takes |
|---|---|---|
| add | `karma ledger add [OPTIONS] --from <FROM>` | `--after <AFTER>` "The existing step id the new one lands after; absent only for the first step of an empty ledger, which lands current"; "The file holding the new step as a JSON object"; `--phase <PHASE>` "accepted only at a phase boundary; its predecessor's phase when absent" |
| request | `karma ledger request --from <FROM>` | "The file holding the request as a JSON object" |
| park | `karma ledger park [OPTIONS] --question <QUESTION>` | "The question that blocks the step"; `--lane <LANE>`; `--step <STEP>` "A step not done to park instead of the current one; the pointer never moves" |
| decide | `karma ledger decide [OPTIONS] --answer <ANSWER>` | "The answer that unblocks the step"; `--lane <LANE>`; `--step <STEP>` "A parked step to rule on instead of the current one" |
| red | `karma ledger red [OPTIONS]` | "Run the current step's proof BEFORE the work and stamp the red on the step; a pass, a vacuous run and a broken build are refused"; `--lane <LANE>` |
| phase declare | `karma ledger phase declare --from <FROM>` | "each phase's id, title, demo and its step ids in ledger order; every step assigned exactly once" |
| reconcile | `karma ledger reconcile` | no arguments: "Admit a hand edit: re-validate the ledger, record the edit, and re-stamp" |
| new | `karma ledger new [OPTIONS] --slice <SLICE>` | `--slug <SLUG>` "The slug the ledger's directory is named for", needed unless `--path` is given; `--path <PATH>` "Where the ledger is written, relative to the repository"; `--bare` "Write only what was asked: the slice and an empty step list" |
| retire | `karma ledger retire [OPTIONS] --ruling <RULING>` | "The ruling that replaces the plan"; `--file <FILE>` "The ledger file to retire, relative to the repository; the live ledger when absent". No step is left current and every writer refuses the ledger afterwards |

Every ledger verb takes `--ledger <path>` (relative to the repository) to read and write a second ledger exactly as the live one; a request file may name its own `"ledger"`.

`--lane <LANE>` (on park, decide, red and prove) is "A step of the lane to act on: that lane's
current alone is touched; with lanes in flight, a verb naming none is refused".

Read-only siblings: `karma ledger show`, `karma ledger current`, `karma ledger walk`,
`karma ledger graph [--step <ID>] [--contract <NAME>]` (waves, critical path, lanes, and for a
step its ancestors, descendants and blockers; a cycle is refused by name),
`karma ledger preflight`, `karma ledger lanes`, `karma ledger requests` (the parked-request
queue), `karma ledger check [--step <id>]`, `karma ledger check --all [--deadline-ms <MS>]`
("Replay every closed step's proof in order, one row per step"), and
`karma ledger check --file <FILE>`, which judges any ledger file, live or not, by the write
gate's judges and the shape law.

Siblings that write: `karma ledger census` ("Run every open step's proof once and record each
answer as a row"), `karma ledger halt` ("red and prove run the check first and refuse by its name
until it exits 0, when the halt lifts"), and `karma ledger claim` ("Claim a lane for a session; a
claim sharing a path or a step with another session's claim is refused, naming both").

### The files they read

- `ledger add --from`: ONE step object. The ledger contract requires `id`, `title`, `status`
  and `proof`; `status` is one of `open`, `current`, `done` — give `open`. A step may also carry
  `flow`, held to the schema file the project declares under `ledger.flowSchema`, and `proofs`,
  one entry per half, each with its `redId`.
- `ledger phase declare --from`: `{"phases":[{"id":…,"title":…,"demo":…,"steps":[ids…]}]}`.
  Every step id appears in exactly one phase, in ledger order, and each phase's FIRST listed
  step is its skeleton.
- `ledger request --from`: one request object, held first to `schema/ledger-request.schema.json`
  (no key outside it is accepted).
- Contract-first keys: a ledger declaring `"contractCard": "required"` refuses an undone step over
  a production file that carries neither `contract` nor `"exempt": "<kind>"` with the kind listed
  under `contractExemptKinds`; `contractTestPatterns` declares what counts as a test (`*suffix`,
  `head*tail` on the last segment, `dir/**`), shipped defaults covering every tabled language.
  A request's proposed step may carry `exempt`; `fixtures` enter only through `ledger add`.

## The request

Required: `kind`, `reason`, `law`. Optional: `target`, `ruling`, `fields`, `phase`, `steps`,
`bit`, `observability`. The kinds: `add`, `split`, `narrow`, `widen`, `reorder-open`,
`retitle`, `add-phase`, `declare-bit`, `declare-observability`, `set`, `remove`, `insert`, `move`, `batch`,
`set-phase`, `set-current`, `declare`.

Judged for every kind, in this order, and refused at the first failure:

1. The shape against the schema.
2. `reason` must CONTAIN `exec-` (a run id), `sha256:` (a digest), or a `path:line` naming a
   file the tree tracks at a line it has. A reason citing only path:lines that do not resolve is
   refused naming the first and why.
3. `narrow` and `remove` need a `ruling`.
4. A `done` target is never touched (only `add` and the declaring kinds may name one).
5. Every kind but `reorder-open`, `remove`, `set`, `set-phase`, `set-current`, `declare`, `widen`, `narrow`
   and the two declaring kinds must propose at least one step.
6. Each proposed step: its `id` must not already stand; `title` at most 240 characters; `proof`
   at most TWO segments — one `&&` at most; each `surface` entry must match a file in the tree,
   and a surface spelling the whole crates tree is refused. A project may lower these caps; a
   request never raises them.
7. The surface holds at most 4 crate files, in one crate. A crate the project lists in
   `ledger.step.testCrates` rides with the crate it proves: it is left out of the crate count,
   and its files still count toward the 4.

| Kind | Shape | Rule |
|---|---|---|
| add | `target` = the step it lands after; `steps: [ {id, title, proof, …} ]` | the steps land after the target, forced `open` |
| add-phase | `target` = an EXISTING phase id; `phase: {id, title, demo, skeleton}`; `steps` | the phase id must be new, and the first proposed step's id must equal `skeleton` |
| retitle | `target`; `steps: [ {id, title, proof} ]` | only the first proposed step's `title` is written onto the target. Its `id` is judged like any proposed step, so it must be a FRESH id that stands nowhere — the target's own id is refused as a duplicate — and its `proof` must fit the cap, though neither is written |
| set | `target`; `fields` with any of `demo`, `surface`, `after`, `awaits`, `mutation` | never `id`, `status` or `proof`; an empty `fields` is refused, and so is a field a set never writes, by name; `awaits` is a list of `{repository, step}`, and where the repository declares a fleet each wait must resolve against it; `mutation` is written only while the step carries no stamped red, then held like the proof |
| set-phase | `target` = a phase id; `fields` with any of `title`, `demo`, `skeleton` | rewrites the phase alone, never its `id`; a `skeleton` is judged by the skeleton-first law against the live steps and the archive together, so only the phase's first step stands; an unknown phase is refused by name |
| set-current | `target` = an open step; no `fields`, no `steps` | the flight moves to the target and the step in flight reopens; a target whose `after` still waits on an unclosed step is refused naming it |
| declare | no `target`; `fields` with any of `contractCard`, `contractExemptKinds`, `contractTestPatterns`, `contractCardSince` | writes the named keys at the ledger's top level and touches no step; an empty `fields` is refused, and any other key is refused naming the four |
| widen | `target`; `fields: {"surface": [ … ]}` | the list REPLACES the surface: carry every entry the step holds plus the new ones — an entry left out is a drop, refused without a `ruling` |
| remove | `target`; `ruling` | deletes the target, the step in flight and a phase's skeleton included: the step now standing where it stood takes the flight and the skeleton pointer. A step another step still names in its `after` cannot go first — remove in reverse-dependency order — and a phase left with no step is refused |
| insert | `target` = the step it lands BEFORE; `steps: [ {id, title, proof, …} ]` | each joiner is marked `inserted` and takes the target's phase; when the target was in flight the first joiner takes the flight, and when it opened its phase the phase points at the joiner. Insert then remove returns the ledger to its starting bytes |
| move | `target` = the step the block lands BEFORE; `moving: [ids…]` | the named steps are carried whole, in the order named, and take the target's phase; they are not proposals, so their surfaces are not judged against the tree again. A closed step, an unknown one, or the anchor itself is refused
| batch | `requests: [ {request}, … ]` | each request is judged and applied in order against the ledger the earlier ones left; the first refusal stops the whole batch, names the request by its place, and nothing is written. An empty or nested batch is refused

`split` replaces its target with the proposed steps (the first inherits `current`);
`reorder-open` moves its target to the tail of its phase; `narrow` rewrites the surface and
needs a `ruling`; `declare-bit` needs `bit: {seam, probe}`; `declare-observability` needs
`observability: {kind, source, event, seam, fixture, negative}`.

A step's `proof` is never rewritten by any kind. A bad proof is replaced by adding a new step,
moving what depends on the old one, then removing it with a ruling.

## The other verbs

| Verb | Usage (quoted) | What it does |
|---|---|---|
| mutation verify | `karma mutation verify <FILTER>` | "Apply each recorded mutation whose fixture matches the filter and demand it turn red; a zero-match filter is a refusal" |
| prove | `karma prove [OPTIONS]` | "Run the current ledger step's proof; only exit zero moves the pointer"; `--lane <LANE>` |
| update | `karma update [OPTIONS]` | "Rewrite ONLY untouched-stale installed files to this binary's shipped bytes"; `--check` "Compare the running version against the newest release"; `--install` "only after its published sha256 matches the bytes that arrived" |
| authoring | `karma authoring [OPTIONS]` | "Judge every authored surface — skills, agents, rules, hooks — against the shipped authoring schema; exit 1 names what to rewrite"; `--rewrite` "First write `cacheTtl: 1h` under `experimental:` onto every agent lacking it, then judge" |
| bit | `karma bit [SEAM]` | "Every built-in-test probe run against the installed binary, one row per seam"; `[SEAM]` "One seam to run alone, e.g. `capability:host.disk`" |

## Every usage line

<!-- usage-lines:begin — generated from the parser; regenerate via karma rules shapes, never by hand -->
| Command | Usage |
|---|---|
| `karma ledger new` | `karma ledger new [OPTIONS] --slice <SLICE>` |
| `karma ledger park` | `karma ledger park [OPTIONS] --question <QUESTION>` |
| `karma ledger decide` | `karma ledger decide [OPTIONS] --answer <ANSWER>` |
| `karma ledger reconcile` | `karma ledger reconcile` |
| `karma ledger retire` | `karma ledger retire [OPTIONS] --ruling <RULING>` |
| `karma ledger preflight` | `karma ledger preflight` |
| `karma ledger request` | `karma ledger request --from <FROM>` |
| `karma ledger requests park` | `karma ledger requests park --from <FROM>` |
| `karma ledger show` | `karma ledger show` |
| `karma ledger current` | `karma ledger current` |
| `karma ledger add` | `karma ledger add [OPTIONS] --from <FROM>` |
| `karma ledger phase declare` | `karma ledger phase declare --from <FROM>` |
| `karma ledger red` | `karma ledger red [OPTIONS]` |
| `karma ledger census` | `karma ledger census` |
| `karma ledger halt` | `karma ledger halt --check <CHECK> --reason <REASON>` |
| `karma ledger walk` | `karma ledger walk` |
| `karma ledger lanes` | `karma ledger lanes` |
| `karma ledger claim` | `karma ledger claim [OPTIONS] --session <SESSION>` |
| `karma ledger graph` | `karma ledger graph [OPTIONS]` |
| `karma ledger check` | `karma ledger check [OPTIONS]` |
| `karma mutation verify` | `karma mutation verify <FILTER>` |
| `karma prove` | `karma prove [OPTIONS]` |
| `karma update` | `karma update [OPTIONS]` |
| `karma authoring` | `karma authoring [OPTIONS]` |
| `karma bit` | `karma bit [SEAM]` |
| `karma rules reply` | `karma rules reply` |
| `karma rules process` | `karma rules process` |
| `karma rules readme` | `karma rules readme` |
| `karma rules usage` | `karma rules usage` |
| `karma rules shapes` | `karma rules shapes` |
| `karma rules context` | `karma rules context` |
<!-- usage-lines:end -->

## Sources

- `karma --help`, `karma ledger --help`, and `--help` of each verb above, run 2026-10-20 against
  the tree binary 3.1.0 (e52a85a7ea95) on the proof host (exec-1792524502037)
- `crates/karma-cli/src/cli_subactions.rs` (the ledger, phase and mutation sub-actions) and
  `crates/karma-cli/src/cli_verbs_table.rs` (the top-level verbs)
- `schema/ledger-request.schema.json`, `schema/ledger.schema.json`
- `crates/karma-contracts/src/ledger_request.rs`, `ledger_request_gate.rs`,
  `ledger_request_kinds.rs`, `ledger_request_caps.rs`, `ledger_request_fields.rs`,
  `ledger_request_phase.rs`, `ledger_request_apply.rs`, `ledger_request_refusal.rs`,
  `ledger_phase_declare.rs`
