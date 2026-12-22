# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]
## [0.0.7](https://github.com/brightmeows/bmsrs/compare/bmsrs-bms-processor-v0.0.6...bmsrs-bms-processor-v0.0.7) - 2026-12-22

### Bug Fixes

- *(model)* tighten the dialect-fallback write path after review

### Other

- *(prek)* 本地提交门槛从 pre-commit 迁至 prek

### Refactoring

- *(api)* [**breaking**] remove the KaleidBeat dialect support (migration: BmsKaleid, KaleidObject, KaleidObjectKind, BmsonKaleid,
ConditionalBlock, ConditionalBranch, BmsCondition*, BmsHeaderKaleid,
BmsHeaderConditional, BmsHeader::Kaleid/Conditional, BmsChannel::Extension,
ExtensionChannel, SynthParams, WavSource, Bms.format, Bms.conditional,)
## [0.0.6](https://github.com/brightmeows/bmsrs/compare/bmsrs-bms-processor-v0.0.5...bmsrs-bms-processor-v0.0.6) - 2026-12-11

### Bug Fixes

- *(model)* [**breaking**] keep header write order and give #STP one store (migration: canonical BMS output keeps each header domain in
stored source order instead of sorted order; writers relying on the
sorted intermediate form from this branch should re-derive it.)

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
- *(bms-processor)* [**breaking**] drop the gameplay and audio projection sidecars (migration: Processed loses its gameplay and audio fields, and the
BmsGameplay and BmsAudio types are removed; read bms.gameplay and bms.audio
instead.)
## [0.0.4](https://github.com/brightmeows/bmsrs/compare/bmsrs-bms-processor-v0.0.3...bmsrs-bms-processor-v0.0.4) - 2026-11-30

### Bug Fixes

- *(player)* [**breaking**] hold the first SPEED keyframe before it starts (migration: `Player::spacing_at_time` returns the first keyframe's
rate before that keyframe instead of interpolating from 1.0. Charts
whose first `#SPEED`/`SP` keyframe is not at time zero render their
lead-in at that rate.)
- *(processor)* leave chart_name empty for BMS charts
- *(processor)* warn on out-of-range VOLWAV instead of saturating silently

### Documentation

- *(readme)* cite the KaleidBeat manual for the .bmc extension
- *(player)* keep gauge and TOTAL policy in the consumer
- *(chart)* align judge and total ownership notes
- update diagnostic and chart boundary contracts
- correct stale passages found in the full read
- apply the three CodeRabbit findings on the prune
- prune AGENTS.md and co-locate the boundary registers
- refresh the release version and record the visibility rules

### Features

- *(facade)* [**breaking**] accept Input on the BMSON entry points (migration: bmson::ParseError::Utf8 is replaced by Decode(TextDecodeError) and the enum is non_exhaustive with a new Format variant; SourceFormat::from_path now maps .json to Bmson.)

### Refactoring

- *(source)* [**breaking**] move the text layer to common and rename it bmsrs-source (migration: `bmsrs-bms-source` is now `bmsrs-source` at
`common/source`. Replace `bmsrs_bms_source` with `bmsrs_source` and)
- *(bms-processor)* [**breaking**] remove the asset probe from process (migration: `AssetLookup`, `Processor::process_with_assets`, the
facade `bms::process_with_assets`, and `ProcessWarningKind::MissingAssetFile`
are removed. Check declared paths against the file system in the consumer.)
- *(source)* [**breaking**] drop incremental parsing and document editing (migration: IncrementalParser is removed; parse with SourceFile::parse. Analysis::update is removed; rebuild with Analysis::from_text. Document editing methods, EditError, DocumentOptions, SourceEncoding::encode, and UnmappableCharacter are removed; Document is read-only and from_bytes_with takes Option<SourceEncoding>.)
- *(chart)* [**breaking**] own chart-level judge and total facts in ChartInfo
- *(chart)* [**breaking**] reuse AssetPathError for unsafe paths
- *(api)* [**breaking**] normalize facade diagnostics and chart boundaries (migration: curated parse/process return pipeline::Diagnostic; typed diagnostics and process warnings stay in raw; bmsrs::diagnostics is removed; ChartDataOverlays and the seven hint setters are replaced by ChartHints and ChartData::with_hints; Chart::new rejects non-finite metadata, non-finite JudgeRank events, and unsafe resource paths.)
- *(facade)* [**breaking**] collect parse diagnostics in the outcome (migration: bms::parse* take SyntaxOptions, ParseError no longer has a Diagnostic variant, and ErrorStrategy is no longer re-exported from the curated bms module.)
- *(chart)* [**breaking**] tighten damage and error invariants (migration: Damage::new returns Option<Self>, ChartDataError is now ChartError, and ProcessError is non-exhaustive.)
- *(model)* [**breaking**] require a non-zero position denominator (migration: Position::new takes NonZeroU32 for denom.)
- *(pipeline)* [**breaking**] rename Outcome warnings to diagnostics (migration: Outcome::warnings is now Outcome::diagnostics, and Outcome::map_warnings is now Outcome::map_diagnostics.)
- *(values)* [**breaking**] rename LnType to LnNotation to free the name (migration: LnType is renamed LnNotation and its Type1 and Type2 variants are Rdm and Mgq; BmsHeaderGameplay::LnType now carries an LnNotation.)
- *(processor,writer,facade)* [**breaking**] name results and namespace types after their module (migration: BmsonProcessed, BmsonProcessWarning, and BmsonParseError lose their Bmson prefix; BmsProcessor and BmsonProcessor are Processor, BmsWriter is Writer, BmsLayout and BmsonLayout are Layout; prelude no longer exports the bmson Processed, ProcessWarning, ParseError, or Layout.)
- *(processor)* [**breaking**] carry the source key in missing-definition warnings (migration: ProcessWarningKind::Missing*Definition key fields are typed indices instead of u16; read the spelling through key.as_str().)
- *(model)* [**breaking**] drop the Owned parameter duplicates (migration: OwnedExWavParams, OwnedExBmpParams, and OwnedSwBgaParams are removed; read ExWavParams, ExBmpParams, and SwBgaParams from bmsrs-bms-values instead.)
- *(facade)* [**breaking**] collapse the parse entry points behind Input (migration: `bms::parse_bytes`, `parse_bytes_with`, and
`parse_file` are removed; build an `Input` (`Input::text(text, format)`,)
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
- *(bms-processor)* [**breaking**] stop exporting the internal LnMarker (migration: `bmsrs_bms_processor::LnMarker` is no longer public; it
was an internal pairing input with no public use.)
- *(bms-processor)* derive the standard traits on BmsProcessor
- *(chart)* [**breaking**] remove the with_* setters that duplicate public fields (migration: construct `VideoAsset` through `VideoAsset::new` plus
field assignment (or a struct literal) instead of `with_fps`,
`with_colors`, and `with_delay_frames`; replace `Note::with_ext(x)` with
`Note { ext: x, ..note }`.)
- *(pipeline)* [**breaking**] split Diagnostic::new into required fields plus setters (migration: `Diagnostic::new` now takes `(severity, message)`; chain
`with_span(span)` and `with_code(code)` for the optional fields.)
- *(chart)* [**breaking**] put resolution second in TimingTrack::new (migration: `TimingTrack::new` now takes `(init_bpm, resolution,
bpm_changes, stops)`; move the resolution argument from fourth to second.)
## [0.0.3](https://github.com/brightmeows/bmsrs/compare/bmsrs-bms-processor-v0.0.2...bmsrs-bms-processor-v0.0.3) - 2026-11-22

### Bug Fixes

- *(source,analysis)* wide-encoding terminators and marker indexing
- *(processor)* assign dense BGA resource ids by insertion position
- *(release)* make internal dev-dependencies path-only

### Documentation

- record format provenance and tighten the sidecar API
- consolidate AGENTS.md toward single sources of truth
- *(readme)* flip install instructions to the released 0.0.2

### Features

- [**breaking**] add BMD synthesis and source-format detection (migration: Bms gains format; Audio gains wav_sources; BmsKaleid gains synth; ParseOptions gains format.)
- [**breaking**] preserve KaleidBeat conditional blocks (migration: Bms gains conditional blocks; BmsKaleid gains conditional; BmsHeader gains Conditional.)
- [**breaking**] add the KaleidBeat declaration and object sidecar (migration: BmsChannel gains Extension; Processed gains kaleid; Gameplay.option and BmsGameplay.option become Vec<OptionWords>.)
- [**breaking**] keep bmson total percent and add caller-probed asset checks (migration: ChartInfo gains a field, so struct literals need
total_percent; ChartInfo is non-exhaustive by convention (Default exists).)
- feat!(processor): support CNOBJ/HCNOBJ/HLNOBJ typed LN markers
- feat!(chart): add frame-sequence BGA resources
- *(processor)* add chart-quality heuristic warnings

### Refactoring

- [**breaking**] remove duplicated sidecar views (migration: BmsKaleid.options and BmsonKaleid.speed_events are removed.)
- [**breaking**] tighten BMS KaleidBeat sidecar shapes (migration: KaleidObject no longer has measure; BmsKaleid.synth is a BTreeMap.)
- [**breaking**] unify WAV sources behind WavSource (migration: Audio.wav_files is removed; Audio.wav_sources now stores WavSource values.)

### Testing

- *(processor)* pin dense BGA resource ids after skipped crops
- *(processor)* add long-note conflict reference tests from jbms-parser
## [0.0.2](https://github.com/brightmeows/bmsrs/compare/bmsrs-bms-processor-v0.0.1...bmsrs-bms-processor-v0.0.2) - 2026-11-10

### Bug Fixes

- *(processor)* drop the facade dev-dependency from warning tests

### Documentation

- *(readme)* flip install instructions to the released 0.0.1

### Refactoring

- *(processor)* split BmsConverter conversion steps by domain
- *(bms-model)* [**breaking**] stop re-exporting the values crate wholesale (migration: import values types from bmsrs-bms-values (or bmsrs::raw::values) instead of bmsrs-bms-model.)
## [0.0.1](https://github.com/brightmeows/bmsrs/releases/tag/bmsrs-bms-processor-v0.0.1) - 2026-11-07

### Bug Fixes

- *(bms-processor)* drop mines on unterminated long-note starts
- *(bms-processor)* [**breaking**] keep LNOBJ end markers silent (migration: LNOBJ end markers no longer produce BGM events.)
- *(bms-processor)* accumulate same-position STP entries
- *(bms)* [**breaking**] make Base16 index decoding base-aware
- *(bms-processor)* pair #LNOBJ long notes on visible channels only ([#48](https://github.com/brightmeows/bmsrs/pull/48))
- *(bms-processor)* resolve #BGA source BMP by hexadecimal value ([#46](https://github.com/brightmeows/bmsrs/pull/46))
- *(bms-processor)* resolve #BGA source BMP by hexadecimal value
- *(processor)* [**breaking**] BPM 无效值统一过滤并产生警告
- *(processor)* 消除 BMS 侧事件向量的重复排序
- *(processor)* BPM 去重移到按 tick 排序之后
- 最终审查修复——benchmark 去重、PMS 检测方法化、TimingCache 排序优化、warning 字段清理
- *(processor)* T1 review——更新测试名和 PairedLn 文档
- *(bms-processor)* 将 pair_lntype 分组改回 BTreeMap 消除测试非确定性
- *(bms)* [**breaking**] 修复索引归一化缺口并接通被丢弃的 BGA/视频数据 (migration: ChartInfo/BgaResource 新增公开字段，Bms 新增 detected_base，)
- *(chart)* 统一负 BPM 校验为非零有限值
- *(processor)* position_to_tick 改用 u128 四舍五入
- *(bmson-processor)* process_default 对异常 keys 报错，保留 DJ.NEXT judge/life deltas
- *(bms-processor)* 修复 LNOBJ 下 ch51-69 静默丢失与 BGA resource_id 不一致
- *(bms-processor,def,tokenizer,facade)* 代码审查问题修复
- *(bmson-def)* v1 BmsonInfo 缺失 ln_type，v0 ln_type 未传递到 ln_type_hint
- *(processor)* build_bar_events 适配变拍号（#xxx02）小节线位置
- *(test)* 更新 Extended BPM 与 speed interpolation 测试断言
- *(bms-parser)* Extended BPM 通道 08 中 "00" 应作为休止跳过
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

### Documentation

- *(readme)* bump pre-release wording to 0.0.1 and simplify the quick start
- *(agents)* record engine-divergence notes for timing semantics
- sync AGENTS.md files with the event-sync changes
- *(bms-processor)* note #STP millisecond-to-tick quantization
- *(bms-processor)* correct negative stop clamp comments
- *(processor)* sync Processed field docs with Outcome change
- *(config)* translate crate descriptions and dependency comments
- *(readme)* translate README to English and add a Chinese guide
- *(bms-processor)* translate comments and docs to English
- *(readme)* 新增根 README
- 更新三处过期架构说明
- *(processor)* JudgeOverride.rank 标注语义未闭合
- *(agents)* 固化三层职责判据与 Bms 保真原则
- *(parser,processor)* 同步 non_event_data 归一化契约变更到 AGENTS.md 和 API 文档
- *(agents)* 记录归一化契约、延迟字段与 IR 限制
- *(agents)* 修正 AGENTS.md 与源码不一致之处
- 添加目录级 AGENTS.md 并精简子 crate
- 同步 AGENTS.md 反映近期 API 变更和新增 hook
- *(bms-processor)* 同步 collect_* 归属 BmsConverter 的现状
- *(processor)* 将文档注释与实现注释中文化
- 全面重写 AGENTS.md 为结构化中文内容
- align AGENTS.md with actual code
- add AGENTS.md for new crates and update root crate table

### Features

- *(bms-processor)* [**breaking**] play long-note-covered notes as BGM (migration: notes covered by a long note now surface as BGM
events instead of being dropped.)
- *(bms-processor)* [**breaking**] resolve same-position note conflicts, later wins (migration: duplicate same-position notes no longer produce one
event each; the later definition wins and new warnings are emitted.)
- *(chart)* [**breaking**] represent unspecified long-note type hint as None (migration: `ChartData::ln_type_hint()` returns
`Option<LnTypeHint>`; `with_ln_type_hint` takes `Option<LnTypeHint>`;)
- *(chart)* infer BGA resource kind from the file extension
- *(chart)* [**breaking**] carry stop durations as precise time (migration: EventKind::Stop, StopEvent, and Event::stop change the
duration field from u64 ticks to Duration.)
- *(bms-processor)* [**breaking**] carry RANK, TOTAL, and VOLWAV in ChartInfo (migration: BmsGameplay loses rank, def_ex_rank, total, and
vol_wav; ChartInfo gains judge_rank, total, and volwav_percent.)
- *(bms-processor)* [**breaking**] resolve judgment rank from EXRANK table (migration: BmsCustomEvent::JudgeOverride is removed; channel A0
produces EventKind::JudgeRank { percent: f64 } instead.)
- *(bms-processor)* [**breaking**] model SWBGA definitions and fix A5 key lookup (migration: BmsCustomEvent::BgaKeyBound changes from
{ resource_id: BgaResourceId } to { swbga_id: SwBgaResourceId };
ChartInfo gains swbga_resources.)
- *(bms-processor)* [**breaking**] carry TEXT bodies in events and add miss_text (migration: BmsCustomEvent::TextDisplay changes from
{ text_index: u32 } to { text: Arc<str> }; ChartInfo gains miss_text.)
- *(bms-processor)* [**breaking**] clear BGA layer on undefined BMP references (migration: EventKind::Bga.resource_id changes from
BgaResourceId to Option<BgaResourceId>.)
- *(facade)* 增加字节入口与统一诊断出口
- *(bmson)* [**breaking**] 收口元数据、切片时间与资源路径
- *(bms-processor)* [**breaking**] 保留 BMS 音频与游玩参数
- *(chart)* [**breaking**] 引入分层音符与释放音角色
- *(processor)* [**breaking**] 警告体系补 thiserror 与位置上下文，值损坏纳入可观测面 (migration: ProcessWarning/BmsonProcessWarning 多个变体字段
变更；新增 UnparsableValue 变体；有效谱面输出不变，坏值谱面新增
警告信号)
- *(bms)* 支持扩展音符通道（1A-1Z 等）
- *(processor)* PMS 变体自动检测（Standard / BME-type）
- *(processor)* 新增 process_with_warnings 结构化 warning 收集
- *(processor)* LN 区间内 visible note 移除（配对 + unpaired start）
- *(chart)* TimingTrack 初始 BPM 校验
- *(chart)* 添加 Event 便利构造器（bar/bgm/bpm/stop/scroll/speed）
- *(bms-processor)* 实现 BmsCustomEvent，保留丢弃的引擎特定通道
- *(processor)* BANNER/BACKBMP/STAGEFILE/PREVIEW 映射至 ChartInfo
- *(player)* 添加滚动位置累积与 SPEED 间距插值
- 支持负 BPM（逆走）与负 STOP 钳位
- upgrade MSRV to 1.88, add itertools/serde_with/insta/proptest, apply across codebase
- *(bms-processor)* implement LNTYPE 2 (MGQ) and fix RDM 00 filtering
- *(bms-processor)* implement BMS to Chart conversion processor
- add workspace metadata, lints, clippy and deny configs
- add workspace structure with empty lib crates

### Other

- Merge pull request #64 from brightmeows/refactor/processor-outcome
- Merge pull request #63 from brightmeows/refactor/entry-unification
- Merge remote-tracking branch 'origin/main' into HEAD
- Merge remote-tracking branch 'origin/main' into HEAD
- Merge remote-tracking branch 'origin/main' into HEAD
- Merge remote-tracking branch 'origin/main' into HEAD
- Merge origin/main into fix/lnobj-case
- *(lints)* 清偿 clippy 1.99 pedantic 债务
- set MSRV 1.85, reorganize clippy lints by category, add expect_used lint
- add package metadata for crates.io publishing

### Performance

- 稠密消息优化——流式 NonZeroChunks 迭代器 + 相邻同值 BPM 去重
- *(chart)* [**breaking**] AudioAsset.path 改用 Arc<Path> 共享所有权
- *(chart)* TimingTrack.build_events() 惰性缓存

### Refactoring

- refactor!(facade): unify entry points on the parse family and Outcome
- *(chart)* [**breaking**] make ChartData and Chart invariant-preserving
- *(chart)* [**breaking**] make the event stream the single timing source
- *(workspace)* [**breaking**] 统一 crate 命名空间为 bmsrs-*
- *(bms-processor)* 重命名 ChannelPos 避免与通道枚举冲突
- *(bms-parser)* [**breaking**] 移除对 bmsrs-chart 的反向依赖
- *(bms-processor)* 收敛为 Processed 结果类型
- *(bmsrs)* [**breaking**] 删除旧解析兼容层
- *(parser)* 类型化单行语法迁入 bms-parser
- *(chart)* [**breaking**] 删除 ChartData.resolution 冗余字段
- [**breaking**] Bms::from_text 移至 bmsrs facade，parser 清掉跳层依赖 (migration: bms_parser::Bms::from_text 删除，改用)
- *(tokenizer)* [**breaking**] 移除整文件分词与编码处理
- *(tokenizer)* [**breaking**] 移除 C 泛型参数，字符串字段统一使用 String
- *(parser)* [**breaking**] Position 字段私有化，提供访问器，移除防御性检查 (migration: Position 字段不再 pub，改用 .measure()/.numer()/.denom()。)
- *(bms)* [**breaking**] NonEventData.values 从 Vec<String> 改为 Vec<BmsIndex> (migration: NonEventData.values 类型 Vec<String> → Vec<BmsIndex>)
- *(parser)* [**breaking**] 移除 Bms.detected_base 字段 (migration: Bms.detected_base 字段移除)
- *(bms)* [**breaking**] MineEvent 改存 raw_value: Option<u16>，伤害计算移至 processor (migration: MineEvent 字段 damage → raw_value，类型 f64 → Option<u16>)
- 消费点迁移至新 TimingTrack API，TimingCache 标记弃用
- *(core)* Rust 化改进——提取 build_sorted_events, 元组排序, HashMap/HashSet, 直解构, .ok().ok_or()→map_err, if+unwrap_or→match, for→find_map
- *(processor)* 两个 processor 统一通过 ChartData::sort_events() 排序事件
- *(chart,processor)* 引入 BpmLookup 结构体消除 bpm_at_tick 自由函数
- *(parser)* [**breaking**] 在 parser 层归一化 non_event_data 索引值，消除 processor 的重复归一化
- *(player)* [**breaking**] Player::new 返回 Result，消除 panic 路径 (migration: 所有 Player::new 调用方需处理 Result。)
- *(chart,processor)* BPM 校验集中化到 TimingTrack::validate
- *(parser,processor)* 将 non_event_data 改为类型安全 NonEventData 结构体
- *(bms-processor)* bga_resources 构建内化到 build_metadata
- *(bms-processor)* stops 循环内化到 BmsConverter::collect_stop_events
- *(bms-processor)* [**breaking**] BmsConverter 内化 events 缓冲区（方案B）
- *(chart)* [**breaking**] 封装 TimingTrack 的 pub 字段以保护缓存不变量 (migration: TimingTrack 的 init_bpm/bpm_changes/stops 不再是 pub
字段；改为 init_bpm() -> f64 / bpm_changes() -> &[BpmChange] /
stops() -> &[StopEvent]。)
- *(bmsrs-chart)* [**breaking**] tick 从 Event 各变体提取到外层 Event { tick, kind: EventKind }
- *(bms-processor)* 引入 BmsConverter 收拢转换步骤归属
- *(chart)* 新增 Event::sort_key 收敛同脉冲排序约定
- *(bms-processor)* 用 partition_point 替换线性 BPM 查找
- *(bms-processor)* 引入 BmsEvent 别名消除重复类型签名
- *(chart)* 事件排序显式使用 (tick, priority) 元组
- *(chart)* [**breaking**] NoteKind::Mine f64 → Damage newtype，开启 Eq 派生
- *(processor)* find_max_measure 用宏减少重复迭代
- *(chart)* [**breaking**] restructure Chart into SongInfo + ChartInfo + ChartData
- *(chart)* [**breaking**] unified Event<T, C> enum with format-extension traits
- *(chart)* [**breaking**] rename NoteSide::ONE/TWO to P1/P2
- *(chart)* [**breaking**] replace PlayerSide enum with NoteSide newtype (migration: PlayerSide is removed; use NoteSide. The Player1/Player2
variants are gone; use NoteSide::ONE / NoteSide::TWO, or NoteSide::new for
arbitrary indices. BmsChannel::player_side is renamed to note_side.)
- *(bms-processor)* [**breaking**] eliminate panic via type-driven BmsChannel.player (migration: `BmsChannel::player()` is removed. Use `player_side()`.)
- *(bms-tokenizer)* [**breaking**] replace BmsIndex generic+tag with newtype+Deref pattern
- enable eight additional clippy lints
- elevate warn-by-default clippy groups to deny and add restriction lints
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
- *(chart,player,bms-processor,bmson-processor)* [**breaking**] use Duration instead of f64 for time domain API

### Testing

- *(bms-processor)* expect colon-separated headers in bmspec cases
- 测试函数名补齐期望后缀
- *(bms-processor)* LNTYPE2 (MGQ) 长音配对集成测试
- *(bms-processor)* STOP 与 BPM 同 tick 时序测试（A11）
- 合并重复测试文件，清理 bmspec 英文草稿注释
- 统一 bmspec 测试编号与注释格式
- *(bms-processor)* 添加 BMSpec 端到端兼容性测试
- move public-API unit tests to integration test directories
