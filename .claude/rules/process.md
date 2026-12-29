---
paths:
  - "docs/**/ledger.json"
---
# The process, as a table

Generated from the transition table in `karma_contracts::process_machine` by `karma rules process`; never edited by hand — a coherence fixture holds this file byte-equal to the render, and every state-moving verb and hook records its transition id on the row it writes, so a flow nobody can read back never happened.

| Transition | From | To | Event | Owner | What the model receives |
|---|---|---|---|---|---|
| `session-opens` | no step in flight | a step in flight | the host starts a session | SessionStart hook | the standards card, and the orientation line naming the current step |
| `prompt-pins-the-step` | a step in flight | unchanged | a prompt arrives | UserPromptSubmit hook | the step, its proof preview, and the measured orientation line |
| `edit-off-surface` | a step in flight | unchanged | an edit lands off the step's surface | PostToolUse hook | a focus-drift notice asking for one disposition |
| `proof-passes` | a step in flight | a step in flight | the step's proof exits zero | prove verb | the step closed, the next step named; on the last, every step done |
| `proof-fails` | a step in flight | unchanged | the step's proof exits non-zero | prove verb | the proof's own output; nothing moves |
| `step-parks` | a step in flight | the step parked | the work cannot honestly proceed | ledger park verb | every following tick carries the question and its age |
| `owner-decides` | the step parked | a step in flight | the owner answers | ledger decide verb | the ruling kept on the step |
| `request-rewrites` | a step in flight | unchanged | a typed request is judged and applied | ledger request verb | the ledger's digest before and after |
| `phases-declared` | a step in flight | unchanged | the ledger's phases are declared from a spec | ledger phase declare verb | the phases, their skeleton steps and every step's phase written; the ledger re-stamped |
| `phase-closes` | a step in flight | unchanged | the last step of a phase closes | prove verb | the phase closed and its demo spoken; a regressed skeleton refuses the close and is named |
| `phase-opens` | a step in flight | unchanged | a phase's skeleton becomes the step in flight | prove and reconcile verbs | the phase opened, its ordinal and its skeleton named |
| `red-recorded` | a step in flight | unchanged | the step's proof fails before the work | ledger red verb | the red stamped on the step with the surface digest; a pass, a vacuous run and a broken build are refused by name |
| `movement-recorded` | a step in flight | unchanged | the turn records its movement, when it chooses to | ledger.movement capability | movement recorded for the step on this turn, rendered in place of the derived one |
| `stop-renders-the-panel` | a step in flight | unchanged | the turn ends | Stop hook | the DEMO-DISTANCE panel rendered from the recorded movement or the one derived from the turn's edits, closes and reds; a turn without its reply is refused |
| `ledger-hand-edited` | a step in flight | the ledger hand-edited | the ledger changes outside its verbs | FileChanged hook | the ledger was edited outside prove; run prove before trusting the step |
| `reconcile-admits` | the ledger hand-edited | a step in flight | the hand edit is admitted | ledger reconcile verb | the ledger re-validated and re-stamped |
| `cache-cause-stamped` | a step in flight | unchanged | a compaction, a model switch, or an idle gap past the TTL | PreCompact, PostModelSwitch and UserPromptSubmit hooks | the cause, on the cache cell and at the next prompt |
| `landing-commits` | a step in flight | unchanged | explicit paths are committed | land.commit capability | the commit id and the paths; hooks never run there |
| `interaction-set` | a step in flight | unchanged | the interaction is set to strict or free | mode verb | the mode with the command that leaves it; free yields the movement demand and the drive rung, and the walls stand in both |
| `ledger-retires` | a step in flight | the ledger retired | the plan is replaced while steps of it stand open | ledger retire verb | the ruling kept on the ledger, no step current, and every writer refusing it by name |

A transition whose `To` reads `unchanged` leaves the state where it stood; the ledger is the single authority on which state that is, and `karma ledger current` answers it.
