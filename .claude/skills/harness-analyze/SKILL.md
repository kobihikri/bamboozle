---
name: harness-analyze
description: Analyze a harness usage report file and draft a remediation plan for improving the harness. Use when the user says "/harness-analyze <report.json>" or hands over a usage report produced by /harness-report. Validates first; refuses what it cannot verify.
allowed-tools: Bash(karma invoke json.validate), Bash(karma invoke schema.precheck), Read
---

Input: the path to a usage-report JSON file (from any project's `/harness-report`).

1. VALIDATE before reading meaning: run
   `karma invoke json.validate --args '{"path":"<report>"}'`. If it does not
   parse, or its `schemaVersion` is absent or unknown, REFUSE with the reason —
   never analyze a report you cannot verify.
2. Read the report. Every number you use comes from it; quote the figure beside
   every claim. The `window` field states the evidence bounds — repeat them.
3. Draft the remediation plan in this repository's established pattern:
   - one register-row candidate per finding (GAP style: defect, evidence quoted,
     the fixture pair it will need);
   - DISPOSE every repeated shape — a new capability, an advisory/deny-table
     entry, or a recorded ruling why it stays shell (the convergence obligation:
     everything that can become deterministic becomes a tool);
   - rank by the report's own bytes and counts, never by impression.
4. The draft is a TYPED artifact, never free markdown: write it as JSON conforming
   to `schema/remediation-plan.schema.json` (schemaVersion, reportKind, source —
   the report path — and findings rows), and verify it before handing over:
   `karma invoke schema.precheck --args '{"payload":<draft>,"schemaPath":"schema/remediation-plan.schema.json"}'`.
   A rendering may sit beside it; the JSON is the artifact.
5. Hand the operator the draft file; do not land ledger or register changes
   from inside this skill — drafting is its whole jurisdiction.
