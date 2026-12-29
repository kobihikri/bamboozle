# studio-running-is-read-on-windows-and-linux

**Promise.** Whether Bambu Studio runs is read from the process list of Windows and of Linux, each asked its own way. A list that cannot be read names no Studio. Quitting and reopening Studio are refused on those systems, with no tool run.

**Verifier.** `karma proof-filter listed_studio`.

| Fixture | Fires | Spares |
|---|---|---|
| `listed_studio_reads_running_from_each_systems_process_list` | a listed Studio answered as closed, or a system asked the other's way | a Studio the list does not name |
| `listed_studio_takes_no_list_as_not_running` | an unreadable process list answered as a running Studio | a list that names Studio |
| `listed_studio_refuses_a_restart` | a quit or a reopen answered as done, or a tool run for it | the running question |

**Red.** `test result: FAILED. 0 passed; 3 failed` (exec-1798564503723), against a stand-in that asked nothing.

**Mutations.** `data/mutations/studio-running-is-read-on-windows-and-linux.json`: the two systems' questions swapped; an unreadable list taken as running; a quit answered as done.

**Bound.** The fixtures hold what each system is asked, through stand-in tools; that Windows' shell and Linux's `pgrep` answer as assumed is not held here. The Windows question was first run for real on a Windows 11 machine after this step. The Linux process name `bambu-studio` is taken from the executable's name and has not been seen on a Linux machine; a packaging that runs Studio under another name would be read as closed. An unreadable list still reads as closed, as on macOS. The test's expected spellings were moved from named constants into the assertions after the red, to keep one declaration of each spelling; what they demand is unchanged or stricter.
