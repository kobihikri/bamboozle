. as $ledger
| "# The ledger, from requirements to production\n\n"
  + "Generated from `docs/bamboozle-guided-path/ledger.json`; the ledger is the\nrecord and this page is its reading. Each step closes only when its proof\nexits 0, after that proof was first seen to fail. A step with a test proof\nnames the tests it will write. Steps closed and archived by the ledger are\nnot listed again.\n\n"
  + "One step is the owner's: `owner-approves-the-screens` closes only on the\nowner's written word, after the owner has read every screen printed on one\npage. Nothing is pushed or released without the owner's word either.\n\n"
  + ([ $ledger.phases[] | . as $phase
      | [ $ledger.steps[] | select(.phase == $phase.id) ] as $steps
      | "## \($phase.title)\n\n*Shown when the phase closes:* \($phase.demo).\n\n"
        + (if ($steps | length) == 0 then "Every step of this phase is closed and archived.\n"
           else "| Step | What is promised | Proof | State |\n|---|---|---|---|\n"
             + ([ $steps[] | "| `\(.id)` | \(.title) | `\(.proof | split(" -- ")[0])` | \(.status) |" ] | join("\n")) + "\n" end)
    ] | join("\n"))
