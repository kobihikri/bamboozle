# guard-system-names-are-listed

**Promise.** `SystemProfileLibrary::names` answers the name of every system profile the set holds, one per profile file, and nothing for a folder that is not there.

**Verifier.** `karma proof-filter library_names`

| Fixture | Fires | Spares |
|---|---|---|
| `library_names_lists_every_system_profile` | a name missing, or a name the library cannot load | — |
| `library_names_of_no_folder_are_none` | a name invented for a folder that is not there | the fixture profile set |

**Red.** Stamped against a stand-in that answered the set's version as its only name: `test result: FAILED. 0 passed; 2 failed` (exec-1798554905708-86330-151).

**Mutations.** `data/mutations/guard-system-names-are-listed.json`: no names at all; the version answered as a name.

**Bound.** Only filament profiles of the one vendor folder the library indexes are listed. Nothing calls this yet.
