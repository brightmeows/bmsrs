# bmsrs-source

## Role

Format-neutral source-text layer: raw bytes, encoding detection, and line
indexing. It handles only the "bytes to lines" part and parses no chart
syntax. Both pipelines read through it: the BMS CST in `bmsrs-bms-syntax`
consumes `Document`, and the facade decodes BMSON JSON through the same
`Document` for strict UTF-8 and BOM stripping. It is a `common/` crate and
depends on no domain crate.

## Core invariants

| Invariant | Meaning |
|-----------|---------|
| Original bytes are unchanged | `render()` returns the exact input byte sequence, without decoding or re-encoding |
| Batch edits are atomic | `Document::edit` applies a batch of `LineEdit` values and returns a new document; an out-of-range index or unencodable text fails the whole batch and leaves the original untouched |
| Untouched lines are byte-exact | An edit re-emits only the lines it changed; every other line keeps its original bytes, terminator, and trivia |
| Line terminators are preserved per line | LF, CRLF, CR, and no terminator are each recorded and returned verbatim |
| The BOM is kept separate | The BOM is a document prefix and never enters the first line's content |
| No semantic classification | Lines are only `Blank` / `Comment` / `Text` / `Error(Decode)` |

## Line model

```text
<prefix trivia><content span><suffix trivia><line terminator>
```

- The scanner locates the first contiguous non-trivia region; `Line` stores the
  whole-line byte range, terminator, and classification
- The prefix and suffix contain indentation, inline `//` comments, and remnants
  of multi-line `/* */` block comments
- `LineKind`: `Blank` / `Comment` / `Text` / `Error`

## Comment state machine

The state machine scans **raw bytes**, not decoded text. The reason: in every
supported ASCII-compatible encoding, comment markers (`/`, `*`, `;`, `"`) and
line terminators never appear in the trailing byte of a multi-byte character
(trailing bytes start at `0x40` in `Shift_JIS` / `GBK` / `Big5` and at `0xA1` in
`EUC-KR` / `EUC-JP`). UTF-16 is scanned as 2-byte code units.

## Encoding

- Supports every ASCII-compatible, stateless encoding plus UTF-16; rejects
  `ISO-2022-JP` (cross-line state) and `replacement` (cannot decode)
- Decoding is lossless when the detector picked the right encoding; undecodable
  bytes become `LineKind::Error` or `TextDecodeError`

## Tests

Completion: `cargo test -p bmsrs-source` green.

## Always / Ask / Never

### Always

- Before adding encoding support, confirm it is ASCII-compatible and stateless,
  or implement a dedicated line-splitting strategy
- New line classifications stay at the byte/trivia level; semantic
  classification belongs to `bmsrs-bms-syntax`

### Ask

- Changing the byte-fidelity invariants (for example, introducing whole-file
  re-encoding)
- Changing comment semantics (affects token boundaries for every consumer)

### Never

- Perform encoding conversion, line-ending normalization, or BOM insertion and
  removal in the source layer
- Re-encode the original bytes
- Add any `bmsrs-bms-*` or `bmsrs-bmson-*` dependency to this crate
