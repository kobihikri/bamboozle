# catalogue-site-source-fetches-over-https

**Promise.** `SiteCatalogue` is a source behind the `CatalogueSource` port: it fetches the index and each preset from a vendor's site, one request a file, with every byte of a path but letters, digits, `-._~` and the slash percent-encoded. A file the site lacks is refused by its path. A file past the size limit is refused. A server that never answers is given up on within the catalogue's patience.

**Shared behaviour.** Strategy: `SiteCatalogue`. Port: `CatalogueSource` in `bfi-preset`. Injection site: the catalogue command, which picks a site or a folder once.

**Technology.** `ureq` 3.6.1 enters here, through `.claude/skills/ureq/SKILL.md`, declared in `.claude/harness.json` with `crates/bfi-catalogue/src/site*.rs` as the one module that calls it, and held by `scripts/check-ureq.sh`. That check was seen to fail with the time limit taken out of the module and to pass with it back.

**Verifier.** `karma proof-filter site_catalogue`, against a server the test itself runs on this machine.

| Fixture | Fires | Spares |
|---|---|---|
| `site_catalogue_fetches_the_index_and_an_encoded_preset_path` | a file not fetched as served, a path sent unencoded | files the site serves |
| `site_catalogue_refuses_a_missing_file_by_its_path` | a missing file answered, or refused without its path | files the site serves |
| `site_catalogue_refuses_a_file_past_its_limit` | a file larger than the limit taken, one within it refused | files within the limit |
| `site_catalogue_gives_up_on_a_silent_server` | a fetch that waits past its patience | servers that answer |

**Red.** `test result: FAILED. 1 passed; 3 failed` (exec-1798560972364-86330-262), against a placeholder that refused everything. After the red two things in the test file changed: its local server asked for one connection more than it was told to answer, which held the test for ever once fetching worked, and the silent-server fixture gained a bound on how long giving up may take, without which a too-long patience would pass.

**Mutations.** `data/mutations/catalogue-site-source-fetches-over-https.json`.

**Bound.** Proven over plain HTTP on this machine only: no test reaches the vendor's site, and TLS, the bundled root certificates, redirects and proxies are not exercised. The TLS provider is built from C; it built on this Mac, and Windows and Linux are not yet shown.
