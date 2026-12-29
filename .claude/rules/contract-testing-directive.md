---
paths:
  - "**/*.contract.json"
  - "**/*.runs.jsonl"
  - "docs/**/ledger.json"
---
# Contract first, top down: the testing directive
Every layer is one contract record and its realisation; every test is that record's checker.
- Top down. A layer's first step lands its record: the operations with their input and output
  schemas, the precondition, postcondition and invariant clauses, the declared errors, at least one
  example per operation, the schemas by path and digest, an input and an output validator per schema,
  the checker files, the conformance command and the runs file. Every other step of the layer lands
  after it, and the layer's own algorithm drives the layer's contract and nothing else.
- Red first, against nothing. The layer's red is the built checker reporting zero passed against a
  realisation that is no tracked file. A red against a stub double, a broken build or a vacuous run
  is no red. The double's first pass against the checker is recorded after the red, on its own step.
- Coverage is counted in cases. A record's owed cases are every example, every declared error, one
  precondition-violation case per operation and one invariant run. The step closes when each owed
  case has a PASS row in the record's runs file; the first case without one holds the step by name.
  Line and branch coverage are reported where a tool answers them, never gated.
- A test reaches the work only as the record's own checker. A test file the record does not name is
  refused by path; the proof's first segment is the record's conformance command; nothing is tested
  against anything but a contract.
- Schemas by reference. A schema is a tracked file named by path and digest; the proto source is the
  truth; a JSON Schema rendering names what it renders from and closes every object it declares; an
  inline schema is a second declaring position and is refused.
- Validators are bound by digest. Each schema's input and output validator declares the schema
  digest it derives from and is called by the checker on every case; a validator deriving from
  another digest is stale; a clause no validator can decide is an owed case that is never PASS.
- Siblings through ports. A step's surface holds one record's realisation. A sibling is reached only
  through a port the parent injects, named in the record's ports with a double on the surface that is
  no card's realisation. The parent's replay over its children's doubles is the one test between
  siblings; a direct sibling-to-sibling test is refused.
- Observation is write-only. A port declared observation carries no example and is asserted in no
  child's example; the emission is the parent's obligation at its call site; the observation facade's
  own record keeps its own examples and is never exempt.
- Exempt kinds are three: release, docs and the ledger itself. Exempt from the card, never from the red.
- Language-neutral. Every judge reads record keys, paths, digests, declared test patterns and command
  verdicts; a language the harness cannot read is answered unsupported by name, a recorded gap,
  never a pass and never a refusal.
