# filament-import-release

**Promise.** The command ships as `bamboozle` 0.1.0. Installed from this tree into a folder outside the repository, it answers `bamboozle --version` with its name and version and plans the golden import there. A workflow, run when a version tag is pushed, tests the workspace and builds the command on macOS (Apple silicon and Intel), Windows and Linux, and attaches one package for each to that tag's release. The README says where to get them, that they are not code-signed, and what is proven on which platform.

**Verifier.** `sh scripts/release-probe.sh`; the fixture `cli_version_is_answered` holds the version answer in the test suite.

| Check | Fires | Spares |
|---|---|---|
| `release-probe.sh` | no version given, the installed command answering another name or version, no plan printed outside the repository, a platform's package missing from the workflow | a tree that ships |
| `cli_version_is_answered` | no version answered, or one answered to other words | the usage and the other verbs |

**Red.** `the probe exited non-zero` (exec-1798561921136-86330-266): the tree stood at version 0.0.0 and answered no version.

**Mutations.** `data/mutations/filament-import-release.json`.

**Bound.** The workflow has never run: no remote repository exists yet, so no package has been built on Windows or Linux and none has been downloaded. The probe reads the workflow for each target's name; it does not run it. The packages are unsigned by the owner's ruling. The command does not yet depend on the network crate, so the workflow has not shown that its TLS provider builds on Windows.
