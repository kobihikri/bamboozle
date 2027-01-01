# Contract: the screen on a terminal

**Facade.** `bamboozle_tui::Canvas`, which shows a `View` on the terminal
behind a writer, in the `Manner` its page is given. What a page shows, and
where, is the contract of `docs/contracts/pages.md`.

- **SCR-18** (screen-needs-no-colour) Without colour every cell has the default colours and the page keeps its marks and its words; with it, only named colours are used, on no background.
- **SCR-19** (screen-needs-no-colour) With the ASCII marks, no cell holds a character outside ASCII.
- **SCR-20** (screen-needs-no-colour) Under a dry run the first row of every page says so.
- **SCR-21** (screen-is-shown-on-a-terminal) `Canvas::on(writer)` shows a view on the terminal behind the writer at the size given: whole the first time, nothing of it again while nothing changed, and whole again at a new size. At each new size it first wipes the terminal in one sweep, and it asks the terminal nothing: where there is no terminal to ask, it draws all the same.
- **SCR-22** (the-screen-says-whose-studio) Where the run writes to another Studio folder than the person's own, the first row of every page says so; under a dry run it says that nothing is written.
