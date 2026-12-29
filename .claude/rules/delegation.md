---
paths:
  - ".claude/*.json"
---
# Delegation: the owner grants, an agent applies, nothing more

Some acts wait on the owner at a terminal: a configuration edit, a karma update, an install, a
push. A grant lets the owner write those acts down once, so an orchestrator can drive the
terminals without the owner at each one.

## How it works

- **The owner grants, at a terminal.** `karma delegate grant` reads the exact acts back and
  writes the grant only when the owner confirms their digest. A grant is bound to one
  repository, expires, and lists each act whole: the configuration key and its value, or the
  executable and its sha256. It never holds a pattern or a wildcard. An update and a push never
  share one grant.
- **An agent applies, one act at a time.** `karma delegate apply <grant> <act>` performs the act
  itself, exactly as the grant wrote it, once, and only in the grant's own repository. A run act
  runs only while the executable's bytes still digest to what the grant recorded. Each use is
  journaled, and that spends the act.
- **The owner reads and ends grants.** `karma delegate list` shows every grant and its uses, and
  `karma delegate revoke <grant>` ends one at once.

## What the walls refuse

The pre-tool wall refuses an agent's `delegate grant`, however the binary is run. It also
refuses any Bash line or file tool aimed at the grant store under `~/.karma/delegations`. No
pre-tool allow exists for any act: apply performs the act; it never admits a tool call.

## The residual, stated plainly

any agent on this machine can replace the verifier, the binary, the settings or the journals; a grant is a record of intent and an audit trail, not a boundary

The walls read what a line spells. A store path built inside a variable, or an act reached
through a script, passes them, because every agent runs as the owner's user. Treat a grant as
consent written down, not as a lock.
