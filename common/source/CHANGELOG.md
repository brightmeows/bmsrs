# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]
## [0.0.7](https://github.com/brightmeows/bmsrs/compare/bmsrs-source-v0.0.6...bmsrs-source-v0.0.7) - 2026-12-22

### Other

- *(prek)* 本地提交门槛从 pre-commit 迁至 prek

### Refactoring

- *(api)* [**breaking**] remove the KaleidBeat dialect support (migration: BmsKaleid, KaleidObject, KaleidObjectKind, BmsonKaleid,
ConditionalBlock, ConditionalBranch, BmsCondition*, BmsHeaderKaleid,
BmsHeaderConditional, BmsHeader::Kaleid/Conditional, BmsChannel::Extension,
ExtensionChannel, SynthParams, WavSource, Bms.format, Bms.conditional,)
## [0.0.6](https://github.com/brightmeows/bmsrs/compare/bmsrs-source-v0.0.5...bmsrs-source-v0.0.6) - 2026-12-11

### Documentation

- sync the crate matrix and layer rules with the slim-down workspace
## [0.0.5](https://github.com/brightmeows/bmsrs/compare/bmsrs-source-v0.0.4...bmsrs-source-v0.0.5) - 2026-11-30

### Features

- *(source)* add atomic batch line editing
## [0.0.4](https://github.com/brightmeows/bmsrs/compare/bmsrs-source-v0.0.3...bmsrs-source-v0.0.4) - 2026-11-30

### Documentation

- *(readme)* cite the KaleidBeat manual for the .bmc extension
- *(player)* keep gauge and TOTAL policy in the consumer
- update diagnostic and chart boundary contracts
- prune AGENTS.md and co-locate the boundary registers
- refresh the release version and record the visibility rules
- record format provenance and tighten the sidecar API
- *(readme)* flip install instructions to the released 0.0.2
- *(readme)* flip install instructions to the released 0.0.1
- *(readme)* bump pre-release wording to 0.0.1 and simplify the quick start
- *(readme)* translate README to English and add a Chinese guide
- *(readme)* 新增根 README

### Features

- *(facade)* [**breaking**] accept Input on the BMSON entry points (migration: bmson::ParseError::Utf8 is replaced by Decode(TextDecodeError) and the enum is non_exhaustive with a new Format variant; SourceFormat::from_path now maps .json to Bmson.)
- *(facade)* add high-level parse/process API and prelude
- *(facade)* 增加字节入口与统一诊断出口

### Other

- Merge remote-tracking branch 'origin/main' into HEAD
- Merge remote-tracking branch 'origin/main' into HEAD
- Merge remote-tracking branch 'origin/main' into HEAD

### Refactoring

- *(source)* [**breaking**] move the text layer to common and rename it bmsrs-source (migration: `bmsrs-bms-source` is now `bmsrs-source` at
`common/source`. Replace `bmsrs_bms_source` with `bmsrs_source` and)
- *(source)* [**breaking**] drop incremental parsing and document editing (migration: IncrementalParser is removed; parse with SourceFile::parse. Analysis::update is removed; rebuild with Analysis::from_text. Document editing methods, EditError, DocumentOptions, SourceEncoding::encode, and UnmappableCharacter are removed; Document is read-only and from_bytes_with takes Option<SourceEncoding>.)
- *(facade)* [**breaking**] collect parse diagnostics in the outcome (migration: bms::parse* take SyntaxOptions, ParseError no longer has a Diagnostic variant, and ErrorStrategy is no longer re-exported from the curated bms module.)
- *(facade)* [**breaking**] collapse the parse entry points behind Input (migration: `bms::parse_bytes`, `parse_bytes_with`, and
`parse_file` are removed; build an `Input` (`Input::text(text, format)`,)
- *(bms)* [**breaking**] split Bms model into bmsrs-bms-model
- *(chart)* [**breaking**] make ChartData and Chart invariant-preserving
- *(bmson)* [**breaking**] make bmson model owned
- *(bmson)* [**breaking**] rename bmson-def to bmson-model
- *(workspace)* [**breaking**] 统一 crate 命名空间为 bmsrs-*
## [0.0.3](https://github.com/brightmeows/bmsrs/compare/bmsrs-bms-source-v0.0.2...bmsrs-bms-source-v0.0.3) - 2026-11-22

### Bug Fixes

- *(source,analysis)* wide-encoding terminators and marker indexing

### Documentation

- record format provenance and tighten the sidecar API
- consolidate AGENTS.md toward single sources of truth
- *(readme)* flip install instructions to the released 0.0.2

### Features

- *(source)* detect UTF-32 BOMs and BOM-less UTF-16 via NUL probing
## [0.0.2](https://github.com/brightmeows/bmsrs/compare/bmsrs-bms-source-v0.0.1...bmsrs-bms-source-v0.0.2) - 2026-11-10

### Documentation

- *(readme)* flip install instructions to the released 0.0.1
## [0.0.1](https://github.com/brightmeows/bmsrs/releases/tag/bmsrs-bms-source-v0.0.1) - 2026-11-07

### Documentation

- *(readme)* bump pre-release wording to 0.0.1 and simplify the quick start
- *(config)* translate crate descriptions and dependency comments
- *(readme)* translate README to English and add a Chinese guide
- *(bms-source)* translate comments and docs to English
- *(readme)* 新增根 README

### Features

- *(facade)* 增加字节入口与统一诊断出口
- *(bmsrs)* 补回 bmsedit 所需的兼容 API
- *(syntax)* 新增 rowan CST 与从 CST 构建 Bms
- *(source)* 新增 bms-source 源文本层

### Other

- Merge remote-tracking branch 'origin/main' into HEAD
- Merge remote-tracking branch 'origin/main' into HEAD
- Merge remote-tracking branch 'origin/main' into HEAD
- Merge remote-tracking branch 'origin/main' into HEAD

### Refactoring

- *(chart)* [**breaking**] make ChartData and Chart invariant-preserving
- *(workspace)* [**breaking**] 统一 crate 命名空间为 bmsrs-*
