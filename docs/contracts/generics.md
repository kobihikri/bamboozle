# Contract: Studio's generic presets

**Facade.** The port `bamboozle_run::Generics`: the generic filament presets
Bambu Studio ships, each with the printers it is for. A preset published for
no printer names its parent in general ("Generic PLA @System"); Studio keeps
one generic preset for each printer and nozzle size, and this port finds it.

- **GEN-1** (a-generic-preset-is-found-for-a-printer) `parent(wanted, printer)` answers the name of the generic preset that is called as the one wanted, whatever stands after ` @` in either name, and is for that printer at that nozzle size.
- **GEN-2** (a-generic-preset-is-found-for-a-printer) Where no preset of that name is for the printer, the name is tried again without its last word, so that "Generic PLA Matte" finds "Generic PLA". Where none is found, there is no parent.
