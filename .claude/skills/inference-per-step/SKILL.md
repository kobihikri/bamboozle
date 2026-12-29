---
name: inference-per-step
description: The harness KPI — useful inference tokens per completed ledger step — read from the measure, never recalled. Use when the user says "/inference-per-step", asks what a step cost in inference, or when the status line's inference cell climbs. Read-only; it points at the status cell and the step's ledger row and moves nothing.
allowed-tools: Bash(karma status), Bash(karma ledger current)
---

The KPI, as the owner ruled it: the inference Claude consumed to complete one
ledger step — reasoning and generated output — with deterministic MCP traffic
and the MCP result bytes retained in context tracked APART. Lower inference per
verified step; never fewer tool calls, less verification or thinner evidence.
Computation, state, validation and mechanical work move into the harness, and
inference is spent on the decisions only inference can make.

1. Read the figure; never recall or estimate it. `karma status` renders
   the inference cell for the current step — tokens since its red (or since the
   step before it closed), beside the tool calls and the retained kilobytes, or
   `unmeasured` with its cause. Proven by the cell's own words: a number that
   did not come from the cell is a guess.
2. Read a closed step's figure on its ledger row. The prove verb writes
   `inferenceTokens`, `toolCalls`, `retainedBytes` and any `unmeasured` cause
   onto the step when its proof passes; `karma ledger current` names
   the step whose row is being written now. Proven by the row itself.
3. Before each turn's work, ask what a deterministic capability already answers
   — the table in `.claude/rules/deterministic-first.md` — and call it; spend
   the turn's inference on the judgment that remains. Proven by the cell falling
   between reads while the tool-call count holds.
4. Never lower the KPI by cutting deterministic work. Tool calls and retained
   bytes are counted apart so that a cut there shows as a cut there, never as a
   saving. Proven: `toolCalls` on the row holds while `inferenceTokens` falls.
5. A step whose figure stands out is a step to break down, not a session to
   scold: one obligation, one proof (`/slice-scaffold`). Proven by the next
   step's row.
