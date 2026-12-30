# A crate exports its facades and nothing new

**Promise.** `docs/contracts/FACADES` declares what each crate may export.
`sh scripts/check-facades.sh` refuses an export the file does not declare, and
a legacy line whose export is gone, so the list of 79 exports that predate the
contracts can only shrink. `--built` also demands that each of the eleven
declared facade entries is exported and that every test builds; it is red
until the facades exist.

**Verifier.** The script. Both polarities, on the tree at the close: a legacy
line removed gave exit 1 naming `bamboozle-run next`; a legacy line added for
an item nobody exports gave exit 1 naming it; the true file is green.

**Not covered.** The script reads `lib.rs` alone: an item made public deeper
in a public module is not seen, and `bamboozle-preset` exports one such module
(`ports`), itself listed as legacy.
