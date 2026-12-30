# Tests are written against facade contracts, and against nothing else

Owner ruling, 2026-12-30. This rule is strict: it binds every plan, every ledger step and
every test in this repository.

Work proceeds top-down and contract first. A facade is declared, then its contract, then the
tests of that contract, then the code that makes them pass. Never the other way round.

## The law

1. **A facade is a named entry the outside world calls.** It is declared before anything
   behind it exists, with a contract: what it takes, what it answers, what it refuses and with
   which reason, and what it leaves behind (files, records). A port a strategy sits behind is a
   facade; a helper, a module's inner function and a private type are not.
2. **A test is written if and only if it has a facade and a contract.** Every test names the
   contract clause it holds. A test with no clause to name is not written; a contract clause
   with no test is a debt the ledger carries as an open step.
3. **Tests reach code only through the facade.** No test calls a function, constructs a type
   or reads a field that the facade's contract does not name. Stand-in strategies are injected
   at the facade's composition site; nothing else is opened for a test's convenience.
4. **Coverage is 100%, earned through the contracts alone.** Every line of production code is
   executed by a contract test. A line no contract test reaches is not covered by adding a
   test of an internal: either the contract is missing a clause, which is then written first,
   or the line serves no contract and is deleted.
5. **Code a test cannot run is isolated and named.** The few lines that enter a real terminal
   or a real process stay in one declared file per crate, kept as thin as a call, and are
   listed where the coverage gate excludes them. Widening that list is a weakening.

## Why

A test of an internal pins the shape of the code instead of its promise. Hundreds of them make
a forest nobody can maintain: every refactor breaks tests that protect nothing a user would
notice, and code survives only because a test mentions it. Tests bound to contracts let the
inside change freely, and a line that no contract needs shows up as uncovered and is removed.
That is how this rule keeps both the tests and the code small.

## What planning owes it

- A ledger for new work opens with its facades and their contracts, and declares
  `"contractCard": "required"`, so a step that writes production code names the contract it
  serves or is refused.
- A step's proof is a contract test. A step whose only possible proof is a test of an
  internal is not yet a step: its facade or its clause is missing.
- Existing tests that reach past a facade are debt, not precedent. They are moved onto a
  contract or removed as the code they pin comes under one; none is added.

## The annotations

- **A facade says which contract it answers to, where it is declared:** a doc line
  `Contract: docs/contracts/<name>.md` above the trait or function. The contract's clauses are
  lines `- **RUN-3** (ledger-step) text`, each id written once.
- **A test says which clauses it holds, on the line above it:** `// contract: RUN-3` or
  `// contract: RUN-3, RUN-4`. A test with no clause to name is not written.
- **What a crate exports is declared** in `docs/contracts/FACADES`, one line an item.

## The strategy pattern, strictly

Every capability is a strategy behind a port, the port is a facade with a contract, and the
strategies are chosen at one composition site. One contract suite per port runs against every
strategy of that port, so a new strategy is a new row in a suite, never a new set of tests.
Logging, auditing and measuring (bytes, time) live in the one wrapper every strategy is
composed under; no strategy carries its own.

## The guardrails (owner, 2026-12-30: strict, and the build fails without them)

| Guardrail | Command | When it runs |
|---|---|---|
| Every test stands on a contract clause that is written; every facade names its contract; every clause is held by a test or owed by an open step | `sh scripts/check-contracts.sh` | every build, through the build script of `bamboozle-guard`; the build fails |
| A crate exports only what is declared | `sh scripts/check-facades.sh` | every build, the same way |
| No Rust file is over 200 lines, and no measured quality limit (function length, parameters, branches, bare numbers, repeated strings, one type a file) is broken beyond the recorded floor, which may only shrink | `sh scripts/check-quality.sh` | every build, the same way; where the harness is not installed only the file length is held |
| Nothing that predates the contracts is left | `sh scripts/check-contracts.sh --tests` | the local gate, from the step that empties the lists |
| Every line of production code is run by a test | `sh scripts/check-coverage.sh` | at the close of each ledger phase and before a release, not at each build: it runs the whole suite under instrumentation |

Tests and exports that predate this rule are listed in `docs/contracts/LEGACY-TESTS` and as
`legacy` lines in `docs/contracts/FACADES`. Both lists may only shrink: a new line that is not
needed and a line whose subject is gone are each refused. Nothing new is ever added to them.

## What this rule does not claim

An annotation is a claim the checks hold to the contract's text, not to the test's body: no
command proves that a test annotated `RUN-3` asserts what RUN-3 says. That stays the
reviewer's question. A test in `tests/` can reach only what its crate exports, so holding
exports to the declared facades is what keeps a test behind its facade.
