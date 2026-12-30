# cli-old-name-is-retired

**Promise.** The command is built under one name only, `bamboozle`. The old name `bambu`, which reads as Bambu Lab's own product, is no longer built, and the design no longer documents the command under it.

**Verifier.** `sh scripts/one-binary.sh`: the binaries the workspace builds are `bamboozle` alone.

**Red.** `the probe exited non-zero` while both names were built (exec-1798559171754-86330-228).

**Carried with it.** Every end-to-end test starts the command as `bamboozle`; `cli_dry_run_exit_codes` expects the usage under that name. `cli_platform.rs` and `cli_verify.rs` changed only in the name of the binary they start.

**Bound.** This promise covers the command's name alone. The crate folders (`bamboozle-*`) and the repository (`bamboozle`) have since been renamed too; neither still carries the name of the first capability.
