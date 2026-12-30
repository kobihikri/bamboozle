# The ports are declared, one step each

Each port is a trait in `bamboozle-run`, exported, declared as a facade in
`docs/contracts/FACADES`, and carrying its `Contract:` line. A step's proof
is `sh scripts/check-facades.sh --has bamboozle-run <Port>`; its red is the
tree before the trait was exported. The build's own guard refuses a facade
with no contract line.

| Step | Port | Contract |
|---|---|---|
| `clock-port-is-declared` | `Clock` | `docs/contracts/clock-and-glyphs.md` |

**Not covered.** A declared port holds no behaviour: its clauses are owed by
the steps the contract names, and stay open until those close.
