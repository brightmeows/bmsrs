# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]
## [0.0.7](https://github.com/brightmeows/bmsrs/compare/bmsrs-bms-parser-v0.0.6...bmsrs-bms-parser-v0.0.7) - 2026-12-22

### Bug Fixes

- *(model)* tighten the dialect-fallback write path after review

### Other

- *(prek)* 本地提交门槛从 pre-commit 迁至 prek

### Refactoring

- *(api)* [**breaking**] remove the KaleidBeat dialect support (migration: BmsKaleid, KaleidObject, KaleidObjectKind, BmsonKaleid,
ConditionalBlock, ConditionalBranch, BmsCondition*, BmsHeaderKaleid,
BmsHeaderConditional, BmsHeader::Kaleid/Conditional, BmsChannel::Extension,
ExtensionChannel, SynthParams, WavSource, Bms.format, Bms.conditional,)
## [0.0.6](https://github.com/brightmeows/bmsrs/compare/bmsrs-bms-parser-v0.0.5...bmsrs-bms-parser-v0.0.6) - 2026-12-11

### Bug Fixes

- *(values)* [**breaking**] keep the header prefix on fallback commands (migration: BmsHeaderFallback gains a prefix field, and the first
element of Bms.fallback_headers now carries the # or % prefix.)

### Documentation

- sync the crate matrix and layer rules with the slim-down workspace

### Refactoring

- *(model)* [**breaking**] store header commands as per-domain enum lists (migration: Bms domain fields become Vec<enum> lists; consumers
switch field reads to the view accessors (bms.gameplay().total()),
normalize-pending apply() and the writer's reconstruction are gone,
BmsKaleid.declarations carries Vec<BmsHeaderKaleid>, and canonical
output preserves repeated headers and sorts domains by formatted
command.)
- *(parser)* [**breaking**] unify the raw diagnostic on the syntax shape (migration: bmsrs_bms_parser::Diagnostic is now a re-export of)
## [0.0.4](https://github.com/brightmeows/bmsrs/compare/bmsrs-bms-parser-v0.0.3...bmsrs-bms-parser-v0.0.4) - 2026-11-30

### Bug Fixes

- *(facade)* honor FailFast on the replay entry point

### Documentation

- *(readme)* cite the KaleidBeat manual for the .bmc extension
- *(player)* keep gauge and TOTAL policy in the consumer
- update diagnostic and chart boundary contracts
- record the naming rules, the parser entry table, and two deferred rows
- prune AGENTS.md and co-locate the boundary registers
- refresh the release version and record the visibility rules

### Features

- *(facade)* [**breaking**] accept Input on the BMSON entry points (migration: bmson::ParseError::Utf8 is replaced by Decode(TextDecodeError) and the enum is non_exhaustive with a new Format variant; SourceFormat::from_path now maps .json to Bmson.)

### Refactoring

- *(source)* [**breaking**] move the text layer to common and rename it bmsrs-source (migration: `bmsrs-bms-source` is now `bmsrs-source` at
`common/source`. Replace `bmsrs_bms_source` with `bmsrs_source` and)
- *(source)* [**breaking**] drop incremental parsing and document editing (migration: IncrementalParser is removed; parse with SourceFile::parse. Analysis::update is removed; rebuild with Analysis::from_text. Document editing methods, EditError, DocumentOptions, SourceEncoding::encode, and UnmappableCharacter are removed; Document is read-only and from_bytes_with takes Option<SourceEncoding>.)
- *(api)* [**breaking**] normalize facade diagnostics and chart boundaries (migration: curated parse/process return pipeline::Diagnostic; typed diagnostics and process warnings stay in raw; bmsrs::diagnostics is removed; ChartDataOverlays and the seven hint setters are replaced by ChartHints and ChartData::with_hints; Chart::new rejects non-finite metadata, non-finite JudgeRank events, and unsafe resource paths.)
- *(facade)* [**breaking**] collect parse diagnostics in the outcome (migration: bms::parse* take SyntaxOptions, ParseError no longer has a Diagnostic variant, and ErrorStrategy is no longer re-exported from the curated bms module.)
- *(syntax)* [**breaking**] split syntax options from parse policy (migration: bmsrs_bms_syntax::ParseOptions is now SyntaxOptions; whole-document parser entry points take bmsrs_bms_parser::ParseOptions.)
- *(model)* [**breaking**] require a non-zero position denominator (migration: Position::new takes NonZeroU32 for denom.)
- *(values)* [**breaking**] rename LnType to LnNotation to free the name (migration: LnType is renamed LnNotation and its Type1 and Type2 variants are Rdm and Mgq; BmsHeaderGameplay::LnType now carries an LnNotation.)
- *(parser,analysis)* [**breaking**] name layer diagnostics after their module (migration: BmsDiagnostic and BmsDiagnosticKind are renamed Diagnostic and DiagnosticKind; AnalysisDiagnostic is renamed Diagnostic; prelude::Diagnostic is now the parser wrapper, import bmsrs::pipeline::Diagnostic explicitly for the shared vocabulary.)
- *(model)* [**breaking**] remove the unused implicit-subtitle parser (migration: Metadata::parse_implicit_subtitle is removed; split titles in the consumer if a player needs the behaviour.)
- *(model)* [**breaking**] drop the Owned parameter duplicates (migration: OwnedExWavParams, OwnedExBmpParams, and OwnedSwBgaParams are removed; read ExWavParams, ExBmpParams, and SwBgaParams from bmsrs-bms-values instead.)
- *(facade)* [**breaking**] collapse the parse entry points behind Input (migration: `bms::parse_bytes`, `parse_bytes_with`, and
`parse_file` are removed; build an `Input` (`Input::text(text, format)`,)
- *(parser)* [**breaking**] carry severity through the parse pipeline (migration: `BmsParseWarning` / `BmsParseWarningKind` are
`BmsDiagnostic` / `BmsDiagnosticKind` with a `severity` field and the
`Syntax` variant renamed `Cst`; `FailFast` fails only on error-severity
diagnostics. The facade's `FromTextError`, `FromTextWarning`, and
`ReplayParseError` are replaced by `ParseError { Diagnostic(BmsDiagnostic),
Branch(BranchMismatch), Io(io::Error) }`; every `bms::parse*` entry
returns `Result<Outcome<Bms, BmsDiagnostic>, ParseError>`.)
- *(parser)* [**breaking**] take ControlFlowRng in the parser and facade entry points (migration: `BmsParser::parse`, `parse_with`, `parse_document`, and
`parse_document_with` take `&mut R` (`R: ControlFlowRng`) instead of a
closure by value; pass `&mut |_| 1` or `&mut FirstBranch`. The facade's
`parse_with`, `parse_with_recording`, and `parse_bytes_with` follow
suit, `bms::parse_with_rng` is removed, and `ParseOptions::first_branch`
is replaced by `bmsrs_bms_syntax::FirstBranch` (re-exported as)
- *(syntax)* [**breaking**] replace the select_lines_* family with select_lines and replay_lines (migration: `SourceFile::select_lines(next)` becomes
`select_lines(&mut rng, ControlFlowCompat::Ideal)` (a closure still
works through the `ControlFlowRng` blanket impl);
`select_lines_with_compat` and `select_lines_with_rng` merge into
`select_lines`; `select_lines_with(selection)` is renamed
`replay_lines(selection)`.)
- *(pipeline)* [**breaking**] make DiagnosticCode the only diagnostic vocabulary (migration: `syntax::DiagnosticKind` is removed in favour of)
- [**breaking**] route error strategy through ParseOptions (migration: parse_with, parse_bytes_with, and
parse_with_recording lose the trailing ErrorStrategy parameter; set
ParseOptions.error_strategy instead. ErrorStrategy is re-exported
from the facade bms module as before.)
- *(pipeline)* relocate ErrorStrategy next to the shared vocabulary
- *(parser)* move tokenize_lines onto BmsParser
## [0.0.3](https://github.com/brightmeows/bmsrs/compare/bmsrs-bms-parser-v0.0.2...bmsrs-bms-parser-v0.0.3) - 2026-11-22

### Documentation

- record format provenance and tighten the sidecar API
- consolidate AGENTS.md toward single sources of truth
- move AGENTS-only details into rustdoc
- *(readme)* flip install instructions to the released 0.0.2

### Features

- [**breaking**] add BMD synthesis and source-format detection (migration: Bms gains format; Audio gains wav_sources; BmsKaleid gains synth; ParseOptions gains format.)
- [**breaking**] add the KaleidBeat declaration and object sidecar (migration: BmsChannel gains Extension; Processed gains kaleid; Gameplay.option and BmsGameplay.option become Vec<OptionWords>.)
- *(syntax)* standard control-flow RNGs and jbms compat mode
- *(syntax)* add JavaRandom and strict branch-selection replay

### Refactoring

- [**breaking**] unify WAV sources behind WavSource (migration: Audio.wav_files is removed; Audio.wav_sources now stores WavSource values.)
## [0.0.2](https://github.com/brightmeows/bmsrs/compare/bmsrs-bms-parser-v0.0.1...bmsrs-bms-parser-v0.0.2) - 2026-11-10

### Documentation

- *(readme)* flip install instructions to the released 0.0.1

### Refactoring

- *(bms-model)* [**breaking**] stop re-exporting the values crate wholesale (migration: import values types from bmsrs-bms-values (or bmsrs::raw::values) instead of bmsrs-bms-model.)
## [0.0.1](https://github.com/brightmeows/bmsrs/releases/tag/bmsrs-bms-parser-v0.0.1) - 2026-11-07

### Bug Fixes

- *(bms)* [**breaking**] make Base16 index decoding base-aware
- *(bms-parser)* restrict Base62 to the seven declared command families ([#47](https://github.com/brightmeows/bmsrs/pull/47))
- *(bms-parser)* restrict Base62 to the seven declared command families
- *(parser)* decode_mine_raw 地雷值始终用 base36（不受 #BASE 62 影响）
- *(bms)* [**breaking**] 修复索引归一化缺口并接通被丢弃的 BGA/视频数据 (migration: ChartInfo/BgaResource 新增公开字段，Bms 新增 detected_base，)
- *(tokenizer)* 行内 // 注释要求前置空白，避免 URL 被截断
- *(bms-parser)* 保留长音事件中的 "00" 条目
- *(bms-parser)* 非 BGM 通道过滤 "00" 值
- *(bms-parser)* finalize 清空 non_event_data 保证幂等
- *(bms-processor,def,tokenizer,facade)* 代码审查问题修复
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
- *(bms-parser)* correct BGA channel routing for 0A (Layer2) and 05 (Seek)
- *(bms-parser)* use lenient value splitting and fix multi-line event positions

### CI

- extend clippy to all-targets and fix test code lint errors

### Documentation

- *(readme)* bump pre-release wording to 0.0.1 and simplify the quick start
- *(readme)* translate README to English and add a Chinese guide
- *(bms-parser)* translate comments and docs to English
- *(readme)* 新增根 README
- *(agents)* 固化三层职责判据与 Bms 保真原则
- *(parser,processor)* 同步 non_event_data 归一化契约变更到 AGENTS.md 和 API 文档
- *(agents)* 记录归一化契约、延迟字段与 IR 限制
- 添加目录级 AGENTS.md 并精简子 crate
- *(tokenizer,parser)* 补充 #WAVCMD 完整规格文档
- *(parser)* 将文档注释与实现注释中文化
- 全面重写 AGENTS.md 为结构化中文内容
- *(parser)* document information-preservation philosophy (no implicit subtitle)
- *(bms-parser)* add design goals section to AGENTS.md

### Features

- *(facade)* 增加字节入口与统一诊断出口
- *(bmsrs)* 补回 bmsedit 所需的兼容 API
- *(syntax)* 新增 rowan CST 与从 CST 构建 Bms
- *(processor)* [**breaking**] 警告体系补 thiserror 与位置上下文，值损坏纳入可观测面 (migration: ProcessWarning/BmsonProcessWarning 多个变体字段
变更；新增 UnparsableValue 变体；有效谱面输出不变，坏值谱面新增
警告信号)
- *(bms)* 支持扩展音符通道（1A-1Z 等）
- *(tokenizer)* 结构化解析 #WAVCMD（WavCmdParams）
- *(bms-parser)* 隐式副标题分割（D5）
- *(tokenizer,parser)* 行内注释处理与 Bms::from_text 便捷方法
- *(bms-processor)* 实现 BmsCustomEvent，保留丢弃的引擎特定通道
- upgrade MSRV to 1.88, add itertools/serde_with/insta/proptest, apply across codebase
- *(bms-processor)* implement LNTYPE 2 (MGQ) and fix RDM 00 filtering
- *(bms-tokenizer)* add BmsChannel enum for channel classification at tokenizer level
- *(bms-tokenizer, bms-tokenizer-derive, bms-control-flow, bms-parser)* [**breaking**] add generic string container parameter C to all types
- *(bms-parser)* [**breaking**] restructure Bms with categorized sub-structs and full token storage
- add bms-control-flow and bms-parser crates, update facade
- add workspace metadata, lints, clippy and deny configs
- add workspace structure with empty lib crates

### Other

- Merge remote-tracking branch 'origin/main' into HEAD
- Merge remote-tracking branch 'origin/main' into HEAD
- Merge remote-tracking branch 'origin/main' into HEAD
- Merge remote-tracking branch 'origin/main' into HEAD
- Merge origin/main into fix/lnobj-case
- *(lints)* 清偿 clippy 1.99 pedantic 债务
- *(parser,bmson-def)* 引号反引号化 + depth u8→u32
- 修复公开工具函数的 clippy lint
- set MSRV 1.85, reorganize clippy lints by category, add expect_used lint
- add package metadata for crates.io publishing

### Performance

- 稠密消息优化——流式 NonZeroChunks 迭代器 + 相邻同值 BPM 去重

### Refactoring

- *(bms-parser)* [**breaking**] make Messages a finalized builder product
- *(chart)* [**breaking**] make ChartData and Chart invariant-preserving
- *(workspace)* [**breaking**] 统一 crate 命名空间为 bmsrs-*
- *(bms-parser)* [**breaking**] 移除对 bmsrs-chart 的反向依赖
- *(bms-parser)* finalize 整体重置
- *(bms-parser)* 用 ChannelContext 收敛通道索引解析
- *(bms-values)* 新增 BodyCells 统一切块
- *(bms-parser)* 公开 Messages::merge_bodies
- *(values)* 抽出 bms-values 单行语法层
- *(bmsrs)* [**breaking**] 删除旧解析兼容层
- *(parser)* 类型化单行语法迁入 bms-parser
- *(parser)* 管道件私有化，收窄公共 API 面
- [**breaking**] Bms::from_text 移至 bmsrs facade，parser 清掉跳层依赖 (migration: bms_parser::Bms::from_text 删除，改用)
- *(tokenizer)* [**breaking**] 移除整文件分词与编码处理
- *(tokenizer)* [**breaking**] 移除 C 泛型参数，字符串字段统一使用 String
- *(parser)* 移除 norm_as! 宏，直接内联 BmpIndex::from(id.normalize(base))
- *(parser)* [**breaking**] Position 字段私有化，提供访问器，移除防御性检查 (migration: Position 字段不再 pub，改用 .measure()/.numer()/.denom()。)
- *(tokenizer)* [**breaking**] base36_digit_value 提升为 pub，消除 parser 本地副本
- *(bms)* [**breaking**] NonEventData.values 从 Vec<String> 改为 Vec<BmsIndex> (migration: NonEventData.values 类型 Vec<String> → Vec<BmsIndex>)
- *(parser)* [**breaking**] Position::new 强制 denom > 0 不变式 (migration: Position::new 不再是 const fn，denom=0 panic)
- *(tokenizer)* [**breaking**] ExWavParams 结构化 flags+values → pan/volume/frequency (migration: ExWavParams 字段 flags/values 移除，改为 pan/volume/frequency；parser::ExWavParams 重命名为 OwnedExWavParams)
- *(tokenizer)* [**breaking**] WavCmdParams 枚举化 command_id，wav_index 改用 WavIndex (migration: WavCmdParams 去 <C> 泛型，字段 command_id→command、wav_index 类型变更)
- *(parser)* [**breaking**] 移除 Bms.detected_base 字段 (migration: Bms.detected_base 字段移除)
- *(bms)* [**breaking**] MineEvent 改存 raw_value: Option<u16>，伤害计算移至 processor (migration: MineEvent 字段 damage → raw_value，类型 f64 → Option<u16>)
- *(core)* Rust 化改进——提取 build_sorted_events, 元组排序, HashMap/HashSet, 直解构, .ok().ok_or()→map_err, if+unwrap_or→match, for→find_map
- *(parser)* 用 iter_nonzero_chunks 消除通道消息分派的重复拆分+过滤
- *(parser)* [**breaking**] 在 parser 层归一化 non_event_data 索引值，消除 processor 的重复归一化
- *(tokenizer,parser)* WavCmdParams.value f64→u32 + from_text 返回 warnings
- *(player,parser)* 恢复排序诊断 + 更新 parser 契约
- *(parser,processor)* 将 non_event_data 改为类型安全 NonEventData 结构体
- *(tokenizer)* [**breaking**] 封装 ChannelIndex/BmsMessage 字段，ChartData 增加 sort_events (migration: ChannelIndex 内部字段不再 pub（移除 Deref，改为显式
方法）；BmsMessage.track/channel 不再是 pub 字段。)
- *(bmsrs-chart)* [**breaking**] tick 从 Event 各变体提取到外层 Event { tick, kind: EventKind }
- *(tokenizer,parser)* 用 expect 取代静默回退值，修复 clippy semicolon 警告
- *(tokenizer)* 将 is_base62/base36_decode 等绑定到 BmsBase 方法
- *(parser)* 消除 messages.rs 中所有模块级 #![allow]/#![expect]
- *(parser)* 提取 finalize 通道分派逻辑到独立方法消除 too_many_lines
- *(tokenizer,parser)* 收拢 base36_decode 等公共工具函数到 tokenizer 并公开导出
- move public-API tests from src/ to tests/
- *(chart)* [**breaking**] restructure Chart into SongInfo + ChartInfo + ChartData
- *(chart)* [**breaking**] unified Event<T, C> enum with format-extension traits
- forbid unsafe and remove the last unsafe blocks
- *(bms-tokenizer)* [**breaking**] replace BmsIndex generic+tag with newtype+Deref pattern
- enable additional clippy restriction/nursery lints
- adopt stricter lint config from bms-rs
- [**breaking**] remove 'a lifetime from token types, remove BmsStr trait
- *(bms-tokenizer, bms-parser)* [**breaking**] split concat_and_parse into two-phase concat_raw + finalize
- *(bms-tokenizer,bms-parser)* [**breaking**] rename BmsChannelId to BmsIndex, restructure BmsMessage
- *(workspace)* move all local path deps to [workspace.dependencies]

### Testing

- 测试函数名补齐期望后缀
- *(parser)* non_event_data 合并行为与 merge_channel 多分辨率集成测试
- *(bms-parser)* 添加 Base62 消息事件大小写敏感索引的集成测试
