# bmsrs-bmson-model

## Role

Type definitions and JSON parsing for the bmson format (v0/v1/v2).

## Module structure

`v0` and `v1` are **independent modules** with their own conversions; import
them as `bmsrs_bmson_model::v0` / `::v1`. Common types live in `common.rs`
re-exported from the root; v2 types live at the crate root.

## Version detection

`DetectedVersion::detect(json)` returns a `DetectedVersion` (V0/V1/V2) by scanning
the JSON `"version"` field. The implementation is lightweight and does not need
`serde_json`. A document with no `"version"` field is V0: bmspec leaves that
case to the implementation's default format, and the v0.21 attempt is this
crate's default.

## Parsing

`Bmson::from_json` is the parse entry: it detects the version, deserializes v2
directly, and deserializes v0/v1 into their own schema before upgrading through
`TryFrom`. Every failure is a `BmsonError` variant (`UnknownVersion`, `Json`,
`Upgrade`). The facade's `bmson::parse_str` and `bmson::parse` delegate to it.

## Dependencies

`serde_json` is a regular dependency used by `Bmson::from_json`. Tests interact
with version-specific types directly through `serde_json::from_str`/`to_string`.

## Non-obvious rules

| Rule | Explanation |
|------|-------------|
| v2 has no separate module | Unlike v0/v1, v2 lives at the crate root rather than in a directory |
| Negative `resolution` takes its absolute value; `0` is kept | Matches the specification: negatives take the absolute value at deserialization (`deserialize_resolution`), and a kept `0` falls back to 240 in the processor with a warning |
| Conversions between versions use `TryFrom` | both directions of v0 and v1 fail only on `UpgradeError::InvalidInitBpm`; v0 mappings additionally drop `BarLine.k` |
| `KaleidBeat` fields | `difficulty`, `comment`, `display_bpm`, `midi_file`, `chara_file`, the extension arrays, and conditional blocks are typed in `kaleid.rs`; every public item is documented as a `KaleidBeat` extension. `LnMode::Hln` is the dialect's value 4 |
| v2 `ChartData.ln_type_hint` is `Option<LnType>` | a missing JSON field deserializes to `None` (the source did not declare it); the former `#[serde(default)] = ln` folding is gone, so "absent" and "explicit `ln`" stay distinguishable. `None` is omitted from JSON output (`skip_serializing_if`), and downgrades to v0/v1 write an explicit `ln` back as an explicit value |
