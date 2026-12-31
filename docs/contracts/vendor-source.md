# Contract: where a vendor's list and files are read

**Facade.** The port `bamboozle_preset::CatalogueSource`. Strategies: a
folder laid out as the vendor's site (`FolderCatalogue`), the site itself
over HTTPS (`SiteCatalogue`), which is tested against a server on this
machine only, and the copy that comes with the program
(`CarriedCatalogue`).

- **SRC-1** (catalogue-stands-on-contracts-alone) A folder laid out as the vendor's site gives its list and its stored presets.
- **SRC-2** (catalogue-stands-on-contracts-alone) A folder refuses a path that leads outside it.
- **SRC-3** (catalogue-stands-on-contracts-alone) A folder refuses a missing file, naming it.
- **SRC-4** (catalogue-stands-on-contracts-alone) A site gives its list and a stored preset, the preset's path encoded for the address.
- **SRC-5** (catalogue-stands-on-contracts-alone) A site refuses a file it does not hold, naming the path asked.
- **SRC-6** (catalogue-stands-on-contracts-alone) A site refuses a file larger than the limit it reads under.
- **SRC-7** (catalogue-stands-on-contracts-alone) A site that does not answer within the time allowed is given up on and refused.
- **SRC-8** (site-keeps-its-connection) Files asked of a site one after another come over one connection, for as long as the site keeps it open.
- **SRC-9** (polymaker-is-carried-for-when-its-site-is-down) The copy the program carries gives its list, every preset that list names, and the licence they are published under. Behind another source it gives only what that source refuses; what neither has is refused with the reason of the first.
