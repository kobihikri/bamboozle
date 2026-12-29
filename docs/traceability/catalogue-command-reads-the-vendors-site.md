# catalogue-command-reads-the-vendors-site

**Promise.** `bamboozle catalogue list` and `catalogue choose` read the catalogue from a site when no folder is named: the site `--catalogue-url` names, or else Polymaker's own. A site that does not answer is a refusal with nothing listed, and the usage text teaches both verbs and the flag.

**Verifier.** `karma proof-filter cli_catalogue_site`.

| Fixture | Fires | Spares |
|---|---|---|
| `cli_catalogue_site_lists_what_a_site_offers` | a site's offers not listed when no folder is named | a catalogue folder that is named |
| `cli_catalogue_site_refuses_a_site_that_does_not_answer` | a site that is not there answered as success or with a list | a site that answers |
| `cli_catalogue_site_is_taught_by_usage` | usage leaving out `choose` or the site flag | the import and verify lines |

**Red.** `test result: FAILED. 0 passed; 3 failed` (exec-1798564243478), the command then answering usage for a listing with no folder.

**Mutations.** `data/mutations/catalogue-command-reads-the-vendors-site.json`: the named address spoilt; a missing index taken as empty; usage as it stood before.

**Bound.** The fixtures speak to a site on this machine over plain HTTP. Against the vendor's own site the command was run by hand once (exec-1798564286212, exec-1798564340556): it listed 61 filaments for the H2C, installed Polymaker HT-PLA Pro from the site into a scratch Studio folder holding the repository's system-profile fixture, and removed it again. No fixture holds that, and no other filament of the 61 was installed. A real Studio folder was not written.
