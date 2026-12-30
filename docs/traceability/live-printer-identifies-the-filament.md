# live-printer-identifies-the-filament

**Promise.** On the H2C, the imported filament can be chosen for a filament slot, and Studio afterwards names that slot by the filament, not by Generic PLA.

**Verifier.** `sh scripts/e2e/attested.sh ams-slot`: the check is made at the machine, and the script holds it to a record of who saw what and that it holds.

**Red.** The probe exited non-zero while `docs/filament-import-path/evidence/ams-slot.json` recorded nothing.

**Observed.** `docs/filament-import-path/evidence/ams-slot.json`: slot B, set to Polymaker HT-PLA Pro through Studio's device view, read back as Polymaker HT-PLA Pro with a 210-230 C nozzle range, then was put back to Generic PLA High Speed.

**Bound.** One printer, one slot, one filament, seen once through Studio's window. No slice or print was made with the slot so set, and nothing was restarted in between. The record is an attestation: no command can repeat it.
