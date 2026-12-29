# catalogue-source-port-reads-a-folder

**Promise.** A catalogue is read through one port, `CatalogueSource`: its index, and each preset at the path the index names. `FolderCatalogue` is one source behind it, a folder laid out as the vendor lays out its site. It gives the files as they stand, refuses any path that is not made of plain names alone, so nothing outside the folder is read, and refuses a preset it lacks by its path.

**Shared behaviour.** Strategy: each source (`FolderCatalogue` now, the vendor's site next). Port: `CatalogueSource`. Injection site: the catalogue command, which picks the source once.

**Verifier.** `karma proof-filter catalogue_source_folder`.

| Fixture | Fires | Spares |
|---|---|---|
| `catalogue_source_folder_gives_its_index_and_presets` | the index or a preset not read as it stands | files the folder holds |
| `catalogue_source_folder_refuses_a_path_outside_it` | a file outside the folder read through a path that climbs out | paths within the folder |
| `catalogue_source_folder_names_a_missing_preset` | a missing preset answered, or refused without its path | presets the folder holds |

**Red.** `test result: FAILED. 0 passed; 3 failed` (exec-1798560781379-86330-260).

**Mutations.** `data/mutations/catalogue-source-port-reads-a-folder.json`.

**Bound.** A link inside the folder that points outside it is followed; the check is on the path's spelling. The vendor's site as a source is not built here.
