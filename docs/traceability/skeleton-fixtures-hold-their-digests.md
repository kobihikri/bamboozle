# skeleton-fixtures-hold-their-digests

**Promise.** Every file under `fixtures/` — the golden sample and the Studio system profiles it needs — is listed in `fixtures/MANIFEST.sha256` and hashes to the digest recorded there, so the golden cannot drift without a proof turning red.

**Verifier.** `karma proof-filter fixtures_manifest`

| Fixture | Fires | Spares |
|---|---|---|
| `fixtures_manifest_matches` | a listed file whose bytes differ from its recorded digest | every listed file hashing to its recorded digest |
| `fixtures_manifest_lists_every_fixture_file` | a file under `fixtures/` the manifest does not list | a manifest naming every fixture file |
| `fixtures_manifest_digest_matches_the_standard` | the test's own SHA-256 disagreeing with the standard's example for `abc` | the digest as FIPS 180-4 states it |

**Bound.** The digest is computed by the test itself, because the workspace has not adopted a hashing dependency; it is held to the standard's example and to the digests `shasum -a 256` wrote into the manifest. The manifest pins bytes: a fixture regenerated with different line endings is a different file.
