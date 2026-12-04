# Creative Utilities Kit

**6 tools. One install. One Rust executable.**

Prepare subtitles, audio loops, musical messages, booklet layouts, accessible themes and calendar graphics locally.

Every subcommand calls its Rust library in-process. No child tool binaries or shell dispatch are required. The original standalone binaries, examples, tests and license notices remain available under `crates/`.

## Install the review branch

Until the initial implementation PR is merged:

```bash
cargo install --git https://github.com/nicholas-ruest/creative-utilities-kit \
  --branch feat/combined-cli --locked creative-utilities-kit
creative-utilities-kit --help
```

From a checkout:

```bash
cargo install --path . --locked
creative-utilities-kit caption-fit --help
```

After merge, the Git install command can omit `--branch feat/combined-cli`. The pinned and tested toolchain is Rust 1.100.1. Existing component MSRV declarations are retained, but this integration does not independently certify every older toolchain.

## Commands

| Command | Responsibility and original usage |
|---|---|
| `creative-utilities-kit caption-fit` | [Retiming SRT subtitles from one or two known sync points](crates/caption-fit/README.md) |
| `creative-utilities-kit loop-stitch` | [Find and render low-click loop points in PCM WAV audio](crates/loop-stitch/README.md) |
| `creative-utilities-kit glyphtone` | [Turn text into deterministic musical WAV postcards](crates/glyphtone/README.md) |
| `creative-utilities-kit foldmark` | [Plan saddle-stitch booklet signatures without wasting paper](crates/foldmark/README.md) |
| `creative-utilities-kit palette-guard` | [Audit terminal and editor palettes for contrast and color-vision distinguishability](crates/palette-guard/README.md) |
| `creative-utilities-kit daytile` | [Render deterministic calendar heatmaps from dated JSONL values](crates/daytile/README.md) |

Append `--help` to any subcommand. All original flags, defaults, input formats, output formats and verdict exit codes are retained. Root `--version` reports the kit version; a tool's `--version` reports its component version. Files are resolved relative to the caller's working directory.

Original documentation shows standalone invocations. Replace the leading tool name with `creative-utilities-kit <tool-name>` and run examples from that tool's directory, or adjust example paths to `crates/<tool-name>/examples/`. Standalone development remains possible using `cargo run -p <tool-name> -- <arguments>`.

## Scope

This is a convenient local utility collection. Audio, subtitle, booklet and theme formats remain independent. Existing overwrite protections and error codes are retained.

There is no universal pipeline or shared result schema in this release. Review each command's schema before joining inputs and outputs. New cross-tool workflows can be added without changing the standalone domain algorithms.

## Architecture

Clap-based components export `cli::command()` and `cli::run_matches()`. Glyphtone retains its original manual parser through `cli::run_args()`, including argument ordering, `--`, and its original error codes. The root executable combines the Clap schemas and dispatches parsed arguments directly to the matching adapter. The standalone executable calls that same adapter. Existing process exit behavior is returned as Rust exit codes, preserving command results without terminating a library caller.

The domain libraries are copied from the immutable revisions in [docs/sources.json](docs/sources.json), with only the CLI module export added. Release optimization settings are centralized at the workspace root. Deprecated binary lookup helpers in upstream CLI tests are modernized without weakening their assertions.

## Verify

```bash
bash scripts/check.sh
cargo build --release --locked -p creative-utilities-kit
```

The suite includes original unit and standalone CLI tests, equivalent scenarios through the combined executable, help for every subcommand and unknown-command rejection. Tests exercise actual outputs and failure paths, not just argument parsing. The GitHub Actions workflow runs the same checks and builds a Linux executable artifact. See [validation](docs/validation.md) for local results.

## Provenance and rollback

Original repositories remain unchanged. Adoption can be reversed by reinstalling the original standalone tools; no service, database or data migration is introduced. This manually requested consolidation creates no schedules, agents or deployments.

MIT licensed integration; original MIT and dual MIT/Apache-2.0 notices are preserved per component. See [source revisions](docs/sources.json) and each crate's license files.
