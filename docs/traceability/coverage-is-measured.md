# Coverage is measured

**Promise.** `sh scripts/check-coverage.sh --report` prints how many lines of
production code the tests run, the files left out of the count, and each file
with missed lines. Without arguments it fails unless every line is run; with
`--missed N` it fails past N missed lines. Nothing is left out yet.

**Verifier.** The script itself, in its three modes. Measured when the step
closed: 96.13% of lines, 73 of 1,886 missed, across eighteen files.

**Both polarities.** Strict mode on that tree: exit 1, "73 missed lines, 0
allowed". `--report --missed 72`: exit 1. `--report --missed 73`: exit 0.

**Not covered.** The figure counts every test, not only contract tests; the
ledger's later steps move the tests behind contracts and then make the strict
mode part of the gate.
