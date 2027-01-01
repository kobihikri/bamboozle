# Contract: the command

**Facade.** The `bamboozle` program: arguments and a terminal or pipe in; an
exit code, lines on standard output and error, files in Bambu Studio's
folder and an audit file out. It composes the real strategies and calls the
run. Tests reach it by running the built program against a Studio folder and
a vendor source they prepared.

- **CMD-1** (command-runs-plain) When output is not a terminal, or `--plain` is given, no screen is drawn: each step is one line, with bytes and milliseconds.
- **CMD-2** (command-runs-plain) In plain mode the choice comes from flags: `--vendor`, `--printer`, `--add`, `--remove`, `--nozzle`.
- **CMD-3** (command-runs-plain) Without `--yes`, plain mode prints the plan and writes nothing.
- **CMD-4** (command-runs-plain) With `--yes`, plain mode applies the plan, and the named filaments are in Studio's folder under `<vendor> <material> @<printer> <nozzle> nozzle`.
- **CMD-5** (command-runs-plain) `--version` prints the name and version; `--help` names every flag.
- **CMD-6** (command-dry-run-writes-nothing) Under `--dry-run` every step but the writes runs, every line says it is a dry run, the summary says "would", and Studio's folder is byte-for-byte unchanged.
- **CMD-7** (command-exits-by-outcome) Exit 0 when everything planned was done, or nothing needed doing.
- **CMD-8** (command-exits-by-outcome) Exit 1 when something failed; what was done stays done and is named.
- **CMD-9** (command-exits-by-outcome) Exit 2 when Bambu Studio is running in plain mode; nothing is written.
- **CMD-10** (command-exits-by-outcome) Exit 3 on arguments it does not understand, with the reason on standard error and nothing fetched.
- **CMD-11** (command-opens-the-screen) In a terminal with no flags the guided screen opens, and Enter through its steps installs what was ticked.
- **CMD-12** (command-opens-the-screen) Quitting the screen leaves the terminal as it was found and Studio's folder unchanged.
- **CMD-13** (command-opens-the-screen) After a run the audit file exists where the result says, one line per record.
- **CMD-14** (every-line-is-run-by-a-contract-test) Where no Studio folder stands the run fails with exit 1, naming the folder, before any vendor is contacted or any download looked for.
- **CMD-15** (guided-screen-shows-its-manner) On the guided screen a dry run says so in every state, and where the locale names no UTF-8 (the first set of `LC_ALL`, `LC_CTYPE`, `LANG`) every mark is drawn in ASCII.
- **CMD-16** (guided-choice-finds-by-typing) On the guided screen in a terminal, the keys typed after `/` reach the choice as the letters they type, a key that means something else when nothing is typed included: finding the one filament by three letters, ticking it and approving installs it.
- **CMD-17** (guided-screen-shows-its-manner) With `NO_COLOR` set to anything but nothing, the guided screen sends the terminal no colour.
- **CMD-18** (plain-names-only-sites-it-contacts) Plain mode says it will contact a site only when it will: where every package is read from a folder, no line says so.
- **CMD-19** (esun-arrives-by-itself) eSUN's filaments are listed and installed with nothing asked of the person and no page opened: from the package the Open Filament Database publishes, else from the one last had, kept in `bamboozle-packages`, else from the copy the program carries. Where eSUN's own package is in the downloads folder, or was kept from there, its filaments are read from that one instead, and nobody is contacted for them.
- **CMD-20** (polymaker-lists-without-its-site) Where Polymaker's site does not answer, its filaments are listed and installed all the same: from the list last had, kept in `bamboozle-packages`, else from the copy of its list and profiles the program carries.
- **CMD-21** (the-screen-dates-a-list) On the guided screen a manufacturer's page says when its list was retrieved, as PAG-17 has it, whichever way the list was had: from its site, the person's download, the copy kept or the one carried.
- **CMD-22** (the-result-says-whose-studio) On the guided screen, with `--studio-dir` naming another folder than the one this system keeps Studio's data in, every state says that it is not the person's own Bambu Studio.
- **CMD-23** (the-command-offers-every-size) Every vendor the command composes is offered, and installs, at each nozzle size the person's printers have, as CAT-16 to CAT-18 have it. Where no size is asked for, the filament is installed at one its vendor published.
- **CMD-24** (the-command-follows-the-printers-chosen) On the guided screen Printers lists every printer the Studio on this machine ships a profile for, and one chosen there is offered every vendor's filaments for it, in that run and in every later one, plain or guided. The choice is kept in `bamboozle-printers.txt`, beside `bamboozle-packages`, and not in Studio's folder.
- **CMD-25** (the-command-follows-the-printers-chosen) In plain mode `--printer` may name any such printer, chosen before or not, and choosing it so lasts for that run alone.
