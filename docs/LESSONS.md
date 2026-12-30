# Lessons

What a later session cannot work out from the code in this repository. Each
entry says what was observed, on what, and what it rests on. An entry marked
*not observed* is a question still open, kept here so nobody takes silence
for an answer.

## The cloud clock runs ahead of the local one

A custom filament that replaces one Studio has already synced must carry, in
its `.info` file, a time later than the copy the cloud holds. Otherwise Studio
takes the cloud's copy as the newer one at its next start and puts the old
values back, though the file on disk was written correctly.

Observed on 2026-12-29 with Bambu Studio 02.09.02.65 on macOS: a preset
stamped with this machine's clock was reverted at launch, because the cloud's
times ran about eight hours ahead of it. The installer therefore writes a time
later than the one the standing `.info` carries, whatever the local clock says.
That one second past the standing time is enough was inferred from that single
observation and then held in one live import that survived a launch and a
sync; it is not known to be the cloud's rule.

## The printer and a custom filament

*Observed once, on an idle H2C with Studio 02.09.02.65.* A filament this tool
installed can be chosen for a filament slot in Studio's device view, and the
slot is afterwards named by it: set to Polymaker HT-PLA Pro, the slot read
back as Polymaker HT-PLA Pro with its own 210-230 °C nozzle range, not as a
generic filament.

Where to look for it surprised: the slot's chooser lists the tool's filament
under its vendor on the **System presets** tab, by the filament's short name
without the `@printer` part; its Filament Manager tab says "No filaments".
The slot's tile keeps only the short type label, PLA.

Not observed: a slice or a print with the slot so set, or the slot after
Studio or the printer restarts.

## The Studio version the rules were read from

Every rule for resolving a preset — values laid over a parent by extruder
variant name, `nil` taking the parent's value, a short per-variant value
spread before the merge, the keys replaced whole, the preset's own include
template not laid over its parent, numbers losing trailing zeros, which keys
are lists — was read off what Bambu Studio 02.09.02.65 with profile set
02.09.00.93 wrote for one preset, Polymaker HT-PLA Pro for the H2C. They were
fitted to that output, not taken from Studio's source. A new Studio version,
or a preset that uses a feature this one does not, can break them without any
test here failing; `scripts/oracle-capture.sh` captures a new reference from a
project Studio saved.

## Where Studio keeps things

- Custom filaments stand at `user/<account>/filament/base/<name>.json` with a
  `.info` beside each; a preset Studio's own import stores stands one folder
  up and inherits from a system preset.
- Studio reads presets only when it starts. A write while it runs is not seen,
  and may be overwritten when it quits.
- Studio copies its system profiles into its data folder the first time it
  starts. Before that, they are only in `resources/profiles` of its
  installation. Seen on Windows 11, 2026-12-29.
- On Windows, git's line-ending conversion changes fixture bytes and breaks
  the fixture digests; `.gitattributes` forbids conversion for that reason.

## Releasing

- A tag pushed to a repository created seconds earlier started no workflow;
  pushing the same tag again did. Cause unknown.
- The packages are unsigned by the owner's ruling of 2026-12-29.
