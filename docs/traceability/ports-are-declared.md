# The ports are declared, one step each

Each port is a trait in `bamboozle-run`, exported, declared as a facade in
`docs/contracts/FACADES`, and carrying its `Contract:` line. A step's proof
is `sh scripts/check-facades.sh --has bamboozle-run <Port>`; its red is the
tree before the trait was exported. The build's own guard refuses a facade
with no contract line.

| Step | Port | Contract |
|---|---|---|
| `clock-port-is-declared` | `Clock` | `docs/contracts/clock-and-glyphs.md` |
| `glyphs-port-is-declared` | `Glyphs`, `Mark` | `docs/contracts/clock-and-glyphs.md` |
| `answers-are-declared` | `Answer`, `Refusal` | `docs/contracts/run.md` |
| `locator-port-is-declared` | `StudioLocator`, `Studio`, `Printer` | `docs/contracts/studio-locator.md` |
| `catalogue-words-are-declared` | `Offer`, `Preset`; `Package` | `docs/contracts/catalogue.md`; `acquisition.md` |
| `catalogue-port-is-declared` | `Catalogue`, `Licence` | `docs/contracts/catalogue.md` |
| `acquisition-port-is-declared` | `Acquisition` | `docs/contracts/acquisition.md` |
| `changes-are-declared` | `Change`, `Plan`, `Files` | `docs/contracts/preset-writer.md` |
| `writer-and-recorder-ports-are-declared` | `PresetWriter`, `Recorder` | `preset-writer.md`, `recorder.md` |
| `outcome-is-declared` | `Outcome` | `docs/contracts/run.md` |
| `face-port-is-declared` | `Face`, `Tick`, `Verdict` | `docs/contracts/face.md` |
| `run-is-declared-and-refuses` | `run`, `Ports` | `docs/contracts/run.md` |
| `screen-facade-is-declared` | `draw`, `View` (crate `bamboozle-tui`, proof also `sh scripts/check-ratatui.sh`) | `docs/contracts/screen.md` |

The words a port speaks (`Studio`, `Offer`, `Plan` and the rest) are declared
as facades too, because a contract test may build and read them. `run`
answers a failed outcome saying it is not yet written.

A facade may be a type alias (`Answer`); the contract check learned that in
the step that declared it, after first refusing the alias as un-annotated.

**Not covered.** A declared port holds no behaviour: its clauses are owed by
the steps the contract names, and stay open until those close.
