# Contract: the person's browser

**Facade.** `bamboozle_studio::Browser`: a page is opened for the person where
only they may download a file. The suite runs it through stand-in programs;
no test opens a browser.

- **BRW-1** (a-page-opens-in-the-browser) `open(page)` hands the page to what the system opens pages with: `open` on macOS, `explorer` on Windows, `xdg-open` on every other.
- **BRW-2** (a-page-opens-in-the-browser) Where the person named a program, in the variable `BROWSER`, the page is handed to that one; a variable set to nothing names none.
- **BRW-3** (a-page-opens-in-the-browser) `open(page)` answers whether a program took the page. The program is not waited for, and what it says does not reach the terminal.
