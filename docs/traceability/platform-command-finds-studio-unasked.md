# platform-command-finds-studio-unasked

**Promise.** `--studio-dir` is optional: without it the command reads and writes Studio's data folder where this system keeps it for the user running the command. A folder named on the command line outranks that. On a system the tool does not place, the flag is still required and the command answers with its usage line.

**Verifier.** `karma proof-filter cli_platform`

| Fixture | Fires | Spares |
|---|---|---|
| `cli_platform_finds_studio_unasked` | a command that demands `--studio-dir` | — the named folder is the second fixture |
| `cli_platform_flag_outranks_the_default` | the system's folder written although another was named | — |

**Red.** Stamped while the flag was required: `test result: FAILED. 1 passed; 1 failed` (exec-1798554730055-86330-149). The fixture that passed at the red is the one whose bug did not exist yet; its mutation below shows it can fail.

**Mutations.** `data/mutations/platform-command-finds-studio-unasked.json`: the flag demanded again; the system's folder preferred over the flag.

**Bound.** The fixtures run on the system that builds them, so only macOS has run them; Windows and Linux are exercised only through the pure rule in `platform-data-dir-per-system`. With no flag the command now writes into the user's real Studio folder, and it still does not check that Studio is closed.
