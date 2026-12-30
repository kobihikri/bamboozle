# Contract: the Studio locator

**Facade.** The port `bamboozle_run::StudioLocator`. Strategy: the installed
Bambu Studio of this system. The suite runs against every strategy, each
given a data folder laid out as that system lays it out.

- **LOC-1** (locator-finds-studio) `find` answers Studio's data folder and the user's filament folder, logged in or not, on the macOS, Windows and Linux layouts.
- **LOC-2** (locator-finds-studio) `find` refuses with "no Studio" when the data folder is absent, naming where it looked.
- **LOC-3** (locator-finds-studio) `printers` answers the printers the user has set up, by Studio's own preset names, with their nozzle sizes.
- **LOC-4** (locator-finds-studio) `printers` answers none, not a failure, when no printer is set up.
- **LOC-5** (locator-finds-studio) `is_running` answers whether Studio runs now, and never decides it from a stale answer.
- **LOC-6** (locator-finds-studio) Each call reports the bytes it read.
- **LOC-7** (locator-looks-where-told) Pointed at a folder, `find` and `printers` answer from that folder, and `is_running` answers no: no program is known to keep a folder that was named.

**What stands behind the locator.** `studio_data_dir` places Studio's data
folder from a system's name and the variables that system sets. Whether
Studio runs is the port `StudioProcess`; its strategies, `MacStudio` and
`ListedStudio`, ask the system's own tools through the port `SystemTool`,
where a test stands in. The names a layout is made of are exported beside
them: the three systems, the variables, the data folder, the settings file
and the kind of a preset's companion file.

- **LOC-8** (studio-stands-on-contracts-alone) The data folder is placed for macOS, Windows and Linux from the home, the roaming folder, and on Linux the configured folder when one is set.
- **LOC-9** (studio-stands-on-contracts-alone) A system nobody placed, or one whose variable is unset, has no data folder; a variable set to nothing counts as unset.
- **LOC-10** (studio-stands-on-contracts-alone) Whether Studio runs is read from the system's own process list, by the program's exact name.
- **LOC-11** (studio-stands-on-contracts-alone) A process list that cannot be read is taken as Studio not running.
- **LOC-12** (studio-stands-on-contracts-alone) Where Studio cannot be quit and reopened for the person, the asking is refused, not pretended.
- **LOC-13** (studio-stands-on-contracts-alone) On macOS a quit answers only once the process is gone.
