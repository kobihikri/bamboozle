# cli-accepts-restart

**Promise.** The command takes `--restart` and its usage names it. An import that writes the folder Studio on this system reads is run only while Studio is closed: refused while it runs, or, given `--restart`, Studio is quit first and reopened after. A folder named with `--studio-dir` that is not that folder, and a dry run, are not held to it. `--skip-running-check` writes without asking whether Studio runs.

**Verifier.** `karma proof-filter cli_restart`.

| Fixture | Fires | Spares |
|---|---|---|
| `cli_restart_is_accepted` | the flag answered as a usage error | a dry run given the flag, which still writes nothing |
| `cli_restart_is_named_in_the_usage` | a usage text leaving the flag out | the usage naming it |

**Red.** `test result: FAILED. 0 passed; 2 failed` (exec-1798558176452-86330-206).

**Mutations.** `data/mutations/cli-accepts-restart.json`.

**Observed, not held by a fixture.** With Studio running on the development Mac and a scratch home, the command answered `bambu: refused — Bambu Studio: is running, and it reads presets only when it starts; quit it, or ask for a restart` and exited 1 (exec-1798558270200-86330-210).

**Bound.** No fixture runs the refusal or the restart through the command: whether Studio runs is a fact of the machine the tests run on, and a restart would quit the developer's Studio. The guard itself is held by `install_running` and the macOS process by `mac_studio`. The process is asked the macOS way on every system; Windows and Linux are not yet answered. `cli_platform_finds_studio_unasked` now passes `--skip-running-check`, because it writes this system's own folder under a scratch home.
