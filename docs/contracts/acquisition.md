# Contract: how a vendor's files arrive

**Facade.** The port `bamboozle_run::Acquisition`. Strategies: fetch (the
tool downloads from the manufacturer's site), bring (the user downloaded
the package; the tool finds it) keep (what another strategy had once is kept
on this machine) and awaited (what only the person can download is waited for). The same suite runs against both, fetch
against a server on this machine.

- **ACQ-1** (acquisition-fetches, acquisition-brings) `package(vendor)` answers the vendor's package as bytes with where it came from: the address fetched, or the file found.
- **ACQ-2** (acquisition-fetches) Fetch contacts only the hosts the catalogue named; any other host is a failure before a byte is sent.
- **ACQ-3** (acquisition-fetches) Fetch gives up at its time limit and its size limit, each a refusal that names the limit.
- **ACQ-4** (acquisition-fetches) A site that refuses the fetch is answered as "refused by the site", distinct from "unreachable".
- **ACQ-5** (acquisition-brings) Bring looks in the folder it is given for the vendor's package by its published name, takes the newest, and refuses with where it looked and the page to download from when there is none.
- **ACQ-6** (acquisition-brings) Bring never contacts the network.
- **ACQ-7** (acquisition-says-whose-files) Both strategies answer the same sentence for `whose(vendor)`: the files are downloaded from the manufacturer's own site and belong to the manufacturer. Where somebody else published them, the sentence names that publisher in the manufacturer's place.
- **ACQ-8** (acquisition-says-whose-files) A refused fetch names bring as the way on.
- **ACQ-9** (acquisition-fetches, acquisition-brings) Each call reports the bytes it moved.
- **ACQ-10** (plain-names-only-sites-it-contacts) `contacts(vendor)` answers the hosts that getting the vendor's package will contact: the vendor's own under fetch, none under bring.
- **ACQ-11** (guided-points-at-the-file) `folder(vendor)` answers the folder a file the person brings is looked for in: the one given under bring, none under fetch.
- **ACQ-12** (a-package-is-kept-with-its-time) Keep answers what the strategy inside it answers and keeps it, one file a vendor; when that strategy refuses, the kept package is answered, and the refusal stands when none is kept. `retrieved(vendor)` answers when the package was retrieved: the time of the file under bring and keep, none under fetch, whose package is of this moment. A package that cannot be kept is answered all the same.
- **ACQ-13** (a-missing-download-is-awaited) Awaited answers what the strategy inside it answers. When that one refuses a package the person brings, the vendor's page is opened once, and the package is taken when two looks one after the other find the same: a file that is empty or still changes is one still arriving. When the person stops the wait, the refusal stands. Nothing is opened or waited for where the package is there, or is not the person's to bring.
- **ACQ-14** (a-carried-list-answers) Carry answers what the strategy before it answers; when that one refuses, it answers the list the program carries, saying that it is, and `retrieved(vendor)` is then the moment the copy was made. A copy that holds no list leaves the refusal standing.
- **ACQ-15** (an-unpacked-download-is-taken) Where a browser unpacked the package as it saved it, Bring takes the folder it left, named as the package is or numbered after it, as the package it was, every preset file in it. A folder of any other name, or with no preset file a folder down, is no package.
- **ACQ-16** (a-carried-package-is-carried-whole) Where the vendor's package is the very archive the program carries, Carry answers that archive, and not a file of it.
