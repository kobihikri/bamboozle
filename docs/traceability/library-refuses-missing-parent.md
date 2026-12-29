# library-refuses-missing-parent

**Promise.** A preset whose parent or include Studio's system profiles do not hold is refused, naming the missing profile and the version the profile set states.

**Verifier.** `karma proof-filter library_missing_parent`

| Fixture | Fires | Spares |
|---|---|---|
| `library_missing_parent_is_named` | `inherits`, and separately `include`, naming a profile absent from the system directory; a refusal that leaves out the set's version | the ancestry of a preset whose six ancestors are all held, read by the two `library_chain` fixtures through the same resolver |

**Red.** Stamped with a missing profile ending its branch silently: `test result: FAILED. 0 passed; 1 failed` (exec-1798550351659-86330-61).

**Mutations.** `data/mutations/library-refuses-missing-parent.json`: the version read from another key; a missing profile skipped instead of refused. The first row of `library-resolves-parent-chain` was respelled against the resolver that can refuse.

**Bound.** The version is the `version` string of `BBL.json` beside the filament profiles; the fixture `BBL.json` is a hand-written stand-in, and that Studio's own file carries the version under that key is from recall, not yet checked against Studio. A set whose description is absent or states no version is named `unstated`. A profile that is held but does not read is refused too, with no fixture of its own. The read-stage port still cannot carry a refusal, so through the port a refused ancestry is answered as an empty chain; `resolve` is what carries it. The surface was widened to a shared test module holding the fixture directory's path.
