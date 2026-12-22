# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]
## [0.0.7](https://github.com/brightmeows/bmsrs/compare/bmsrs-pipeline-v0.0.6...bmsrs-pipeline-v0.0.7) - 2026-12-22

### Other

- *(prek)* 本地提交门槛从 pre-commit 迁至 prek

### Refactoring

- *(api)* [**breaking**] remove the KaleidBeat dialect support (migration: BmsKaleid, KaleidObject, KaleidObjectKind, BmsonKaleid,
ConditionalBlock, ConditionalBranch, BmsCondition*, BmsHeaderKaleid,
BmsHeaderConditional, BmsHeader::Kaleid/Conditional, BmsChannel::Extension,
ExtensionChannel, SynthParams, WavSource, Bms.format, Bms.conditional,)
## [0.0.6](https://github.com/brightmeows/bmsrs/compare/bmsrs-pipeline-v0.0.5...bmsrs-pipeline-v0.0.6) - 2026-12-11

### Documentation

- sync the crate matrix and layer rules with the slim-down workspace
## [0.0.4](https://github.com/brightmeows/bmsrs/compare/bmsrs-pipeline-v0.0.3...bmsrs-pipeline-v0.0.4) - 2026-11-30

### Documentation

- *(readme)* cite the KaleidBeat manual for the .bmc extension
- *(player)* keep gauge and TOTAL policy in the consumer
- update diagnostic and chart boundary contracts
- *(pipeline)* list ErrorStrategy and SourceFormat in the crate doc
- prune AGENTS.md and co-locate the boundary registers
- refresh the release version and record the visibility rules

### Features

- *(pipeline)* [**breaking**] add outcome error and diagnostic display (migration: Outcome::into_result returns OutcomeError<D> instead of Vec<D>; pipeline::Diagnostic gains a line field, so struct literals must add line: None or use Diagnostic::new.)
- *(facade)* [**breaking**] accept Input on the BMSON entry points (migration: bmson::ParseError::Utf8 is replaced by Decode(TextDecodeError) and the enum is non_exhaustive with a new Format variant; SourceFormat::from_path now maps .json to Bmson.)

### Refactoring

- *(source)* [**breaking**] move the text layer to common and rename it bmsrs-source (migration: `bmsrs-bms-source` is now `bmsrs-source` at
`common/source`. Replace `bmsrs_bms_source` with `bmsrs_source` and)
- *(pipeline)* [**breaking**] remove the Bmc source format label (migration: `SourceFormat::Bmc` is removed. A `.bmc` path yields)
- *(source)* [**breaking**] drop incremental parsing and document editing (migration: IncrementalParser is removed; parse with SourceFile::parse. Analysis::update is removed; rebuild with Analysis::from_text. Document editing methods, EditError, DocumentOptions, SourceEncoding::encode, and UnmappableCharacter are removed; Document is read-only and from_bytes_with takes Option<SourceEncoding>.)
- *(facade)* [**breaking**] collect parse diagnostics in the outcome (migration: bms::parse* take SyntaxOptions, ParseError no longer has a Diagnostic variant, and ErrorStrategy is no longer re-exported from the curated bms module.)
- *(pipeline)* [**breaking**] rename Outcome warnings to diagnostics (migration: Outcome::warnings is now Outcome::diagnostics, and Outcome::map_warnings is now Outcome::map_diagnostics.)
- *(facade)* [**breaking**] collapse the parse entry points behind Input (migration: `bms::parse_bytes`, `parse_bytes_with`, and
`parse_file` are removed; build an `Input` (`Input::text(text, format)`,)
- *(pipeline)* [**breaking**] make DiagnosticCode the only diagnostic vocabulary (migration: `syntax::DiagnosticKind` is removed in favour of)
- *(pipeline)* [**breaking**] split Diagnostic::new into required fields plus setters (migration: `Diagnostic::new` now takes `(severity, message)`; chain
`with_span(span)` and `with_code(code)` for the optional fields.)
- *(pipeline)* relocate ErrorStrategy next to the shared vocabulary
## [0.0.3](https://github.com/brightmeows/bmsrs/compare/bmsrs-pipeline-v0.0.2...bmsrs-pipeline-v0.0.3) - 2026-11-22

### Documentation

- record format provenance and tighten the sidecar API
- *(readme)* flip install instructions to the released 0.0.2

### Features

- [**breaking**] add BMD synthesis and source-format detection (migration: Bms gains format; Audio gains wav_sources; BmsKaleid gains synth; ParseOptions gains format.)
## [0.0.2](https://github.com/brightmeows/bmsrs/compare/bmsrs-pipeline-v0.0.1...bmsrs-pipeline-v0.0.2) - 2026-11-10

### Documentation

- *(readme)* flip install instructions to the released 0.0.1
## [0.0.1](https://github.com/brightmeows/bmsrs/releases/tag/bmsrs-pipeline-v0.0.1) - 2026-11-07

### Documentation

- *(readme)* bump pre-release wording to 0.0.1 and simplify the quick start
- *(readme)* translate README to English and add a Chinese guide
- *(readme)* 新增根 README

### Features

- *(pipeline)* add shared outcome and diagnostic types ([#55](https://github.com/brightmeows/bmsrs/pull/55))
- *(facade)* 增加字节入口与统一诊断出口

### Other

- Merge remote-tracking branch 'origin/main' into HEAD
- Merge remote-tracking branch 'origin/main' into HEAD
- Merge remote-tracking branch 'origin/main' into HEAD

### Refactoring

- *(chart)* [**breaking**] make ChartData and Chart invariant-preserving
- *(workspace)* [**breaking**] 统一 crate 命名空间为 bmsrs-*
