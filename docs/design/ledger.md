# The guided-screen ledger, designed whole

A proposal, 2026-12-30, awaiting the owner. It follows
`.claude/rules/contract-first-tests.md`: top-down, facade and contract first,
tests only against facade contracts, 100% coverage earned through them. It
replaces the two bottom-up steps built the same day, whose code is kept only
where a contract below needs it.

## The facades

Ten, and no test may reach anything else. Each gets one contract document
under `docs/contracts/` and one contract suite; a port's suite runs against
every strategy of that port, so a new vendor adds no new tests, only a new
row to the suite's list.

| # | Facade | Where | Its contract, in one line |
|---|---|---|---|
| 1 | The command | `bamboozle` binary | arguments in; exit code, lines, files in Studio's folder and an audit file out |
| 2 | The run | `bamboozle_run::run(task, ports)` | the main algorithm: states visited follow the state table; a write only after an approved review; a result that reconciles |
| 3 | Studio locator | port | where Studio keeps its data, its printers, whether it runs; refuses with "no Studio" |
| 4 | Catalogue | port, one strategy per vendor | hosts, licence, offers for given printers, one preset; names in `<vendor> <material> @<printer> <nozzle>` form |
| 5 | Acquisition | port: fetch, bring | a vendor's package as bytes with its source; says whose files they are before moving; a refused fetch offers bring |
| 6 | Preset writer | port: Studio's folder, dry run | applies one change, verifies a plan; never touches what it did not install; dry run writes nothing |
| 7 | Recorder | port: audit file | keeps every record in order; answers what this tool installed; names its file |
| 8 | Face | port: guided screen, plain lines | announce, choose, review, progress, result; plain lines say the same sentences |
| 9 | The screen | `bamboozle_tui::draw(view, frame)` | the committee's twelve criteria on the drawn text, at any size |
| 10 | Clock and glyphs | ports | the time a record carries; the mark for each state, with an ASCII twin |

The measuring wrapper and the table of moves are not facades. They are
reached only through the run (2): its contract says every port call leaves
one record with bytes and microseconds, and that states follow the table.

## Coverage

`cargo llvm-cov --workspace --fail-under-lines 100`, with one excluded file
per binary crate holding the lines that enter a real terminal or process.
Measured before this work: 96.13% of lines, 73 of 1,886 missed.

The owner ruled when each guardrail runs. Tests on contracts and declared
exports are held by every build. Coverage runs the whole suite under
instrumentation, so it is run at the close of each phase: the last step of
phases 3 to 6 is followed by `sh scripts/check-coverage.sh --report --missed
N` with N no larger than at the phase before, and phase 7 brings N to zero.

## Phases and steps

**Superseded on 2026-12-30.** The list below is the first design. The plan in
force is the ledger itself, read as `docs/design/ledger-steps.md` (rendered by
`jq -r -f scripts/ledger-page.jq docs/bamboozle-guided-path/ledger.json`):
ten phases from the ground to production, with the screens drawn and approved
by the owner before the rest is built on them.

Every step's proof is a contract suite (or a check script where the promise
is about the tree). A step that writes production code names its contract.

### 1. Ground
1. `names-are-bamboozle` — the crates are `bamboozle-*`; a check refuses `bfi` in a crate name or path.
2. `coverage-is-measured` — the gate prints the coverage figure and the excluded files; it does not fail yet.
3. `exports-are-the-facades` — a check holds each crate's public items equal to the facades it declares.

### 2. Contracts declared (the skeleton: every facade exists and refuses)
4. `contracts-are-written` — ten documents under `docs/contracts/`, each clause numbered; a check holds that every clause is cited by a test or by an open step.
   Then, by the owner's ruling that the build itself must fail on a broken guardrail: `build-fails-on-a-test-off-contract` and `build-fails-on-an-undeclared-export`.
5. `facades-exist-and-refuse` — every facade compiles and answers "not built". Done as thirteen steps, one per port or group of words (`docs/traceability/ports-are-declared.md`), and the umbrella step removed with its ruling. The contract suites arrive with the steps that owe their clauses.

### 3. The command and the run, on stand-ins
6. `run-visits-the-states` — run suite: the happy path, back from review, quit, Studio open then closed.
7. `run-writes-only-after-review` — run suite: no writer call before approval, in any order of events.
8. `run-records-every-call` — run suite: one record per port call, with bytes, microseconds and outcome.
9. `run-reconciles-its-result` — run suite: planned, done, failed, not tried; partial failure and retry.
10. `command-runs-plain` — command suite: flags choose, `--yes` applies, without it the plan is printed and nothing written.
11. `command-dry-run-writes-nothing` — command suite.
12. `command-exits-by-outcome` — command suite: 0 done, 1 something failed, 2 Studio open, 3 bad usage.

### 4. Studio
13. `locator-finds-studio` — locator suite on macOS, Windows and Linux layouts; the existing code moves behind the port.
14. `writer-applies-and-verifies` — writer suite: add, remove, collision, cloud copy outranked.
15. `writer-dry-run-is-a-strategy` — the same suite, second row; asserts nothing changed on disk.
16. `recorder-keeps-the-audit` — recorder suite: order, fields, the file's place, what was installed.

### 5. Vendors
17. `catalogue-polymaker-holds-the-contract` — catalogue suite, first row; Polymaker moves behind the port.
18. `acquisition-fetches` — acquisition suite against a local server: bytes, source, limits.
19. `acquisition-brings` — the same suite, second row: a package found in a folder.
20. `acquisition-says-whose-files` — both rows: the manufacturer sentence precedes any move; a refused fetch offers bring.
21. `catalogue-esun-holds-the-contract` — catalogue suite, second row, from a fixture shaped like eSUN's package.

### 6. The screen
22. `ratatui-is-pinned` — the dependency enters `bamboozle-tui`; the adoption check is green.
23. `screen-asks-one-question` — screen suite, criteria 1 and 2.
24. `screen-looks-and-names-hosts` — criteria 3, 4, 5.
25. `screen-chooses` — families, ticks, nozzle sizes, find.
26. `screen-reviews` — criteria 6, 7, 10.
27. `screen-applies-and-ends` — criteria 8, 9.
28. `screen-follows-the-window` — resize in every state; 60x16; smaller.
29. `screen-needs-no-colour` — criteria 11, 12; the ASCII twin.
30. `face-plain-says-the-same` — face suite: both rows produce the same sentences.
31. `command-opens-the-screen` — command suite in a pseudo-terminal: the guided path end to end.

### 7. Debt and the gate
32. `old-tests-stand-behind-contracts` — every test that reaches past a facade is moved onto a clause or removed.
33. `uncovered-lines-are-gone` — each line no contract reaches gains a clause or is deleted.
34. `coverage-gate-fails-under-100` — the local gate and the release workflow refuse less.

### 8. Release
35. `readme-shows-the-guided-screen` — use case text, two vendors, the film re-recorded.
36. `guided-screen-land` — version 0.5.0, gate green, pushed, release built.

## How the steps enter the ledger

The live ledger is `docs/bamboozle-guided-path/ledger.json`. It refuses a
step whose proof is a test of a crate that does not build yet, so steps 1
to 5 were entered at once and steps 6 to 36 are entered, with the proofs
written here, when step 5 has made every facade and every contract suite
exist.

## What happens to today's two steps

The ledger opened today is retired with a ruling. `measured` and the table
of moves stay as private code of the run; their two test files are deleted
when step 6 and step 8 cover the same promises through the run's contract.
