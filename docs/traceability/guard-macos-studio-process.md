# guard-macos-studio-process

**Promise.** On macOS, `MacStudio` answers whether Bambu Studio runs from the process list (an unreadable list reads as not running), asks it to quit through the system's scripting tool and answers only once the process is gone, giving up after a bounded number of looks, and reopens it by its bundle identifier.

**Verifier.** `karma proof-filter mac_studio`

| Fixture | Fires | Spares |
|---|---|---|
| `mac_studio_reads_running_from_the_process_list` | a Studio reported running when the list does not hold it or cannot be read | a listed Studio |
| `mac_studio_quit_waits_until_gone` | a quit answered before the process left, or answered done for one that never leaves | a Studio that leaves after two looks |

**Red.** Stamped against a stand-in that never asked for a quit: `test result: FAILED. 0 passed; 2 failed` (exec-1798555323229-86330-160).

**Mutations.** `data/mutations/guard-macos-studio-process.json`: an unreadable list read as running; a quit answered without looking.

**Bound.** The fixtures drive stand-in tools; the real tools were not run against a live Studio here. The executable name `BambuStudio` and identifier `com.bambulab.bambu-studio` were read from the installed application's own description (exec-1798555167871). Nothing calls this yet; Windows and Linux have no counterpart.
