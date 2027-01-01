# Contract: the pages

**Facade.** `bamboozle_tui::Page`, drawn by `Canvas` and `draw_page`: one place
of the system as a person sees it. The design is the section "Layers" of
`docs/design/ui-committee.md`. Every clause is held by the drawn screen, at the
window sizes it names; what a key does is held by pressing it and reading the
screen that follows.

- **PAG-1** (page-shows-where-you-are) Every page has the same frame: the name and what is known of Studio and the printer on the first row, the path from Home on the second, the list at the left, what the row under the cursor is at the right, and the keys on the last row.
- **PAG-2** (page-shows-where-you-are) The row under the cursor carries a mark besides its style, stays in view however long the list is, and a list longer than its room shows where in it the person is.
- **PAG-3** (page-follows-the-window) From 100 columns the details take the greater part; from 76 the list and the details stand side by side; below that the details stand under the list, and go when there is no height for both. The frame of PAG-1 stands at every size down to 60 by 16.
- **PAG-4** (page-follows-the-window) No word is cut at any size: a path too long keeps its first and last places, and keys with no room go from the least needed, never the way back, the help or the way out.
- **PAG-5** (home-opens-on-the-areas) The program opens on Home, which lists the areas: Filaments, Printers, History. Enter opens the row under the cursor, Esc goes one level up, and the row a person came from is under the cursor again. A page names only the keys that do something on it.
- **PAG-6** (home-opens-on-the-areas) Filaments holds Import and Installed. Import lists the manufacturers with how each one's files arrive; one whose file the person brings names the file, its page and its folder in the details.
- **PAG-7** (printers-and-history-are-places) Printers lists the person's printers, each with its nozzle sizes. History lists the past runs, newest first, each with what it did. An empty one says so and what would fill it.
- **PAG-8** (a-manufacturer-opens-its-filaments) A manufacturer opens on its filaments by family, the details naming the printer, the nozzle sizes and whether it is installed. Space selects, Right goes to the nozzle sizes, where Space selects a size; `/` finds among the filaments and does nothing among the nozzle sizes; Enter reviews what is selected. Selecting, reviewing, the way to the sizes and finding are named before every other key, in that order, so that a narrow window keeps them.
- **PAG-9** (installed-lists-what-was-added) Installed lists what bamboozle added, whoever made it, with no manufacturer asked, each with its printer and nozzle size; Space selects what is to be removed and Enter reviews it.
- **PAG-10** (review-and-work-are-pages) The review, the wait for Studio, the work and its result are pages of the same frame, their path saying where they were begun.
- **PAG-11** (a-finished-run-returns) From a result Esc goes back to where the run was begun, what is installed read afresh, whether the run changed something or failed before it could; `q` alone leaves the program, from anywhere but the work, and once is enough: leaving before anything was changed shows no result.
- **PAG-13** (a-view-shows-its-page) A view is shown as its page and as nothing else of it, and its list stands still while the cursor moves within what is in view.
- **PAG-12** (help-names-every-key) `?` lists every key of the page it is pressed on, and any key returns to that page. Every page that waits for a person names it on the last row; in a name being typed it is a letter.
- **PAG-14** (only-pages-are-drawn) The review counts what will be added and removed. While the work goes on the last row shows how much of the plan was tried, as a bar and a count, the change in hand is under the cursor, and Esc to stop is the one key named. The result counts what was done, what failed and what was left, the first that failed under the cursor with its reason.
- **PAG-15** (only-pages-are-drawn) Under a dry run the first row of every page says that nothing is written, and the result says that nothing was.
- **PAG-16** (each-family-is-listed-once) A family stands in the list once, with every filament of it below, whatever order the manufacturer names them in; the families come in the order they are first named, and the cursor moves down the rows as they stand.
- **PAG-17** (a-list-says-when-it-was-retrieved) The details on a manufacturer's page say when its list was retrieved; one that is not of this moment is called a copy, with how old it is.
- **PAG-20** (the-arrows-go-in-and-back) On every page Right goes one level in, where the row under the cursor has one, and Left goes one level back wherever Esc does; neither approves anything, and Left does not stop the work.
- **PAG-21** (enter-acts) In a list of what can be ticked Enter goes on with what is ticked, wherever the cursor is, and where nothing is ticked with the row under the cursor; it never goes a level in. While a name is typed Up and Down move among what was found.
- **PAG-22** (a-filament-stands-for-its-sizes) A filament stands for its nozzle sizes, which are those the person's printers have: Space on it ticks every size, and takes every one away again where all were ticked; its mark says whether all, some or none is ticked, and its row names those the person ticked.
- **PAG-23** (back-from-the-review-keeps-the-ticks) Going back from the review finds the list as it was left: what was ticked, and the row under the cursor. Nothing of it is kept once the plan was approved.
- **PAG-19** (the-result-says-whose-studio) Where the run wrote to another Studio folder than the person's own, the result says that their own Bambu Studio was not changed.
- **PAG-18** (a-page-says-who-published) The details of a manufacturer whose files somebody else published name who did, and say that they are not the manufacturer's own tuned profiles. Of every other manufacturer nothing of the kind is said.
