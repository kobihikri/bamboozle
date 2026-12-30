---
name: md-5
description: How this repository computes a custom filament's id with the md-5 crate — the pinned version and features, why MD5 is used at all, and the one module allowed to call it. Use before touching crates/bamboozle-preset/src/identity*.rs or the md-5 dependency.
---
# md-5 — the filament id, and nothing else

Bambu Studio names a custom filament `P` plus the first seven hex digits of an MD5 over the
filament's name. The importer must produce the id Studio would, so it hashes with MD5 for that
one purpose. The crate is `md-5`; its library name is `md5`.

**Pinned:** `md-5` 0.11.0, `default-features = false`. The documentation badge states
"rustc-1.85+".

## Rules

1. **MD5 is for interoperability only.** The crate "is provided for the purposes of legacy
   interoperability with protocols and systems which mandate the use of MD5", and "MD5 is
   cryptographically broken and unsuitable for further use." Nothing here uses it to detect
   tampering, to deduplicate, or as a secret; fixture digests are SHA-256.
2. **Hash through the `Digest` trait the crate re-exports:** `Md5::new()`, `update(bytes)`,
   `finalize()`, as the crate's own example does, or the one-shot `Md5::digest(bytes)`.
3. **`finalize` returns a byte array, not text.** It answers `Array<u8, Self::OutputSize>`; the
   documentation shows no hex conversion, so the hex digits are written here, lowercase, two
   per byte, and held by a fixture against digests Studio's rule is known to produce.
4. **No default features.** The defaults are `alloc` and `oid`; the id needs neither, and
   `zeroize` stays off because a filament name is not a secret.
5. **The digest stays inside the seam.** Callers receive the finished id as text.

## What goes wrong

- A collision is cheap to construct, so two names can be made to share an id on purpose.
  Studio's own rule answers a collision by hashing again with `#<attempt>` appended; the
  importer follows that rule and never assumes an id is unique because it is a hash.
- Hashing the preset name (`<filament> @<printer>`) where Studio hashes the filament name
  yields a valid-looking id that Studio treats as a different filament.

## The seam

`md5::` is called only from `crates/bamboozle-preset/src/identity*.rs`. `scripts/check-md5.sh` holds
that, and that every manifest naming the crate turns its default features off.

## Not established by the sources read

The crate's edition, whether `default-features = false` is a supported configuration (the build
of this workspace is what shows it), and any hex-string recipe.

## Sources

- https://docs.rs/md-5/0.11.0/md5/ — purpose, the security warning, the usage example, the MSRV badge
- https://docs.rs/md-5/0.11.0/md5/struct.Md5.html — `Md5` and what each feature gates
- https://docs.rs/md-5/0.11.0/md5/trait.Digest.html — `new`, `update`, `finalize`, `digest` and their signatures
- https://docs.rs/crate/md-5/0.11.0/features — the three feature flags and the default set
- https://docs.rs/crate/md-5/0.11.0 — the release date and the dependencies
