---
name: harness-usage
description: How a session works THROUGH the deterministic facade — the exact argument shapes of the capabilities a session reaches for most, what each wall refuses and the exempt token that passes it, and the turn's movement and reply records. Load at session start, before the first read, search or long run, and whenever a capability answers "invalid" or a wall denies a Bash line.
---

Quote the standing guidance, verbatim — it is the one source, byte-stable:

Correct harness usage: prefer the deterministic capabilities over shell duplicates; run commands whose output you will re-read under exec.run, never behind a redirect; read container logs through container.logs with its cursor; a trimmed answer states its cut out loud; reports are typed JSON per the shipped schemas, markdown only as a rendering.

The capability table is `.claude/rules/deterministic-first.md`, generated from the registry.
This skill adds the SHAPES that table cannot carry, each read from the registry's argument
rosters and the implementation behind them. A capability refuses an argument its roster does
not declare and names the ones it accepts — so a refusal is a lookup, never a retry. The
shipped report schemas stand under `schema/`; `schema.precheck` verifies a report against them.

## How a capability is called

- MCP: `capability_invoke` with the name and an args object.
- Shell: `karma invoke <name> '<json-args>'`, or `karma invoke <name> --json --args '<json-args>'`
  (the form the coveredDeny wall quotes back).

## Reading

- `file.read` — `path` (required); `from`, `to`, `maxLines`, `tailLines`, `level`, `ranges`, `since`.
  `ranges` is ONE FLAT LIST of from/to pairs: `{"path":"a.rs","ranges":[10,20,80,95]}`.
  A nested `[[10,20],[80,95]]` is refused by the roster (its members are not integers); an odd
  or empty list is refused ("ranges is a flat list of from/to pairs"); pairs ascend without
  overlap. Skipped gaps are named inside the answer. `level: "aggressive"` drops comment lines
  — never on code about to be edited.
- A sibling checkout is read by a RELATIVE path: `{"path":"../kapcom/README.md"}` is admitted
  today; the absolute spelling is refused unless its root is declared under
  `capabilities.readRoots` in `.claude/harness.json`. `repo.list` takes `{"path":"../kapcom"}`
  the same way.
- `repo.list` — `path` optional (the root when absent); a directory carries a trailing `/`.
- `json.read` — `path`; `pointer` (the whole document when absent); `select` as `key=value`,
  which picks the FIRST member of the array at the pointer whose `key` is that string. Absent is
  answered `found: false`, never null. The value is cut at 4,000 bytes, `withheld` counted.
- `ledger.read` — `select` one of `current`, `step`, `phase`, or none for the whole plan; `name`
  with `step` or `phase`. The step in flight and its proof are INJECTED at every prompt, so read
  the ledger at most once per turn, and only for what the injection does not carry.

## Searching

- `repo.search.exact` — `pattern` (required); `max`, `maxLen`, `glob`, `fileType`, `contextOnly`.
  TODAY its pattern goes to `git grep -e` WITHOUT `-F`: it is a git-grep BASIC regular
  expression, not a fixed string. `[` must balance ("brackets not balanced"); `\(` groups and
  must balance ("parentheses not balanced"); `.` and `*` are wildcards; `\|` alternates. A bare
  `(`, `|`, `+` and `?` are literal. Write `\[` for a literal bracket.
- `repo.search` — `pattern` (required); `glob`, `max`, `invert`, `count`. Extended regex (`-E`):
  a bare `(` must balance. It takes no `maxLen`.
- Both search TRACKED files of this repository only: a `glob` naming `../<sibling>/…` is refused
  by git ("outside repository"). Search a sibling with `exec.run` and `cwd`.
- `repo.find` — `pattern` alone, a glob over tracked paths. Brace alternation `{a,b}` is not
  expanded and answers ZERO matches, not a refusal: run one pattern per alternative. A sibling
  path also answers zero.

## Running

- `exec.run` — `command` and `timeoutMs` are REQUIRED; `tailLines` (default 40) and `cwd`.
  `cwd` joins the repository root, so `"cwd":"../kapcom"` runs in a sibling checkout; a `cwd`
  naming no directory is refused, never silently moved. The transcript stays on disk and the
  excerpt's cut is counted. A deadline is a verdict (`timedOut`), never a hang.
- `exec.start` — `argv` (required, a list) and `cwd`; answers a run id at once.
- `exec.wait` — `runId` (required); `timeoutMs` (default 30,000), `quietWindowMs`, `tailLines`
  (default 12). It returns when the run settles, or early when the watch judges it hung or
  stalled, with the record's last lines and a cursor. Call it ONCE per run, with a deadline that
  covers the run; a second wait on a settled run learns nothing new. An UNSETTLED answer carries
  `cursor` (the transcript length `exec.watch` also answers) and `next`: `exec.stop` when the
  watch judged the run hung, `exec.wait` otherwise — make that call, never a sleep.
- `exec.result` — `runId` (required); `tailLines`, `sinceCursor` (the byte cursor a previous
  answer returned — exclusive, so no line doubles), `failedOnly`.
- `exec.watch` — `runId`; `sinceCursor`, `quietWindowMs`. It reads the child it started, not the
  grandchildren a wrapper script spawns.

## Writing and recording

- `land.commit` — `paths` (explicit, required, never empty) and `subject` (required); `body`;
  `trailers` as an object `{"Key":"value"}`. Commits through libgit2 in THIS repository: hooks
  NEVER run, and the answer says so (`hooksRun`). Keys listed under `land.forbiddenTrailers` are
  stripped and reported, not refused. It never pushes.
- `json.edit` — `path`, `pointer`, `value` (required); `schemaPath`. The resolved ledger path is
  refused: the ledger's verbs are its only writer.
- `schema.precheck` — `payload` and `schemaPath`, both required.
- `ledger.movement` — `step` (must be the CURRENT step's id) and `movement`: one line,
  non-empty, at most 240 characters; a longer one is refused with its count.
- `reply.record` — `answer` required; `evidence`, `gaps`, `needsYou` optional; each section at
  most 4,096 characters; a key outside these four is refused rather than dropped.
- `turn.record` — `movement` (`{"step":…,"movement":…}`, held as `ledger.movement`) and `reply`
  (`{"answer":…}` plus the optional sections, held as `reply.record`): both are written, or
  neither when either half is refused. It is refused inside `capability.batch`. The per-turn
  line names the exact call the Stop gate will demand — `turn.record`, `reply.record` alone for
  a pinned worker or a tree with the panel off, or nothing in free interaction.
- `session.leaks` — `session` optional; a WORKER's agent id answers that worker's own leaks
  beside a `worker` block: its parent session, its transcript, the context its last turn read
  and its tool-call count.
- `remote.run` — `host` and `command`, both required; `command` names one entry of
  `remoteGate.gateCommands`. The exact tracked tree is synced and the verdict is read from the
  far side's marker, never from ssh's exit: `anotherTree` means the far side holds a different
  tree, so nothing it said is a verdict on this one.

## What a read costs

`session.analyze` takes no arguments and declares no ceiling: its answer grows with the
session's journals (83,620 characters measured in the karma checkout; 407,884 reported from a
long 221b session). Read it once, late, or under `exec.run` so the excerpt is bounded.

## The walls, and what passes each

A deny names its dial. A token passes only with a reason after it on the same line — a bare
token exempts nothing — and the reason is journaled. The reason begins with a kind, then says
why: `raw-bytes`, `outside-tree`, `no-capability` or `owner-ruled`, or the project's own
`capabilities.exemptReasons`; an unknown or bare kind is refused. A token buys nothing on a
line a capability answers in full: that line is rewritten all the same.

<!-- do-card:begin — generated from the Do table; regenerate via karma rules usage, never by hand -->
| Wall | Refuses | Do instead | Token |
|---|---|---|---|
| `lossy` | `\| head` or `\| tail` in a pipeline, and any discard to /dev/null | search with repo.search.exact {pattern, glob, max}; read with file.read {path, from, to}; bound with max, never with head or tail; a long run goes under exec.run {command, timeoutMs, cwd} | `visible-output-exempt:` |
| `blindWait` | a bare `sleep` outside a poll, and `\|\| true`, `\|\| echo` or `\|\| :` | start a run with exec.start {argv, cwd} and wait by id with exec.wait {runId, timeoutMs}; a failing exit is a verdict to read, never `\|\| true` | `wait-exempt:` |
| `maskedExit` | `\| tee` with a `$?` read and no pipefail | run the pipeline under exec.run {command, timeoutMs}; its exit is the command's own, never tee's | `masked-exit-exempt:` |
| `localCi` | `git push` or a workflow dispatch while the recorded local-CI verdict is not this tree's | before `git push`, run the local-ci gate; push.ready {revision} answers whether the tree's recorded verdict is current | `local-ci-exempt:` |
| `destructive` | a hard reset, a forced clean, or a recursive delete of the tree | discard one file with `git checkout -- <path>`; a tree reset is the owner's act at a terminal | — |
| `protectedPath` | an edit to a path under capabilities.protectedPaths | read a protected path with file.read; an edit there is asked of the owner | — |
| `coveredDeny` | a `cat`, `ls`, `grep` or `sed -n` line a capability answers in full | run exactly the call the refusal composes: `karma invoke <capability> --json --args '<json>'` | `duplicate-shape-exempt:` |
| `uncoveredShape` | a line made wholly of reads no single capability answers | run each read as its own capability call, or the shape under exec.run {command, timeoutMs}; file the feature request the refusal prints | `duplicate-shape-exempt:` |
| `forbidInterpreters` | a segment starting with a Python interpreter | read JSON with json.read {path, pointer}, edit it with json.edit {path, pointer, value}, read files with file.read {path}; no interpreter runs here | — |
| `ledgerOnlyWriter` | a file tool, a redirect, `sed` or `perl` aimed at the ledger | change the plan with `karma ledger request --from <file>` or `karma ledger add --from <file>`; a step closes only through `karma prove` | — |
| `redFirst` | a production-code edit on a step whose red is not recorded | run `karma ledger red` before the first production-code edit of the step | — |
| `runs` | a build, test or install started bare in the shell | start a build, test or install with exec.start {argv, cwd} or run it under exec.run {command, timeoutMs} | — |
| `qualityDial` | a write that lands a file past a quality dial | write within the dials the standards card names; split the module and extract the function before the write, never after the refusal | — |
| `commitAuthor` | a commit passing --author or a trailer the project forbids | land through land.commit {paths, subject}; never pass --author or a forbidden trailer | — |
| `killByName` | `pkill`, `killall` or a kill that names a process rather than a run | stop a run by its id with exec.stop {runId}; exec.list names the ids | — |
| `grantStore` | a write to the owner's delegation grants | ask the owner to run `karma delegate grant`; an agent runs `karma delegate apply` only | — |
| `orchestration` | driving another session by its terminal, or spawning one by hand | tell another session through bus.publish {message}; list runs with exec.list; start one beside this with exec.start {argv, cwd} | — |
| `handCommit` | a hand `git commit`, which lands without the composed message, the trailer block or the tree's verdict | commit through land.commit {paths, subject, body}; reading history with `git log` or `git show` passes | — |
| `readTool` | a host Read of a tracked text file by an agent the facade reaches | read it with file.read {path, from, to}; an image, a notebook or an untracked path passes to the host Read | — |
| `templateRequired` | a delegated prompt without the marker of a journaled render, or one edited after it, where templates are required | render the prompt with template.render {name, fields} and pass it unchanged; template.list names the templates | — |
| `contractFirst` | a write to production source on the current step while it carries no contract card and no declared exemption kind | name the contract card through `karma ledger request --from <file>` before the write, or declare an exempt kind the ledger lists; a test or document the patterns cover passes | — |
| `stop.reply` | a strict turn ending with no reply recorded | record the reply with reply.record {answer, evidence, gaps, needsYou} before the turn ends; turn.record writes the movement beside it | — |
| `stop.stepBudget` | a step past the tool-call budget the dials set since its red | split the step through `karma ledger request --from <file>` of kind split before the budget runs out | — |
| `stop.detourBudget` | more files edited off the step's surface than the detour budget allows | land the detour with land.commit {paths, subject}, shelve it, or widen the surface through a widen request | — |
| `stop.subagentReturn` | a worker's answer longer than the return ceiling the dials set | return a bounded findings packet — findings and gaps, never a transcript | — |
| `stop.deliverable` | a worker stopping without the path `karma expect-deliverable` declared | leave the declared path standing before the worker stops, or say under Gaps why it is not there | — |
| `stop.exemptionKind` | an exemption token with a bare or unknown kind | write the token, then a kind — raw-bytes, outside-tree, no-capability or owner-ruled — then why | — |
<!-- do-card:end -->

## The capability table

Every capability by the question it answers, its answer and its arguments — generated from the registry, the same set `capabilities_list` answers.

<!-- capability-table:begin — generated from the registry; regenerate via karma rules usage, never by hand -->
| Question | Capability | Arguments |
|---|---|---|
| What is in this file? | `file.read` — the content — whole under a 200-line default, a slice, or a list of ranges of one file with every skipped gap named; every cut declared | `path`, `from`, `to`, `maxLines`, `tailLines`, `level`, `ranges`, `since`, `repository` |
| How big / how recent is this file? | `file.stat` — size, mtime, type; never content | `path`, `repository` |
| Is this JSON valid? | `json.validate` — the parse verdict | `path`, `repository` |
| What value stands at this JSON pointer? | `json.read` — the value bounded, the cut counted; absent is not null | `path`, `pointer`, `select`, `repository` |
| How much room is left on the volumes this project depends on? | `host.disk` — free bytes and percent per volume, the floor verdict; an unreadable path named | `diskFloorBytes` |
| How much of this host's memory is still free? | `host.memory` — free and total bytes with the free percent; an unreadable host is named, never answered with a zero | — |
| Where does this PATTERN appear? | `repo.search` — extended regex, inversion and counting; the overflow declared as a count | `pattern`, `glob`, `max`, `invert`, `count`, `repository` |
| What did this session actually do? | `session.analyze` — the field report from the journals: turns, refusals, commits, focus, repeated shapes | `transcript` |
| How is a long run started without waiting on it? | `exec.start` — the run id at once, its transcript on disk; read or wait for it by that id | `argv`, `cwd`, `declares`, `lane` |
| How is a started run waited for, by id? | `exec.wait` — the exit when it settles with the record's last lines, the cut counted and the cursor beside, so no second read follows; the deadline said out loud with the watch's verdict when it does not | `runId`, `timeoutMs`, `quietWindowMs`, `tailLines` |
| How is one run stopped, by its id? | `exec.stop` — that run's whole process group asked, then insisted, the stop recorded on the run; a settled run answered by name with nothing signalled — never a kill by name that reaches every session's processes | `runId` |
| Is this run progressing, stalled, hung or done? | `exec.watch` — the verdict from facts — bytes since the cursor, the child's state and cpu delta, the loader-stall signature, the silence against the quiet window — with the cursor for the next read | `runId`, `sinceCursor`, `quietWindowMs` |
| Is the container daemon up, and how is it restarted? | `container.daemon` — reachable, version, data-root free; a restart issued, never awaited | `action` |
| How is space reclaimed, safely? | `host.reclaim` — the declared targets measured, dry by default; an undeclared name refused | `apply`, `name` |
| How is one JSON value set? | `json.edit` — the pointer written, the indent kept; the ledger refused | `path`, `pointer`, `value`, `schemaPath` |
| Does this payload conform to that schema? | `schema.precheck` — json.validate composed with the structural schema subset; violations bounded, the cut counted | `payload`, `schemaPath` |
| What is in this directory? | `repo.list` — the directory's entries | `path`, `repository` |
| How many lines / files / matches? | `repo.metrics` — counts over the tracked tree | `path`, `repository` |
| What files changed? | `git.changed` — the working tree's changes, structured | `repository` |
| What are the recent commits? | `git.log` — one line each; bodies on request | `count`, `bodies`, `paths`, `repository` |
| What did this file look like at a revision? | `git.show` — the file at that ref, sliceable | `path`, `ref`, `from`, `to`, `repository` |
| What does this depend on? | `deps.summary` — direct dependencies and ranges | `repository` |
| Where does this string appear? | `repo.search.exact` — matches grouped under one path header per file; overflow declared as a count, never dropped | `pattern`, `max`, `maxLen`, `glob`, `fileType`, `contextOnly`, `repository` |
| Which files match a glob? | `repo.find` — repo-relative path matches; the cut declared | `pattern`, `repository` |
| What is the directory structure? | `repo.tree` — bounded depth and entries; every cut declared | `depth`, `repository` |
| What toolchain is this? | `repo.capabilities` — manifest-presence answers | `repository` |
| Which version is installed? | `package.version` — the installed version | `name` |
| How heavy is this session, in tokens and pinned dollars? | `session.pressure` — snapshot-priced, never estimated; one session's prefix proxy and growth beside the harness-owned surface in bytes; the newest sample's rate and spend windows quoted by name | `session` |
| What does the GitHub API say? | `gh.api` — bounded gh wrapper; exit-code fidelity; `unsupported` without gh | `path`, `jq` |
| Did the tests pass, and which failed? | `test.run` — failures only, biased to over-emit | `command` |
| Does it compile / lint clean? | `build.errors` — errors only, biased to over-emit | `command` |
| How is a turn's movement recorded? | `ledger.movement` — one typed row for the current step and turn; the Stop gate renders the panel from it, and a step that is not current is refused | `step`, `movement` |
| What did this command do, without the flood? | `exec.run` — the full transcript on disk, a bounded excerpt under a 16 KiB ceiling with the cut counted in lines and bytes, exit intact; the required timeout is a verdict, never a hang; `cwd` names where it runs, so no `cd` line is ever needed | `command`, `timeoutMs`, `tailLines`, `cwd` |
| Do ALL the configured checks pass? | `verify.change` — the composed done-gate: ok, vacuous, and every command's exit | — |
| What changed in them? | `git.diff` — changed lines only; `full:true` for the raw diff | `full`, `paths`, `repository` |
| What deterministic work am I still doing by hand? | `capability.discover` — hand-done work the registry could answer | `home` |
| What have the capabilities actually saved? | `capability.savings` — the audited savings ledger; the bytes one call emits per capability beside the pre-trim floor recorded at a named moment, absent by name until one is | `floorEpochMs` |
| Have we already researched this? | `research.recall` — sanitized keyword/phrase match with bookended verbatim excerpts; decisions/ADRs included; stale records return marked, never hidden | `query`, `max`, `prune` |
| What leaked past the facade this session? | `session.leaks` — the per-session leak report — grouped shapes with the capped claim beside the raw figure; a worker's id answers its own leaks beside its last context and calls; a leakless session answers plainly | `session` |
| How does a change land? | `land.commit` — explicit paths staged one by one and committed with the composed message and trailer block; a sweep is unrepresentable; hooks never run, said out loud | `paths`, `subject`, `body`, `trailers`, `lane` |
| How does a structured command run? | `shell.run` — argv only with no shell ever synthesized; env an allowlist from empty, echoed resolved; the canonical action record digested; timedOut apart from exit; expect codes as data; tier and enforced stated; each stream's excerpt under the 16 KiB ceiling, its cut counted in lines and bytes | `argv`, `cwd`, `env`, `envPassthrough`, `outputs`, `timeoutMs`, `killAfterMs`, `expect`, `tailLines`, `combine`, `tier` |
| What did run X do, by id? | `exec.result` — the runner's metadata beside a bounded tail with the cut counted; an exclusive byte cursor so no boundary line doubles; failedOnly biased to over-emit; unknown ids answer the newest ids, a pruned record answers gone | `runId`, `tailLines`, `sinceCursor`, `failedOnly` |
| How does a builder run? | `build.run` — the structured run with the host toolchain recorded as an input and the over-emitting failure view beside the record; the done-gate keeps its own path until the owner moves it | `argv`, `cwd`, `env`, `envPassthrough`, `outputs`, `timeoutMs`, `killAfterMs`, `expect`, `tailLines`, `combine`, `tier` |
| Was that run deterministic? | `exec.check` — the recorded action re-executed and the declared outputs byte-compared; divergence names every path and keeps the first run beside the second as a .check twin; execution is never skipped on a match | `runId` |
| How is the harness being used, right now, portably? | `report.usage` — the any-moment usage report from the logs alone — capability use, leaks, candidates — written as JSON with markdown beside; window bounds stated inside | — |
| What did a past session say or decide? | `session.recall` — verbatim quotes from this project's own transcripts; interactive over subagent, windows + bookends | `query`, `home`, `max` |
| Which language layer answers for this file? | `language.dispatch` — the declared analyzer dispatch, per file | `path` |
| What does this file's syntax tree measure? | `ast.metrics` — parsed-tree numbers, never regex guesses | `path` |
| Which containers are running? | `container.ps` — the daemon's own JSON rows, structured; `unsupported` without docker, remedy named | — |
| What did this container log, since last time? | `container.logs` — a bounded, cursored delta read — the withheld cut counted never dropped; pass the returned cursor to read only new lines | `name`, `tailLines`, `sinceCursor` |
| How does one command run inside a container? | `container.exec` — one argv run in the named container, no shell synthesized; exec.run's answer shape — transcript on disk, the excerpt under the 16 KiB ceiling with its cut counted, exit intact, the required deadline a verdict; `unsupported` without docker, remedy named | `name`, `argv`, `timeoutMs`, `tailLines` |
| Which languages make up this repository? | `repo.languages` — the Linguist inventory via the pinned image; `unsupported` without docker, remedy named | — |
| Does the corpus meet the declared quality dials? | `quality.check` — per-dimension findings with thresholds quoted; `paths` keeps only the named files' findings and above-floor rows, `dimensions` only the named dials' blocks, status and above-floor rows, the rest counted as withheld; a dial the check does not judge is refused by name | `paths`, `dimensions` |
| What floor does the quality ratchet hold? | `quality.baseline` — records today's findings as the floor; growth is weakening | — |
| Did a change weaken the checks? | `quality.weakening` — raises, widenings, and deletions on the threshold surfaces as `{key, from, to}`; a weakening-note reference excuses, echoed | `diff` |
| Which reviewer owns each semantic dimension? | `review.route` — the dimension-to-agent table with verdict paths under docs/reviews/; missing verdicts are named gaps; spawning stays with the model | `dims` |
| Which model tier should take this task? | `route_task` — the deterministic escalation score (deep ≥4, frontier ≥7); retrieval routes cheap; privacy vetoes and classifier refusals answer a lower tier with the downgrade recorded | `description`, `retrieval`, `contradictoryRequirements`, `architecturalDomains`, `failedVerifiedAttempts`, `securityTrustBoundary`, `externalResearchSynthesis`, `irreversibleMigration`, `lowConfidenceReview`, `longHorizon`, `refusedByClassifier` |
| How is the turn's reply recorded? | `reply.record` — the four sections as one typed row — the Answer owed, Evidence, Gaps and Needs you when the turn has them; the Stop gate renders the message from it, and a section past its ceiling is refused | `answer`, `evidence`, `gaps`, `needsYou` |
| How are the turn's movement and reply recorded in one call? | `turn.record` — both typed payloads written together through ledger.movement and reply.record, or neither when either half is refused; never inside capability.batch | `movement`, `reply` |
| What does the plan say? | `ledger.read` — the plan through the facade — the whole document, one step or one phase by name, or the step in flight; a name the plan does not carry is refused by that name, and reading never changes it | `select`, `name`, `repository` |
| How does the plan change? | `ledger.request` — one typed request judged and applied through the SAME judge the verb uses, the result held to the one conformance before a byte is written, and the ledger stamped as verb-written with both digests on the logged row | `request` |
| What does this repository already provide? | `repo.facades` — the register of facades rendered from the tree — capabilities, verbs, hook families, shared behaviours, adopted technologies, skills, agents, runtimes and CI entry points — as a page and a JSON twin, both stamped with the tree address | — |
| How are several calls made in one round trip? | `capability.batch` — several capability calls answered in order as one bounded result, each row carrying its own status so a refusal in one hides none of the others; whole rows kept under the ceiling with the cut counted; a batch inside a batch refused | `calls` |
| Is this revision ready to push? | `push.ready` — ready only when the recorded local gate verdict is the checked-out tree's own address and nothing differs from the revision; both addresses and every differing path named, and the one push command when ready; it never pushes | `revision`, `repository` |
| How does the gate run on a declared host? | `remote.run` — the exact tree synced over the pinned ssh transport, the far side held to the sent address before anything runs, and the declared command's verdict read from its marker — green, red, another tree, or a transport failure named as one; a green of the declared verdict command recorded where push.ready and the push wall read it, any other verdict of it clearing that record; the far transcript kept under a run id exec.result reads and answered as a counted excerpt; an undeclared host or command refused by name | `host`, `command` |
| How is a declared host's key pinned? | `remote.pin` — its ED25519 key scanned over IPv4 and written under its alias into the repository's pinned key file only at the confirmed fingerprint, that alias's old line replaced and every other kept; a different key writes nothing and names both fingerprints | `host`, `fingerprint` |
| Is a declared host ready to run the gate? | `remote.ready` — each requirement the host declares, and karma's own version and address of the synced tree there, probed over the pinned transport and named fulfilled, lacking, or needing an administrator; dry by default, and with apply a lacking requirement's declared provision runs and it is probed again | `host`, `apply` |
| Which session in the declared fleet waits, and on what? | `fleet.report` — every repository listed under fleet.repositories whose newest session transcript ends at an owner question nobody answered — the session, the moment it was asked, how long it has waited and the question's first line — read from the session's own record, never its screen; beside them every awaits entry a fleet ledger declares that names a repository the fleet does not list or a step that ledger does not carry, with why; beside them every current step awaiting a step elsewhere in the fleet not yet closed, with when that step first took the flight or that the moment is unrecorded; and every current step that could run now, held by no open wait, in a repository whose newest session has not moved within the quiet window; and the fleet's critical chain — the longest path through every open step, each estimated at its repository's median proof time, crossing repositories where a step awaits another — with its total, the repositories it could not weigh, and whether a cycle was left out; no fleet declared answers none; and, where a broker is declared, every session registered on the fleet bus from any machine with its step, state, last-seen time and unread count, an unreadable bus said in the sentence | `home` |
| Which runs of this project are still running? | `exec.list` — every run whose record holds no exit and whose leader still lives — its id, pid, command and age — through the one running judgment exec.stop reads; a run that has ended is not named | — |
| How is a delegated prompt rendered from a declared template? | `template.render` — the template named, every field bound and none left unused, the static body's digest and the rendered prompt's digest journaled under the session, and the prompt answered ending on the marker line a delegating door reads | `name`, `fields` |
| Which inference templates does this project declare? | `template.list` — every template under the declared template roots, by name | — |
| How is a bug on karma itself filed? | `bug.report` — one record fingerprinted by its normalised title and command under the runtime directory; a repeat answers the id it duplicates with its state and is counted as seen again | `title`, `command`, `kind`, `evidence` |
| Which bugs has karma filed on itself? | `bug.list` — the filed records, open or closed as asked, with the karma version and repository each was seen in | `state` |
| Which catalog symbol already spells this value? | `catalog.find` — the symbol, its file and line to import, narrowed to a path's grammar when one is given; found false when none spells it; unsupported without a declared catalog | `spelling`, `path` |
| How is a new constant added to the catalog? | `catalog.add` — one typed Rust constant appended to the asked or first catalog file and the index refreshed; a value already named is refused with its symbol, and a file at the line ceiling with the next catalog file | `symbol`, `value`, `path` |
| What does the constant catalog hold, and where does it collide? | `catalog.index` — the catalog files, the files this build read, and every symbol name declared twice and value two symbols spell | — |
| How does a session send a typed message to another? | `bus.publish` — the message held to the bus contract before anything is reached — refused naming every field it breaks — then appended to its recipient's inbox stream; the stream and id answered; the password read only from its home, never an argument; or, in its place, a control act held to the control contract and appended to its machine's control stream for that machine's supervisor | `message`, `control` |
| What has arrived in this session's inbox? | `bus.read` — the inbox read through the session's consumer group — its own unsettled entries first, so a restarted reader resumes, then the undelivered — each with its id, acknowledged unless asked not to, the cursor the last id answered | `session`, `acknowledge` |
| How does a session announce itself on the bus, and keep saying it is alive? | `bus.register` — the registration held to its contract before the broker is reached, then written with a heartbeat that lapses after its time to live and the time it was last seen; calling it again with the current registration is the heartbeat | `registration`, `ttlSeconds` |
| Which sessions are on the bus, and which have gone? | `bus.status` — every registered session with its machine, repository, step and model, alive while its heartbeat stands and gone once it lapsed, each with when it was last seen and how many inbox messages it has not settled | — |
| How does karma update itself and this repository? | `karma.update` — the installed karma asked to install the newest release — current answered with nothing downloaded, the published sha256 verified first, the binary placed on a fresh inode and the previous one placed back if the new one will not launch — then init this repository; checkOnly asks only whether a newer release is out; the run's exit and lines answered, and this server forwards every later call to the installed binary, so no reconnect is needed | `checkOnly` |
<!-- capability-table:end -->

## Sources

- `crates/karma-capabilities/src/registry_rosters.rs` and `registry_rosters_rest.rs` — every roster
- `crates/karma-capabilities/src/file_read_ranges.rs`, `path_argument.rs`;
  `crates/karma-contracts/src/read_roots.rs`
- `crates/karma-capabilities/src/search_exact.rs`, `search_request.rs`
- `crates/karma-capabilities/src/exec_ops.rs`, `exec_start.rs`, `exec_wait.rs`, `exec_result.rs`,
  `shell_run.rs`
- `crates/karma-capabilities/src/land_ops.rs`, `land_trailers.rs`, `json_read.rs`, `json_edit.rs`,
  `ledger_read.rs`, `ledger_movement.rs`, `reply_record.rs`, `session_analyze.rs`
- `crates/karma-contracts/src/movement.rs`, `reply_sections.rs`, `exemption.rs`, `wall_rungs.rs`,
  `command_lossy.rs`, `covered_shapes.rs`
- `crates/karma-hooks/src/walls.rs`, `wall_dials.rs`, `wall_shapes.rs`, `covered_wall.rs`,
  `interpreter_wall.rs`, `ledger_wall.rs`, `push_wall.rs`, `output_policy.rs`
- Probed with `karma invoke` (karma 3.0.1), 2026-09-28: `repo.search.exact` on `a[b` and
  `exact\(`, `repo.search` on `fn exact(`, `repo.find` on `{main,lib}`, `file.read` and
  `repo.list` on `../kapcom`, `session.analyze` measured.
