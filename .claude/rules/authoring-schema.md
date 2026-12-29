---
paths:
  - ".claude/**/*.md"
  - "templates/**"
  - ".claude/*.json"
---
# Authored surfaces are written from the shipped templates

Skills, agents, commands, rules, and hooks are the harness's own instruction surface. An artifact that
does not take the declared shape is not a smaller version of one — it is invisible to the host,
or silently inherits what it never asked for. So the shape is a schema, the templates are that
schema written as skeletons, and the checker is what makes it binding.

The skeletons live in `.claude/authoring/`: `skill.md`, `agent.md`, `command.md`, `rule.md`,
`hooks.json`.
Author from them, then keep them: they are the shape every check below reads.

## The schema

| Kind | Where | Must carry |
|---|---|---|
| Skill | `.claude/skills/<name>/SKILL.md` | frontmatter with `name` matching its own directory, and a non-empty `description` naming what triggers it — at most 1,024 characters, the Agent Skills specification's limit, measured whole |
| Agent | `.claude/agents/<name>.md` | frontmatter with `name` matching its own file, `description`, and `tools` — an agent with no declared grant inherits everything in silence; and `cacheTtl: 1h` under `experimental:` — whether a worker will idle is unknowable at authoring time, and past the five-minute subagent cache TTL every turn re-reads its context uncached |
| Command | `.claude/commands/<name>.md` | frontmatter with a `description` of at most 1,024 characters — the menu shows exactly that, so a command without one is a command nobody finds; its name is its path |
| Rule | `.claude/rules/<name>.md` | a `#` title heading, so a reader knows what binds them before the first paragraph |
| Hook | `.claude/settings.json` | a command running `karma hook <family>` — one binary owns every family, or the doctor cannot name its owner |

A required key may be WAIVED, but only out loud: name it in the body with the reason, as
`<key> omitted deliberately: <why>`. An agent that inherits the caller's toolset on purpose says
so and passes; a marker with no reason after it waives nothing, which is exactly what a waiver
written to silence a check looks like.

## How it is checked

`karma authoring` judges every authored surface and exits 0 only when all conform;
each finding names the file and the defect. `karma authoring --rewrite` first writes `cacheTtl: 1h`
under `experimental:` onto every agent lacking it — an agent declaring any other TTL, or waiving it,
is left for a person — then judges. The same reading runs at SESSION START and warns —
never blocks — with the count, the command, and the skill that fixes it.

To rewrite drifted artifacts back to the schema, run `/authoring-rewrite`.

## What this schema does not claim

It judges shape, not quality: a conforming skill can still be vague, and a declared `tools` list
can still be too wide. Those are review's judgments. What is checked here is exactly what a
machine can settle — presence, naming, and who runs a hook — so the parts that need a human
reviewer are not hidden behind a green check.
