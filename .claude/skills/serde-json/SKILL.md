---
name: serde-json
description: How this repository reads and writes Bambu Studio preset JSON with serde_json — the pinned version, the preserve_order feature and what it changes, and the one module allowed to call it. Use before touching crates/bamboozle-preset/src/preset_json*.rs or the serde_json dependency.
---
# serde_json — preset files in, preset files out

A Studio preset is one JSON object whose values are strings or lists of strings. The tool reads
them from a vendor bundle and from Studio's system profiles, and writes one back. A written
preset must diff cleanly against the one it came from, so key order is kept end to end.

**Pinned:** `serde_json` 1.0.157, `features = ["preserve_order"]` (the default `std` stays on).

## Rules

1. **`preserve_order` is on, always.** Without it "the map is backed by a BTreeMap" and every
   object is iterated in sorted key order. With it the map is an `IndexMap` that "preserves
   entries in the order they are inserted", so a parsed preset keeps the vendor's order.
2. **Never `Map::remove`.** Under `preserve_order`, "`.remove(key)` is equivalent to
   `.swap_remove(key)`": the last entry jumps into the removed one's place and the order is
   quietly broken. Remove with `shift_remove`, which keeps relative order.
3. **`Map::insert` on a present key keeps its place** and returns the old value; a new key goes
   to the end. Order-sensitive code relies on exactly that and nothing more.
4. **`Value` stays inside the seam.** JSON is converted to this repository's own `Preset` at
   the boundary; no other module names `serde_json::`. A value that is neither a string nor a
   list of strings is refused by its key, never coerced.
5. **Parse bytes with `from_slice`,** and name the entry or file beside the error it returns.

## What goes wrong

- A crate elsewhere in the build that enables or omits `preserve_order` changes this one too:
  Cargo unifies features across the workspace. The feature is declared here on purpose and
  `scripts/check-serde-json.sh` fails when a manifest names the crate without it.
- `is_f64` is "not a guarantee in the future"; presets carry numbers as strings, so the tool
  never reads a JSON number and never has to round-trip one.

## The seam

`serde_json::` is called only from `crates/bamboozle-preset/src/preset_json*.rs`. Everything else —
the bundle reader, the profile library, the installer, every test — goes through the functions
that module exports. `scripts/check-serde-json.sh` holds both that and rule 1.

## Not established by the sources read

Which value wins when a JSON object repeats a key, how `to_string_pretty` indents and escapes
non-ASCII text, and the shape of `Error` (line, column, category). Each is settled by a fixture
in the step that first depends on it, against a file Studio itself wrote.

## Sources

- https://docs.rs/serde_json/1.0.157/serde_json/ — version and the crate's entry points
- https://docs.rs/crate/serde_json/1.0.157/features — the feature flags and the default set
- https://docs.rs/serde_json/1.0.157/serde_json/enum.Value.html — `Value`, the map's backing, `as_object`, `as_str`, `as_array`
- https://docs.rs/serde_json/1.0.157/serde_json/map/struct.Map.html — `insert`, `remove`, `shift_remove`, `swap_remove`, `sort_keys`
