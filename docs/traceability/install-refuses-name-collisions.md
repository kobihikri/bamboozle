# install-refuses-name-collisions

**Promise.** A name held by a system preset, by a user preset that inherits from one, or by a different standalone preset is refused by that name and nothing is written; the very preset that already stands is left untouched, with its `.info`.

**Verifier.** `karma proof-filter install_collision`

| Fixture | Fires | Spares |
|---|---|---|
| `install_collision_refuses_inheriting_twin` | a standalone preset written beside an ordinary vendor import of the same name | a name with no such twin |
| `install_collision_refuses_system_name` | a system preset's name accepted | a name no system preset holds |
| `install_collision_same_bytes_is_noop` | a second identical import rewriting the `.info` Studio has since stamped, or a different preset written over the first | a first import |

**Red.** Stamped with no name ever refused: `test result: FAILED. 0 passed; 3 failed` (exec-1798552611484-86330-104).

**Mutations.** `data/mutations/install-refuses-name-collisions.json`: the twin never looked for; a system name matched by inequality; an identical preset written again.

**Bound.** This step is narrower than the plan's title in one place: stating replacement lets a different standalone preset be overwritten, but an inheriting twin is refused even then, because removing a user's preset and the cloud record behind it is not something this tool does yet; the refusal says to remove it in Studio. No fixture exercises the stated replacement; the next step, which stamps the replaced preset's `.info`, is where it is first held. An inheriting twin is recognised by where it stands, one folder above the standalone folder, not by reading its parent. The system names are handed in by the caller; taking them from the profile library belongs to the step that wires the command. Two presets are the same when their written JSON is byte for byte the same.
