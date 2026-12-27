# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]
## [0.0.7](https://github.com/brightmeows/bmsrs/compare/bmsrs-v0.0.6...bmsrs-v0.0.7) - 2026-12-27

### Bug Fixes

- *(model)* tighten the dialect-fallback write path after review

### CI

- *(dependabot)* 自动合并限定 main 分支
- *(dependabot)* 移除分组以单独创建更新 PR

### Documentation

- *(chart)* gate core IR promotion behind a checklist

### Other

- *(prek)* 本地提交门槛从 pre-commit 迁至 prek

### Refactoring

- *(api)* [**breaking**] remove the KaleidBeat dialect support (migration: BmsKaleid, KaleidObject, KaleidObjectKind, BmsonKaleid,
ConditionalBlock, ConditionalBranch, BmsCondition*, BmsHeaderKaleid,
BmsHeaderConditional, BmsHeader::Kaleid/Conditional, BmsChannel::Extension,
ExtensionChannel, SynthParams, WavSource, Bms.format, Bms.conditional,)

### Testing

- *(facade)* guard BMS extension erasure to the core chart
## [0.0.6](https://github.com/brightmeows/bmsrs/compare/bmsrs-v0.0.5...bmsrs-v0.0.6) - 2026-12-11

### Bug Fixes

- *(model)* [**breaking**] keep header write order and give #STP one store (migration: canonical BMS output keeps each header domain in
stored source order instead of sorted order; writers relying on the
sorted intermediate form from this branch should re-derive it.)
- *(values)* [**breaking**] keep the header prefix on fallback commands (migration: BmsHeaderFallback gains a prefix field, and the first
element of Bms.fallback_headers now carries the # or % prefix.)

### Documentation

- sync the crate matrix and layer rules with the slim-down workspace
- *(agents)* record vocabulary and diagnostic-shape rulings
- *(agents)* drop the drifting release version from the status note
- *(chart)* clarify pass-through semantics of map_custom and map_ext

### Features

- *(chart)* [**breaking**] expose note volume and pan through NoteExt (migration: NotePoint gains volume and pan fields, so struct literals
must add them; BmsonNoteExt.vol is renamed volume.)
- *(values-derive)* forward format_header through the dispatch enum

### Other

- Merge branch 'main' into docs/release-status-note

### Refactoring

- *(bmson)* [**breaking**] merge the model and processor crates into bmsrs-bmson (migration: the bmsrs-bmson-model and bmsrs-bmson-processor crates
are gone from the registry surface; import from bmsrs-bmson (the
facade path bmsrs::raw::bmson::model is unchanged).)
- *(model)* [**breaking**] merge the writer crate into bmsrs-bms-model (migration: the bmsrs-bms-writer crate is gone from the registry
surface; import Writer from bmsrs-bms-model::writer (the facade path)
- *(model)* [**breaking**] store header commands as per-domain enum lists (migration: Bms domain fields become Vec<enum> lists; consumers
switch field reads to the view accessors (bms.gameplay().total()),
normalize-pending apply() and the writer's reconstruction are gone,
BmsKaleid.declarations carries Vec<BmsHeaderKaleid>, and canonical
output preserves repeated headers and sorts domains by formatted
command.)
- *(bmson)* [**breaking**] privatize the v0/v1 legacy schemas (migration: bmsrs_bmson_model::v0 and ::v1 are no longer public;
legacy documents are read through Bmson::from_json, which upgrades to
the root schema.)
- *(parser)* [**breaking**] unify the raw diagnostic on the syntax shape (migration: bmsrs_bms_parser::Diagnostic is now a re-export of)
- *(analysis)* [**breaking**] remove the analysis crate
- *(player)* [**breaking**] unify range-query return shape as slice (migration: Player::notes_in_range and NoteTable::notes_in_range
return &[NotePoint] instead of iterators over NoteRef / &NotePoint;
replace .count() with .len() and drop the .point() indirection.)
- *(facade)* [**breaking**] remove bmson::parse_file (migration: bmson::parse_file is removed; pass the path to bmson::parse.)
- *(bms-processor)* [**breaking**] drop the gameplay and audio projection sidecars (migration: Processed loses its gameplay and audio fields, and the
BmsGameplay and BmsAudio types are removed; read bms.gameplay and bms.audio
instead.)

### Security

- *(deps)* update serde_json to 1.0.157 for RUSTSEC-2026-0649 and RUSTSEC-2026-0650

### Testing

- *(values)* table-drive header parsing tests
## [0.0.5](https://github.com/brightmeows/bmsrs/compare/bmsrs-v0.0.4...bmsrs-v0.0.5) - 2026-11-30

### Features

- *(source)* add atomic batch line editing
## [0.0.4](https://github.com/brightmeows/bmsrs/compare/bmsrs-v0.0.3...bmsrs-v0.0.4) - 2026-11-30

### Bug Fixes

- *(player)* [**breaking**] hold the first SPEED keyframe before it starts (migration: `Player::spacing_at_time` returns the first keyframe's
rate before that keyframe instead of interpolating from 1.0. Charts
whose first `#SPEED`/`SP` keyframe is not at time zero render their
lead-in at that rate.)
- *(analysis)* report channel group labels in docs
- *(player)* correct exclusive delta bounds and collapsed progress
- *(processor)* leave chart_name empty for BMS charts
- *(processor)* warn on out-of-range VOLWAV instead of saturating silently
- *(facade)* honor FailFast on the replay entry point
- *(facade)* reject the Bmson source format on the BMS entry points
- *(bmson-processor)* keep Hln through the LN hint conversion
- *(facade)* re-export Outcome from both curated modules
- *(facade)* re-export every type the curated signatures name
- *(facade)* re-export DocumentOptions from the curated bms path

### Documentation

- *(readme)* cite the KaleidBeat manual for the .bmc extension
- *(bmson-model)* state that a missing version means a v0.21 attempt
- *(player)* keep gauge and TOTAL policy in the consumer
- *(source)* describe the read-only document accurately
- *(chart)* align judge and total ownership notes
- update diagnostic and chart boundary contracts
- *(agents)* require checking gh stack PR titles
- *(agents)* require conventional commit titles on pull requests
- record the naming rules, the parser entry table, and two deferred rows
- correct stale passages found in the full read
- *(syntax)* rename select_lines_with in the API notes
- *(pipeline)* list ErrorStrategy and SourceFormat in the crate doc
- apply the three CodeRabbit findings on the prune
- prune AGENTS.md and co-locate the boundary registers
- *(agents)* third revision of the interface rules
- *(agents)* replace the free-function prohibition with a criterion
- refresh the release version and record the visibility rules
- record the interface-shape convention and the deferred input model
- *(agents)* align the free-function exception list with reality

### Features

- *(bmson-model)* [**breaking**] parse JSON into the root schema with Bmson::from_json (migration: `bmsrs_bmson_model::BmsonError` gains a `Json` variant
and `serde_json` is a regular dependency of `bmsrs-bmson-model`. The
facade `bmson::ParseError::Json` is removed; match)
- *(pipeline)* [**breaking**] add outcome error and diagnostic display (migration: Outcome::into_result returns OutcomeError<D> instead of Vec<D>; pipeline::Diagnostic gains a line field, so struct literals must add line: None or use Diagnostic::new.)
- *(chart)* group chart-level overlays in ChartDataOverlays
- *(facade)* [**breaking**] accept Input on the BMSON entry points (migration: bmson::ParseError::Utf8 is replaced by Decode(TextDecodeError) and the enum is non_exhaustive with a new Format variant; SourceFormat::from_path now maps .json to Bmson.)
- *(bms)* add parse_with_rng and fix the first_branch contract

### Other

- bump serde_with
- *(facade)* add the documentation package link

### Refactoring

- *(source)* [**breaking**] move the text layer to common and rename it bmsrs-source (migration: `bmsrs-bms-source` is now `bmsrs-source` at
`common/source`. Replace `bmsrs_bms_source` with `bmsrs_source` and)
- *(source)* stop re-exporting the UnitWidth scanning detail
- *(bms-syntax)* [**breaking**] remove the LR2 lane shuffle from the random source (migration: `Lr2Mt19937::shuffle_key_table` is removed. Continue
the generator with `get_rand` or `next_u32` to reproduce the lane option.)
- *(pipeline)* [**breaking**] remove the Bmc source format label (migration: `SourceFormat::Bmc` is removed. A `.bmc` path yields)
- *(chart)* [**breaking**] remove try_map_events (migration: `ChartData::try_map_events` and `Chart::try_map_events`
are removed. Call `try_filter_map_events` and return `Some` for every
event to keep the extension-only mapping.)
- *(bms-processor)* [**breaking**] remove the asset probe from process (migration: `AssetLookup`, `Processor::process_with_assets`, the
facade `bms::process_with_assets`, and `ProcessWarningKind::MissingAssetFile`
are removed. Check declared paths against the file system in the consumer.)
- *(player)* [**breaking**] drop viewport and keep the player a pure chart-time function (migration: `Viewport`, `VisibleNote`, `VisibleLongNote`, and
`VisibleLine` are removed from `bmsrs_player`. Compute note deltas with)
- *(prelude)* [**breaking**] keep only the common pipeline path (migration: prelude no longer exports advanced sidecars, layouts, branch-control types, hints, or encoding options. Import them from bms::, bmson::, chart::, or raw; the common Bms, Bmson, Input, Outcome, Chart, Event, Note, Player, and diagnostic types remain.)
- *(source)* [**breaking**] drop incremental parsing and document editing (migration: IncrementalParser is removed; parse with SourceFile::parse. Analysis::update is removed; rebuild with Analysis::from_text. Document editing methods, EditError, DocumentOptions, SourceEncoding::encode, and UnmappableCharacter are removed; Document is read-only and from_bytes_with takes Option<SourceEncoding>.)
- *(chart)* [**breaking**] own chart-level judge and total facts in ChartInfo
- *(chart)* [**breaking**] reuse AssetPathError for unsafe paths
- *(api)* [**breaking**] normalize facade diagnostics and chart boundaries (migration: curated parse/process return pipeline::Diagnostic; typed diagnostics and process warnings stay in raw; bmsrs::diagnostics is removed; ChartDataOverlays and the seven hint setters are replaced by ChartHints and ChartData::with_hints; Chart::new rejects non-finite metadata, non-finite JudgeRank events, and unsafe resource paths.)
- *(facade)* [**breaking**] collect parse diagnostics in the outcome (migration: bms::parse* take SyntaxOptions, ParseError no longer has a Diagnostic variant, and ErrorStrategy is no longer re-exported from the curated bms module.)
- *(syntax)* [**breaking**] split syntax options from parse policy (migration: bmsrs_bms_syntax::ParseOptions is now SyntaxOptions; whole-document parser entry points take bmsrs_bms_parser::ParseOptions.)
- *(chart)* [**breaking**] tighten damage and error invariants (migration: Damage::new returns Option<Self>, ChartDataError is now ChartError, and ProcessError is non-exhaustive.)
- *(model)* [**breaking**] require a non-zero position denominator (migration: Position::new takes NonZeroU32 for denom.)
- *(values)* [**breaking**] hide BmsMessage address behind an accessor (migration: BmsMessage::addr is now a method; rebuild messages through BmsMessage::compose instead of mutating the field.)
- *(pipeline)* [**breaking**] rename Outcome warnings to diagnostics (migration: Outcome::warnings is now Outcome::diagnostics, and Outcome::map_warnings is now Outcome::map_diagnostics.)
- *(facade)* [**breaking**] drop the root re-export of the pipeline vocabulary (migration: bmsrs::Diagnostic, bmsrs::DiagnosticCode, bmsrs::Outcome, bmsrs::Severity, and bmsrs::SourceSpan are removed; use bmsrs::pipeline:: or the prelude.)
- *(values)* [**breaking**] rename LnType to LnNotation to free the name (migration: LnType is renamed LnNotation and its Type1 and Type2 variants are Rdm and Mgq; BmsHeaderGameplay::LnType now carries an LnNotation.)
- *(processor,writer,facade)* [**breaking**] name results and namespace types after their module (migration: BmsonProcessed, BmsonProcessWarning, and BmsonParseError lose their Bmson prefix; BmsProcessor and BmsonProcessor are Processor, BmsWriter is Writer, BmsLayout and BmsonLayout are Layout; prelude no longer exports the bmson Processed, ProcessWarning, ParseError, or Layout.)
- *(parser,analysis)* [**breaking**] name layer diagnostics after their module (migration: BmsDiagnostic and BmsDiagnosticKind are renamed Diagnostic and DiagnosticKind; AnalysisDiagnostic is renamed Diagnostic; prelude::Diagnostic is now the parser wrapper, import bmsrs::pipeline::Diagnostic explicitly for the shared vocabulary.)
- *(chart)* share the u32 index newtype boilerplate through a private macro
- *(processor)* [**breaking**] carry the source key in missing-definition warnings (migration: ProcessWarningKind::Missing*Definition key fields are typed indices instead of u16; read the spelling through key.as_str().)
- *(bmson-model)* [**breaking**] validate init_bpm on every schema conversion (migration: From<v1::Bmson> for Bmson and From<Bmson> for v1::Bmson are now TryFrom with UpgradeError; v0::TryFromV0Error is replaced by UpgradeError and BmsonError::V0Conversion by BmsonError::Upgrade.)
- *(model)* [**breaking**] remove the unused implicit-subtitle parser (migration: Metadata::parse_implicit_subtitle is removed; split titles in the consumer if a player needs the behaviour.)
- *(values)* [**breaking**] remove the unused TryUnwrap derive from BmsHeader (migration: BmsHeader::try_unwrap_* generated by derive_more::TryUnwrap are removed; match on the BmsHeader variant instead.)
- *(model)* [**breaking**] drop the Owned parameter duplicates (migration: OwnedExWavParams, OwnedExBmpParams, and OwnedSwBgaParams are removed; read ExWavParams, ExBmpParams, and SwBgaParams from bmsrs-bms-values instead.)
- *(facade)* [**breaking**] collapse the parse entry points behind Input (migration: `bms::parse_bytes`, `parse_bytes_with`, and
`parse_file` are removed; build an `Input` (`Input::text(text, format)`,)
- *(facade)* [**breaking**] mirror the directory tree in raw (migration: `raw::bmson_model` is `raw::bmson::model`,)
- *(parser)* [**breaking**] carry severity through the parse pipeline (migration: `BmsParseWarning` / `BmsParseWarningKind` are
`BmsDiagnostic` / `BmsDiagnosticKind` with a `severity` field and the
`Syntax` variant renamed `Cst`; `FailFast` fails only on error-severity
diagnostics. The facade's `FromTextError`, `FromTextWarning`, and
`ReplayParseError` are replaced by `ParseError { Diagnostic(BmsDiagnostic),
Branch(BranchMismatch), Io(io::Error) }`; every `bms::parse*` entry
returns `Result<Outcome<Bms, BmsDiagnostic>, ParseError>`.)
- *(processor)* [**breaking**] take layouts by value through process_with (migration: `BmsProcessor::process::<L>(bms)` becomes
`process_with(bms, L)`; `BmsonProcessor::process::<L>(bmson)` becomes
`process_with(bmson, L)`; `process_nkeys(bmson, keys)` becomes
`process_with(bmson, GenericLayout::new(keys)?)`;)
- *(parser)* [**breaking**] take ControlFlowRng in the parser and facade entry points (migration: `BmsParser::parse`, `parse_with`, `parse_document`, and
`parse_document_with` take `&mut R` (`R: ControlFlowRng`) instead of a
closure by value; pass `&mut |_| 1` or `&mut FirstBranch`. The facade's
`parse_with`, `parse_with_recording`, and `parse_bytes_with` follow
suit, `bms::parse_with_rng` is removed, and `ParseOptions::first_branch`
is replaced by `bmsrs_bms_syntax::FirstBranch` (re-exported as)
- *(syntax)* [**breaking**] move JavaRandom from the facade into the syntax crate (migration: `JavaRandom::choice` is gone; call)
- *(syntax)* [**breaking**] replace the select_lines_* family with select_lines and replay_lines (migration: `SourceFile::select_lines(next)` becomes
`select_lines(&mut rng, ControlFlowCompat::Ideal)` (a closure still
works through the `ControlFlowRng` blanket impl);
`select_lines_with_compat` and `select_lines_with_rng` merge into
`select_lines`; `select_lines_with(selection)` is renamed
`replay_lines(selection)`.)
- *(syntax)* [**breaking**] implement ControlFlowRng for closures and add FirstBranch (migration: the trait gained a blanket implementation over
closures, so a downstream `ControlFlowRng` impl for a closure type is
no longer possible.)
- *(bms-processor)* [**breaking**] stop exporting the internal LnMarker (migration: `bmsrs_bms_processor::LnMarker` is no longer public; it
was an internal pairing input with no public use.)
- *(bms-processor)* derive the standard traits on BmsProcessor
- *(bmson-processor)* derive the standard traits on BmsonProcessor
- *(player)* implement Debug for Player
- *(chart)* [**breaking**] hide the SwBgaResourceId inner value (migration: read an `SwBgaResourceId` through `get()`,)
- *(chart)* [**breaking**] remove the with_* setters that duplicate public fields (migration: construct `VideoAsset` through `VideoAsset::new` plus
field assignment (or a struct literal) instead of `with_fps`,
`with_colors`, and `with_delay_frames`; replace `Note::with_ext(x)` with
`Note { ext: x, ..note }`.)
- *(syntax)* [**breaking**] move the first branch selector onto ParseOptions (migration: `bmsrs::bms::first_branch` is removed; call)
- *(pipeline)* [**breaking**] make DiagnosticCode the only diagnostic vocabulary (migration: `syntax::DiagnosticKind` is removed in favour of)
- *(pipeline)* [**breaking**] split Diagnostic::new into required fields plus setters (migration: `Diagnostic::new` now takes `(severity, message)`; chain
`with_span(span)` and `with_code(code)` for the optional fields.)
- *(chart)* [**breaking**] put resolution second in TimingTrack::new (migration: `TimingTrack::new` now takes `(init_bpm, resolution,
bpm_changes, stops)`; move the resolution argument from fourth to second.)
- *(bmson-model)* [**breaking**] keep serde attribute helpers crate-private (migration: the six serde helper functions are no longer public
in bmsrs-bmson-model; v0/v1/v2 data types and the facade parse entry
points are unaffected.)
- [**breaking**] route error strategy through ParseOptions (migration: parse_with, parse_bytes_with, and
parse_with_recording lose the trailing ErrorStrategy parameter; set
ParseOptions.error_strategy instead. ErrorStrategy is re-exported
from the facade bms module as before.)
- *(pipeline)* relocate ErrorStrategy next to the shared vocabulary
- *(parser)* move tokenize_lines onto BmsParser

### Testing

- *(bms-syntax)* cover mixed line endings and UTF-16BE in the boundary contract
- *(facade)* compile and pass the prelude test without the bmson feature
## [0.0.3](https://github.com/brightmeows/bmsrs/compare/bmsrs-v0.0.2...bmsrs-v0.0.3) - 2026-11-22

### Bug Fixes

- *(bmson)* map filters to every sliced asset
- *(syntax)* iterate the MT state through a deref for MSRV 1.95
- *(source,analysis)* wide-encoding terminators and marker indexing
- *(bmson)* finish clip offset semantics from review feedback
- *(processor)* assign dense BGA resource ids by insertion position
- *(bmson-model)* default BGAEvent id and document bga_sequence in the track table
- *(release)* make internal dev-dependencies path-only

### CI

- *(deps)* bump cargo-deny to 0.22
- *(deps)* bump cargo-semver-checks to 0.51
- *(release)* track the release-plz 0.4 minor
- 补齐 Dependabot 分组

### Documentation

- require approval before merging, not opening
- gate pull requests on user review
- record format provenance and tighten the sidecar API
- consolidate AGENTS.md toward single sources of truth
- move AGENTS-only details into rustdoc
- correct the free-zone row and record the LNTYPE 2 divergence
- point the free_zone limitation at the dialect provenance
- *(analysis)* align the dialect reference with the shipped manual
- *(analysis)* record the KaleidBeat dialect's provenance
- *(analysis)* point every KaleidBeat entry at the contract document
- *(analysis)* document KaleidBeat channels and tighten the AGENTS note
- *(common)* replace zero-external-dependency rule with dependency direction
- *(agents)* require path-only internal dev-dependencies
- *(readme)* flip install instructions to the released 0.0.2
- *(agents)* mark 0.0.2 as released

### Features

- [**breaking**] add BMD synthesis and source-format detection (migration: Bms gains format; Audio gains wav_sources; BmsKaleid gains synth; ParseOptions gains format.)
- [**breaking**] add KaleidBeat bmson extensions and sidecar (migration: BmsonProcessed replaces the bare Chart return; Bmson and v1::Bmson gain extension fields; LnMode/LnType gain Hln.)
- [**breaking**] preserve KaleidBeat conditional blocks (migration: Bms gains conditional blocks; BmsKaleid gains conditional; BmsHeader gains Conditional.)
- [**breaking**] add the KaleidBeat declaration and object sidecar (migration: BmsChannel gains Extension; Processed gains kaleid; Gameplay.option and BmsGameplay.option become Vec<OptionWords>.)
- [**breaking**] keep bmson total percent and add caller-probed asset checks (migration: ChartInfo gains a field, so struct literals need
total_percent; ChartInfo is non-exhaustive by convention (Default exists).)
- *(syntax)* standard control-flow RNGs and jbms compat mode
- feat!(processor): support CNOBJ/HCNOBJ/HLNOBJ typed LN markers
- *(source)* detect UTF-32 BOMs and BOM-less UTF-16 via NUL probing
- *(analysis)* recognize KaleidBeat dialect commands and channels
- feat!(chart): add frame-sequence BGA resources
- *(syntax)* add JavaRandom and strict branch-selection replay
- *(processor)* add chart-quality heuristic warnings

### Other

- bump rand
- *(pre-commit)* enforce common dependency direction with a hook
- *(deps)* refresh lockfile and drop unused itertools workspace dep
- *(pre-commit)* reject version-carrying internal dev-dependencies

### Refactoring

- [**breaking**] remove duplicated sidecar views (migration: BmsKaleid.options and BmsonKaleid.speed_events are removed.)
- [**breaking**] tighten the bmson KaleidBeat sidecar (migration: BmsonKaleid.filters is BTreeMap<AudioIndex, SoundFilter>; BmsonProcessed no longer dereferences to Chart.)
- [**breaking**] tighten BMS KaleidBeat sidecar shapes (migration: KaleidObject no longer has measure; BmsKaleid.synth is a BTreeMap.)
- [**breaking**] unify WAV sources behind WavSource (migration: Audio.wav_files is removed; Audio.wav_sources now stores WavSource values.)

### Testing

- *(processor)* pin dense BGA resource ids after skipped crops
- *(processor)* add long-note conflict reference tests from jbms-parser
## [0.0.2](https://github.com/brightmeows/bmsrs/compare/bmsrs-v0.0.1...bmsrs-v0.0.2) - 2026-11-10

### Bug Fixes

- *(bmsrs)* gate the whole bmson subtree behind the bmson feature
- *(processor)* drop the facade dev-dependency from warning tests

### CI

- remove the trusted publishing enforcement bootstrap
- log the enforcement patch response body
- one-shot trusted publishing enforcement bootstrap
- *(release)* publish through crates.io trusted publishing

### Documentation

- *(agents)* mark 0.0.1 as released
- *(readme)* flip install instructions to the released 0.0.1

### Other

- *(release)* skip merge-commit and redacted commits in changelogs
- *(bmson-model)* drop the chumsky-based bmson_parser example
- *(workspace)* add default-members covering every member

### Refactoring

- *(bms-analysis)* share the pipeline Severity type
- *(bms-model)* [**breaking**] stop re-exporting the values crate wholesale (migration: import values types from bmsrs-bms-values (or bmsrs::raw::values) instead of bmsrs-bms-model.)
## [0.0.1](https://github.com/brightmeows/bmsrs/releases/tag/bmsrs-v0.0.1) - 2026-11-07

### Bug Fixes

- *(pre-commit)* cover CJK scripts and block comments in the comment hook
- *(bms-writer)* 复用共享合并规则
- *(syntax)* 识别 IFEND/RONDAM/ENDSWITCH 别名
- *(document)* 行 content 区间补行起始偏移
- *(bmsrs)* [**breaking**] from_text 暴露分词错误（Err + warnings 双通道）
- *(processor)* [**breaking**] GenericLayout 键数收窄为 u8
- *(processor)* [**breaking**] BPM 无效值统一过滤并产生警告
- *(processor)* 消除 BMS 侧事件向量的重复排序
- *(bmson)* [**breaking**] BGA resource_id 稠密化 (migration: BMSON 谱面的 BgaResource.id 从原始 id 变为稠密下标)
- *(def)* [**breaking**] resolution:0 拒绝加载，不再静默回退 240 (migration: resolution:0 的 JSON 文件从可加载（静默 240）
变为拒绝加载)
- *(processor)* BPM 去重移到按 tick 排序之后
- *(player)* [**breaking**] advance 改时间驱动状态机，修复帧步进无法穿过 STOP (migration: current_tick() 失去 const；STOP 期间 current_time()
的返回值从暂停前时刻变为真实流逝时间)
- *(ci)* merge duplicate env block in release workflow
- *(parser)* decode_mine_raw 地雷值始终用 base36（不受 #BASE 62 影响）
- 最终审查修复——benchmark 去重、PMS 检测方法化、TimingCache 排序优化、warning 字段清理
- *(chart)* T2 review——TimingCache 委托 TimingTrack + 清除不可达 arm
- *(processor)* T1 review——更新测试名和 PairedLn 文档
- *(bms-processor)* 将 pair_lntype 分组改回 BTreeMap 消除测试非确定性
- *(bms)* [**breaking**] 修复索引归一化缺口并接通被丢弃的 BGA/视频数据 (migration: ChartInfo/BgaResource 新增公开字段，Bms 新增 detected_base，)
- *(chart)* 统一负 BPM 校验为非零有限值
- *(tokenizer)* 行内 // 注释要求前置空白，避免 URL 被截断
- *(control-flow)* try_map_payload 继承原始 FlowDoc 的 warnings
- *(bms-parser)* 保留长音事件中的 "00" 条目
- *(bmson-def)* BMSON version 字段 SemVer 前缀校验
- *(bmson-processor)* 每通道独立 BGM discard，不再使用全局 playable_pulses 集合
- *(bmson-def)* 版本检测扫描跟踪花括号深度，忽略嵌套 version 键
- *(bms-parser)* 非 BGM 通道过滤 "00" 值
- *(player)* Player::new 运行时验证 resolution 和 BPM，自动排序事件
- *(control-flow)* [**breaking**] 未闭合 #RANDOM/#SWITCH 块内容提升到顶层而非丢弃
- *(chart)* tick_to_duration 钳位超出 Duration::MAX 的秒数
- *(processor)* position_to_tick 改用 u128 四舍五入
- *(chart)* 跳过无效 BPM 变更值（0/NaN/Inf）
- *(chart)* TimingCache::new 内部排序 bpm_changes
- *(player)* 修正复杂度标注并添加 TimingCache Debug
- *(bmson-def)* v1→root 回填 per-note ln_type_hint 对齐 v0 路径
- *(bmson-processor)* process_default 对异常 keys 报错，保留 DJ.NEXT judge/life deltas
- *(bms-parser)* finalize 清空 non_event_data 保证幂等
- *(bms-processor)* 修复 LNOBJ 下 ch51-69 静默丢失与 BGA resource_id 不一致
- *(tokenizer)* preprocess 正确保留 UTF-8 多字节字符
- *(bmson-def,processor)* 统一 LN 类型模型，移除冗余 ln_mode 字段
- *(bms-processor,def,tokenizer,facade)* 代码审查问题修复
- *(bmson-def)* v1 BmsonInfo 缺失 ln_type，v0 ln_type 未传递到 ln_type_hint
- *(chart)* TimingTrack::default 使用安全的 init_bpm=120 而非 0.0
- *(processor)* build_bar_events 适配变拍号（#xxx02）小节线位置
- *(player)* SpeedCache 同脉冲关键帧插值除零守护
- *(bmson-processor)* 从完整事件集计算小节线末尾脉冲
- *(test)* 更新 Extended BPM 与 speed interpolation 测试断言
- *(bms-parser)* Extended BPM 通道 08 中 "00" 应作为休止跳过
- *(tokenizer)* [**breaking**] BmsIndex case-sensitive comparison for Base62 support
- *(parser,processor)* measure length ratio, mine damage, Base62 normalization, SPEED events
- *(bms-parser, bms-processor)* filter BPM 00 rest, add LNOBJ BGM playback
- *(bms-parser)* [**breaking**] implement position-based channel merge and case-insensitive BmsIndex (migration: Messages::raw type changed from
BTreeMap<u16, BTreeMap<BmsChannel, String>> to
BTreeMap<u16, BTreeMap<BmsChannel, Vec<String>>>

Sub-project A — Channel merge:
- Change Messages::raw to store individual lines per (measure, channel)
  as Vec<String> instead of concatenated String
- Add merge_channel() for position-based merge: later lines overwrite
  non-00 positions, 00 preserves existing values
- BGM channel (01) processed independently per line (polyphony support)
- Measure length (02) uses last-line-wins semantics

Sub-project B — Case-insensitive BmsIndex:
- BmsIndex now uses case-insensitive PartialEq/Eq/Ord/Hash
- BmsBaseMode removed (unified with BmsBase in index.rs)
- Add BmsIndex::normalize(base) for explicit normalization
- Parser pre-scans for #BASE header before processing tokens
- All BTreeMap insertions in parser normalize keys via normalize()
- pair_lnobj uses BmsIndex comparison instead of string comparison
- Fix pre-existing broken doc links in bmsrs-chart and decorative
  comments in bmsrs-player)
- *(bmson-processor)* respect continuation flag in slicing algorithm
- *(bms-parser)* correct BGA channel routing for 0A (Layer2) and 05 (Seek)
- *(bms-control-flow)* avoid panic on #RANDOM 0 / #SWITCH 0
- replace confusable Unicode dashes/spaces, add clippy rules and pre-commit hook
- *(bmson-def)* spec compliance fixes, missing fields, and test migration
- *(lint)* allow pub_use

### CI

- *(release)* render migration notes in changelog entries
- *(release)* skip publish when the registry token is missing
- *(release)* trigger publish on changelog-only release PRs
- *(dependabot)* point cargo updates at the workspace root
- run the ripgrep hygiene hooks on pull requests
- translate workflow comments to English
- *(pre-commit)* reject CJK in Rust comments and expect reasons
- *(dependabot)* 锁定 msrv 工具链引用不被自动升级
- *(workflows)* 补 D-Bus 系统头文件
- *(workflows)* 补 ALSA 头文件并修正 advisory 缓存路径
- *(dependabot)* 新增依赖自动更新与自动合并工作流
- *(workflows)* 新增 CI 工作流作为合并闸门
- migrate release automation and mirror sync to GitHub
- 使用codeberg-small，默认安装semver-check
- 添加 no-module-level-expect-allow pre-commit hook
- reference bms-table-rs workflow patterns
- extend clippy to all-targets and fix test code lint errors
- treat warnings as errors in pre-commit clippy and doc hooks
- *(.forgejo)* use rust-latest docker image to accelerate toolchain setup
- *(.forgejo)* bump release-plz to v0.3.159 and add cargo-semver-checks
- *(.forgejo)* align workflow steps and rust-toolchain-action with bms-table-fetch
- add pre-commit configuration with parallel hooks
- use self-hosted toolchain setup
- persist git credentials for release-plz push auth
- split cache into explicit restore+save to avoid timeout losing cache
- add rustup cache and configure git user for release-plz
- cache rust toolchain
- fix install-rust-toolchain requirement for release-plz calling `cargo metadata`
- add release-plz

### Documentation

- *(agents)* require migration notes in breaking-change footers
- *(agents)* update pre-release status to 0.0.1
- *(readme)* bump pre-release wording to 0.0.1 and simplify the quick start
- *(examples)* add quick start example
- *(facade)* add quick-start doctests for both formats
- *(agents)* annotate known-limitation parity and add bmson BGA sequences
- sync AGENTS.md files with the event-sync changes
- document the event-sourced simulation contracts
- *(agents)* keep skill references in the root instructions only
- *(agents)* drop personal skill references and fix the terminology rule
- *(config)* translate crate descriptions and dependency comments
- *(readme)* translate README to English and add a Chinese guide
- *(agents)* translate bms and bmson pipeline instructions to English
- *(examples)* translate flow_doc_bms_view comments to English
- *(facade)* translate facade and pipeline test comments to English
- *(chart)* translate comments and docs to English
- *(agents)* switch root instructions and project language to English
- *(agents)* 收口测试规则与已知限制
- *(readme)* 新增根 README
- 更新三处过期架构说明
- *(facade)* 标注 values 与 parser 的规范路径
- *(chart)* 写明变换 API 的消费者场景
- *(lsp)* 补最小 TextMate 与 Vim 语法 fallback
- *(bmsrs)* 补充 bms-writer 的管道与职责记录
- *(processor)* JudgeOverride.rank 标注语义未闭合
- *(chart)* BpmLookup 补 init_bpm 不校验的前置条件
- *(common)* 记录跨格式抽象的有意豁免
- *(bms)* 同步文档层引入后的阶段描述
- point skill repository links at GitHub ([#2](https://github.com/brightmeows/bmsrs/pull/2))
- 简化提交格式节，新增 .worktrees 约定
- *(tokenizer)* 更新值约束对应字段的文档注释
- *(agents)* 固化三层职责判据与 Bms 保真原则
- *(parser,processor)* 同步 non_event_data 归一化契约变更到 AGENTS.md 和 API 文档
- *(agents)* 记录归一化契约、延迟字段与 IR 限制
- 新增开发用 skill 来源说明与引用规则
- *(agents)* 修正二轮审计发现的三处 API 不一致
- *(agents)* 修正 AGENTS.md 与源码不一致之处
- 添加目录级 AGENTS.md 并精简子 crate
- *(tokenizer,parser)* 补充 #WAVCMD 完整规格文档
- 同步 AGENTS.md 反映近期 API 变更和新增 hook
- 移除职责矩阵的「零依赖？」列
- 记录新增的热路径基准基础设施
- *(chart)* 明确 TimingTrack 与 TimingCache 的职责分工
- 新增私有接口按公有模式设计的建议
- *(bms-processor)* 同步 collect_* 归属 BmsConverter 的现状
- *(chart)* 补充 TimingCache 与 Event::sort_key 说明
- *(player)* 同步 TimingCache 下沉至 chart 的现状
- 标注当前预发布状态，说明接口可随时变动
- 固化测试防重复规则与公开 API 测试放置约定
- *(agents)* 更新中文化约定，中文用于文档、注释与提交信息
- *(bmsrs)* 将文档注释与实现注释中文化
- *(bmson-processor)* 将文档注释与实现注释中文化
- *(bmson-de-chumsky)* 将文档注释与实现注释中文化
- *(bmson-def)* 将文档注释与实现注释中文化
- *(processor)* 将文档注释与实现注释中文化
- *(parser)* 将文档注释与实现注释中文化
- *(control-flow)* 将文档注释与实现注释中文化
- *(tokenizer)* 将文档注释与实现注释中文化
- *(tokenizer)* 将文档注释与实现注释中文化
- *(player)* 将文档注释与实现注释中文化
- *(chart)* 将文档注释与实现注释中文化
- 全面重写 AGENTS.md 为结构化中文内容
- *(parser)* document information-preservation philosophy (no implicit subtitle)
- align MSRV with Cargo.toml (1.85 -> 1.88)
- align AGENTS.md with actual code
- add release workflow note to root AGENTS.md
- expand AGENTS.md with lint, edition, pipeline, and structure notes
- add AGENTS.md for new crates and update root crate table
- *(AGENTS.md)* add crate list and commit format
- update AGENTS.md with MSRV and clippy lint restrictions
- move bmson-def API conventions to crate-level AGENTS.md

### Features

- *(facade)* add parse_file entry points
- *(bms-values)* accept colon-separated header values after the command word
- *(facade)* 增加字节入口与统一诊断出口
- *(bmsrs)* 补回 bmsedit 所需的兼容 API
- *(lsp)* 新增 BMS stdio language server
- *(analysis)* 新增诊断、符号索引与命令文档
- *(syntax)* 新增 rowan CST 与从 CST 构建 Bms
- *(source)* 新增 bms-source 源文本层
- *(bmsedit)* bmson scroll 支持与双侧 scroll-remove
- *(bmsedit)* 谱面编辑 CLI
- *(writer)* Bms 模型全量重写生成器
- *(tokenizer)* 通道行打包原语——compose/to_line_text/encode_body
- *(processor)* 规范外 mode_hint 回退产生 UnknownModeHint 警告
- *(chart)* [**breaking**] Chart::validate 承载 BGA 引用完整性 (migration: ChartDataError 新增变体；手构谱面 BGA 引用
越界可被拒绝)
- *(processor)* [**breaking**] 警告体系补 thiserror 与位置上下文，值损坏纳入可观测面 (migration: ProcessWarning/BmsonProcessWarning 多个变体字段
变更；新增 UnparsableValue 变体；有效谱面输出不变，坏值谱面新增
警告信号)
- *(chart)* [**breaking**] ChartData::validate 补交叉不变量与音频索引完整性 (migration: ChartDataError 新增两个变体（#[non_exhaustive]
下游 match 不受影响）；手构谱面新增两处可被拒绝的状态)
- *(flow)* 支持按行构建与选择控制流树
- *(document)* 新增无损文档层与编码检测
- *(gitignore)* 整体忽略 OpenSpec 变更
- *(tokenizer-derive)* 新增 #[derive(BmsIndexNewtype)] proc-macro 简化 12 个索引 newtype
- *(tokenizer)* WavCmdParams pitch 范围 0–127 校验
- *(tokenizer)* StpParams measure 范围 0–999 校验
- *(tokenizer)* ExWavParams 参数范围校验
- *(bms)* 支持扩展音符通道（1A-1Z 等）
- *(processor)* PMS 变体自动检测（Standard / BME-type）
- *(processor)* 新增 process_with_warnings 结构化 warning 收集
- *(processor)* LN 区间内 visible note 移除（配对 + unpaired start）
- *(tokenizer)* 新增编码检测与转换模块
- *(tokenizer)* 结构化解析 #WAVCMD（WavCmdParams）
- *(bms-parser)* 隐式副标题分割（D5）
- *(tokenizer,parser)* 行内注释处理与 Bms::from_text 便捷方法
- *(chart)* TimingTrack 初始 BPM 校验
- *(player)* 添加 visible_tick_range 便捷方法
- *(chart)* 添加 EventKind::map_custom/map_ext 与 filter_map_events
- *(chart)* 添加 ChartData::map_events + Chart::map_events
- *(chart)* 添加 Event 便利构造器（bar/bgm/bpm/stop/scroll/speed）
- *(chart)* 添加 TimingTrack::simple(bpm) 便利构造器
- *(bms-processor)* 实现 BmsCustomEvent，保留丢弃的引擎特定通道
- *(processor)* BANNER/BACKBMP/STAGEFILE/PREVIEW 映射至 ChartInfo
- *(bmsrs)* 添加 microquad_player 示例（BMS/BMSON 谱面播放器）
- *(player)* 添加滚动位置累积与 SPEED 间距插值
- 支持负 BPM（逆走）与负 STOP 钳位
- *(tokenizer)* add preprocess() for BMS comment stripping
- *(chart)* add Event::Speed variant for visual note-spacing keyframes
- upgrade MSRV to 1.88, add itertools/serde_with/insta/proptest, apply across codebase
- *(bms-processor)* implement LNTYPE 2 (MGQ) and fix RDM 00 filtering
- *(bmsrs)* add facade re-exports for chart, processors, and player
- *(bmsrs-player)* implement Player simulator with TimingCache
- *(bms-processor)* implement BMS to Chart conversion processor
- *(bmson-processor)* implement BMSON to Chart conversion
- add bms-control-flow and bms-parser crates, update facade
- extend pre-commit hook to catch decorative comment patterns
- *(bmson-de-chumsky)* implement chumsky-based JSON parser + bmson deserializer
- replace hand-written header match with proc-macro derive
- *(bmsrs)* add root re-export crate
- add bms/tokenizer/AGENTS.md
- enable clippy::missing_docs_in_private_items lint
- *(bmson-def)* implement multi-version bmson type definitions
- add serde support to workspace and bms-tokenizer types
- *(bms-tokenizer)* implement BMS tokenizer
- add workspace metadata, lints, clippy and deny configs
- add workspace structure with empty lib crates

### Other

- *(release)* set initial version to 0.0.1
- *(deps)* bump encoding_rs from 0.8.42 to 0.8.44
- Merge pull request #67 from brightmeows/refactor/facade-polish
- Merge pull request #65 from brightmeows/refactor/raw-narrowing
- Merge pull request #64 from brightmeows/refactor/processor-outcome
- Merge pull request #63 from brightmeows/refactor/entry-unification
- Merge remote-tracking branch 'origin/main' into HEAD
- Merge remote-tracking branch 'origin/main' into HEAD
- Merge remote-tracking branch 'origin/main' into HEAD
- 移除已停用的 pi-lsp 项目配置 ([#37](https://github.com/brightmeows/bmsrs/pull/37))
- 移除 macroquad 示例并清理依赖
- *(bmsrs)* 移除 bmsedit 工作区成员
- *(deps)* bump actions/cache from 4 to 6 ([#6](https://github.com/brightmeows/bmsrs/pull/6))
- *(deps)* bump kira from 0.12.1 to 0.12.5
- *(deps)* bump syn from 2.0.117 to 3.0.9
- *(deps)* bump insta from 1.48.0 to 1.49.0 ([#19](https://github.com/brightmeows/bmsrs/pull/19))
- *(deps)* bump rand from 0.10.1 to 0.10.3 ([#20](https://github.com/brightmeows/bmsrs/pull/20))
- *(deps)* bump thiserror from 2.0.18 to 2.0.21 ([#17](https://github.com/brightmeows/bmsrs/pull/17))
- *(deps)* bump clap from 4.6.1 to 4.6.7 ([#18](https://github.com/brightmeows/bmsrs/pull/18))
- *(deps)* bump serde_with from 3.21.0 to 3.24.0 ([#12](https://github.com/brightmeows/bmsrs/pull/12))
- *(deps)* bump serde from 1.0.228 to 1.0.229 ([#8](https://github.com/brightmeows/bmsrs/pull/8))
- *(deps)* bump encoding_rs from 0.8.35 to 0.8.42 ([#16](https://github.com/brightmeows/bmsrs/pull/16))
- *(deps)* bump quote from 1.0.45 to 1.0.47 ([#11](https://github.com/brightmeows/bmsrs/pull/11))
- *(deps)* bump proc-macro2 from 1.0.106 to 1.0.107 ([#13](https://github.com/brightmeows/bmsrs/pull/13))
- *(deps)* bump macroquad from 0.4.15 to 0.4.16 ([#9](https://github.com/brightmeows/bmsrs/pull/9))
- *(deps)* bump serde_json from 1.0.150 to 1.0.154 ([#10](https://github.com/brightmeows/bmsrs/pull/10))
- *(deps)* bump serde_json from 1.0.150 to 1.0.154
- *(deny)* unmaintained 作用域改置 none
- *(workspace)* MSRV 提至 1.95
- *(deny)* unmaintained 降为 warn 并豁免 macroquad 公告
- *(deps)* 解除三个可升级的审计告警
- *(lints)* 清偿 clippy 1.99 pedantic 债务
- add pi-lsp config
- OpenSpec Config
- *(cargo)* allow multiple_crate_versions
- OpenSpec config
- *(parser,bmson-def)* 引号反引号化 + depth u8→u32
- *(example)* normalize_event 改为 const fn 修复预存 clippy 警告
- *(tokenizer)* 合并 many_single_char_names 为模块级 expect
- 修复公开工具函数的 clippy lint
- 更新 workspace 依赖至最新版本
- *(player)* 扩展 events_in_range 基准并覆盖 BGM 密集场景
- *(player)* 新增 criterion 热路径基准
- 启用 clippy::clone_on_ref_ptr 要求显式 Arc::clone()
- pin release-plz to v0.3.158 and add release-plz.toml
- set MSRV 1.85, reorganize clippy lints by category, add expect_used lint
- add package metadata for crates.io publishing
- upgrade workspace resolver from v2 to v3
- remove all //===== section divider comments
- bmson-ser
- *(ignore)* ignore /docs/blueprint
- init

### Performance

- 稠密消息优化——流式 NonZeroChunks 迭代器 + 相邻同值 BPM 去重
- *(chart)* TimingCache::duration_to_tick 由 O(log² n) 降为 O(log n)
- *(player)* advance/seek 改用 TimingCache 快路径
- *(chart)* [**breaking**] AudioAsset.path 改用 Arc<Path> 共享所有权
- *(chart)* TimingTrack.build_events() 惰性缓存
- *(player)* 为 scroll_rate_at 添加预计算 ScrollCache

### Refactoring

- *(facade)* route bmson types through crate-internal paths
- refactor!(facade): unify entry points on the parse family and Outcome
- *(chart)* [**breaking**] make ChartData and Chart invariant-preserving
- *(workspace)* [**breaking**] 统一 crate 命名空间为 bmsrs-*
- *(bms-parser)* [**breaking**] 移除对 bmsrs-chart 的反向依赖
- *(bmson-processor)* 收敛为 Processed 结果类型
- *(bms-processor)* 收敛为 Processed 结果类型
- *(bmson/def)* 提取 LN 类型回填 helper
- *(common/chart)* 过滤无效 BPM 并统一 bpm_at_tick
- *(bms-parser)* finalize 整体重置
- *(bms-parser)* 用 ChannelContext 收敛通道索引解析
- *(bms-values)* 新增 BodyCells 统一切块
- *(bms-parser)* 公开 Messages::merge_bodies
- *(lsp)* 拆出 bms-lsp 到独立仓库
- *(values)* 抽出 bms-values 单行语法层
- *(bmsrs)* [**breaking**] 删除旧解析兼容层
- *(parser)* 类型化单行语法迁入 bms-parser
- *(bmsedit)* 依赖收敛到 bmsrs facade
- *(processor)* bmson BGA 三层收集收敛为层数组单循环
- *(chart)* [**breaking**] 删除恒真的 TimingTrack::validate
- *(chart)* [**breaking**] 删除 ChartData.resolution 冗余字段
- *(chart)* map_events 与 filter_map_events 的字段重列收敛到私有辅助
- *(parser)* 管道件私有化，收窄公共 API 面
- [**breaking**] Bms::from_text 移至 bmsrs facade，parser 清掉跳层依赖 (migration: bms_parser::Bms::from_text 删除，改用)
- *(player)* [**breaking**] 裁剪同模板浅过滤查询 (migration: 删除 Player::notes_in_lane、bgm_in_range、
bar_lines_in_range、bga_events_in_range)
- *(chart)* [**breaking**] 删除已废弃的 TimingCache 委托包装
- *(chart)* TimingTrack 改用派生 Clone
- *(chart)* 删除 TimingEvent 未使用的 is_stop 方法
- *(tokenizer)* [**breaking**] 移除整文件分词与编码处理
- *(bmsrs)* 将 facade crate 从 bmsrs/ 子目录移至工作区根目录
- *(bmson)* [**breaking**] 将 bmson-de-chumsky 合并为 bmson-def 的示例，不再作为独立 crate 导出
- *(tokenizer)* [**breaking**] 移除 C 泛型参数，字符串字段统一使用 String
- *(tokenizer)* 启用 derive_more::try_unwrap 消除 8 个 TryFrom impl
- *(de-chumsky)* 抽取 deser_err 和 join_errors 辅助函数消除重复
- *(parser)* 移除 norm_as! 宏，直接内联 BmpIndex::from(id.normalize(base))
- *(parser)* [**breaking**] Position 字段私有化，提供访问器，移除防御性检查 (migration: Position 字段不再 pub，改用 .measure()/.numer()/.denom()。)
- *(tokenizer)* [**breaking**] base36_digit_value 提升为 pub，消除 parser 本地副本
- *(bms)* [**breaking**] NonEventData.values 从 Vec<String> 改为 Vec<BmsIndex> (migration: NonEventData.values 类型 Vec<String> → Vec<BmsIndex>)
- *(parser)* [**breaking**] Position::new 强制 denom > 0 不变式 (migration: Position::new 不再是 const fn，denom=0 panic)
- *(tokenizer)* [**breaking**] ExWavParams 结构化 flags+values → pan/volume/frequency (migration: ExWavParams 字段 flags/values 移除，改为 pan/volume/frequency；parser::ExWavParams 重命名为 OwnedExWavParams)
- *(tokenizer)* [**breaking**] WavCmdParams 枚举化 command_id，wav_index 改用 WavIndex (migration: WavCmdParams 去 <C> 泛型，字段 command_id→command、wav_index 类型变更)
- *(parser)* [**breaking**] 移除 Bms.detected_base 字段 (migration: Bms.detected_base 字段移除)
- *(bms)* [**breaking**] MineEvent 改存 raw_value: Option<u16>，伤害计算移至 processor (migration: MineEvent 字段 damage → raw_value，类型 f64 → Option<u16>)
- 消费点迁移至新 TimingTrack API，TimingCache 标记弃用
- *(chart)* TimingTrack 分段化——O(log n) 查询，合并 TimingCache 功能
- *(core)* Rust 化改进——提取 build_sorted_events, 元组排序, HashMap/HashSet, 直解构, .ok().ok_or()→map_err, if+unwrap_or→match, for→find_map
- *(processor)* 两个 processor 统一通过 ChartData::sort_events() 排序事件
- *(chart,processor)* 引入 BpmLookup 结构体消除 bpm_at_tick 自由函数
- *(parser)* 用 iter_nonzero_chunks 消除通道消息分派的重复拆分+过滤
- *(parser)* [**breaking**] 在 parser 层归一化 non_event_data 索引值，消除 processor 的重复归一化
- *(player)* [**breaking**] Player::new 返回 Result，消除 panic 路径 (migration: 所有 Player::new 调用方需处理 Result。)
- *(chart,processor)* BPM 校验集中化到 TimingTrack::validate
- *(tokenizer,parser)* WavCmdParams.value f64→u32 + from_text 返回 warnings
- *(player,parser)* 恢复排序诊断 + 更新 parser 契约
- *(tokenizer)* detect_encoding 移为 BmsEncoding::detect 关联方法
- *(parser,processor)* 将 non_event_data 改为类型安全 NonEventData 结构体
- *(example)* 用 use 替换全量路径引用
- *(example)* 使用新 API 简化 normalize 并修复错误处理与内存
- *(example)* 简化 microquad_player 示例
- *(bmson-processor)* [**breaking**] 引入 BmsonConverter struct，消除自由函数 &mut 参数
- *(bms-processor)* bga_resources 构建内化到 build_metadata
- *(bms-processor)* stops 循环内化到 BmsConverter::collect_stop_events
- *(bms-processor)* [**breaking**] BmsConverter 内化 events 缓冲区（方案B）
- *(tokenizer)* [**breaking**] 封装 ChannelIndex/BmsMessage 字段，ChartData 增加 sort_events (migration: ChannelIndex 内部字段不再 pub（移除 Deref，改为显式
方法）；BmsMessage.track/channel 不再是 pub 字段。)
- *(chart)* [**breaking**] 封装 TimingTrack 的 pub 字段以保护缓存不变量 (migration: TimingTrack 的 init_bpm/bpm_changes/stops 不再是 pub
字段；改为 init_bpm() -> f64 / bpm_changes() -> &[BpmChange] /
stops() -> &[StopEvent]。)
- *(bmson-def,de-chumsky)* [**breaking**] 公开自由函数挂到类型 (migration: detect_version() 移除，改为 DetectedVersion::detect()；
from_str() 移除，改为 BmsonParser::parse()。)
- *(control-flow)* [**breaking**] #IF-#ELSEIF-#ELSE 重构为互斥链模型 (migration: RandomBlock.branches 移除，改为 RandomBlock.chains
（Vec<RandomChain>），RandomChain.branches 含互斥分支组。)
- *(tokenizer)* [**breaking**] #SKIP 改为无参数符合 BMS 规范 (migration: BmsHeaderControlFlow::Skip(u64) 变为 Skip（unit 变体）。)
- *(bmsrs-chart)* [**breaking**] tick 从 Event 各变体提取到外层 Event { tick, kind: EventKind }
- *(bmsrs,tokenizer)* 消除门面模块重复导出，增加 tokenize_owned 便捷方法
- *(tokenizer,parser)* 用 expect 取代静默回退值，修复 clippy semicolon 警告
- 用切片模式取代大部分 indexing_slicing expect
- *(tokenizer)* 将 is_base62/base36_decode 等绑定到 BmsBase 方法
- *(parser)* 消除 messages.rs 中所有模块级 #![allow]/#![expect]
- *(parser)* 提取 finalize 通道分派逻辑到独立方法消除 too_many_lines
- *(bmson-processor)* BmsonNoteExt ln_* 字段改用 typed enum 而非 String
- *(tokenizer,parser)* 收拢 base36_decode 等公共工具函数到 tokenizer 并公开导出
- *(chart)* [**breaking**] 移除 ChartData/Chart 的非法 Default (migration: ChartData 与 Chart 不再实现 Default。)
- *(bmson-processor)* 移除 slice_channel 冗余排序
- *(bms-processor)* 引入 BmsConverter 收拢转换步骤归属
- *(bmson-processor)* slice_channel 改用 TimingCache 加速切片
- *(chart)* 将 TimingCache 从 player 下沉至 chart
- *(chart)* 新增 Event::sort_key 收敛同脉冲排序约定
- *(bms-processor)* 用 partition_point 替换线性 BPM 查找
- *(bms-processor)* 引入 BmsEvent 别名消除重复类型签名
- *(chart)* 事件排序显式使用 (tick, priority) 元组
- *(chart)* [**breaking**] NoteKind::Mine f64 → Damage newtype，开启 Eq 派生
- *(processor)* find_max_measure 用宏减少重复迭代
- move public-API tests from src/ to tests/
- *(chart)* [**breaking**] restructure Chart into SongInfo + ChartInfo + ChartData
- *(chart)* [**breaking**] unified Event<T, C> enum with format-extension traits
- forbid unsafe and remove the last unsafe blocks
- *(chart)* [**breaking**] rename NoteSide::ONE/TWO to P1/P2
- *(chart)* [**breaking**] replace PlayerSide enum with NoteSide newtype (migration: PlayerSide is removed; use NoteSide. The Player1/Player2
variants are gone; use NoteSide::ONE / NoteSide::TWO, or NoteSide::new for
arbitrary indices. BmsChannel::player_side is renamed to note_side.)
- *(bms-processor)* [**breaking**] eliminate panic via type-driven BmsChannel.player (migration: `BmsChannel::player()` is removed. Use `player_side()`.)
- *(bms-tokenizer)* [**breaking**] replace BmsIndex generic+tag with newtype+Deref pattern
- enable eight additional clippy lints
- elevate warn-by-default clippy groups to deny and add restriction lints
- enable additional clippy restriction/nursery lints
- [**breaking**] move layout mapping to processor crates, rename Bme to Beat on BMSON side (migration: Layout types/traits removed from bmsrs-chart.
Import from bms_processor::layout / bmson_processor::layout instead.)
- *(chart)* [**breaking**] add BmsChannel type for type-safe BMS channel parameter in BmsLayout (migration: BmsLayout::map_channel signature changed from
 to . All callers must
update.)
- [**breaking**] replace hardcoded mode layouts with unified mode-family mapping and semantic note model (migration: Chart::lane_count removed; Beat5k/Beat7k/Beat10k/Beat14k/
Popn5k/Popn9k/GenericLayout and Layout trait removed; BmsMapping/BmsonMapping
renamed to BmsLayout/BmsonLayout with new method signatures returning
NoteData; DefaultNoteData renamed to NoteData; NoteData trait renamed to
NoteDataLike; Player::notes_in_lane takes (PlayerSide, Lane, …) instead of
u16; processor process() returns Chart<NoteData> instead of Chart<L::NoteData>.)
- eliminate expect attributes via better implementations
- adopt stricter lint config from bms-rs
- *(bmsrs)* move root crate to bmsrs/ directory
- *(bms-control-flow)* [**breaking**] replace DeterministicRng with rand::RngExt blanket impl (migration: DeterministicRng is removed from the public API.)
- *(bms-control-flow)* rename FlowTree -> FlowDoc
- *(bms-control-flow)* use tuple struct + Deref for FlowTree<P>
- *(bms-control-flow)* [**breaking**] redesign as generic FlowTree<P> (migration: FlowDocumentBuilder, FlowItem, FlowContent removed.
Migrate to FlowTree::from_tokens / .to_tokens() / .select_branches(), and
use .map_payload() / .try_map_payload() to derive other payload views.
RandomBlock/SwitchBlock now take a payload type parameter <P>; branch/case
body is Vec<FlowNode<P>>.)
- rename core/ to common/ and move player/ under common/
- *(pre-commit)* inline external script, consolidate repos, add comments
- *(workspace)* move all local path deps to [workspace.dependencies]
- remove decorative divider comments, add bmson version detection
- categorize errors and use thiserror throughout
- type header values and unify error handling
- *(bmson-def)* migrate key string/path fields to borrowed references
- *(bmson-def)* migrate path fields to PathBuf, add Eq/Copy, improve error handling
- *(bms-tokenizer)* split BmsHeader sub-enums into dedicated submodules
- trim obvious content from AGENTS.md files
- *(bmson-def)* move V0LnType to common.rs, rename to LnMode
- *(bmson-def)* [**breaking**] replace X enum with raw u64 for NoteEvent.x
- rename bmsrs-processor to bmsrs-chart

### Testing

- *(bms-analysis)* 锁定资源定义表与 values header 一致
- *(bms-syntax)* 锁定 source 与 syntax 的行边界
- *(player)* player_audio_assets 断言改为匹配有效夹具
- *(document)* 补 Shift_JIS 行编辑保真测试
- 测试函数名补齐期望后缀
- *(bmson-def)* 版本检测边缘用例
- *(bmson-processor)* 地雷通道伤害值测试
- *(bms-processor)* LNTYPE2 (MGQ) 长音配对集成测试
- *(player)* BGM 与 BGA 事件查询测试
- *(chart)* TimingTrack 极端值测试
- *(parser)* non_event_data 合并行为与 merge_channel 多分辨率集成测试
- *(bms-parser)* 添加 Base62 消息事件大小写敏感索引的集成测试
- *(bms-control-flow)* 添加空 #SWITCH 块的集成测试
- *(bms-control-flow)* 添加深层嵌套 #RANDOM / #SWITCH 的集成测试
- *(processor)* BMSON 反向滚动事件和 key_channels 不可见音符测试
- *(tokenizer)* BGA 裁剪坐标边界测试
- *(bmsrs-chart)* 负 BPM roundtrip 测试（A12）
- *(bms-processor)* STOP 与 BPM 同 tick 时序测试（A11）
- *(player)* 添加 InvalidBpm panic 测试覆盖缺失的验证路径
- 合并重复测试文件，清理 bmspec 英文草稿注释
- 统一 bmspec 测试编号与注释格式
- *(bms-processor)* 添加 BMSpec 端到端兼容性测试
- *(bmsrs-player)* 添加播放器仿真层集成测试
- *(bmsrs-chart)* 添加核心数据模型集成测试
- *(bmson-processor)* 添加 BMSON 处理器集成测试
- *(bmson-de-chumsky)* 添加解析器与 JSON 解析集成测试
- *(bmson-def)* 添加版本检测、serde 往返与 v0/v1 转换测试
- move public-API unit tests to integration test directories
