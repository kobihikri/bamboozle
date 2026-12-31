# bamboozle as an algorithm

Draft of 2026-12-30, written before any of it is coded. It follows the
method of the owner's algorithms repository (`~/git/algorithms`), as read on
that date:

- "an algorithm is declared and analysed before it is coded — its steps
  named, its complexity stated, its lower bound named"
  (`.claude/rules/authoring-preflight.md:44`);
- the template's shape: `# Main Algorithm`, phases, types with predicates,
  numbered steps whose only control words are `Until`, `For each`, `If`,
  `Else`, `Assert`, `Return`, every `Until` with a strictly decreasing
  variant (`algorithm-catalog/ALGORITHM-TEMPLATE.md`);
- state tables with the columns `From | To | By | Required` and terminal
  rows (`docs/catalogue/README.md:59-74`), and for an interface `State |
  What is shown | How it is left` (`docs/intent-clarification-interface-path/
  UI-SPEC.md:62-73`);
- every phase a strategy behind a port, chosen at one composition site;
  instrumentation is a wrapper applied there, "a strategy is never
  instrumented by hand; it is instrumented by being composed"
  (`run-service/src/instrumentation/instrumented.ts`);
- a closed outcome: ANSWERED, REFUSED with a declared reason, FAILED with a
  kind (`run-contract/proto/run/service/instrumentation_outcome.proto`).

What that repository does not have, so it is decided here: a state-machine
notation (its one such entry is marked dropped), a byte count in its record
(it measures microseconds only), and anything about terminals.

# Main Algorithm: RunTask(Task, Terminal)

1. Inject StudioLocator = ListedStudio, Catalogue[Vendor] = the vendor's
   own strategy, PresetWriter = StudioFolderWriter, Recorder = AuditFile,
   Face = GuidedScreen if Terminal.IsInteractive else PlainLines
2. Studio = StudioLocator.Find()
3. If (!Studio.IsFound) Return Failed(NO_STUDIO)
4. Printers = Studio.Printers()
5. For each Vendor in Task.Vendors
    5.1 Face.Announce(Vendor.Hosts)
    5.2 Offers[Vendor] = Catalogue[Vendor].Offers(Printers)
6. Installed = Recorder.InstalledByThisTool(Studio)
7. Until (Plan.IsApproved || Face.HasLeft)    -- variant: none; the user ends it
    7.1 Ticks = Face.Choose(Offers, Installed)
    7.2 Plan = Changes(Installed, Ticks)
    7.3 Plan.IsApproved = Face.Review(Plan, Studio.Folder)
8. If (Face.HasLeft) Return Left
9. Until (!Studio.IsRunning || Face.HasLeft)  -- variant: none; a wait the user may leave
    9.1 Face.AskToCloseStudio()
10. For each Change in Plan                    -- variant: changes not yet tried
    10.1 Fetched = Catalogue[Change.Vendor].Preset(Change)   if Change.IsAddition
    10.2 Outcome[Change] = PresetWriter.Apply(Change, Fetched)
11. Verified = PresetWriter.Verify(Plan, Outcome)
12. Return Result(Plan, Outcome, Verified, Recorder.Path)

Step 7 and step 9 have no decreasing variant: they wait on a person. They
terminate only by the user's act, which the interface always offers (Esc).
Everything else terminates in the count of vendors and changes.

## States

| From | To | By | Required |
|---|---|---|---|
| Starting | Asking | the run begins | — |
| Asking | Looking | what to do and whose filaments are answered | at least one vendor |
| Looking | Choosing | studio, printers and every vendor's offers are read | at least one printer and one offer |
| Choosing | Asking | Esc | — |
| Looking | Failed | a locator or catalogue strategy fails or refuses | the reason, and `r` to look again |
| Choosing | Reviewing | Enter | — (an empty plan says "nothing to change") |
| Reviewing | Choosing | Esc | ticks kept |
| Reviewing | Waiting for Studio | Enter while Bambu Studio runs | — |
| Waiting for Studio | Applying | Studio is seen closed | — |
| Reviewing | Applying | Enter while Studio is closed | a plan that is not empty |
| Applying | Verifying | every change was tried | — |
| Verifying | Done | all changes done and found as written | terminal |
| Verifying | Partly done | some change failed | terminal; `r` re-enters Applying with the failed ones |
| any but Applying | Left | `q` | terminal; nothing written |
| Applying | Verifying | Esc | the change in flight finishes first; the rest count as not tried |

No transition reaches a write except Reviewing → Applying.

## Ports and their strategies

| Port | Answers | Strategies today | To come |
|---|---|---|---|
| StudioLocator | where Studio keeps its data, its printers, whether it runs | per operating system | — |
| Catalogue | a vendor's hosts, licence, offers for printers, one preset | Polymaker (its preset site) | a second vendor |
| PresetWriter | apply one change; verify a plan | Studio's folder; a dry run that writes nothing | — |
| Recorder | keep each record; what this tool installed | a file of lines | — |
| Face | announce, choose, review, show progress, show the result | the guided screen; plain lines | — |
| Glyphs | the mark for each state | thirteen single-width marks; an ASCII twin | — |

### How a vendor's files arrive (owner's ruling, 2026-12-30)

A second port, Acquisition, with two strategies the user chooses between
for any vendor: **Fetch** (the tool downloads from the manufacturer's
site) and **Bring** (the tool points at the manufacturer's page, the user
downloads in their browser, and the tool finds the package and imports
from it). The tool never carries a vendor's files. Both strategies say
the same sentence before anything moves, and it is one shared message,
Polymaker's included: the files come from the manufacturer's own site
and belong to the manufacturer. A Fetch the site refuses offers Bring
instead of failing. Second vendor: eSUN (see `research.md`).

A vendor is one Catalogue strategy and nothing else in the tool names a
vendor. A new task (a new use case) is a new Main Algorithm over the same
ports, wrapper and Face.

## The base every strategy runs under

One wrapper, applied where strategies are injected (step 1) and nowhere
else, so a strategy that is not measured cannot be composed. For every call
it writes one record through the Recorder:

| Field | Meaning |
|---|---|
| sequence | the call's place in the run |
| port, operation, strategy | what was asked, of which implementation |
| started, microseconds | when, and how long (shown as milliseconds) |
| bytes in, bytes out | read or fetched; written or sent |
| source, destination | host and address; path |
| outcome | answered, refused with its reason, or failed with its kind |
| files | created, changed, removed |

The apply list, the result screen and the audit file are three views of
these records.

## Cost

With v vendors, f filaments offered and c changes planned: one index fetch
per vendor and one preset fetch per addition, so v + c requests at most;
time linear in f to build and draw the list, and in c to apply. Lower
bound: every offer must be read once to be shown and every change written
once, so Ω(f + c); the design meets it. Space is linear in f.

## Not yet decided

- Whether a failed write is undone or kept and named (today: kept, named).
- Where the audit file lives on each operating system.
- Whether the user-wait loops need a time limit in plain mode.
