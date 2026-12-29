---
name: quality-baseline
description: Measure the corpus, write the quality baseline, and propose the declared-data numbers with their distributions quoted — the owner declares by accepting. Use when the user says "/quality-baseline" or wants the ratchet's floor recorded.
---
Run `karma invoke quality.check '{}'` and quote the per-dimension counts. Then run `karma invoke quality.baseline '{}'` to record the floor, and report exactly what was recorded.

Propose — never decide — the declared-data numbers the corpus suggests (thresholds, allowlist candidates), each WITH its measured distribution quoted, as questions the owner answers. A baseline may only shrink after this; growth is refused by the check as weakening.
