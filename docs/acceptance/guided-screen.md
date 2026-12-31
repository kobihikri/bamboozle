# The first run against a real Bambu Studio

Made on 2026-12-31 with a Linux build of commit 24458bd, not yet a released
package: the owner ruled that the release follows this run. The audit file
the run left is beside this page, `guided-screen.audit.jsonl`;
`sh scripts/check-acceptance.sh` holds both.

## Where

The recorder machine: an Ubuntu 24.04 virtual machine with
Bambu Studio 02.09.02.65 from its official AppImage, nobody signed in, one
printer set up (Bambu Lab H2C), nothing personal on it.

The run wrote in a copy of that Studio's own data folder, without the two
filaments an earlier build had installed there, and Studio was then started
on that copy. The machine's original folder was only read: no file in it
changed. Why a copy is the first finding below.

## What ran

`bamboozle --studio-dir <the copy>`, the guided screen in a terminal, driven
by its keys: find `polyterra`, tick; find `petg-basic`, tick; review; go ahead.

- Polymaker's index came from presets.polymaker.com (477,418 bytes), and one
  preset with it (7,715 bytes). Nothing else was fetched.
- eSUN's package was read from the machine's Downloads folder, where a person
  had saved it from eSUN's site (578,765 bytes).
- The review named two additions, no removal, and the folder.
- The result: 2 planned, 2 done, 0 failed; the program ended with code 0.

## What Studio shows

In Prepare, under the project's filaments, User presets, Custom, Studio shows
"Polymaker PolyTerra PLA" and "eSUN PETG-Basic" for the Bambu Lab H2C at
0.4 mm. Neither was selected or sliced with.

## Findings

- **An older install would be renamed, not recognised.** The earlier build
  installed "PolyTerra PLA @..."; this one names the same filament "Polymaker
  PolyTerra PLA @...". From reading the code, the screen would open with the
  old one ticked, and going ahead would remove it and add it under the new
  name. This was not run.
- **Every ticked filament is fetched, installed already or not**, because its
  name is compared only after its preset was read.
- **A removal nobody asked for.** In a plain dry run with no filament named,
  a filament installed earlier that no vendor offers now was planned for
  removal.
- **Studio often crashes as it starts on this machine** (exit 139). It is not
  the presets: started in turn on a copy with them and a copy without, it
  crashed three times of four with them and four of four without.
