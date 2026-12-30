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

## How it is checked

- The coverage gate: `cargo llvm-cov` over the workspace failing under 100% of lines, run by
  the local gate once the ledger step that adds it closes.
- The ledger's contract-first wall (`contractCard`), which refuses a production write on a
  step that names no contract.
- Review: a test file is read against the contract it cites.

## What this rule does not claim

No command yet proves that a given test stays behind its facade; visibility helps (a test in
`tests/` sees only what a crate exports) but an over-wide export defeats it. Until a check
measures it, keeping a crate's exports equal to its declared facades is the discipline, and
the reviewer's question.
