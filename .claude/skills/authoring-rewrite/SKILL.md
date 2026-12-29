---
name: authoring-rewrite
description: Rewrite skills, agents, commands, rules, and hooks that have drifted from the shipped authoring templates, one artifact at a time, proving each with the authoring check. Use when the session-start warning names drifted surfaces, when `karma authoring` exits 1, or when adding an artifact that was authored by hand rather than from a template.
---
Bring every authored surface back to the schema in `.claude/rules/authoring-schema.md`, using
the skeletons in `.claude/authoring/`. Nothing here is rewritten from memory of the shape.

## 1. Read the list, not the tree

```
karma authoring
```

Exit 0 means there is nothing to do — say so and stop. Otherwise the reading names every file
and its defect. Work that list; do not go looking for artifacts it did not name.

## 2. Rewrite one artifact at a time

For each named file, open the matching skeleton — `.claude/authoring/skill.md`, `agent.md`,
`command.md`, `rule.md`, `hooks.json` — and repair only the declared shape:

- a missing frontmatter block gets one, with the keys its kind requires;
- a missing `description` gets the sentence that says what the artifact does AND what triggers
  it, because the description is the whole trigger surface;
- a missing `tools` on an agent gets the narrowest grant that lets it do its job — never a
  copy of another agent's list;
- an agent named as idling past the five-minute subagent cache TTL gets `cacheTtl: 1h` under
  `experimental:` in its frontmatter, or a waiver saying why its workers never resume;
- a command with no `description` gets the sentence the menu will show;
- a rule with no title gets the heading naming what it binds;
- a hook command is repointed at `karma hook <family>`.

Keep every word of the body that was already there. This is a shape repair, not a rewrite of
what the artifact says: an artifact whose meaning changes here is a change the operator never
approved.

## 3. Prove it, then say what stayed broken

```
karma authoring
```

Exit 0 is the proof. Report the artifacts you repaired and, plainly, any the check still names —
a hook owned by another program, or an artifact whose name cannot change because a host
addresses it, is a decision for the operator, not something to force green.
