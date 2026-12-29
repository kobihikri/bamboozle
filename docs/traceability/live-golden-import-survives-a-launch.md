# live-golden-import-survives-a-launch

**Promise.** Polymaker HT-PLA Pro, imported by the command into the real Studio folder of this machine, stands unchanged and registered with Studio's cloud after Studio has launched and synced.

**Verifier.** `sh scripts/e2e/live-verify.sh`: the command's own `verify filament --synced` against this machine's Studio folder, and the evidence on record in `docs/filament-import-path/evidence/live-import.json`.

**Red.** `the probe exited non-zero` before the import: `bambu: refused — Polymaker HT-PLA Pro @Bambu Lab H2C 0.4 nozzle: its file no longer stands` (exec-1798558640988-86330-217).

**What was done.** On 2026-12-29, with Studio 02.09.02.65 running, `bambu import filament <golden bundle> --restart` exited 0 having quit Studio, written the preset and reopened Studio (exec-1798558675675-86330-218). After the launch the info file beside the preset held a setting id the cloud assigned, and `verify filament --synced` answered `verified` (exec-1798558693725-86330-219). The preset read back after the launch differs from Studio's own resolution in no reference key.

**Before the run.** The owner's Studio user folder was copied aside. The inheriting preset of the same name that had been imported through Studio to capture the reference, and the reference copy made through Studio's dialog, were deleted through Studio with the owner's leave.

**Bound.** One machine, one Studio version, one preset. This proof reads the owner's real Studio folder, so it holds only on this machine while that filament stands. Seeing the filament in Studio's list, and on the printer, is the next step's.
