---
paths:
  - "**/Cargo.toml"
  - "**/package.json"
  - ".claude/skills/**"
  - ".claude/*.json"
---
# A technology arrives with a researched skill, or it does not arrive

When a new technology or architecture pattern is about to enter this system — a library, a
datastore, a protocol, a secrets manager, an aspect-oriented layer — the repository researches it
from its OFFICIAL publications and authors a skill for it BEFORE any of it is implemented. The
skill is the repository's standing answer to "how is this used correctly here", written from the
sources rather than from recollection of them.

Practice invented while implementing becomes the house habit within a day and outlives every
later correction. That is the failure this law exists to prevent, and it is why the order is
fixed: research, then skill, then declaration, then implementation.

## What the harness enforces, not merely asks

| Obligation | How it is checked |
|---|---|
| Every dependency is a declared technology or a recorded exemption | `every_dependency_is_an_adopted_technology_or_a_declared_exemption` reads the manifests through the same reader `deps.summary` answers with |
| Every declared technology's skill is written from its literature | `every_declared_technology_has_a_skill_written_from_its_literature` — the skill must carry a `## Sources` section and at least one link |
| The technology cannot be reached around its seam | `every_declared_technology_is_reached_through_a_declared_owner_surface` — each `call:` prefix must be owned in `quality.sharedBehaviour.map` |
| A skill's practices are measured, not asserted | `every_declared_technology_carries_a_deterministic_check` — the register's `check` field must name a command, script, or fixture inside the repository |
| Generated artifacts belong to the repository they govern | `every_generated_artifact_belongs_to_the_repository_not_the_harness` — a skill or check declared under `templates/` is named, because that surface installs everywhere |
| An exemption cannot be slipped in | `adoption.exemptDependencies` is a list, so widening it is a weakening finding that only a recorded note excuses |

The register lives in `.claude/harness.json` under `adoption`, schema-declared and doctor-audited:

```json
{
  "adoption": {
    "technologies": {
      "OpenBAO": {
        "evidence": ["dep:openbao", "call:secrets::"],
        "skill": ".claude/skills/openbao/SKILL.md",
        "check": "scripts/check-openbao.sh"
      }
    },
    "exemptDependencies": ["serde"]
  }
}
```

## Where the artifacts live

A skill written for a technology, the deterministic check that holds its practices, and any
guardrail for using it correctly all govern work INSIDE one repository — so they belong to that
repository: `.claude/skills/`, `scripts/`, its own fixtures. They are never written into the
harness's shipped `templates/`, which installs everywhere and would carry one repository's
adoption into repositories that never made it. The LAW generalizes and ships; its instances stay
home, and the gate names an instance that strayed.

## The procedure

`/adopt-technology` carries it in full: stop before the first line, research the official
sources through `/research` so `research.recall` answers them later, author the skill with its
sources cited, write the deterministic check that measures its practices, declare the technology
with its owner surface and its check, update these rules, and prove it
with `cargo test -p karma-capabilities --quiet adoption`.

## What this law does not claim

The gate reads the manifest and the declared call prefixes. A technology reached by a spelling
nobody declared — a re-export under another name, a transport used through a wrapper — is
invisible to it until its prefix is declared, so the register is the thing that must grow when a
technology arrives by a new door. The exemptions seeded when this law landed are dependencies
that predate it: they carry no skill, and each one is a debt the register names out loud rather
than a precedent.
