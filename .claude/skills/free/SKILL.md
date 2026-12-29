---
name: free
description: Put this session into free interaction — a turn may end without its movement record and the drive rung stops holding stops, so conversation, review and exploration are not fought by the ledger's demands. Use for "free mode", "go free", "just talk", "stop demanding the movement record", "let the turn end".
---
Free is for the stretches that are not a ledger step: a question, a review,
an exploration, a decision being talked through. The ledger's two demands
yield in it — the turn owes no movement record, and the drive rung stops
holding a stop while steps remain open — so the session can answer and end.

1. Run `karma mode free`. The verb writes `process.interaction`
   into `.claude/harness.json`, journals the change as the `interaction-set`
   transition, and answers with the mode and the command that leaves it.
   Do not edit the configuration by hand: a dial nobody journaled is a dial
   nobody can read back.
2. Say the mode back to the operator. Both the orientation line and the
   status line carry it with its toggle, so the state is never a guess.
3. Free is not a licence to move the ledger. A step still closes only
   through its own proof, and nothing here changes what a proof judges.

The walls stand unchanged: the quality dials still refuse a worsening
write, the blind-wait rung still refuses a swallowed exit, protected paths
are still protected. This dial decides what a TURN owes, never what a write
is allowed to be. To bind the demands again, run `karma mode strict`.
