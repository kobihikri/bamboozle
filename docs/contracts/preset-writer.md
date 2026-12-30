# Contract: the preset writer

**Facade.** The port `bamboozle_run::PresetWriter`. Strategies: Studio's
folder, and the dry run. The same suite runs against both; for the dry run
every "is written" below reads "is reported as it would be written, and the
folder is unchanged".

- **WRI-1** (writer-applies-and-verifies, writer-dry-run-is-a-strategy) Applying an addition writes the preset and its info file in the user's filament folder, in the form Studio itself writes.
- **WRI-2** (writer-applies-and-verifies, writer-dry-run-is-a-strategy) Applying a removal deletes only a preset this tool installed; anything else is refused and untouched.
- **WRI-3** (writer-applies-and-verifies) An addition whose name a system preset or a preset of the user's already holds is refused, naming the holder.
- **WRI-4** (writer-applies-and-verifies) An addition written again replaces this tool's own copy and outranks the copy Studio's cloud holds.
- **WRI-5** (writer-applies-and-verifies) A write is whole or absent: an interrupted write leaves no partial file.
- **WRI-6** (writer-applies-and-verifies, writer-dry-run-is-a-strategy) `verify(plan)` answers, per change, whether the folder now holds what the plan says.
- **WRI-7** (writer-applies-and-verifies, writer-dry-run-is-a-strategy) Each call reports the bytes written and the files created, changed and removed.
- **WRI-8** (writer-dry-run-is-a-strategy) After any sequence of calls to the dry run, the folder is byte-for-byte what it was.
