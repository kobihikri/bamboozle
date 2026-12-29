---
paths:
  - "**/*.rs"
  - ".claude/*.json"
---
# Shared behaviour is injected, never re-implemented

Logging, auditing, instrumentation, metrics, health checks, retry, caching, authorization —
every behaviour more than one service needs — is implemented ONCE as a strategy behind a port
and INJECTED into the services that use it. A service receives the behaviour; it never carries
its own copy, and a second copy is never the smaller change.

This is one law with two halves, and both are checkable:

- **Injected.** A service names the port, not the mechanism. Construction wires the strategy in
  at one composition site, so the behaviour can be replaced, silenced, or tested without editing
  a single service.
- **Written once.** A shared behaviour has exactly one implementation. A hand-rolled second
  spelling of a behaviour that already exists is a DRY violation, and the harness enforces zero
  of them for its users — not by asking, by measuring.

## How the harness checks it

`quality.sharedBehaviour.map` declares each shared behaviour by the prefix its calls carry and
the one module glob that owns it:

```json
{
  "quality": {
    "gate": "block",
    "sharedBehaviour": {
      "map": {
        "tracing::": "crates/*-observability/**/*.rs",
        "audit::": "crates/*-audit/**/*.rs",
        "health::": "crates/*-health/**/*.rs"
      }
    }
  }
}
```

`quality.check` then answers a `sharedBehaviour` finding for every call to a declared behaviour
from a file its owner glob does not claim — the hand-rolled copy, named with its file and line.
The dimension is exact-class: at `quality.gate: "block"` those findings fail `verify.change`.
Call sites come from the real syntax tree, so a behaviour named in a comment or a string is
never a finding.

Until the map is declared the dimension answers `unsupported` — a recorded gap, never a pass.
Declaring it is how a repository turns this law from prose into a gate.

## What planning owes it

A plan or ledger step that introduces shared behaviour names three things or is not yet a step:
the strategy that implements it, the port it sits behind, and the injection site that wires it.
A step that would spell an existing behaviour a second time is a step to delete.
