# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]
## [0.0.7](https://github.com/brightmeows/bmsrs/compare/bmsrs-bms-model-v0.0.6...bmsrs-bms-model-v0.0.7) - 2026-12-22

### Bug Fixes

- *(model)* tighten the dialect-fallback write path after review

### Other

- *(prek)* 本地提交门槛从 pre-commit 迁至 prek

### Refactoring

- *(api)* [**breaking**] remove the KaleidBeat dialect support (migration: BmsKaleid, KaleidObject, KaleidObjectKind, BmsonKaleid,
ConditionalBlock, ConditionalBranch, BmsCondition*, BmsHeaderKaleid,
BmsHeaderConditional, BmsHeader::Kaleid/Conditional, BmsChannel::Extension,
ExtensionChannel, SynthParams, WavSource, Bms.format, Bms.conditional,)
## [0.0.6](https://github.com/brightmeows/bmsrs/compare/bmsrs-bms-model-v0.0.5...bmsrs-bms-model-v0.0.6) - 2026-12-11

### Bug Fixes

- *(model)* [**breaking**] keep header write order and give #STP one store (migration: canonical BMS output keeps each header domain in
stored source order instead of sorted order; writers relying on the
sorted intermediate form from this branch should re-derive it.)
- *(values)* [**breaking**] keep the header prefix on fallback commands (migration: BmsHeaderFallback gains a prefix field, and the first
element of Bms.fallback_headers now carries the # or % prefix.)

### Documentation

- sync the crate matrix and layer rules with the slim-down workspace

### Refactoring

- *(model)* [**breaking**] merge the writer crate into bmsrs-bms-model (migration: the bmsrs-bms-writer crate is gone from the registry
surface; import Writer from bmsrs-bms-model::writer (the facade path)
- *(model)* [**breaking**] store header commands as per-domain enum lists (migration: Bms domain fields become Vec<enum> lists; consumers
switch field reads to the view accessors (bms.gameplay().total()),
normalize-pending apply() and the writer's reconstruction are gone,
BmsKaleid.declarations carries Vec<BmsHeaderKaleid>, and canonical
output preserves repeated headers and sorts domains by formatted
command.)
## [0.0.4](https://github.com/brightmeows/bmsrs/compare/bmsrs-bms-model-v0.0.3...bmsrs-bms-model-v0.0.4) - 2026-11-30

### Documentation

- *(readme)* cite the KaleidBeat manual for the .bmc extension
- *(player)* keep gauge and TOTAL policy in the consumer
- update diagnostic and chart boundary contracts
- prune AGENTS.md and co-locate the boundary registers
- refresh the release version and record the visibility rules
- record the interface-shape convention and the deferred input model

### Features

- *(facade)* [**breaking**] accept Input on the BMSON entry points (migration: bmson::ParseError::Utf8 is replaced by Decode(TextDecodeError) and the enum is non_exhaustive with a new Format variant; SourceFormat::from_path now maps .json to Bmson.)

### Refactoring

- *(source)* [**breaking**] move the text layer to common and rename it bmsrs-source (migration: `bmsrs-bms-source` is now `bmsrs-source` at
`common/source`. Replace `bmsrs_bms_source` with `bmsrs_source` and)
- *(source)* [**breaking**] drop incremental parsing and document editing (migration: IncrementalParser is removed; parse with SourceFile::parse. Analysis::update is removed; rebuild with Analysis::from_text. Document editing methods, EditError, DocumentOptions, SourceEncoding::encode, and UnmappableCharacter are removed; Document is read-only and from_bytes_with takes Option<SourceEncoding>.)
- *(facade)* [**breaking**] collect parse diagnostics in the outcome (migration: bms::parse* take SyntaxOptions, ParseError no longer has a Diagnostic variant, and ErrorStrategy is no longer re-exported from the curated bms module.)
- *(model)* [**breaking**] require a non-zero position denominator (migration: Position::new takes NonZeroU32 for denom.)
- *(values)* [**breaking**] rename LnType to LnNotation to free the name (migration: LnType is renamed LnNotation and its Type1 and Type2 variants are Rdm and Mgq; BmsHeaderGameplay::LnType now carries an LnNotation.)
- *(model)* [**breaking**] remove the unused implicit-subtitle parser (migration: Metadata::parse_implicit_subtitle is removed; split titles in the consumer if a player needs the behaviour.)
- *(model)* [**breaking**] drop the Owned parameter duplicates (migration: OwnedExWavParams, OwnedExBmpParams, and OwnedSwBgaParams are removed; read ExWavParams, ExBmpParams, and SwBgaParams from bmsrs-bms-values instead.)
- *(facade)* [**breaking**] collapse the parse entry points behind Input (migration: `bms::parse_bytes`, `parse_bytes_with`, and
`parse_file` are removed; build an `Input` (`Input::text(text, format)`,)
## [0.0.3](https://github.com/brightmeows/bmsrs/compare/bmsrs-bms-model-v0.0.2...bmsrs-bms-model-v0.0.3) - 2026-11-22

### Documentation

- record format provenance and tighten the sidecar API
- consolidate AGENTS.md toward single sources of truth
- *(readme)* flip install instructions to the released 0.0.2

### Features

- [**breaking**] add BMD synthesis and source-format detection (migration: Bms gains format; Audio gains wav_sources; BmsKaleid gains synth; ParseOptions gains format.)
- [**breaking**] preserve KaleidBeat conditional blocks (migration: Bms gains conditional blocks; BmsKaleid gains conditional; BmsHeader gains Conditional.)
- [**breaking**] add the KaleidBeat declaration and object sidecar (migration: BmsChannel gains Extension; Processed gains kaleid; Gameplay.option and BmsGameplay.option become Vec<OptionWords>.)
- feat!(processor): support CNOBJ/HCNOBJ/HLNOBJ typed LN markers

### Refactoring

- [**breaking**] unify WAV sources behind WavSource (migration: Audio.wav_files is removed; Audio.wav_sources now stores WavSource values.)
## [0.0.2](https://github.com/brightmeows/bmsrs/compare/bmsrs-bms-model-v0.0.1...bmsrs-bms-model-v0.0.2) - 2026-11-10

### Documentation

- *(readme)* flip install instructions to the released 0.0.1

### Refactoring

- *(bms-model)* [**breaking**] stop re-exporting the values crate wholesale (migration: import values types from bmsrs-bms-values (or bmsrs::raw::values) instead of bmsrs-bms-model.)
## [0.0.1](https://github.com/brightmeows/bmsrs/releases/tag/bmsrs-bms-model-v0.0.1) - 2026-11-07

### Documentation

- *(readme)* bump pre-release wording to 0.0.1 and simplify the quick start
- *(readme)* translate README to English and add a Chinese guide
- *(readme)* 新增根 README

### Features

- *(bms-processor)* [**breaking**] model SWBGA definitions and fix A5 key lookup (migration: BmsCustomEvent::BgaKeyBound changes from
{ resource_id: BgaResourceId } to { swbga_id: SwBgaResourceId };
ChartInfo gains swbga_resources.)
- *(facade)* 增加字节入口与统一诊断出口

### Other

- Merge remote-tracking branch 'origin/main' into HEAD
- Merge remote-tracking branch 'origin/main' into HEAD
- Merge remote-tracking branch 'origin/main' into HEAD
- Merge remote-tracking branch 'origin/main' into HEAD

### Refactoring

- *(chart)* [**breaking**] make ChartData and Chart invariant-preserving
- *(workspace)* [**breaking**] 统一 crate 命名空间为 bmsrs-*
