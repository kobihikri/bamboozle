# install-locates-the-user-folder

**Promise.** The folder a custom filament is installed into is `<data dir>/user/<preset folder>/filament/base`, the preset folder read from the `app` section of Studio's configuration, and `default` when that names nobody or no configuration stands.

**Verifier.** `karma proof-filter install_locates`

| Fixture | Fires | Spares |
|---|---|---|
| `install_locates_logged_in_folder` | a logged-in user's filament sent to the default folder | a configuration naming preset folder `1234509876` |
| `install_locates_default_folder` | an empty folder name joined into the path, or a missing configuration treated as an error | a configuration with an empty preset folder; a data directory with no configuration |

**Red.** Stamped with nobody ever read and the path cut short: `test result: FAILED. 0 passed; 2 failed` (exec-1798552052626-86330-91).

**Mutations.** `data/mutations/install-locates-the-user-folder.json`: the section and the key swapped; an empty folder name accepted.

**Bound.** A configuration that exists but does not read as JSON is treated like none at all and sends the filament to `default`; nothing says so until the journal step records the decision. That the preset folder is also the user id Studio hashes into a filament id is the design's statement, unverified here. The layout is the one seen on macOS; the Windows and Linux data directories are found by the caller and have no step yet. The command's stand-in pipeline and the command word `filament` now take their spellings from this module, so the layout is written once.
