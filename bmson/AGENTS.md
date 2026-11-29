# bmson/: BMSON format parsing pipeline

## Role

Pipeline for parsing BMSON (the JSON serialization of BMS). `.bmson` JSON goes
through parsing, type definitions, and conversion to produce a format-agnostic
`Chart<T>`.

Core design idea: the player slices audio at runtime, so chart authors do not
need to pre-cut sound effects.

## Pipeline

```mermaid
flowchart LR
    JSON[".bmson (JSON)"] --> Def[bmsrs-bmson-model]
    Def --> Proc[bmsrs-bmson-processor]
    Proc --> Chart["Chart&lt;T&gt;"]
```

Stage responsibilities live in each crate's AGENTS.md.

## Version model

bmson has three schema versions: v0.21, v1.0, and v2.0. v2 is the root schema;
`Bmson::from_json` parses any version and upgrades v0/v1 to v2, so the processor
always receives the root schema. The legacy `TryFrom` conversions stay for
callers that deserialize into `v0::Bmson` or `v1::Bmson` on purpose.

## Design principles

| Principle | Meaning |
|-----------|---------|
| Type definition and parsing combined | `bmsrs-bmson-model` owns both the schema types and the parse entry `Bmson::from_json`; there is no separate parsing crate |
| Mode families decoupled | `Layout` zero-sized types decouple key mapping; `mode_hint` decides dispatch |
| Audio pre-slicing | `SoundChannel` is pre-sliced at startup into an array of `AudioAsset`s, looked up by index at runtime |

## Tests

Completion: `cargo test -p bmsrs-bmson-model` and
`cargo test -p bmsrs-bmson-processor` green.
