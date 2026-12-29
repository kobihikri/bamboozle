# Authoring a ledger

A ledger is the plan, and the plan is a product: it names the one target a
session may move, the proof that moves it, and what the owner will see. Author
it from the form below — `karma ledger new --slug <slug> --slice
'<what this slice delivers>'` writes exactly that form, already conforming,
and every later change goes through `ledger request` rather than an editor.

## What a step's fields mean

A step has two kinds of field, and confusing them is the mistake this page
exists to prevent. The AUTHORED fields are the ones a person writes, and they
are the whole content of a plan. The RECORDED fields are written by verbs and
must never be typed by hand: a hand-written red proves nothing, and a
hand-written proof time measures nothing.

| Field | Authored or recorded | What it must say |
|---|---|---|
| `id` | authored | The step's name, in kebab-case, stable forever: journals, mutation rows and rulings all point at it. |
| `title` | authored | ONE obligation, stated so a reader outside the work can tell whether it was met. Not a task list. |
| `status` | authored once, then recorded | `open`, `current` or `done`. Exactly one step is `current`; only `prove` moves it to `done`. |
| `proof` | authored | The command whose exit 0 IS the definition of done. A filtered test run, a probe, a script — never prose. |
| `mutation` | authored | The mutation-verify filter this step's pairs answer to, when it differs from the proof's own filter. |
| `demo` | authored | What the owner can see work when the step closes. Required on an open step once phases are declared. |
| `phase` | authored | The declared phase this step belongs to. Its steps stand contiguous and in declared order. |
| `after` | authored | The step ids this step depends on. Each must stand EARLIER in the ledger and in the same or an earlier phase; a cycle is unrepresentable. |
| `consumes` | authored | The contracts this step reads — interfaces, schemas or files another step produces. Required on every step a request adds or a phase declaration lists; an empty list is a stated choice, never an omission. |
| `produces` | authored | The contracts this step establishes for other steps to consume. Required alike; an empty list says the step produces none. |
| `surface` | authored | The paths this step may touch. An edit outside them is a detour to land, shelve, or widen the surface for. |
| `uses` | authored | The facades from the register this step uses. A name the register does not carry is refused when the request is judged. |
| `extends` | authored | The declared shared behaviours this step extends. Each needs a surface entry inside that behaviour's territory, and occupying a behaviour's territory without declaring the extension is refused. |
| `flow` | authored | The step's flow in the project's own shape, held to the schema the project declares under `ledger.flowSchema`. Left out where a project declares no flow. |
| `proofs` | authored | The halves the step's one proof runs, by name, each with the `redId` it declares; a red naming a half and its own red id is the step's declared red, anything else is foreign to it. |
| `bit` | authored | The built-in tests this step adds: each names a seam and the probe row that exercises it. |
| `observability` | authored | The rows this step's flow writes through the one logging port: kind, source, event, seam, the fixture that reads the row back, and the fixture proving the negative path writes none. |
| `fixtures` | authored | The step's fixture pair: one to three entries, each with its `name`, the case it `fires` on and the clean case it `spares`. One obligation is one pair; a fixture that needs more files than the surface ceiling is testing two things, so the fixture is split, never the title. |
| `expectedRed` | authored | The assertion the red run will show before the work. A red that shows something else is foreign to the step. |
| `mutationsPlanned` | authored | One planned row per fixture at least: the `file` and the `from` text the mutation will weaken. Each becomes a row of `data/mutations/<id>.json` when the step closes. |
| `red` | recorded | Stamped by `ledger red`: the proof run BEFORE the work and seen to fail, with the surface digest it failed on. |
| `provenInMs`, `fixturesMs` | recorded | Stamped by `prove`. The fixtures' own time is what the budget judges; the difference is the build and the loader. |
| `inferenceTokens`, `toolCalls`, `retainedBytes`, `rebuilds` | recorded | Stamped by `prove` from the journals, or absent with `inferenceUnmeasured` naming why. |
| `closedEvidence` | recorded | What the closing run showed. |
| `parked`, `rulings` | recorded | Written by `ledger park` and `ledger decide`. A parked step stays current; a ruling is kept after it un-parks. |

A ledger that declares `"stepTemplate": "required"` at its top level holds every OPEN step to the
three authored template fields above: `ledger add`, `ledger request`, `ledger check --file`, the
doctor and `prove` read one law and name the field a step lacks. A ledger declaring nothing judges
only the template a step chooses to carry, so a ledger authored before the template keeps conforming.

A ledger that declares `"contractCard": "required"` holds every step not yet done whose surface
holds a production file to a `contract` card or to `"exempt": "<kind>"`, the kind one of the
ledger's `contractExemptKinds`; a step over tests and documents alone owes neither. What counts as
a test is `contractTestPatterns` — `*suffix`, `head*tail` read against the path's last segment, or
`dir/**` — shipped for every language the harness tables and declared here for any other, so the
law binds any language alike; `*.md` is never production. The `contractFirst` wall refuses the
write itself while the current step is unbound.

Under a required card, `contractCardSince` names the step the card counts from, so a ledger adopts
the law without reopening its history, and a `declare` request writes the four ledger-level keys
through the one write path; the exempt kinds are closed at `release`, `docs` and `ledger`. A card's
record names its schemas by path and digest under `data.schemas`, each schema its input and output
`validators` deriving from the schema's digest, its `ports` doubled on the surface, and the
`runsFile` whose PASS rows close the step case by case.

## The recurring step kinds

Most slices need the same steps, and a slice that discovers them late pays for
them late: the release nobody planned lands unproven, the mirror nobody planned
diverges, and the memory nobody planned is lost with the session. These kinds
are written here so a plan STARTS with them rather than growing them, and each
carries the shape of its own proof. The form below already holds the five that
every slice ends with, plus the one every slice opens with.

| Kind | When it belongs in a plan | The shape of its proof |
|---|---|---|
| green-tree preflight | First, always. A slice that starts on a red tree cannot tell its own failures from the ones it inherited. | `sh scripts/local-ci.sh` |
| research | Before any unfamiliar technology or pattern is used, so practice comes from the sources and not from recollection. | `cargo run -q -p karma-cli -- invoke research.recall --args '{"query":"<the topic>"}'` |
| technology skill | With every technology that arrives: the skill written from its literature, its owner surface declared, its check named. | `cargo test -p karma-capabilities --quiet adoption` |
| spec gate | Where a specification governs the work, so the document and the code cannot drift apart unnoticed. | `cargo run -q -p karma-cli -- proof-filter <the spec's own filter>` |
| register closure | Whenever the slice adds a capability, verb, hook family, skill or agent — the facade register is re-rendered so the next plan reads the truth. | `cargo run -q -p karma-cli -- invoke repo.facades` |
| mirror | Whenever an installed authored surface changes, so its shipped twin changes in the same commit. | `cargo run -q -p karma-cli -- proof-filter mirror` |
| consumer probe | Before a release is believed: the harness run against a repository that is not its own. | `cargo run -q -p karma-cli -- dogfood field <a consumer repository>` |
| cleanup | Wherever the slice leaves scaffolding: a step that deletes it, so the temporary never becomes the house style. | `cargo run -q -p karma-cli -- proof-filter <the fixture that refuses the scaffolding>` |
| goal set | Where the session's own target must bind, because prose binds nothing and a goal is a command that exits 0. | `cargo run -q -p karma-cli -- goal check` |
| release | Where the slice ships: the version moved, the artifact built, the release probed. | `sh scripts/local-ci.sh && cargo run -q -p karma-cli -- update --check` |
| memory | At the end, for what the next session cannot re-derive from the tree: a ruling, a measured cost, a host pathology. | `cargo run -q -p karma-cli -- proof-filter <the fixture that reads the record back>` |
| land | Last. Explicit paths committed, the gate green before the push, nothing swept. | `sh scripts/local-ci.sh` |

## The form

A slice opens by proving the tree is green, then walks the WHOLE PATH end to
end with stubs before any phase fills it, and ends with the steps every slice
ends with. That is why the form has three phases and not one: the parts a plan
always needs are already there, and what is left to author is the middle.

```json
{
  "slice": "SLICE",
  "skeleton": "preflight",
  "phases": [
    {
      "id": "preflight",
      "title": "The tree is green before the slice starts, so this slice's failures are its own",
      "demo": "the gate is green on the tree this slice begins from, and its verdict is recorded",
      "skeleton": "SLUG-preflight"
    },
    {
      "id": "skeleton",
      "title": "The whole path walked end to end with stubs, so every later phase fills a seam that already exists",
      "demo": "WHAT THE OWNER CAN SEE WORK when this phase closes — one sentence, in the owner's words",
      "skeleton": "SLUG-skeleton"
    },
    {
      "id": "closing",
      "title": "The steps every slice ends with: the register refreshed, the mirrors held, the release probed, what was learned recorded, the work landed",
      "demo": "the register describes this tree, every shipped twin matches its installed copy, the release is installed and probed, and the whole slice stands pushed",
      "skeleton": "SLUG-register"
    }
  ],
  "steps": [
    {
      "id": "SLUG-preflight",
      "title": "The tree is green before this slice writes a line",
      "status": "current",
      "proof": "sh scripts/local-ci.sh",
      "demo": "the gate answers green on the tree this slice begins from",
      "phase": "preflight",
      "after": [],
      "consumes": [],
      "produces": [],
      "surface": [],
      "uses": [],
      "extends": [],
      "bit": [],
      "observability": []
    },
    {
      "id": "SLUG-skeleton",
      "title": "ONE obligation, stated so a reader outside the work can tell whether it was met",
      "status": "open",
      "proof": "cargo run -q -p karma-cli -- proof-filter THE_FILTER_THIS_STEPS_FIXTURES_ANSWER_TO",
      "demo": "WHAT THE OWNER CAN SEE WORK when this step closes",
      "phase": "skeleton",
      "after": ["SLUG-preflight"],
      "consumes": [],
      "produces": [],
      "surface": [],
      "uses": [],
      "extends": [],
      "bit": [],
      "observability": []
    },
    {
      "id": "SLUG-register",
      "title": "The facade register describes this tree again, so the next plan reads the truth",
      "status": "open",
      "proof": "cargo run -q -p karma-cli -- proof-filter repo_facades_stale",
      "demo": "the doctor's register row is green at the address this tree carries",
      "phase": "closing",
      "after": ["SLUG-skeleton"],
      "consumes": [],
      "produces": [],
      "surface": [],
      "uses": ["repo.facades"],
      "extends": [],
      "bit": [],
      "observability": []
    },
    {
      "id": "SLUG-mirror",
      "title": "Every installed authored surface this slice changed matches its shipped twin",
      "status": "open",
      "proof": "cargo run -q -p karma-cli -- proof-filter mirror",
      "demo": "each shipped template is byte-equal to the copy this repository loads",
      "phase": "closing",
      "after": ["SLUG-register"],
      "consumes": [],
      "produces": [],
      "surface": [],
      "uses": [],
      "extends": [],
      "bit": [],
      "observability": []
    },
    {
      "id": "SLUG-release",
      "title": "The slice ships: the version moved, the artifact built, the release probed against a repository that is not its own",
      "status": "open",
      "proof": "sh scripts/local-ci.sh && cargo run -q -p karma-cli -- update --check",
      "demo": "the new version is installed and answers for a consumer repository",
      "phase": "closing",
      "after": ["SLUG-mirror"],
      "consumes": [],
      "produces": [],
      "surface": [],
      "uses": [],
      "extends": [],
      "bit": [],
      "observability": []
    },
    {
      "id": "SLUG-memory",
      "title": "What the next session cannot re-derive from this tree is recorded where it will be read",
      "status": "open",
      "proof": "cargo run -q -p karma-cli -- proof-filter THE_FIXTURE_THAT_READS_THE_RECORD_BACK",
      "demo": "the record answers the question that cost this slice the most time",
      "phase": "closing",
      "after": ["SLUG-release"],
      "consumes": [],
      "produces": [],
      "surface": [],
      "uses": [],
      "extends": [],
      "bit": [],
      "observability": []
    },
    {
      "id": "SLUG-land",
      "title": "Explicit paths committed with the gate green before the push, nothing swept",
      "status": "open",
      "proof": "sh scripts/local-ci.sh",
      "demo": "the whole slice stands pushed and the gate is green on what was pushed",
      "phase": "closing",
      "after": ["SLUG-memory"],
      "consumes": [],
      "produces": [],
      "surface": [],
      "uses": ["land.commit"],
      "extends": [],
      "bit": [],
      "observability": []
    }
  ]
}
```

`SLUG` and `SLICE` are the only substitutions the verb makes. Everything in
capitals is yours to replace before the first `ledger red`; leave the empty
arrays empty until the step actually adds a probe, a logged row, a facade or an
extension, and declare the surface before the first edit, because an edit off a
surface nobody declared is a detour by definition. A closing step a slice does
not need is REMOVED through `ledger request` with the ruling that says why —
never left standing as a step nobody will do.
