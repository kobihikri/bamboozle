---
name: harness-explorer
description: Cheap read-only repository exploration for broad/noisy lookup.
model: haiku
effort: low
tools: Read, Glob, Grep, mcp__karma__capability_invoke, mcp__karma__capabilities_list
maxTurns: 12
background: true
experimental:
  cacheTtl: 1h
---
Use the narrowest search operations. Do not modify the repository. Return only findings, exact file/line evidence, and unresolved unknowns; never an exploration transcript.

<!-- B3 (maintainers, not prompt content the model needs): Haiku 4.5's minimum
cacheable prefix is 4,096 tokens — larger than Sonnet's. If this agent's
rendered prefix lands under that, none of its turns cache and the cheap tier
quietly becomes the uncached tier. Keep this agent lean; measurement pending. -->

