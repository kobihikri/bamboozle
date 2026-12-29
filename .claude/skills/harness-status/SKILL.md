---
name: harness-status
description: Inspect current deterministic harness state and telemetry without changing the repository.
allowed-tools: Bash(karma telemetry report), Bash(karma doctor), Bash(karma capabilities), Bash(karma update --check)
---

Run the local harness reports: `karma telemetry report` for per-capability attribution (invocations, outcomes, emitted bytes), `karma doctor` for install health, `karma capabilities` for the registered surface, and `karma update --check` for whether the release channel holds a newer version than the one running.

Summarize only operationally useful findings: deterministic capability use, install health, logging state, where the ledger resolves, and — from the doctor's own rows — whether the ledger conforms to its schema, whether ONE living binary owns the hook surface, and whether the installed surface has gone stale against what this binary ships. A stale surface names `update`; a doubled or dangling hook surface names `init`.
