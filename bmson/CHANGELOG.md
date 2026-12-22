# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]
## [0.0.7](https://github.com/brightmeows/bmsrs/compare/bmsrs-bmson-v0.0.6...bmsrs-bmson-v0.0.7) - 2026-12-22

### Other

- *(prek)* 本地提交门槛从 pre-commit 迁至 prek

### Refactoring

- *(api)* [**breaking**] remove the KaleidBeat dialect support (migration: BmsKaleid, KaleidObject, KaleidObjectKind, BmsonKaleid,
ConditionalBlock, ConditionalBranch, BmsCondition*, BmsHeaderKaleid,
BmsHeaderConditional, BmsHeader::Kaleid/Conditional, BmsChannel::Extension,
ExtensionChannel, SynthParams, WavSource, Bms.format, Bms.conditional,)
## [0.0.6](https://github.com/brightmeows/bmsrs/compare/bmsrs-bmson-v0.0.5...bmsrs-bmson-v0.0.6) - 2026-12-11

### Bug Fixes

- *(bmson-processor)* keep Hln through the LN hint conversion
- *(bmson)* map filters to every sliced asset
- *(bmson)* finish clip offset semantics from review feedback
- *(bmson-model)* default BGAEvent id and document bga_sequence in the track table
- *(bmson-model)* preserve explicit ln hints across conversions
- *(bmson-processor)* accumulate same-pulse stop durations per bmson spec
- *(bmson-def)* accept snake_case top-level keys in legacy v0 files
- *(processor)* [**breaking**] GenericLayout 键数收窄为 u8
- *(bmson)* [**breaking**] BGA resource_id 稠密化 (migration: BMSON 谱面的 BgaResource.id 从原始 id 变为稠密下标)
- *(def)* [**breaking**] resolution:0 拒绝加载，不再静默回退 240 (migration: resolution:0 的 JSON 文件从可加载（静默 240）
变为拒绝加载)
- *(bms)* [**breaking**] 修复索引归一化缺口并接通被丢弃的 BGA/视频数据 (migration: ChartInfo/BgaResource 新增公开字段，Bms 新增 detected_base，)
- *(chart)* 统一负 BPM 校验为非零有限值
- *(bmson-def)* BMSON version 字段 SemVer 前缀校验
- *(bmson-processor)* 每通道独立 BGM discard，不再使用全局 playable_pulses 集合
- *(bmson-def)* 版本检测扫描跟踪花括号深度，忽略嵌套 version 键
- *(bmson-def)* v1→root 回填 per-note ln_type_hint 对齐 v0 路径
- *(bmson-processor)* process_default 对异常 keys 报错，保留 DJ.NEXT judge/life deltas
- *(bmson-def,processor)* 统一 LN 类型模型，移除冗余 ln_mode 字段
- *(bms-processor,def,tokenizer,facade)* 代码审查问题修复
- *(bmson-def)* v1 BmsonInfo 缺失 ln_type，v0 ln_type 未传递到 ln_type_hint
- *(bmson-processor)* 从完整事件集计算小节线末尾脉冲
- *(bmson-processor)* respect continuation flag in slicing algorithm
- replace confusable Unicode dashes/spaces, add clippy rules and pre-commit hook
- *(bmson-def)* spec compliance fixes, missing fields, and test migration

### CI

- extend clippy to all-targets and fix test code lint errors

### Documentation

- sync the crate matrix and layer rules with the slim-down workspace
- *(readme)* cite the KaleidBeat manual for the .bmc extension
- *(bmson-model)* state that a missing version means a v0.21 attempt
- *(player)* keep gauge and TOTAL policy in the consumer
- *(chart)* align judge and total ownership notes
- update diagnostic and chart boundary contracts
- correct stale passages found in the full read
- apply the three CodeRabbit findings on the prune
- prune AGENTS.md and co-locate the boundary registers
- refresh the release version and record the visibility rules
- record format provenance and tighten the sidecar API
- consolidate AGENTS.md toward single sources of truth
- *(readme)* flip install instructions to the released 0.0.2
- *(readme)* flip install instructions to the released 0.0.1
- *(readme)* bump pre-release wording to 0.0.1 and simplify the quick start
- sync AGENTS.md files with the event-sync changes
- *(agents)* record the BMSON resolution negative-value limitation
- *(agents)* drop personal skill references and fix the terminology rule
- *(readme)* translate README to English and add a Chinese guide
- *(agents)* translate bms and bmson pipeline instructions to English
- *(bmson-processor)* translate comments and docs to English
- *(bmson-def)* translate comments and docs to English
- *(readme)* 新增根 README
- *(agents)* 修正二轮审计发现的三处 API 不一致
- *(agents)* 修正 AGENTS.md 与源码不一致之处
- 添加目录级 AGENTS.md 并精简子 crate
- *(bmson-processor)* 将文档注释与实现注释中文化
- *(bmson-de-chumsky)* 将文档注释与实现注释中文化
- *(bmson-def)* 将文档注释与实现注释中文化
- 全面重写 AGENTS.md 为结构化中文内容
- add AGENTS.md for new crates and update root crate table
- move bmson-def API conventions to crate-level AGENTS.md

### Features

- *(chart)* [**breaking**] expose note volume and pan through NoteExt (migration: NotePoint gains volume and pan fields, so struct literals
must add them; BmsonNoteExt.vol is renamed volume.)
- *(bmson-model)* [**breaking**] parse JSON into the root schema with Bmson::from_json (migration: `bmsrs_bmson_model::BmsonError` gains a `Json` variant
and `serde_json` is a regular dependency of `bmsrs-bmson-model`. The
facade `bmson::ParseError::Json` is removed; match)
- *(chart)* group chart-level overlays in ChartDataOverlays
- *(facade)* [**breaking**] accept Input on the BMSON entry points (migration: bmson::ParseError::Utf8 is replaced by Decode(TextDecodeError) and the enum is non_exhaustive with a new Format variant; SourceFormat::from_path now maps .json to Bmson.)
- [**breaking**] add KaleidBeat bmson extensions and sidecar (migration: BmsonProcessed replaces the bare Chart return; Bmson and v1::Bmson gain extension fields; LnMode/LnType gain Hln.)
- [**breaking**] keep bmson total percent and add caller-probed asset checks (migration: ChartInfo gains a field, so struct literals need
total_percent; ChartInfo is non-exhaustive by convention (Default exists).)
- feat!(chart): add frame-sequence BGA resources
- *(chart)* [**breaking**] represent unspecified long-note type hint as None (migration: `ChartData::ln_type_hint()` returns
`Option<LnTypeHint>`; `with_ln_type_hint` takes `Option<LnTypeHint>`;)
- *(bmson-processor)* [**breaking**] fall back resolution 0 to 240 per spec (migration: deserialize_resolution_nonzero is replaced by
deserialize_resolution, which keeps 0; BmsonProcessWarning gains
ZeroResolutionFallback.)
- *(chart)* [**breaking**] carry stop durations as precise time (migration: EventKind::Stop, StopEvent, and Event::stop change the
duration field from u64 ticks to Duration.)
- *(bms-processor)* [**breaking**] carry RANK, TOTAL, and VOLWAV in ChartInfo (migration: BmsGameplay loses rank, def_ex_rank, total, and
vol_wav; ChartInfo gains judge_rank, total, and volwav_percent.)
- *(bms-processor)* [**breaking**] model SWBGA definitions and fix A5 key lookup (migration: BmsCustomEvent::BgaKeyBound changes from
{ resource_id: BgaResourceId } to { swbga_id: SwBgaResourceId };
ChartInfo gains swbga_resources.)
- *(bms-processor)* [**breaking**] carry TEXT bodies in events and add miss_text (migration: BmsCustomEvent::TextDisplay changes from
{ text_index: u32 } to { text: Arc<str> }; ChartInfo gains miss_text.)
- *(bms-processor)* [**breaking**] clear BGA layer on undefined BMP references (migration: EventKind::Bga.resource_id changes from
BgaResourceId to Option<BgaResourceId>.)
- *(facade)* add high-level parse/process API and prelude
- *(chart)* [**breaking**] add Note struct and chart constructors
- *(facade)* 增加字节入口与统一诊断出口
- *(bmson)* [**breaking**] 收口元数据、切片时间与资源路径
- *(chart)* [**breaking**] 引入分层音符与释放音角色
- *(processor)* 规范外 mode_hint 回退产生 UnknownModeHint 警告
- *(processor)* [**breaking**] 警告体系补 thiserror 与位置上下文，值损坏纳入可观测面 (migration: ProcessWarning/BmsonProcessWarning 多个变体字段
变更；新增 UnparsableValue 变体；有效谱面输出不变，坏值谱面新增
警告信号)
- *(processor)* 新增 process_with_warnings 结构化 warning 收集
- *(chart)* TimingTrack 初始 BPM 校验
- *(chart)* 添加 Event 便利构造器（bar/bgm/bpm/stop/scroll/speed）
- *(chart)* 添加 TimingTrack::simple(bpm) 便利构造器
- 支持负 BPM（逆走）与负 STOP 钳位
- upgrade MSRV to 1.88, add itertools/serde_with/insta/proptest, apply across codebase
- *(bmson-processor)* implement BMSON to Chart conversion
- extend pre-commit hook to catch decorative comment patterns
- *(bmson-de-chumsky)* implement chumsky-based JSON parser + bmson deserializer
- enable clippy::missing_docs_in_private_items lint
- *(bmson-def)* implement multi-version bmson type definitions
- add workspace metadata, lints, clippy and deny configs
- add workspace structure with empty lib crates

### Other

- release v0.0.4
- release v0.0.3
- release v0.0.2
- *(bmson-model)* drop the chumsky-based bmson_parser example
- release v0.1.0
- Merge pull request #67 from brightmeows/refactor/facade-polish
- Merge pull request #64 from brightmeows/refactor/processor-outcome
- Merge remote-tracking branch 'origin/main' into HEAD
- Merge remote-tracking branch 'origin/main' into HEAD
- Merge remote-tracking branch 'origin/main' into HEAD
- *(lints)* 清偿 clippy 1.99 pedantic 债务
- *(parser,bmson-def)* 引号反引号化 + depth u8→u32
- 修复公开工具函数的 clippy lint
- set MSRV 1.85, reorganize clippy lints by category, add expect_used lint
- add package metadata for crates.io publishing
- remove all //===== section divider comments
- bmson-ser

### Performance

- *(chart)* [**breaking**] AudioAsset.path 改用 Arc<Path> 共享所有权
- *(chart)* TimingTrack.build_events() 惰性缓存

### Refactoring

- *(bmson)* [**breaking**] merge the model and processor crates into bmsrs-bmson (migration: the bmsrs-bmson-model and bmsrs-bmson-processor crates
are gone from the registry surface; import from bmsrs-bmson (the
facade path bmsrs::raw::bmson::model is unchanged).)
- *(bmson)* [**breaking**] privatize the v0/v1 legacy schemas (migration: bmsrs_bmson_model::v0 and ::v1 are no longer public;
legacy documents are read through Bmson::from_json, which upgrades to
the root schema.)
- *(source)* [**breaking**] move the text layer to common and rename it bmsrs-source (migration: `bmsrs-bms-source` is now `bmsrs-source` at
`common/source`. Replace `bmsrs_bms_source` with `bmsrs_source` and)
- *(source)* [**breaking**] drop incremental parsing and document editing (migration: IncrementalParser is removed; parse with SourceFile::parse. Analysis::update is removed; rebuild with Analysis::from_text. Document editing methods, EditError, DocumentOptions, SourceEncoding::encode, and UnmappableCharacter are removed; Document is read-only and from_bytes_with takes Option<SourceEncoding>.)
- *(chart)* [**breaking**] own chart-level judge and total facts in ChartInfo
- *(chart)* [**breaking**] reuse AssetPathError for unsafe paths
- *(api)* [**breaking**] normalize facade diagnostics and chart boundaries (migration: curated parse/process return pipeline::Diagnostic; typed diagnostics and process warnings stay in raw; bmsrs::diagnostics is removed; ChartDataOverlays and the seven hint setters are replaced by ChartHints and ChartData::with_hints; Chart::new rejects non-finite metadata, non-finite JudgeRank events, and unsafe resource paths.)
- *(facade)* [**breaking**] collect parse diagnostics in the outcome (migration: bms::parse* take SyntaxOptions, ParseError no longer has a Diagnostic variant, and ErrorStrategy is no longer re-exported from the curated bms module.)
- *(chart)* [**breaking**] tighten damage and error invariants (migration: Damage::new returns Option<Self>, ChartDataError is now ChartError, and ProcessError is non-exhaustive.)
- *(pipeline)* [**breaking**] rename Outcome warnings to diagnostics (migration: Outcome::warnings is now Outcome::diagnostics, and Outcome::map_warnings is now Outcome::map_diagnostics.)
- *(processor,writer,facade)* [**breaking**] name results and namespace types after their module (migration: BmsonProcessed, BmsonProcessWarning, and BmsonParseError lose their Bmson prefix; BmsProcessor and BmsonProcessor are Processor, BmsWriter is Writer, BmsLayout and BmsonLayout are Layout; prelude no longer exports the bmson Processed, ProcessWarning, ParseError, or Layout.)
- *(bmson-model)* [**breaking**] validate init_bpm on every schema conversion (migration: From<v1::Bmson> for Bmson and From<Bmson> for v1::Bmson are now TryFrom with UpgradeError; v0::TryFromV0Error is replaced by UpgradeError and BmsonError::V0Conversion by BmsonError::Upgrade.)
- *(facade)* [**breaking**] collapse the parse entry points behind Input (migration: `bms::parse_bytes`, `parse_bytes_with`, and
`parse_file` are removed; build an `Input` (`Input::text(text, format)`,)
- *(processor)* [**breaking**] take layouts by value through process_with (migration: `BmsProcessor::process::<L>(bms)` becomes
`process_with(bms, L)`; `BmsonProcessor::process::<L>(bmson)` becomes
`process_with(bmson, L)`; `process_nkeys(bmson, keys)` becomes
`process_with(bmson, GenericLayout::new(keys)?)`;)
- *(bmson-processor)* derive the standard traits on BmsonProcessor
- *(pipeline)* [**breaking**] split Diagnostic::new into required fields plus setters (migration: `Diagnostic::new` now takes `(severity, message)`; chain
`with_span(span)` and `with_code(code)` for the optional fields.)
- *(chart)* [**breaking**] put resolution second in TimingTrack::new (migration: `TimingTrack::new` now takes `(init_bpm, resolution,
bpm_changes, stops)`; move the resolution argument from fourth to second.)
- *(bmson-model)* [**breaking**] keep serde attribute helpers crate-private (migration: the six serde helper functions are no longer public
in bmsrs-bmson-model; v0/v1/v2 data types and the facade parse entry
points are unaffected.)
- [**breaking**] remove duplicated sidecar views (migration: BmsKaleid.options and BmsonKaleid.speed_events are removed.)
- [**breaking**] tighten the bmson KaleidBeat sidecar (migration: BmsonKaleid.filters is BTreeMap<AudioIndex, SoundFilter>; BmsonProcessed no longer dereferences to Chart.)
- refactor!(facade): name the default branch selector and polish prelude
- refactor!(processor): return warnings as Outcome and drop facade wrappers
- refactor!(facade): unify diagnostics on pipeline::Diagnostic
- *(bms)* [**breaking**] split Bms model into bmsrs-bms-model
- *(chart)* [**breaking**] make ChartData and Chart invariant-preserving
- *(bmson)* [**breaking**] make bmson model owned
- *(bmson)* [**breaking**] rename bmson-def to bmson-model
- *(chart)* [**breaking**] make the event stream the single timing source
- *(workspace)* [**breaking**] 统一 crate 命名空间为 bmsrs-*
- *(bmson-processor)* 收敛为 Processed 结果类型
- *(bmson/def)* 提取 LN 类型回填 helper
- *(processor)* bmson BGA 三层收集收敛为层数组单循环
- *(chart)* [**breaking**] 删除 ChartData.resolution 冗余字段
- *(bmson)* [**breaking**] 将 bmson-de-chumsky 合并为 bmson-def 的示例，不再作为独立 crate 导出
- *(de-chumsky)* 抽取 deser_err 和 join_errors 辅助函数消除重复
- 消费点迁移至新 TimingTrack API，TimingCache 标记弃用
- *(core)* Rust 化改进——提取 build_sorted_events, 元组排序, HashMap/HashSet, 直解构, .ok().ok_or()→map_err, if+unwrap_or→match, for→find_map
- *(processor)* 两个 processor 统一通过 ChartData::sort_events() 排序事件
- *(chart,processor)* BPM 校验集中化到 TimingTrack::validate
- *(bmson-processor)* [**breaking**] 引入 BmsonConverter struct，消除自由函数 &mut 参数
- *(tokenizer)* [**breaking**] 封装 ChannelIndex/BmsMessage 字段，ChartData 增加 sort_events (migration: ChannelIndex 内部字段不再 pub（移除 Deref，改为显式
方法）；BmsMessage.track/channel 不再是 pub 字段。)
- *(bmson-def,de-chumsky)* [**breaking**] 公开自由函数挂到类型 (migration: detect_version() 移除，改为 DetectedVersion::detect()；
from_str() 移除，改为 BmsonParser::parse()。)
- *(bmsrs-chart)* [**breaking**] tick 从 Event 各变体提取到外层 Event { tick, kind: EventKind }
- *(bmson-processor)* BmsonNoteExt ln_* 字段改用 typed enum 而非 String
- *(bmson-processor)* 移除 slice_channel 冗余排序
- *(bmson-processor)* slice_channel 改用 TimingCache 加速切片
- *(chart)* 新增 Event::sort_key 收敛同脉冲排序约定
- *(chart)* 事件排序显式使用 (tick, priority) 元组
- *(chart)* [**breaking**] NoteKind::Mine f64 → Damage newtype，开启 Eq 派生
- *(chart)* [**breaking**] restructure Chart into SongInfo + ChartInfo + ChartData
- *(chart)* [**breaking**] unified Event<T, C> enum with format-extension traits
- *(chart)* [**breaking**] rename NoteSide::ONE/TWO to P1/P2
- *(chart)* [**breaking**] replace PlayerSide enum with NoteSide newtype (migration: PlayerSide is removed; use NoteSide. The Player1/Player2
variants are gone; use NoteSide::ONE / NoteSide::TWO, or NoteSide::new for
arbitrary indices. BmsChannel::player_side is renamed to note_side.)
- elevate warn-by-default clippy groups to deny and add restriction lints
- enable additional clippy restriction/nursery lints
- [**breaking**] move layout mapping to processor crates, rename Bme to Beat on BMSON side (migration: Layout types/traits removed from bmsrs-chart.
Import from bms_processor::layout / bmson_processor::layout instead.)
- [**breaking**] replace hardcoded mode layouts with unified mode-family mapping and semantic note model (migration: Chart::lane_count removed; Beat5k/Beat7k/Beat10k/Beat14k/
Popn5k/Popn9k/GenericLayout and Layout trait removed; BmsMapping/BmsonMapping
renamed to BmsLayout/BmsonLayout with new method signatures returning
NoteData; DefaultNoteData renamed to NoteData; NoteData trait renamed to
NoteDataLike; Player::notes_in_lane takes (PlayerSide, Lane, …) instead of
u16; processor process() returns Chart<NoteData> instead of Chart<L::NoteData>.)
- adopt stricter lint config from bms-rs
- *(chart,player,bms-processor,bmson-processor)* [**breaking**] use Duration instead of f64 for time domain API
- remove decorative divider comments, add bmson version detection
- *(bmson-def)* migrate key string/path fields to borrowed references
- *(bmson-def)* migrate path fields to PathBuf, add Eq/Copy, improve error handling
- trim obvious content from AGENTS.md files
- *(bmson-def)* move V0LnType to common.rs, rename to LnMode
- *(bmson-def)* [**breaking**] replace X enum with raw u64 for NoteEvent.x

### Testing

- 测试函数名补齐期望后缀
- *(bmson-def)* 版本检测边缘用例
- *(bmson-processor)* 地雷通道伤害值测试
- *(processor)* BMSON 反向滚动事件和 key_channels 不可见音符测试
- *(bmson-processor)* 添加 BMSON 处理器集成测试
- *(bmson-de-chumsky)* 添加解析器与 JSON 解析集成测试
- *(bmson-def)* 添加版本检测、serde 往返与 v0/v1 转换测试
- move public-API unit tests to integration test directories
