# platform-data-dir-per-system

**Promise.** `studio_data_dir` answers where Studio keeps its data on the system named, read through that system's variables: `$HOME/Library/Application Support/BambuStudio` on macOS, `%APPDATA%\BambuStudio` on Windows, `$XDG_CONFIG_HOME/BambuStudio` on Linux and `$HOME/.config/BambuStudio` when that variable is unset or empty. A system outside those three, or one whose variable is unset, has no directory.

**Verifier.** `karma proof-filter platform_data_dir`

| Fixture | Fires | Spares |
|---|---|---|
| `platform_data_dir_follows_each_system` | a system given another's folder; Linux ignoring its configuration variable | Linux without that variable |
| `platform_data_dir_refuses_what_it_cannot_place` | a folder invented for an unknown system or a missing home; an empty variable taken as a path | — |

**Red.** Stamped against a stand-in that answered the bare folder name: `test result: FAILED. 0 passed; 2 failed` (exec-1798554611275-86330-144).

**Mutations.** `data/mutations/platform-data-dir-per-system.json`: the home folder preferred over the configuration variable; an empty variable taken as set.

**Bound.** Only the macOS folder was seen on a real machine. The Windows and Linux folders are the ones `docs/DESIGN.md` names and no Studio on those systems has confirmed them. The Flatpak build, which keeps its data under `~/.var/app/`, is not placed. Nothing calls this yet: the command still requires `--studio-dir`.
