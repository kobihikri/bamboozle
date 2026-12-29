# filament-import-preflight

**Promise.** The slice begins from a tree the local gate has judged green, and that verdict is recorded against the tree's own content address, so a later failure belongs to the slice and not to what it inherited.

**Verifier.** `sh scripts/verdict-stands.sh`

| Check | Fires | Spares |
|---|---|---|
| the recorded address equals the tree's address | no verdict is recorded, or the verdict judged a tree that has since changed | a green gate run with no edit after it |

**Red.** Stamped before the gate was rerun: the verdict on record judged the tree as it stood before the plan was made live, so the check exited 1 (exec-1798547723617-86330-3).

**Bound.** The check compares addresses and never runs the gate; a gate whose three stages pass with no tests in the workspace is still recorded green, which is the state this slice starts from.
