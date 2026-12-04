# Palette Guard

Palette Guard is a Rust CLI and library for catching inaccessible terminal and editor themes before they ship. It checks named foreground/background pairs using WCAG 2.x contrast ratios and checks status-color groups in OKLab after normal, protanopia, deuteranopia, and tritanopia simulations.

It is useful in theme repositories and design-system CI: the input is strict TOML, JSON output is stable, and exit codes distinguish a failed audit from malformed input.

## Install

```console
cargo install --git https://github.com/nicholas-ruest/palette-guard
```

Or build from a clone with stable Rust 1.85 or newer:

```console
cargo build --release
```

## Use

Audit the included example:

```console
$ cargo run -- audit examples/accessible.toml
palette: 6 colors, 2 contrast checks, 12 distinguishability checks
PASS contrast 16.9754:1  primary text (text on background)
PASS contrast  6.9873:1  muted text (muted on background)
result: PASS
```

Emit a report for CI or another tool:

```console
cargo run -- audit examples/accessible.toml --format json
```

Preview the palette in a true-color terminal:

```console
cargo run -- preview examples/accessible.toml
```

Exit codes are `0` for a passing audit, `2` for valid input with accessibility failures, and `1` for malformed input or an operational error.

## Theme format

```toml
schema = 1

[settings]
min_contrast = 4.5
min_delta_e = 0.08
visions = ["normal", "protanopia", "deuteranopia", "tritanopia"]

[colors]
background = "#111827"
text = "#f9fafb"
success = "#22c55e"
warning = "#f9fafb"

[[contrast]]
name = "body"
foreground = "text"
background = "background"

[[distinguish]]
name = "status"
colors = ["success", "warning"]
```

Rules may override the global threshold with `min`. Every pair in a `distinguish` group is checked under every configured vision mode. Palette Guard rejects unknown fields, missing color references, repeated group members, unsupported schemas, invalid hex values, and invalid thresholds before producing a report.

The reported `delta_e` is Euclidean distance in OKLab (a unit interval-style scale), not CIE ΔE2000. The color-vision matrices model complete dichromacy and are a deterministic screening tool; they do not replace testing with people or guarantee that color alone communicates meaning.

## Development

```console
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
```

## License

MIT
