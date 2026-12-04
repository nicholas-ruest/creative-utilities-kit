# caption-fit

`caption-fit` retimes SubRip (`.srt`) subtitles from sync points you can actually
observe. One anchor applies a constant offset. Two anchors also correct gradual
clock drift, which is common when captions and video came from different cuts,
frame rates, or capture devices.

The implementation is a Rust library and CLI. It uses integer arithmetic,
preserves multiline caption text, validates cue structure and durations, reports
overlaps, rejects negative timestamps, and will not replace an output file unless
you explicitly pass `--force`.

## Install

```console
cargo install --path .
```

Stable Rust 1.85 or newer is supported.

## Use

Suppose the first spoken line currently starts at `00:00:10,000`, but should
start at `00:00:12,000`. A single anchor shifts every cue by two seconds:

```console
caption-fit movie.srt \
  --output movie.retimed.srt \
  --anchor 00:00:10,000=00:00:12,000
```

If a line at 40 minutes is also one second late, add a second anchor. The tool
fits a linear time map between the points and extrapolates consistently outside
them:

```console
caption-fit examples/drifted.srt \
  --output examples/drifted.retimed.srt \
  --anchor 00:00:10,000=00:00:12,000 \
  --anchor 00:40:00,000=00:40:01,000 \
  --report json
```

Use `--deny-overlap` when overlapping adjacent cues should fail the run, and
`--force` only when replacing the destination is intentional.

## What it guarantees

- strict `HH:MM:SS,mmm` timestamps and forward-duration cues;
- a positive time scale when two anchors are supplied;
- nearest-millisecond deterministic integer rounding;
- no partial output when parsing, mapping, or overlap policy fails;
- exclusive output creation by default.

This first release intentionally targets UTF-8 SubRip files. WebVTT, styling
metadata on timing lines, encoding conversion, nonlinear edits, and automatic
audio alignment are out of scope.

## Verify

```console
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
```

## License

MIT
