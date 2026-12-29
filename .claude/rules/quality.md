---
paths:
  - "**/*.rs"
  - ".claude/*.json"
---
# Quality rules

Generated from the RESOLVED `quality.*` configuration — declared values over the shipped
defaults, the same resolution `quality.check` measures with — so this prose and the report can
never quote two different dials. Regenerate via `rules_doc.rs`, never by hand; a coherence test
holds the table equal to the configuration.

<!-- quality-table:begin — generated from the resolved quality config; regenerate via rules_doc.rs, never by hand -->
| Dimension | Threshold | Status | Note |
|---|---|---|---|
| magicNumbers | every integer or float literal outside a named constant | engaged | — |
| duplicateStrings | a string of 2+ characters written 2+ times | engaged | — |
| fileLength | 200 | engaged | — |
| nestingDepth | 4 | engaged | — |
| parameterCount | 3 | engaged | — |
| typesPerFile | 1 | engaged | — |
| abbreviations | 2 | engaged | suggest severity by design; findings never block |
| descriptionLength | 500 | engaged | suggest severity by design; findings never block |
| dispatchChains | 4 | engaged | a proxy measure capped at suggest; the judgment belongs to review |
| namingFormat | — | delegated-to-clippy | rides the ecosystem linter's naming rules; clippy denies warnings in this workspace |
| deadCode | — | delegated-to-clippy | clippy already denies dead_code via -D warnings |
| layout | — | unsupported | undeclared by design — declare quality.layout.map to engage |
| sharedBehaviour | — | unsupported | undeclared by design — declare quality.sharedBehaviour.map to engage |
| functionLength | 20 | engaged | — |
| cyclomaticComplexity | 4 | engaged | — |
| testsApart | an implementation item beside an inline #[cfg(test)] module body | engaged | — |
| duplicateConstants | a string of 2+ characters declared as a const or static value in 2+ files | engaged | — |
| duplicatedDispatch | the same 3+ match-arm patterns matched in 2+ functions | engaged | suggest severity by design; findings never block |
| constructorSites | — | unsupported | undeclared by design — declare quality.constructorSites.map to engage |
<!-- quality-table:end -->

The dials: `quality.gate` and `quality.weakening` default to suggest — findings inform, and only
the block dial fails `verify.change`. A baseline at `.claude/quality-baseline.json` suppresses
recorded findings but counts them out loud; its growth is a weakening finding, never a quiet pass.

Generated files are declared, never self-asserted: `quality.generated` lists globs, and a file one of
them matches is skipped by every literal dial — `magicNumbers`, `duplicateStrings`,
`duplicateConstants` — in `quality.check`, prove's surface delta and the write wall alike, while the
structural dials still judge it. A glob matching no file is refused by `quality.check` and, at the
block dial, by the gate; widening the list is a weakening finding.

Platform callbacks are declared, never self-asserted: `quality.parameterCount.platformCallbacks` maps
each callback type a platform fixes to its parameter types, copied from the platform's header. A C
function whose parameter types are exactly one declared list (whitespace around a pointer's star
ignored) is set aside by `parameterCount` in `quality.check`, prove's surface delta and the write wall
alike, and listed under `parameterCount.setAside` with its file, line, function and callback; every
other dial still judges it. Declaring or widening an entry is a weakening finding.
