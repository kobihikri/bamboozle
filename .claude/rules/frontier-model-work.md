---
paths:
  - ".claude/**/*.md"
  - "templates/**"
  - ".claude/*.json"
---
# Frontier work runs on the latest frontier model, routed by karma

Research, workflows and the authoring of templates, prompts, prompt caching, skills, rules,
agent definitions and hook-injected text run on the latest frontier model, whatever model the
session itself runs. Day-to-day work — code, tests, fixes, reviews — stays on the session's
default model. Nobody asks for the routing: karma applies it.

## How karma routes it

- **The door.** A PreToolUse door reads every `Agent` or `Task` call. One that is frontier work
  and asks any other model is allowed with `model` rewritten to the frontier alias, and the
  change is stated beside the result. A `fork` keeps its parent's model, and day-to-day work
  passes untouched.
- **What counts as frontier work**, judged in order: a workflow; a research seat
  (`harness-researcher`, `frontier-researcher`); an authoring path the call names (`templates/`,
  `.claude/skills`, `.claude/agents`, `.claude/rules`, `.claude/commands`, `CLAUDE.md`); a research
  word (`research`, `prompt engineering`, `prompt caching`).
- **The dial.** `routing.frontierWork` in `.claude/harness.json` carries `model` (shipped
  `"fable"`), `seats`, `authoringPaths`, `researchWords`, `routeWorkflows` (shipped `true`) and
  `frontierRoutingOn` (shipped `true`). `privacy.allowFrontierModel: false` turns all of it off.
- **The workflow rule.** A Workflow script cannot be rewritten safely, so a script (inline or at
  `scriptPath`) that is frontier work and names no frontier model is refused with the fix. A
  saved workflow run by name is not read.

## What the session still owes

- A Workflow script passes `model: 'fable'` on every `agent()` call, or on each `meta.phases`
  entry.
- A subagent is a tier change with its own cache; never `/model`-switch the session for frontier
  work — a switch re-reads the whole conversation uncached.

Owner ruling, 2026-10-22.

## What this rule does not claim

The door reads what a call spells: a seat, a path or a word. Research described in other words,
or authoring reached through a script, passes it as day-to-day work. The door routes the model
and nothing more — effort, tools and the cache TTL stay as the seat or the call declares them.
