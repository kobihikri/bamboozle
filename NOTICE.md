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

The program carries a copy of the eSUN filaments of the
[Open Filament Database](https://openfilamentdatabase.org)
(`data/esun/esun_3d.zip`), for when its site cannot be reached. When you are
online the tool asks that site first. The data is under this licence:

> Copyright © 2025 SimplyPrint ApS and the Open Filament Database contributors
>
> Permission is hereby granted, free of charge, to any person obtaining a copy
> of this software and associated documentation files (the "Software"), to deal
> in the Software without restriction, including without limitation the rights to
> use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies
> of the Software, and to permit persons to whom the Software is furnished to do
> so, subject to the following conditions:
>
> The above copyright notice and this permission notice shall be included in all
> copies or substantial portions of the Software.
>
> THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
> IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
> FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
> AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
> LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
> OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
> SOFTWARE.

It does **not** contain eSUN's own profiles, whose terms do not allow it. If you
download that file from eSUN's site, the tool reads it and keeps it on your
computer.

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
