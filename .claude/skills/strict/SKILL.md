---
name: strict
description: Put this session into strict interaction — the ledger's demands bind again: the turn owes its movement record and the drive rung holds a stop while steps remain open. Use for "strict mode", "go strict", "bind the ledger's demands", "resume harness work", or after a stretch of free conversation.
---
Strict is what the harness ships, and it is the mode harness WORK happens
in. Two demands bind in it, both measured and neither a matter of style:
the turn records its movement through `ledger.movement`, and the drive rung
holds a stop while open steps remain and the current step is not parked.

1. Run `karma mode strict`. The verb writes `process.interaction`
   into `.claude/harness.json` where every surface already reads it, journals
   the change as the `interaction-set` transition, and answers with the mode
   and the command that leaves it. Do not edit the configuration by hand:
   a dial nobody journaled is a dial nobody can read back.
2. Read the answer back to the operator. The next prompt's orientation line
   and the status line both carry the mode in force, so there is never a
   question about which one is on.
3. The demands resume at the NEXT stop, not retroactively: a turn that
   already ended in free owes nothing.

The walls are not part of this dial. A quality refusal, a blind-wait
refusal, a protected path, the red-first rung — every one of them stands in
both modes. Strict and free decide what a TURN owes, never what a write is
allowed to be. To go the other way, run `karma mode free`.
