---
name: adopt-technology
description: Research a technology or architecture pattern from its official publications and author the repository's skill for it BEFORE any of it is implemented, then declare it so the gates enforce going through that skill. Use when a new library, framework, datastore, protocol, or design pattern is about to enter the system (OpenBAO, Rust AOP, a message broker, an auth provider), when a dependency is about to be added, or when the adoption gate names something unadopted.
---
A technology arrives with a researched skill or it does not arrive. Practice invented at the
keyboard becomes the repository's habit within a day and outlives every correction, so the
research happens FIRST, from the sources the maintainers publish — not from memory of them.

## 1. Stop before the first line

Nothing of the technology is implemented yet — no dependency added, no import written. If work
already started, that work is the thing to pause; the gate will name it either way.

## 2. Research from the literature, recorded

Read the OFFICIAL sources: the project's own documentation and specification, the maintainers'
publications and release notes for the version this repository will pin, and — for an
architecture pattern — the standard works that define it rather than a blog restating them.
Prefer a primary source to a summary of one, and record the version each claim came from: a
practice true of one major release is a defect in the next.

Run the research through `/research` so it lands where `research.recall` answers it later, and
keep every URL: the skill you write must cite them, and a fixture checks that it does.

## 3. Author the skill from what the sources say

Write `.claude/skills/<technology>/SKILL.md` carrying, in this order: what the technology is and
which version this repository pins; the correct-usage rules distilled from the sources, each
traceable to one of them; the failure modes and anti-patterns the sources warn about; the seam
this repository reaches it through; and a `## Sources` section listing every URL. A skill with
no sources section and no link is not research — the adoption gate refuses it by name.

## 4. Back the skill with a deterministic check

A skill is prose, and prose is inference waiting to happen. Every practice the skill states that
a command could measure gets one: a script under `scripts/`, or a fixture in the repository's own
test suite, that fails when the practice is broken. Name it in the register's `check` field —
a declared technology with no check is named by the gate, because a skill nothing measures leaves
correct use to whoever reads it next.

Write the check to fail FIRST, against the practice broken on purpose, exactly as any other
verifier here: a check that cannot fail measures nothing.

**Where these artifacts live.** The skill, its check, and any guardrail you write for using the
technology correctly govern work INSIDE this repository, so they belong TO this repository —
`.claude/skills/<technology>/SKILL.md`, `scripts/`, the repository's own fixtures. They are never
written into the harness's shipped `templates/`: that surface installs everywhere, and a
technology one repository adopted would arrive in repositories that never did. The gate names an
artifact declared under `templates/` for exactly this reason. What generalizes to every
repository is the LAW — and the law already ships; only its instances are local.

## 5. Declare it, so the gates enforce it

Two declarations, both in `.claude/harness.json`:

- `adoption.technologies.<name>` — its `evidence` (`dep:<manifest dependency>` and
  `call:<call prefix>`), its `skill` path, and the `check` that measures its practices. This is what makes the technology's presence a
  fact the tree can check rather than a memory.
- `quality.sharedBehaviour.map` — the technology's call prefix mapped to the ONE surface allowed
  to reach it. Without this the skill is advice: any file could call the library directly and
  nothing would say so. With it, every reach around the seam is a finding.

Adding it to `adoption.exemptDependencies` instead is the bypass, and it is a weakening finding:
the list is a ratchet, so an exemption has to be argued for in a recorded note, never slipped in.

## 6. Update the guidelines, then prove

State the law's new instance where the repository's own rules live — `.claude/rules/technology-adoption.md`
for the adoption itself, and the always-on contract only if the technology changes how work is
done. Then prove it:

```
cargo test -p karma-capabilities --quiet adoption
```

Five fixtures answer: every dependency is adopted or exempt, every declared technology's skill
cites its literature, every technology is reached through a declared surface, every one carries a
deterministic check, and every artifact belongs to the repository rather than the harness. Red before the
declaration, green after — and if it was green before you started, the technology was already
adopted and this skill had nothing to do.
