# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]
## [0.0.4](https://github.com/brightmeows/bmsrs/compare/bmsrs-bmson-model-v0.0.3...bmsrs-bmson-model-v0.0.4) - 2026-11-30

### Documentation

- *(readme)* cite the KaleidBeat manual for the .bmc extension
- *(bmson-model)* state that a missing version means a v0.21 attempt
- *(player)* keep gauge and TOTAL policy in the consumer
- update diagnostic and chart boundary contracts
- correct stale passages found in the full read
- prune AGENTS.md and co-locate the boundary registers
- refresh the release version and record the visibility rules

### Features

- *(bmson-model)* [**breaking**] parse JSON into the root schema with Bmson::from_json (migration: `bmsrs_bmson_model::BmsonError` gains a `Json` variant
and `serde_json` is a regular dependency of `bmsrs-bmson-model`. The
facade `bmson::ParseError::Json` is removed; match)
- *(facade)* [**breaking**] accept Input on the BMSON entry points (migration: bmson::ParseError::Utf8 is replaced by Decode(TextDecodeError) and the enum is non_exhaustive with a new Format variant; SourceFormat::from_path now maps .json to Bmson.)

### Refactoring

- *(source)* [**breaking**] move the text layer to common and rename it bmsrs-source (migration: `bmsrs-bms-source` is now `bmsrs-source` at
`common/source`. Replace `bmsrs_bms_source` with `bmsrs_source` and)
- *(source)* [**breaking**] drop incremental parsing and document editing (migration: IncrementalParser is removed; parse with SourceFile::parse. Analysis::update is removed; rebuild with Analysis::from_text. Document editing methods, EditError, DocumentOptions, SourceEncoding::encode, and UnmappableCharacter are removed; Document is read-only and from_bytes_with takes Option<SourceEncoding>.)
- *(facade)* [**breaking**] collect parse diagnostics in the outcome (migration: bms::parse* take SyntaxOptions, ParseError no longer has a Diagnostic variant, and ErrorStrategy is no longer re-exported from the curated bms module.)
- *(bmson-model)* [**breaking**] validate init_bpm on every schema conversion (migration: From<v1::Bmson> for Bmson and From<Bmson> for v1::Bmson are now TryFrom with UpgradeError; v0::TryFromV0Error is replaced by UpgradeError and BmsonError::V0Conversion by BmsonError::Upgrade.)
- *(facade)* [**breaking**] collapse the parse entry points behind Input (migration: `bms::parse_bytes`, `parse_bytes_with`, and
`parse_file` are removed; build an `Input` (`Input::text(text, format)`,)
- *(bmson-model)* [**breaking**] keep serde attribute helpers crate-private (migration: the six serde helper functions are no longer public
in bmsrs-bmson-model; v0/v1/v2 data types and the facade parse entry
points are unaffected.)
## [0.0.3](https://github.com/brightmeows/bmsrs/compare/bmsrs-bmson-model-v0.0.2...bmsrs-bmson-model-v0.0.3) - 2026-11-22

### Bug Fixes

- *(bmson)* finish clip offset semantics from review feedback
- *(bmson-model)* default BGAEvent id and document bga_sequence in the track table

### Documentation

- record format provenance and tighten the sidecar API
- consolidate AGENTS.md toward single sources of truth
- *(readme)* flip install instructions to the released 0.0.2

### Features

- [**breaking**] add KaleidBeat bmson extensions and sidecar (migration: BmsonProcessed replaces the bare Chart return; Bmson and v1::Bmson gain extension fields; LnMode/LnType gain Hln.)
- feat!(chart): add frame-sequence BGA resources
## [0.0.2](https://github.com/brightmeows/bmsrs/compare/bmsrs-bmson-model-v0.0.1...bmsrs-bmson-model-v0.0.2) - 2026-11-10

### Documentation

- *(readme)* flip install instructions to the released 0.0.1

### Other

- *(bmson-model)* drop the chumsky-based bmson_parser example
## [0.0.1](https://github.com/brightmeows/bmsrs/releases/tag/bmsrs-bmson-model-v0.0.1) - 2026-11-07

### Bug Fixes

- *(bmson-model)* preserve explicit ln hints across conversions

### Documentation

- *(readme)* bump pre-release wording to 0.0.1 and simplify the quick start
- *(readme)* translate README to English and add a Chinese guide
- *(readme)* 新增根 README

### Features

- *(chart)* [**breaking**] represent unspecified long-note type hint as None (migration: `ChartData::ln_type_hint()` returns
`Option<LnTypeHint>`; `with_ln_type_hint` takes `Option<LnTypeHint>`;)
- *(bmson-processor)* [**breaking**] fall back resolution 0 to 240 per spec (migration: deserialize_resolution_nonzero is replaced by
deserialize_resolution, which keeps 0; BmsonProcessWarning gains
ZeroResolutionFallback.)
- *(facade)* 增加字节入口与统一诊断出口

### Other

- Merge remote-tracking branch 'origin/main' into HEAD
- Merge remote-tracking branch 'origin/main' into HEAD
- Merge remote-tracking branch 'origin/main' into HEAD

### Refactoring

- refactor!(facade): name the default branch selector and polish prelude
- *(chart)* [**breaking**] make ChartData and Chart invariant-preserving
- *(workspace)* [**breaking**] 统一 crate 命名空间为 bmsrs-*
