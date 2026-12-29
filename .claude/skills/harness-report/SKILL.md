---
name: harness-report
description: Generate the harness usage report at any moment — capability use, leaks past the facade, and capability candidates, from the logs alone. Use when the user says "/harness-report" or asks how the harness is being used. Writes only the report files.
allowed-tools: Bash(karma invoke report.usage)
---

Run `karma invoke report.usage`. It composes the report from the recorded
logs alone and writes two files.

Then hand the operator, verbatim:

1. the answer's `content` sentence — the capped claim beside the raw figure;
2. both file paths from the answer (`jsonPath` and `markdownPath`) — the JSON is the
   portable artifact `/harness-analyze` consumes in the harness repository, the
   markdown is the human rendering.

Never re-summarize the logs by hand — the report IS the summary; every cut it makes
it declares, and a declared cut stays declared in what you relay.
