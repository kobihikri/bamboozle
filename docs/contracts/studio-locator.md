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
