---
name: quality-review
description: Review the current diff through the quality system — quality.check findings routed to the reviewer seats, one severity-ordered report with thresholds quoted. Use when the user says "/quality-review" or asks for a quality review of pending changes.
---
Run `karma invoke quality.check '{}'` and read the changed files via `karma invoke git.changed '{}'`. Route each semantic dimension to its reviewer agent (naming-quality-reviewer, error-handling-reviewer, test-hygiene-reviewer, methodology-reviewer) with the relevant files; a seat that returns no verdict is a RECORDED GAP in the report, never a pass.

Compose ONE report: the mechanical findings with each threshold quoted beside its measurement, then each reviewer verdict, severity-ordered, then the coverage block and the named gaps. The report ends with the baseline delta (`newFindings`) when a baseline exists.
