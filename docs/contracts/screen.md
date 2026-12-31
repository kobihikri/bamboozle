# Contract: the screen

**Facade.** `bamboozle_tui::draw(view, frame)`: one state of the run, drawn
onto a frame of any size. Tests draw onto a frame held in memory and read its
text and styles. The design is `docs/design/ui-committee.md`.

- **SCR-1** (screen-asks-one-question) Every state shows the wordmark, its step ("Choose · 2 of 4") and exactly one question or status sentence.
- **SCR-2** (screen-asks-one-question) No state shows more than four key hints, more than one rule, or any side pane.
- **SCR-3** (screen-looks-and-names-hosts) Looking shows the hosts to be contacted and whose files they are before any request is made.
- **SCR-4** (screen-looks-and-names-hosts) A call shorter than 150 ms shows only its finished sentence; a longer one shows an active sentence with elapsed seconds.
- **SCR-5** (screen-looks-and-names-hosts) A fetch of known length shows bytes so far, the total and elapsed time; of unknown length, bytes so far.
- **SCR-6** (screen-chooses) Choosing puts the vendor and printer in the question and on no row; families are headings with counts that open and close.
- **SCR-7** (screen-chooses) A ticked row shows the nozzle sizes the vendor publishes with 0.4 on; an unticked row shows none; installed filaments open ticked.
- **SCR-8** (screen-chooses) Typing after `/` keeps only matching rows in every family; Esc restores them.
- **SCR-9** (screen-chooses) The cursor's row is always in view, and the footer counts what will be added and removed.
- **SCR-10** (screen-reviews) Reviewing shows the folder, each addition and removal by name, the counts, and "Nothing else in Bambu Studio is touched."
- **SCR-11** (screen-reviews) While Studio runs, Reviewing says to close it and that it is checking again, and offers no key that applies.
- **SCR-12** (screen-applies-and-ends) Applying shows an overall bar and one line per call, bytes and milliseconds at the right edge.
- **SCR-13** (screen-applies-and-ends) The result shows planned, done and failed, total bytes and time, and the audit file's path; `d` replaces the body with every record and a "Not touched" line.
- **SCR-14** (screen-applies-and-ends) With changes failed, the result shows the counts and a retry key, and the word "Done" does not stand alone.
- **SCR-15** (screen-follows-the-window) In every state, drawing at a new size lays the screen out afresh: the column is at most 76 cells, no line is clipped down to 60x16.
- **SCR-16** (screen-follows-the-window) Narrowing collapses, in order: the helper sentence, the change words, the margins, the unticked nozzle sizes.
- **SCR-17** (screen-follows-the-window) Below 60x16 the screen is one sentence asking for a larger window.
- **SCR-18** (screen-needs-no-colour) Without colour every cell has the default colours and every state keeps its mark and its word.
- **SCR-19** (screen-needs-no-colour) With the ASCII marks, no cell holds a character outside ASCII.
- **SCR-20** (screen-needs-no-colour) Under a dry run every state says so.
- **SCR-21** (screen-is-shown-on-a-terminal) `Canvas::on(writer)` shows a view on the terminal behind the writer at the size given: whole the first time, nothing of it again while nothing changed, and whole again at a new size. At each new size it first wipes the terminal in one sweep, and it asks the terminal nothing: where there is no terminal to ask, it draws all the same.
- **SCR-22** (screen-shows-what-is-typed) While the person finds a filament, the sentence is "Find:" and what they typed so far, in place of the question.
- **SCR-23** (choice-offers-only-heard-keys) While choosing, the footer offers the keys that are heard there and no other: space to tick, Enter to review, `/` to find and `q` to quit.
- **SCR-24** (dry-run-result-says-nothing-was-written) The result of a dry run that ended well says "Done. This was a dry run: nothing was written." and counts its changes as "would be done"; any other result says neither.
- **SCR-25** (applying-offers-only-to-stop) While changes are written the footer offers Esc to stop and no other key, since no other is heard.
- **SCR-26** (choice-shows-who-is-left-out) While choosing, each vendor the run passed over is named below the list as "Left out:" with the whole reason; a window too short for both keeps the list.
- **SCR-27** (screen-counts-what-arrives) While the ticked filaments are being got, the sentence says how many of them came, and the footer offers no key.
- **SCR-28** (looking-names-only-what-it-contacts) Looking speaks of contacting only when a host is named, and whose files they are is shown in full, on as many lines as it needs.
- **SCR-29** (screen-asks-with-a-list) Asking shows one question, one row an answer with a few words saying what it means, the cursor's row marked, and the step it is of five; the words go before the answers are cut when the window narrows.
- **SCR-30** (guided-points-at-the-file) When a file is to be brought, the screen says its name, the page and the folder, each whole.
- **SCR-31** (screen-works-a-line-a-filament) The work screen shows one bar for the plan and one line a change with its name, how it stands, its bytes and its time; a failed one shows its reason, and when all were tried the sentence says how it ended.
- **SCR-32** (guided-adds-or-removes) While removing, the question asks which to remove, or says there are none; a ticked row shows no nozzle size and the footer counts the ticked ones as to remove. While adding, an installed filament's row says it was added before, and the question names no printer when it is given none.
