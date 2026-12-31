# Notices

`bamboozle` is an independent project. It is not affiliated with, endorsed by
or sponsored by Bambu Lab, Polymaker or eSUN. "Bambu Lab", "Bambu Studio",
"Polymaker" and "eSUN" are trademarks of their owners and are used here only to say what
the tool works with.

## What ships in a release

The released program contains this project's own code (MIT, see `LICENSE`)
and the Rust crates it depends on, each under its own licence.

The program carries a copy of Polymaker's list and Bambu Studio profiles
(`data/polymaker/presets.zip`), for when their site cannot be reached. They are
Polymaker's, published at `Polymaker3D/Polymaker-Preset` under the MIT licence,
which is inside the copy. When you are online the tool asks their site first.

It does **not** contain eSUN's profiles, whose terms do not allow it. You
download that file from eSUN's own site and the tool reads it and keeps it on
your computer.

The program also carries a few short lists of Bambu Studio setting names
(`data/studio/*.txt`), written down from reading Bambu Studio's published
source so that a filament is saved in the shape Studio itself saves it.
Bambu Studio is published by Bambu Lab under the GNU AGPL-3.0.

## What is in this repository for testing only

These files are used by the tests and are not part of the released program.
Each stays under its owner's licence, not this project's:

| Files | From | Licence |
|---|---|---|
| `fixtures/studio-system/` | Bambu Studio's bundled system profiles | GNU AGPL-3.0, Bambu Lab |
| `fixtures/golden/*/source.json` and vendor bundles under `fixtures/` | Polymaker's published presets (`Polymaker3D/Polymaker-Preset`) | MIT, Polymaker |
