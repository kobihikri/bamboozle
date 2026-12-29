# cli-stages-carry-refusals

**Promise.** Reading a bundle, resolving a parent chain and installing a preset can each answer with a refusal, and identifying answers with one preset per printer; an import ends with the first refusal, and no preset of a bundle is installed unless every preset of it was read and resolved.

**Verifier.** `karma proof-filter ports_`

| Fixture | Fires | Spares |
|---|---|---|
| `ports_refusal_of_a_parent_installs_nothing` | the first preset installed before the second one's missing parent is found | a bundle of two presets that both resolve, both installed |
| `ports_refusal_of_an_install_is_answered` | an installer's refusal swallowed and the import answered as done | — the spare is the first fixture's second half |

**Red.** Stamped with the interfaces changed but refusals dropped — an unresolved preset skipped, an install's refusal discarded: `test result: FAILED. 0 passed; 2 failed` (exec-1798553106043-86330-114).

**Mutations.** `data/mutations/cli-stages-carry-refusals.json`: unresolved presets skipped; an install's refusal dropped. The eight earlier rows on the composition were respelled to the new code and still turn their fixtures red.

**Bound.** "Nothing is written" holds up to the first install: when the second of two presets is refused by the installer, the first is already on disk, and nothing takes it back. The eight earlier composition fixtures were adapted to the new signatures, not weakened: each still asserts what it asserted. The profile library now answers its refusal through the interface instead of an empty chain. The command's stand-in stages were adapted too; they are replaced by the real ones in the next step. The step was added to the plan because the interfaces could not carry what the real stages answer.
