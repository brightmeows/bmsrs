# bmsrs-chart

## Role

Format-agnostic chart data model: the central IR between format processors and
the player.

**Dependency direction.** `bmsrs-chart` must not depend on domain crates
(`bmsrs-bms-*`, `bmsrs-bmson-*`) or on `bmsrs-player`; see `../AGENTS.md`
for the full rule.

`resolution` defines ticks per quarter note (default 240).

`ChartData` stores the scalar timing configuration (`init_bpm`, `resolution`)
and the event stream. BPM changes and stops live only in
`EventKind::Bpm`/`EventKind::Stop`; `bmsrs-player` derives its `TimingTrack`
from them. There is no second timing source to keep in sync.

## Vocabulary ownership

`EventKind` variants carry cross-format semantics only (note, BGM, BPM, stop,
scroll, speed, BGA, bar line, judgment rank). A variant earns its place when
it passes every item; record the answers in the PR description:

1. Neutral semantics: the meaning survives without naming the source format
   or an engine-specific mapping.
2. Universal handleability: every renderer handles it meaningfully, or
   ignores it without losing notes or timing.
3. Consumption path: the player or a concrete renderer consumes it now; no
   promotion "for later".

Same-tick ordering and erasure survival stay ordinary review concerns.
Format-specific events travel through that format's `CustomEvent` parameter
(`BmsCustomEvent`, `OsuCustomEvent`), and per-note format data through
`NoteExt`. BMS-originated `JudgeRank` stays a core variant because its
percentage semantics apply to any engine, not because of its source format.

### NoteExt admission

A `NoteExt` method is added only when both hold:

- at least two formats express the per-note semantic natively;
- the player copies it into `NotePoint`.

Single-format per-note data stays in the format's extension struct and reads
as `None` through the trait.

## Generic parameters

`Chart<T, C>` has two generic parameters, both with defaults:

| Parameter | Default | Use |
|-----------|---------|-----|
| `T: NoteExt` | `()` | per-note extension data (volume, pan, LN mode, and so on) |
| `C: CustomEvent` | `NoCustomEvent` | format-specific custom event type |

Core note fields:

| Type | Purpose |
|------|---------|
| `Note<T>` | playable note payload: side, lane, kind, role, audio, ext; `EventKind::Note(Note<T>)` |
| `NoteAudio` | audio layer set: `None` / `One(AudioIndex)` / `Many(Box<[AudioIndex]>)`; `Many` has at least two layers |
| `NoteRole` | `Normal` / `Release`, orthogonal to `NoteKind`, survives erasing `NoteExt` |
| `AudioIndex` / `BgaResourceId` | dedicated newtypes preventing audio and BGA indices from being assigned to each other |
| `SwBgaResourceId` / `BgaResourceKind` | `SwBgaResourceId` indexes `ChartInfo.swbga_resources`; `BgaResource.kind()` infers Static/Video from the file extension |

## Event priority

`Event` enum variants sort by priority:

```
Bar(0) < Note/BGA/BGM(1) < BPM(2) < Stop(3) < Scroll(4) < Speed(5) < Custom(6)
```

The stable sort preserves insertion order at the same tick.

`JudgeRank` shares priority 2 with BPM: a same-tick judgment width change takes
effect before the notes at that tick.

## Data ownership

Mode families are **not defined here**. Each format processor owns its own
`layout` module. `Chart` does not store mode information; notes already carry
`(NoteSide, Lane)`.

## BPM lookup

| Type | Method | Use |
|------|--------|-----|
| [`BpmLookup`] | `new(init_bpm, &[BpmChange])` | query BPM before constructing [`TimingTrack`] (for example, STP milliseconds to ticks) without a full timing track |
| [`BpmLookup`] | `bpm_at_tick(tick) -> f64` | BPM in effect at a tick (binary search) |

`BpmLookup::bpm_at_tick` matches `TimingTrack::bpm_at_tick` semantically; the
former needs no full timing track and serves lightweight pre-construction
queries.

## Non-obvious rules

| Rule | Explanation |
|------|-------------|
| `Player::duration()` is the render duration of `last_tick` | no extra tail after the last event |
| `AudioAsset.start` is in the Time domain | defines the trigger offset of an audio asset |
| `TimingTrack::default()` is 120 BPM | a safe default, not 0.0; `ChartData` still does not implement `Default` |
| `LnTypeHint`/`LnJudgeHint`/`LnLifeHint` | typed enums for long-note hints in `note.rs`. `LnTypeHint` is filled by both BMS `#LNMODE` and BMSON `ln_type_hint` |
| chart-level `ln_type_hint` is `Option` | `None` means the source did not declare it (BMS without `#LNMODE`, BMSON without the field); the unspecified state travels to the caller, matching bmz's `long_note_mode_defined` |
| `Event`'s `tick()` method | uniform access to the tick field of every variant |
| `Event::sort_key()` | the `(tick, priority)` composite key and the only same-tick ordering entry point |
| `ChartData::new(init_bpm, resolution, events, audio_assets)` | sorts events, validates, and returns the only public constructor result; fields are private |
| `ChartData::validate()` | private constructor guard: positive finite `init_bpm`, positive `resolution`, finite life deltas, positive finite BPM events, finite SCROLL/SPEED rates, finite JudgeRank percentages, and note/BGM audio indices |
| `ChartData::try_filter_map_events` | re-sorts and revalidates after a transformation and returns `Result`; a closure that returns `Some` for every event covers the extension-only mapping |
| `ChartHints` / `with_hints` | groups the five per-chart hints (LN type/judge/life and judge/life deltas), replaces them as one block, and validates finite life deltas; there are no per-field hint setters |
| `Chart::new(song, chart, data)` | validates finite numeric metadata, safe resource paths, and BGA resource references; the embedded `ChartData` is already valid |
| Resource paths | `AudioAsset.path`, `BgaResourceContent::File.path`, `VideoAsset.path`, and the `ChartInfo` image paths are safe relative paths in a validated `Chart`; `sanitize_asset_path` normalizes backslashes and rejects absolute paths, drive prefixes, `..`, NUL, and empty paths |
| `Player::new` | infallible; consumes an already validated `Chart` |
| BPM/Stop single source | `EventKind::Bpm`/`EventKind::Stop` are authoritative; `TimingTrack::from_events` derives the timing cache |
| Negative BPM | changes are dropped with a processor warning and a negative initial BPM is rejected; time flowing backwards (a negative BPM segment) is not modeled. Negative SCROLL rates, which reverse only the visual scrolling, are supported. bmz-player clamps invalid changes to `1.0` and reflects the judgment clock around the latest negative event (`reflect_time` over `TimeUs(i64)`), which needs a signed time domain; both deliberately not followed (beatoraja drops the changes) |
| Same-tick STOP | BMS keeps the last stop (matching beatoraja); BMSON sums durations per the bmson specification; `TimingTrack::new` applies last-wins defensively. jbms-parser keeps the last bmson stop instead; the specification (and bmz-player) sum, and bmsrs follows the specification |
| Stop durations are time, not ticks | `EventKind::Stop`/`StopEvent` hold `Duration`; processors convert `#STOP` through the tick's BPM and `#STP`/BMSON pulses directly, so no tick quantization remains |
| `ChartInfo.judge_rank` / `total` / `volwav_percent` | raw source values; `JudgeRank` carries `BmsRank(u8)`, `DefExRank(f64)`, or `BmsonMultiplier(f64)`, and `GaugeTotal` carries `Concrete(f64)` or `PercentOfDefault(f64)`. Numeric values are finite in a validated `Chart`; the mapping to concrete windows or gauge totals stays with the caller. No note-count formula, fallback, gauge type, or clamping is applied here |
| Gauge total is source data | `ChartInfo.total` is `None` when the source did not specify it; a missing BMS `#TOTAL` stays missing after `MissingTotal`. BMSON `life_multiplier` is stored as a relative percentage. The consumer resolves the concrete gauge |
| `ChartInfo.miss_text` | nanasi `#TEXT00`; belongs to the miss system and never becomes a channel event |
| `EventKind::Bga` clears layers | `resource_id: None` means the layer shows nothing (undefined BMP reference); `Some` indexes `bga_resources` |
| `TextDisplay` carries its body | the resolved text travels in the event (`Arc<str>`); an empty string clears the display; `text_index` no longer exists |
| `ChartInfo.swbga_resources` | key-bound BGA animation definitions (`#SWBGAxx`); `BmsCustomEvent::BgaKeyBound.swbga_id` indexes this table, and pattern frames reference `bga_resources` (`None` is a blank frame) |
| `ChartData::with_start_margin` | shifts the chart so the first judgeable note lands at least `margin` after tick 0 (beatoraja `setStartNoteTime`); the leading bar line stays at tick 0, and late-enough charts return unchanged |
| `NoteExt` per-note accessors | `volume`/`pan`/`ln_type_hint`/`ln_judge_hint`/`ln_life_hint` default to `None`; BMSON overrides all five per note. The player copies them into `NotePoint`, so a field the trait does not expose is invisible through `NoteRef` |
| Chart-level judge/life facts | owned only by `ChartInfo`; `ChartHints` no longer duplicates them |
| `ChartInfo.key_count` | total playable keys; `None` means not provided or not inferable |
| `ChartInfo.subartists` / `title_image` | aligned with BMSON v2's chart-level ownership; BMS `#SUBARTIST` also maps to `subartists` |
| `TimingTrack::tick_to_musical_duration` | unlike `tick_to_duration`, excludes STOP pauses; used for audio slicing |
| `BgaResourceContent::File.crop` | source crop rectangle and target offset (BMS `#BGA`/`#@BGA`). `None` means the whole image. BMSON has no crop concept and always uses `None` |
| `BgaResourceContent` has no `id` | the vector index into `bga_resources` is the unique resource id; events reference it through `BgaResourceId` |
| `BgaResourceContent::file_kind()` | `Some(Static)`/`Some(Video)` for files, inferred from the extension (`#BMPxx` may reference a video); `None` for sequences |
| `BgaResourceContent::Sequence` | frame-sequence animations (BMS multi-object `#xxx06` poor lines, bmson `bga_sequence` clips); frames reference `bga_resources` ids, `None` frames are blank, and the sequence event fires once at its trigger tick |
| `ChartInfo.video` | background video (BMS `#VIDEOFILE`/`#MOVIE`). BMSON has no such concept and always uses `None` |
| `VideoAsset` equality | `fps: Option<f64>` keeps the type at `PartialEq`; no manual `Eq` promise. `colors`/`delay_frames` use `u32` to avoid the issue |
| `CropRect` is all integers | source rectangle and offset are `i32`, so `Eq` derives naturally |

## Known limitations (not in the IR)

| Item | Status | Reassess when |
|------|--------|---------------|
| Display fields such as `#CHARFILE` | not included in `Chart` | a renderer needs character images |
| BMS `#EXBMP` per-image transparent color | stored in `Visual` as `ExBmpParams` but not converted; no `Chart` field or event carries the per-image transparency | a renderer needs the transparent color |
| BMS `#ARGB` per-layer tinting (as a resource attribute) | already carried as events through `BmsCustomEvent::BgaArgb` (channels A1-A4), so the raw definition is not modeled again | a consumer wants it as a resource attribute instead of an event |
