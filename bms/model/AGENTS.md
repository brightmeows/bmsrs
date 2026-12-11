# bmsrs-bms-model

## Role

Whole-file BMS model plus the canonical text writer. `Bms` stores one header
list per tokenizer group (`metadata`, `gameplay`, `timing`, `display`,
`audio`, `visual`, `kaleid`) alongside messages, conditional blocks, and
fallback headers. Input is a flat `BmsToken` stream; output is the faithful
`Bms` model. This crate does not know about the CST, control flow, encoding,
or line indexing.

## Design philosophy

`Bms` is a faithful mapping: fields are a direct structured representation of
BMS file content and do not store derived values that require computation or
semantic interpretation. Derived values belong to `bmsrs-bms-processor`.

## Lifecycle

`Bms::from_flat_tokens` pre-scans `#BASE`, normalizes every header's index
ids against that radix, and pushes the header enums into their domain lists;
messages go through `MessagesBuilder::finish(base)` whose consuming finalizer
is documented on `MessagesBuilder`. `Messages` keeps the raw store private and
exposes it through `raw()` for the writer. Control-flow headers are skipped
here (handled by `bmsrs-bms-syntax`).

Consumers read through borrowed views: `bms.metadata()`, `bms.gameplay()`,
and so on. Scalar queries are last-wins, indexed definitions fold to a
per-id `BTreeMap`, and the audio view derives `WavSource::Synth` from the
format at read time. The lists themselves stay faithful, including repeated
commands.

## Non-obvious rules

| Rule | Explanation |
|------|-------------|
| `Bms` is rebuildable | the stored header lists roundtrip through the in-crate `writer::Writer` |
| `.bmd` format | `Bms.format` is `Bmd`; `#WAV` values that parse as `SynthParams` become `WavSource::Synth` in `bms.audio().wav_sources()`, otherwise `WavSource::File`; the effective base is Base62 without rewriting `bms.gameplay().base()` |
| `"00"` differs per channel | note channels mean no note; BPM ch03 means rest; LN/ext channels treat it as a value |
| Normalization contract | `Bms::from_flat_tokens` insertion normalizes each header's index ids against the `#BASE` radix, with the Base62 family list applied per domain; headers pushed directly into the lists skip normalization, so the caller must supply ids consistent with the message indices, and view maps keep the stored ids |
| Derived values are forbidden | store the raw literal; move damage, reference resolution, and table lookup to the processor |
| Message source spans | `BmsMessage.span` is a whole-line `SourceSpan`; `Messages` keeps one span per `(measure, channel)` and exposes `line_span()` |
| Canonical writer order | the writer emits each domain in stored (source) order: repeated commands survive, and last-wins overrides keep their winner because the effective value lives in the relative order |

## Tests

Completion: `cargo test -p bmsrs-bms-model` and `cargo test -p bmsrs-bms-parser`
green.

The parser integration tests exercise the model through `BmsParser` and
`Bms::from_flat_tokens`.

