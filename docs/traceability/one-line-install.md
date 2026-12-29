# one-line-install

**Promise.** One command installs bamboozle from the newest release: `install.sh` for macOS and Linux, `install.ps1` for Windows, each given as a one-liner in the README.

**Verifier.** `sh scripts/install-probe.sh`: runs `install.sh` from this tree into a scratch folder, demands that the installed command answers a version, and that both one-liners stand in the README and `install.ps1` exists.

**Red.** `the probe exited non-zero` (exec-1798575710854), against placeholder scripts.

**Bound.** The probe needs the network and GitHub, so it is not part of the local gate. It runs the script from this tree, not the copy the one-liner fetches. `install.ps1` is only checked to exist here; it was run on a Windows 11 machine after this step. Intel macOS and Linux paths of `install.sh` were not run. The installed binary is unsigned.
