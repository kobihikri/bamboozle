# Contract: the run

**Facade.** `bamboozle_run::run(task, ports) -> Outcome`. It is the main
algorithm of `docs/design/algorithm.md`. `task` names the vendors and whether
this is a dry run. `ports` carries one strategy for each port: Studio locator,
catalogue, acquisition, preset writer, recorder, face, clock.

**Answers.** An `Outcome`: the last state reached, the plan, what became of
each change, and where the audit is.

Each clause names, in brackets, the ledger step whose tests hold it.

- **RUN-1** (run-visits-the-states) With every port answering and the face approving, the states visited are Starting, Looking, Choosing, Reviewing, Applying, Verifying, Done, in that order.
- **RUN-2** (run-visits-the-states) When the face goes back from the review, the run returns to Choosing with the ticks it had, and may review again.
- **RUN-3** (run-visits-the-states) When the face quits before applying, the outcome's state is Left and the writer was never called.
- **RUN-4** (run-visits-the-states) When the locator says Studio is running at approval, the run waits, asks the face to have it closed, asks the locator again, and applies only once it answers closed.
- **RUN-5** (run-visits-the-states) When the locator finds no Studio or a catalogue cannot read its package, the outcome's state is Failed with that port's reason, and a retry from the face looks again.
- **RUN-6** (run-writes-only-after-review) The writer's apply is never called before the face has approved a plan naming that very change.
- **RUN-7** (run-writes-only-after-review) An empty plan is never applied: the outcome is Done with nothing planned.
- **RUN-8** (run-writes-only-after-review) Before any acquisition is asked for a vendor's files, the face was told the hosts getting them will contact and that the files are the manufacturer's own.
- **RUN-9** (run-records-every-call) Every call the run makes to a port leaves exactly one record with the recorder, in call order, naming the port, the operation and the strategy.
- **RUN-10** (run-records-every-call) A record carries the microseconds between two readings of the clock port and the bytes the call reported; a failed call is recorded as failed with its reason and zero bytes.
- **RUN-11** (run-records-every-call) The face is shown each record as it is made, so progress and audit are the same facts.
- **RUN-17** (record-carries-what-a-call-touched) A record carries what its call touched, as the answer states it: where the bytes came from, where they went, how many of them were written, and the files created, changed and removed; a call that wrote nothing carries no file and no written byte.
- **RUN-12** (run-reconciles-its-result) The outcome counts planned, done, failed and not tried, and the four always reconcile: done + failed + not tried = planned.
- **RUN-13** (run-reconciles-its-result) One failed change does not stop the others; the outcome's state is PartlyDone and names each failure with its reason.
- **RUN-14** (run-reconciles-its-result) A retry from PartlyDone applies only the failed changes, and done changes are kept.
- **RUN-15** (run-reconciles-its-result) When the face stops the work, the change in flight finishes, the rest count as not tried, and the result is verified as usual.
- **RUN-16** (run-reconciles-its-result) After applying, the writer's verify is asked once for the whole plan and its answer decides between Done and PartlyDone.
- **RUN-18** (result-names-the-audit-file) The outcome names the audit file the recorder kept, by the full path the recorder answers.
- **RUN-19** (installed-filaments-are-left-alone) A ticked filament that is installed already at the ticked nozzle size, under the name it is given now or the one without the vendor that earlier releases gave it, is not asked of its vendor and is not changed.
- **RUN-20** (installed-filaments-are-left-alone) An installed preset is removed only when it was offered and is not ticked; one that no vendor offers stays.
- **RUN-21** (run-passes-over-a-missing-package) A vendor whose package cannot be had is passed over: its record says why, and the run goes on with what the others offer; when no package can be had, the outcome is Failed with the first reason.
- **RUN-22** (run-asks-what-to-do-first) Before it looks for anything the run asks the face what to do and whose filaments, naming every vendor; only the vendors answered are announced and asked for their package, and no answer ends the run as Left with no port but the face called.
- **RUN-23** (run-asks-what-to-do-first) When the face goes back from choosing, the run asks again what to do, and looks again for the vendors then answered.
- **RUN-24** (run-gets-files-while-working) A vendor is asked for a ticked filament's preset only after the plan naming it was approved, right before that change is written; a preset its vendor refuses makes that change fail with the reason, and the others are still tried.
- **RUN-25** (guided-points-at-the-file) Each vendor the face is asked about comes with its name and, when the person brings its file, that file's published name, its page and the folder it is looked for in.
- **RUN-26** (what-is-named-is-removed) A person who answers what is installed by name has just that removed, whoever made it: with no vendor asked about, none is contacted and no package is had. A name that is not installed is passed over.
