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

**The printers a person chose.** `ChosenPrinters` is the locator over the
installed one that also knows the printers Studio is not set up with. It is
given the folder of the profiles Studio ships and the file the choice is kept
in, which is the tool's own and stands outside Studio's folder.

- **LOC-14** (every-printer-can-be-chosen) `every` answers the printers set up, which `set_up` answers alone, then every other Bambu Lab printer the Studio on this machine ships a profile for, each once, with every nozzle size that profile names, smallest first. A model whose profile does not read, or names no size, is left out.
- **LOC-15** (every-printer-can-be-chosen) Its `printers` answers, of every printer, those chosen: until a person says otherwise the ones set up. A printer set up later is chosen from then on, unless it was left out by name.
- **LOC-16** (every-printer-can-be-chosen) `turn` chooses a printer that was not chosen and leaves out one that was, and the next locator over the same file answers so. Where the choice cannot be kept it is refused with the reason, and nothing changed.
- **LOC-18** (a-printer-named-is-chosen) Told `also` of printers by name, it answers them among those chosen for as long as it lives, whatever the file says; the file is left as it was, and a name no printer has adds none.
- **LOC-17** (every-printer-can-be-chosen) What it answers to `find` and `is_running` is what the installed Studio answers, and nothing in Studio's folder is written.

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
