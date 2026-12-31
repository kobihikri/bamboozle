# Contract: a zip archive read from memory

**Facade.** The function `bamboozle_preset::unpacked`. A vendor's package
that is a zip archive is read through it and through nothing else; nothing
is ever extracted to disk, and an entry's name is data, never a path.

- **ARC-1** (catalogue-esun-holds-the-contract) `unpacked(bytes)` answers every entry of the archive, its name as the archive spells it and its bytes unpacked, in the archive's order, whatever the entry holds.
- **ARC-2** (catalogue-esun-holds-the-contract) Bytes that are no zip archive are refused, saying they are no bundle; nothing is answered as empty.
- **ARC-3** (every-line-is-run-by-a-contract-test) An archive one of whose entries will not unpack is refused whole, with the cause; no entry of it is answered.
- **ARC-4** (files-are-packed-as-they-were) `packed(files)` answers a zip archive that `unpacked` answers as the same files, by the same names and in the same order; the same files make the same archive.
