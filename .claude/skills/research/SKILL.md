---
argument-hint: <question> — the thing to find out
name: research
description: Source-grounded research that PERSISTS by default — recall before researching, write the record before reporting. Research that lives in chat scrollback did not happen.
context: fork
agent: harness-researcher
background: true
---
<!-- background stated explicitly: research runs behind the turn and lands as
a task notification; the record on disk is the deliverable either way. -->
Research $ARGUMENTS — with recall first and persistence as the done-gate.

**1. RECALL BEFORE RESEARCHING.** Read `docs/research/index.jsonl` (if present)
and match the question against each record's `question` and `tags`. On a hit,
quote the prior record's path, verdict and date FIRST. A record past its
`staleness.review_by` is quoted as `STALE — verify before trusting`, never
silently trusted and never hidden. Re-research only what recall did not settle.

**2. RESEARCH.** Prefer primary sources. For every claim: source URL actually
fetched, version/date, supporting location, and whether it is documented fact
or inference. Vendor claims are labeled claims. What could not be verified goes
in the could-not-verify list — a null result is a result.

**3. PERSIST — the final step, and the done-gate.** Findings are NOT delivered
until the record exists:
- Create `docs/research/<YYYY-MM-DD>-<slug>/RESEARCH.md`, opening with a fenced
  JSON header block: `question`, `date`, `slug`, `sources` (each
  `{url, fetched, standing}`), `verdict` (`answered|partial|unanswered`),
  `tags`, `staleness` (`{class: stable|volatile, review_by}` — product docs and
  pricing are volatile, 90 days; standards are stable).
- Body sections in fixed order: **Question · Findings (observation vs
  inference labeled) · Verdict · Could not verify · Sources.**
  Could-not-verify is mandatory and may be "none".
- Append one line to `docs/research/index.jsonl`
  (`{date, slug, question, verdict, tags, path, staleness}`) and regenerate the
  human table in `docs/research/INDEX.md`.
- Verify the header parses (`karma invoke json.validate` against a
  temp copy, or a JSON.parse check) and END by printing the record's path.

The record is the deliverable; the chat message is its summary.
