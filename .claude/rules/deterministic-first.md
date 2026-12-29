---
paths:
  - "**/*.rs"
  - "scripts/**"
  - ".claude/*.json"
---
# Deterministic capability policy

Use computation rather than inference for repository discovery, Git state, installed versions,
parsing, build/typecheck/lint/format/test results, schema validation, generated-artifact
consistency, counts and arithmetic. Gather deterministic evidence before semantic interpretation.

## What exists — the names, and where each is described

<!-- capability-names:begin — generated from the registry; regenerate via karma rules context, never by hand -->
file.read, file.stat, json.validate, json.read, host.disk, host.memory, repo.search, session.analyze, exec.start, exec.wait, exec.stop, exec.watch, container.daemon, host.reclaim, json.edit, schema.precheck, repo.list, repo.metrics, git.changed, git.log, git.show, deps.summary, repo.search.exact, repo.find, repo.tree, repo.capabilities, package.version, session.pressure, gh.api, test.run, build.errors, ledger.movement, exec.run, verify.change, git.diff, capability.discover, capability.savings, research.recall, session.leaks, land.commit, shell.run, exec.result, build.run, exec.check, report.usage, session.recall, language.dispatch, ast.metrics, container.ps, container.logs, container.exec, repo.languages, quality.check, quality.baseline, quality.weakening, review.route, route_task, reply.record, turn.record, ledger.read, ledger.request, repo.facades, capability.batch, push.ready, remote.run, remote.pin, remote.ready, fleet.report, exec.list, template.render, template.list, bug.report, bug.list, catalog.find, catalog.add, catalog.index, bus.publish, bus.read, bus.register, bus.status, karma.update
<!-- capability-names:end -->

Each capability's question, answer and arguments stand in the on-demand `harness-usage` skill's capability table, loaded when a session reaches for one; `capabilities_list` answers the same at any moment. The table left this always-loaded rule under the 2026-10-20 ruling to keep the cached prefix small; if the fortnightly leak count that `report.usage` reports rises after the move, the table returns here.

Read a **range** rather than a whole file when you know roughly where you are going: on this
repository's own specification a fourteen-line slice is 734 bytes against 39,595 for the whole
file — a factor of fifty. Filtering levels help far less: between 3% and 60% depending on how
much of a file is blank lines and comments. Figures re-measured against the Rust binary
2026-08-12.

`level: "aggressive"` drops whole-line comments. Do not use it on code you are about to change:
comments carry the reasoning, and losing it is a bad trade for a few hundred bytes.

Search groups matches under one path header per file and caps line length. Re-measured on the
Rust corpus 2026-08-12 that saving is SMALL — 3,175 bytes against grep's 3,208 for a common
pattern across `crates/**/*.rs`, about one percent — because this corpus has short paths and
short lines; the Node-era 43% figure did not survive the rewrite and is retired rather than
carried. Grouping earns its place on wide corpora and on long lines, and the honest reason to
prefer it here is the overflow contract, not the byte count: it never drops a match silently —
anything beyond `max` is reported as a count, because a search that quietly omits a hit answers
"where does this appear" with a falsehood.

`test.run` and `build.errors` each run the required `command` argument and filter its
unstructured output by heuristic, not by parsing. They are biased to over-emit: on failure they
keep anything that looks like an error plus trailing context, and if they recognise nothing they
return the output unchanged. Losing the one line that explains a failure costs far more than the
bytes it saves.

When a Bash command's shape duplicates a capability — cat/head/tail/`sed -n` for `file.read`,
grep/rg for `repo.search.exact`, ls, find, tree, wc, and the git status/diff/log/show family —
the PreToolUse hook REFUSES the line. That is the `refuse` rung, the default of
`capabilities.bashSuggestions` by owner ruling (2026-10-04, reversing the ruling that trimmed the
stronger rung): a line the registry answers in full is refused with the exact call to make, its
arguments filled in from the command. Work is never wedged — a line ended with
`# duplicate-shape-exempt: <kind> <why>` passes once and the reason is journaled, because sometimes
you do want the raw bytes; a bare token passes nothing. `notify` (or `suggest`) adds ONE advisory
line naming the capability and refuses nothing, `off` says nothing, and first words listed in
`capabilities.suggestExclude` never draw the line. The classifier reads every simple command on
the line — through a comment line, a `cd` segment, an env assignment and a heredoc body — and
respects quoted strings. `rewrite` (ruled 2026-10-20) rewrites a line one capability answers in full into that call in the same trip, the change stated beside the result; every other shape is refused as at `refuse`.

Output belongs to the harness: a command whose output you will re-read runs under `exec.run`,
never behind a shell redirect; container logs read through `container.logs` with its cursor;
and a trimmed answer states its cut out loud — a cut the operator cannot see is a silent one.
The cut is stated by its count, not by a sentence: `withheld` speaks only above zero, a key
that would only echo the call — the pointer asked for, the pattern searched — is never written
back, and prose rides an answer only where it carries a fact no sibling key carries. Every
key earns its bytes or stays silent; the answer shape declares which keys are always carried
and which speak only while they inform, and the generated schema requires the former alone.

The facade bounds output losslessly, so size alone never justifies delegation: a long transcript
is cut and counted by the capability that answers it, never handed to a subagent to read on this
session's behalf. Ask for bounded findings, not transcripts.

If a capability returns `unsupported`, that is a recorded gap, not permission to guess.
