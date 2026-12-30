# The ledger, from requirements to production

Generated from `docs/bamboozle-guided-path/ledger.json`; the ledger is the
record and this page is its reading. Each step closes only when its proof
exits 0, after that proof was first seen to fail. A step with a test proof
names the tests it will write. Steps closed and archived by the ledger are
not listed again.

One step is the owner's: `owner-approves-the-screens` closes only on the
owner's written word, after the owner has read every screen printed on one
page. Nothing is pushed or released without the owner's word either.

## Ground and guardrails

*Shown when the phase closes:* The crates are named bamboozle, coverage is measured, contracts are written and the build fails on a broken guardrail.

Every step of this phase is closed and archived.

## Contracts and facades

*Shown when the phase closes:* Ten contracts, every facade declared, and a build that fails on a broken guardrail.

| Step | What is promised | Proof | State |
|---|---|---|---|
| `clock-port-is-declared` | The clock port is a declared facade: the only source of time, naming its contract | `sh scripts/check-facades.sh --has bamboozle-run Clock` | done |
| `glyphs-port-is-declared` | The glyphs port and its thirteen marks are declared facades | `sh scripts/check-facades.sh --has bamboozle-run Glyphs && sh scripts/check-facades.sh --has bamboozle-run Mark` | done |
| `answers-are-declared` | What every port answers is declared: a value with its bytes, or a refusal with its reason | `sh scripts/check-facades.sh --has bamboozle-run Answer && sh scripts/check-facades.sh --has bamboozle-run Refusal` | done |
| `locator-port-is-declared` | The Studio locator port is a declared facade, with the Studio and the printers it answers | `sh scripts/check-facades.sh --has bamboozle-run StudioLocator && sh scripts/check-facades.sh --has bamboozle-run Printer` | done |
| `catalogue-words-are-declared` | The words a catalogue speaks are declared: a package, an offer, a preset | `sh scripts/check-facades.sh --has bamboozle-run Offer && sh scripts/check-facades.sh --has bamboozle-run Preset` | done |
| `catalogue-port-is-declared` | The catalogue port is a declared facade, one strategy per vendor | `sh scripts/check-facades.sh --has bamboozle-run Catalogue && sh scripts/check-facades.sh --has bamboozle-run Licence` | done |
| `acquisition-port-is-declared` | The acquisition port is a declared facade: how a vendor's files arrive | `sh scripts/check-facades.sh --has bamboozle-run Acquisition` | done |
| `changes-are-declared` | The words a writer speaks are declared: a change, a plan, the files touched | `sh scripts/check-facades.sh --has bamboozle-run Plan && sh scripts/check-facades.sh --has bamboozle-run Files` | done |
| `writer-and-recorder-ports-are-declared` | The preset writer and the recorder ports are declared facades | `sh scripts/check-facades.sh --has bamboozle-run PresetWriter && sh scripts/check-facades.sh --has bamboozle-run Recorder` | done |
| `outcome-is-declared` | What a run leaves is declared: the counts, the failures with their reasons, the audit file | `sh scripts/check-facades.sh --has bamboozle-run Outcome` | done |
| `face-port-is-declared` | The face port is a declared facade: how the run speaks to a person and hears them | `sh scripts/check-facades.sh --has bamboozle-run Face && sh scripts/check-facades.sh --has bamboozle-run Verdict` | done |
| `run-is-declared-and-refuses` | The run is a declared facade taking its ports, and refuses until it is written | `sh scripts/check-facades.sh --has bamboozle-run run && sh scripts/check-facades.sh --has bamboozle-run Ports` | done |
| `screen-facade-is-declared` | The screen's draw is a declared facade: one view drawn onto a frame of any size | `sh scripts/check-facades.sh --has bamboozle-tui draw && sh scripts/check-ratatui.sh` | done |

## The run begins on stand-ins

*Shown when the phase closes:* A run finds Studio, says whose files it will fetch and reaches the list.

| Step | What is promised | Proof | State |
|---|---|---|---|
| `run-takes-a-task` | The run takes a task naming the vendors and whether it is a dry run | `sh scripts/check-facades.sh --has bamboozle-run Task` | done |
| `run-fails-without-studio` | A run whose locator finds no Studio ends Failed with the locator's reason, having visited Starting, Looking, Failed | `cargo test -p bamboozle-run --test run_contract --quiet` | done |
| `run-looks-before-it-chooses` | A run that finds Studio tells the face each vendor's hosts and whose files they are before asking for the package, reads the offers and reaches Choosing | `cargo test -p bamboozle-run --test run_contract --quiet` | done |

## The screens, drawn and approved

*Shown when the phase closes:* Every state printed on one page, read and approved by the owner.

| Step | What is promised | Proof | State |
|---|---|---|---|
| `screen-asks-one-question` | Every state of the screen shows the wordmark, its step and exactly one question or status sentence, with at most four key hints, one rule and no side pane | `cargo test -p bamboozle-tui --test screen_contract --quiet` | current |
| `screen-looks-and-names-hosts` | Looking shows the hosts to be contacted and whose files they are before any request, and each call as a sentence with bytes and time | `cargo test -p bamboozle-tui --test screen_contract --quiet` | open |
| `screen-chooses` | Choosing puts the vendor and printer in the question, groups filaments under family headings with counts that open and close, ticks rows, picks nozzle sizes with 0.4 on by default, and finds by typing | `cargo test -p bamboozle-tui --test screen_contract --quiet` | open |
| `screen-reviews` | Reviewing shows every addition and removal and the folder, is the only state offering a write, and says nothing will change for an empty plan | `cargo test -p bamboozle-tui --test screen_contract --quiet` | open |
| `screen-applies-and-ends` | Waiting for Studio says how to go on; applying shows each change as it finishes with bytes and time; the result shows counts that reconcile, failures with reasons and the audit file, with the audit lines behind one key | `cargo test -p bamboozle-tui --test screen_contract --quiet` | open |
| `screen-follows-the-window` | Every state is drawn whole from the frame's own size: at 200x60, 80x24 and 60x16 nothing is cut mid-word, and below the smallest size one sentence asks for a larger window | `cargo test -p bamboozle-tui --test screen_contract --quiet` | open |
| `screen-needs-no-colour` | Every meaning carried by colour is also carried by a mark and a word; the thirteen marks have an ASCII twin chosen by BAMBOOZLE_ASCII or a dumb terminal; only the sixteen named colours are used | `cargo test -p bamboozle-tui --test screen_contract --quiet` | open |
| `screens-are-printed-for-the-owner` | Every state of the screen, with realistic Polymaker and eSUN data, is printed as text at 80x24 and 60x16 into one page the owner can read, regenerated by a command and held equal to the code | `sh scripts/check-gallery.sh` | open |
| `owner-approves-the-screens` | The owner has read the printed screens and approved them: the approval names the page's digest, so a later change to any screen asks again | `sh scripts/check-approval.sh` | open |

## The whole run on stand-ins

*Shown when the phase closes:* Choose, review, apply, verify, retry, with every call recorded and the result reconciled.

| Step | What is promised | Proof | State |
|---|---|---|---|
| `run-leaves-from-choosing` | A run whose person leaves while choosing ends Left, and the writer was never called | `cargo test -p bamboozle-run --test run_contract --quiet` | open |
| `run-reviews-a-plan` | The ticks become a plan of additions and removals the face reviews; back returns to choosing with the ticks kept, quit ends Left with nothing written | `cargo test -p bamboozle-run --test run_contract --quiet` | open |
| `run-applies-what-was-approved` | The writer is called only for changes of a plan the face approved, and an empty plan is never applied: the run ends Done with nothing planned | `cargo test -p bamboozle-run --test run_contract --quiet` | open |
| `run-verifies-and-ends` | After applying, verify is asked once for the whole plan and decides between Done and PartlyDone; with everything answering, the states are Starting, Looking, Choosing, Reviewing, Applying, Verifying, Done | `cargo test -p bamboozle-run --test run_contract --quiet` | open |
| `run-waits-for-studio` | When Studio runs at approval the run waits, asks the face to have it closed, asks the locator again, and applies only once it answers closed; leaving the wait writes nothing | `cargo test -p bamboozle-run --test run_contract --quiet` | open |
| `run-looks-again-on-retry` | When looking fails, the face is shown the reason and may ask to try again, and the run looks again | `cargo test -p bamboozle-run --test run_contract --quiet` | open |
| `run-records-every-call` | Every call the run makes to a port goes through one wrapper that leaves exactly one record with the recorder, in call order, naming port, operation and strategy, with the bytes the call reported and the microseconds between two readings of the clock port; a failed call is recorded as failed with its reason | `cargo test -p bamboozle-run --test run_contract --quiet` | open |
| `run-shows-each-record` | The face is shown each record as it is made, so progress and audit are the same facts; a record the recorder cannot keep fails the run instead of being lost | `cargo test -p bamboozle-run --test run_contract --quiet` | open |
| `run-reconciles-its-result` | The outcome carries the plan and what became of each change: planned, done, failed and not tried always reconcile; one failed change does not stop the others and the run ends PartlyDone naming each failure | `cargo test -p bamboozle-run --test run_contract --quiet` | open |
| `run-retries-only-the-failed` | A retry from PartlyDone applies only the failed changes and keeps the done ones; when the face stops the work the change in flight finishes, the rest count as not tried and the result is verified as usual | `cargo test -p bamboozle-run --test run_contract --quiet` | open |
| `run-stands-on-contracts-alone` | The run crate has no test that predates the contracts and exports nothing but declared facades | `sh scripts/check-contracts.sh --legacy-free bamboozle-run` | open |
| `run-is-covered-whole` | Every line of the run crate and the screen crate is run by a contract test | `sh scripts/check-crate-coverage.sh bamboozle-run,bamboozle-tui` | open |

## The command and its two faces

*Shown when the phase closes:* The same run through the guided face and plain lines, with flags, dry run and exit codes.

| Step | What is promised | Proof | State |
|---|---|---|---|
| `face-plain-says-the-same` | The face has two strategies, the guided screen and plain lines, fed by one table of sentences: for the same run both say the same sentences, and plain lines never wait for a key | `cargo test -p bamboozle-cli --test face_contract --quiet` | open |
| `command-runs-plain` | Without a terminal, or with --plain, the command prints the plan from its flags; with --yes it applies, without it nothing is written | `cargo test -p bamboozle-cli --test command_contract --quiet` | open |
| `command-dry-run-writes-nothing` | --dry-run composes the dry-run writer: the whole run is shown and the folder is unchanged | `cargo test -p bamboozle-cli --test command_contract --quiet` | open |
| `command-exits-by-outcome` | The command exits 0 when done, 1 when something failed, 2 when Studio stayed open, 3 on bad usage with the usage text | `cargo test -p bamboozle-cli --test command_contract --quiet` | open |

## Studio

*Shown when the phase closes:* Real folders found, presets written as Studio writes them, the audit kept.

| Step | What is promised | Proof | State |
|---|---|---|---|
| `locator-finds-studio` | The installed-Studio strategy holds the locator contract on the macOS, Windows and Linux layouts: the folders, the printers with nozzle sizes, whether Studio runs, and the bytes read | `cargo test -p bamboozle-studio --test locator_contract --quiet` | open |
| `writer-applies-and-verifies` | The Studio-folder strategy holds the writer contract: additions in Studio's own form, removals only of this tool's presets, name collisions refused, the cloud copy outranked, writes whole or absent, verify per change | `cargo test -p bamboozle-studio --test writer_contract --quiet` | open |
| `writer-dry-run-is-a-strategy` | The dry-run strategy runs the same writer suite as a second row: it reports what it would write and the folder is byte-for-byte unchanged after any sequence of calls | `cargo test -p bamboozle-studio --test writer_contract --quiet` | open |
| `recorder-keeps-the-audit` | The audit-file strategy holds the recorder contract: one line per record in order with every field, one file per run under the user's data folder, what this tool installed surviving across runs, nothing personal beyond paths | `cargo test -p bamboozle-studio --test recorder_contract --quiet` | open |
| `studio-stands-on-contracts-alone` | The Studio crate has no test that predates the contracts and exports nothing but declared facades | `sh scripts/check-contracts.sh --legacy-free bamboozle-studio` | open |

## Vendors

*Shown when the phase closes:* Polymaker and eSUN behind one port, their files fetched or brought, the manufacturer named.

| Step | What is promised | Proof | State |
|---|---|---|---|
| `catalogue-polymaker-holds-the-contract` | Polymaker is a catalogue strategy holding the vendor contract from a package shaped like its own: name, hosts, licence, offers per printer with families and nozzle sizes, presets named in the promised form, a foreign package refused | `cargo test -p bamboozle-catalogue --test catalogue_contract --quiet` | open |
| `acquisition-fetches` | The fetch strategy holds the acquisition contract against a server on this machine: the package bytes and the address, only the hosts the catalogue named, a time limit and a size limit, and a site's refusal told apart from unreachable | `cargo test -p bamboozle-catalogue --test acquisition_contract --quiet` | open |
| `acquisition-brings` | The bring strategy runs the same suite as a second row: it finds the vendor's package by its published name in a folder, takes the newest, never touches the network, and refuses naming where it looked and the page to download from | `cargo test -p bamboozle-catalogue --test acquisition_contract --quiet` | open |
| `acquisition-says-whose-files` | Both strategies answer the same sentence that the files are downloaded from the manufacturer's own site and belong to the manufacturer, and a refused fetch names bring as the way on | `cargo test -p bamboozle-catalogue --test acquisition_contract --quiet` | open |
| `esun-terms-are-read-whole` | eSUN's terms of service are read in full and recorded with their source: what the tool may do with eSUN's files is stated before any eSUN code is written, and the tool never carries or republishes them | `sh scripts/check-research.sh esun-terms` | open |
| `catalogue-esun-holds-the-contract` | eSUN is the second row of the vendor suite, from a fixture shaped like its Bambu Lab package and written here, not copied: printer folders, filament files paired with process files that are passed over | `cargo test -p bamboozle-catalogue --test catalogue_contract --quiet` | open |
| `catalogue-stands-on-contracts-alone` | The preset and catalogue crates have no test that predates the contracts and export nothing but declared facades | `sh scripts/check-contracts.sh --legacy-free bamboozle-catalogue,bamboozle-preset` | open |

## The whole tool, and the strict gates

*Shown when the phase closes:* The real command end to end, no old test left, every line run by a contract test.

| Step | What is promised | Proof | State |
|---|---|---|---|
| `command-composes-the-real-strategies` | One composition site in the command chooses every strategy: locator, both vendors, fetch or bring, writer or dry run, recorder, face by terminal; the old pipeline is removed | `cargo test -p bamboozle-cli --test command_contract --quiet` | open |
| `command-opens-the-screen` | In a terminal the command opens the guided screen, reads key presses alone, redraws on resize and always gives the terminal back, on exit and on panic; the lines that enter a real terminal are one thin declared file | `cargo test -p bamboozle-cli --test command_contract --quiet` | open |
| `strategies-are-chosen-at-one-site` | A check holds the strategy pattern: every strategy implements a declared port, is constructed only at the composition site, and none measures or logs for itself | `sh scripts/check-strategies.sh` | open |
| `nothing-predates-the-contracts` | The lists of old tests and old exports are empty and the build refuses any entry | `sh scripts/check-contracts.sh --tests` | open |
| `every-line-is-run-by-a-contract-test` | Coverage is 100% of lines through contract tests alone, with the excluded terminal-entry files listed; the local gate and the release workflow refuse less | `sh scripts/check-coverage.sh` | open |

## Production

*Shown when the phase closes:* Accepted against a real Studio, filmed, released for three systems, and the downloads run.

| Step | What is promised | Proof | State |
|---|---|---|---|
| `tool-works-against-real-studio` | On the recorder machine, with a real Bambu Studio and nothing personal, the released build imports one Polymaker and one eSUN filament through the guided screen and Studio shows them; the run's audit file is kept as evidence | `sh scripts/check-acceptance.sh` | open |
| `readme-shows-the-guided-screen` | The README tells each use case with its own film of the guided screen, re-recorded on the recorder machine: import from Polymaker, import from eSUN, bring a downloaded file, dry run | `sh scripts/check-readme.sh` | open |
| `release-builds-for-three-systems` | Version 0.5.0 builds and passes its gate on macOS, Windows and Linux in the release workflow, and the release carries a package for each | `sh scripts/check-release.sh v0.5.0` | open |
| `released-packages-run` | Each released package, downloaded as a user would, starts and answers its version on its own system, and the one-line installers fetch it | `sh scripts/check-release.sh v0.5.0 --installed` | open |

