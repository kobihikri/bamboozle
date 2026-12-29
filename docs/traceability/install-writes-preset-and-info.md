# install-writes-preset-and-info

**Promise.** An install leaves `<name>.json` and `<name>.info` in the folder and nothing else; the `.info` of a new preset carries an empty sync marker and an empty setting id; an install whose files cannot be placed is refused and leaves the folder as it was.

**Verifier.** `karma proof-filter install_writes`

| Fixture | Fires | Spares |
|---|---|---|
| `install_writes_preset_and_info` | a preset written without its `.info`, or an `.info` that is not the five rows Studio writes | one preset installed into an empty folder for user `4455667788` |
| `install_writes_atomically` | a staged file left behind after a good install or after a refused one | a placement that refuses every file |

**Red.** Stamped with nothing written: `test result: FAILED. 0 passed; 2 failed` (exec-1798552390476-86330-99).

**Mutations.** `data/mutations/install-writes-preset-and-info.json`: the `.info` never written; a staged file never removed.

**Bound.** The five rows and their order, the space after an empty value and the closing line break were read from `.info` files Studio wrote on the proof machine. Each file is placed by one rename, so no file is ever half-written, but the pair is not one step: a disk that takes the `.info` and then refuses the preset leaves an `.info` naming no preset. The interruption is modelled by a placement that refuses; a process killed between the two renames is not exercised. The file name is the preset's name as it stands; a name holding a character a platform forbids in file names is not yet refused. The time written is handed in by the caller, who owns the clock. Placement is a function the installer is built with, which is where a Windows rename that replaces will be given.
