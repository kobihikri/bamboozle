# Contract: the face

**Facade.** The port `bamboozle_run::Face`: how the run speaks to a person
and hears them. Strategies: the guided screen and plain lines. The suite
feeds both the same run and compares what they said.

- **FACE-1** (face-plain-says-the-same) `announce` says which hosts will be contacted and whose files they are, before the run goes on; when none will be contacted, plain mode says only whose they are.
- **FACE-2** (face-plain-says-the-same) `choose(offers, installed)` answers the ticks, opening with what is installed already ticked; while removing, FACE-23 says what is ticked.
- **FACE-3** (face-plain-says-the-same) `review(plan, folder)` shows each addition and removal and the folder, and answers approved, back or quit.
- **FACE-4** (face-plain-says-the-same) `show(record)` shows one finished call as a past-tense sentence with its bytes and time.
- **FACE-5** (face-plain-says-the-same) `result(outcome)` shows the counts, the failures with their reasons and the audit file's path.
- **FACE-6** (face-plain-says-the-same) For the same run, both strategies say the same sentences, from one table of sentences.
- **FACE-7** (face-plain-says-the-same) Plain lines never wait for a key: its answers come from the flags it was built with.
- **FACE-8** (face-plain-says-the-same) `close_studio` asks to have Bambu Studio closed and answers whether to look again or to leave.
- **FACE-9** (face-plain-says-the-same) `retry(reason)` shows why a step failed and answers whether to try it again.
- **FACE-10** (every-line-is-run-by-a-contract-test) On the guided screen the cursor moves from one family of offers into the next, and a key that means nothing there is passed over without a redraw.
- **FACE-11** (every-line-is-run-by-a-contract-test) Plain lines tick, of what is not installed, only offers for the printer the flags name, when they name one.
- **FACE-12** (guided-screen-shows-its-manner) The guided face shows every state in the manner it was given: its marks, its colour and whether it is a dry run.
- **FACE-13** (guided-result-shows-its-records) On the guided result `d` shows every record of the run and what was not touched, `d` again shows the summary, and `q` leaves and Esc goes back; any other key is passed over and nothing is drawn for it.
- **FACE-14** (guided-choice-finds-by-typing) While choosing on the guided screen, `/` starts a find: every key typed after it is a letter of what is looked for, Backspace erases one, and only matching filaments stay, the cursor on the first; Enter ends the typing and keeps them, so the keys tick and move again; while nothing matches the keys tick nothing; Esc, while typing or after, brings every filament back.
- **FACE-15** (plain-removes-only-what-is-named) Whatever is installed stays ticked, at the nozzle size it is installed in and on whatever printer; plain lines untick it only when the flags ask its removal on that printer or name none.
- **FACE-16** (choice-names-the-missing-package) While choosing, the guided face shows the reason of every package that could not be had in this look.
- **FACE-17** (guided-shows-the-work) From the approval on, and again once Studio is closed or what failed is tried again, the guided face shows the run applying, its calls told by the lines of FACE-24 alone; the result has every call again.
- **FACE-18** (esc-stops-the-work) While changes are written the guided face answers that the work should stop once Esc was pressed; it never waits for a key, and any other pressed meanwhile is kept and heard by what is asked next.
- **FACE-20** (plain-asks-nothing) `ask(makers)` answers what to do and the places of the vendors to do it with. Plain lines answer from their flags at once: add and remove as the flags say, with every vendor.
- **FACE-23** (guided-adds-or-removes) While adding, the guided face shows what is installed as there and its tick cannot be taken away; while removing it lists only what is installed, none ticked, and names the ticked ones alone, to be removed.
- **FACE-24** (guided-shows-one-line-a-filament) From the approval on, the guided face shows one line for each change of the plan: waiting, being had, being written, done or failed with its reason, with its bytes and time; the same lines stand as the result until a key.
- **FACE-25** (waiting-for-a-download-is-said) `awaiting(file, page)` shows on the guided screen which file is waited for, the page it is downloaded from and the key that ends the wait. `waits()` answers, without waiting for a key, whether the person still waits: Esc ends it, and so does the key to leave, which is then heard by what is asked next; any other key is kept.
