# 🎨 Creative Utilities Kit

**Small local tools for precise creative preparation.**

[![CI](https://github.com/nicholas-ruest/creative-utilities-kit/actions/workflows/ci.yml/badge.svg)](https://github.com/nicholas-ruest/creative-utilities-kit/actions/workflows/ci.yml)
![Rust](https://img.shields.io/badge/Rust-1.100.1-tested?logo=rust)
![Commands](https://img.shields.io/badge/commands-6-blue)

Package subtitle retiming, audio-loop selection, text-to-music rendering, booklet imposition planning, theme contrast checks, and calendar heatmaps in one Rust executable.

**6 tools. One installed executable. Real Rust source in this repository.** Commands execute their library code in the same process. The workspace includes the component implementations, original standalone entry points, examples, and tests. Installing the kit does not require installing its component executables separately.

![Tool map and responsibilities](docs/visuals/01-overview.svg)

## Contents

- [Who this is for](#who-this-is-for)
- [Install and quick start](#install-and-quick-start)
- [Command reference](#command-reference)
- [Inputs and outputs](#inputs-and-outputs)
- [Worked examples](#worked-examples)
- [Architecture](#architecture)
- [Operating boundaries](#operating-boundaries)
- [Verification and development](#verification-and-development)
- [Provenance and licensing](#provenance-and-licensing)
- [Troubleshooting](#troubleshooting)

## Who this is for

Developers, editors, designers, audio experimenters, and creators who prefer reproducible local file workflows.

Typical uses:

- Correct subtitle offset and drift using observed synchronization anchors.
- Find candidate loop boundaries before hand-editing a sound bed.
- Generate a reproducible musical postcard from a phrase.
- Prepare booklet layouts, inspect accessible themes, or visualize daily activity.

The kit provides a common installation and command-discovery surface. Tool-specific policies, schemas, algorithms, and result formats remain explicit. Choose a command because its contract fits your problem; do not treat a similar name or file extension as proof that two contracts are interchangeable.

## Install and quick start

The implementation is on `main`. Install from Git with Cargo:

```bash
cargo install --git https://github.com/nicholas-ruest/creative-utilities-kit \
  --branch main --locked creative-utilities-kit
creative-utilities-kit --help
creative-utilities-kit caption-fit --help
```

For a checkout with examples and tests:

```bash
git clone https://github.com/nicholas-ruest/creative-utilities-kit.git
cd creative-utilities-kit
cargo build --release --locked -p creative-utilities-kit
cargo install --path . --locked
```

The repository pins Rust **1.100.1** through `rust-toolchain.toml`; the recorded integration checks used that toolchain on Linux. Rustup can install the pinned toolchain when you enter the checkout. A native linker and the standard Rust build prerequisites are needed. Dependency downloads require network access during an uncached build. Component minimum-version declarations are retained, but the combined workspace has not independently certified every older toolchain or operating system.

The executable is installed in Cargo’s bin directory, commonly `$HOME/.cargo/bin`. Add that directory to `PATH` if your shell cannot find the command. Run without installing by using `cargo run --locked -p creative-utilities-kit -- <tool> <arguments>`. Use `-p creative-utilities-kit` explicitly because this workspace contains multiple binary packages.

For repeatable deployments, use `--rev <full-commit-sha>` in place of `--branch main`. Keep that revision, `Cargo.lock`, the toolchain version, your input files, and policy files with your run record. A moving branch is convenient for exploration; an immutable revision is necessary to identify exactly what you ran.

## Registry packaging

crates.io and npm release preparation is implemented. Publication is manual and is not triggered by a commit or tag. See [publishing instructions](docs/publishing.md) for workspace crate archives, five native npm platforms, artifact checks, and the dependency-first publish order. Until registry publication, use the Git installation above.

## Command reference

| Invocation | Responsibility | Documentation |
|---|---|---|
| `creative-utilities-kit caption-fit` | Retime subtitles from sync anchors | [Guide](crates/caption-fit/README.md) · [Source](https://github.com/nicholas-ruest/caption-fit) |
| `creative-utilities-kit loop-stitch` | Rank and render audio loop points | [Guide](crates/loop-stitch/README.md) · [Source](https://github.com/nicholas-ruest/loop-stitch) |
| `creative-utilities-kit glyphtone` | Turn text into musical WAV postcards | [Guide](crates/glyphtone/README.md) · [Source](https://github.com/nicholas-ruest/glyphtone) |
| `creative-utilities-kit foldmark` | Plan booklet sheet order | [Guide](crates/foldmark/README.md) · [Source](https://github.com/nicholas-ruest/foldmark) |
| `creative-utilities-kit palette-guard` | Audit theme contrast and status colors | [Guide](crates/palette-guard/README.md) · [Source](https://github.com/nicholas-ruest/palette-guard) |
| `creative-utilities-kit daytile` | Render dated-value calendar heatmaps | [Guide](crates/daytile/README.md) · [Source](https://github.com/nicholas-ruest/daytile) |

Append `--help` at the level you are using, including nested actions such as `compile`, `verify`, or `render` where supported. The root `--version` identifies the kit; a component’s version identifies that component. Original guides use standalone names: replace the leading command with `creative-utilities-kit <tool>` to use the integrated executable.

Paths are relative to your current working directory. When following an original guide from the repository root, prefix fixture paths with `crates/<tool>/`. Alternatively, change into that component directory and use the installed kit command there. Do not assume the executable finds repository fixtures from an unrelated directory.

## Inputs and outputs

![Selected input, validation, and output contracts](docs/visuals/03-contracts.svg)

| Input family | Check or transformation | Result |
|---|---|---|
| SubRip subtitles + anchors | Offset, drift and cue validity | Retimed SRT + report |
| 16-bit PCM WAV audio | Waveform / slope discontinuity | Loop ranking / rendered WAV |
| Text + musical configuration | Deterministic text-to-note mapping | Self-contained WAV file |
| Page count + signature settings | Padding and sheet-side ordering | Text, CSV or JSON page plan |
| Theme / dated-value data | Contrast checks / date aggregation | Audit report / SVG heatmap |

This table highlights representative contracts, not every option. The linked component guides and nested help are the authoritative references for field names, required values, supported formats, defaults, and exit-code meanings. There is no universal JSON envelope or shared configuration file across the kit.

Preserve the exact input bytes where a command binds evidence to digests or ranges. Keep source fixtures separate from outputs, choose explicit output paths, and read each command’s overwrite behavior before rerunning. Some tools print reports to standard output; others write files or support multiple formats. Select machine-readable output only when that particular tool advertises it.

## Worked examples

![Caller-controlled example workflow](docs/visuals/04-workflow.svg)

Run the following from the repository root after installation. Paths refer to fixtures committed in this workspace. Generated artifacts use a fresh temporary directory where needed.

```bash
work_dir="$(mktemp -d)"
creative-utilities-kit foldmark 28 --signature-sheets 4
creative-utilities-kit glyphtone \
  --output "$work_dir/postcard.wav" "Hello from Rust"
creative-utilities-kit daytile render crates/daytile/examples/activity.jsonl \
  --year 2026 --aggregate sum --week-start monday \
  --title "Project activity" --output "$work_dir/activity.svg"
creative-utilities-kit daytile summary crates/daytile/examples/activity.jsonl \
  --year 2026 --aggregate sum
```

Foldmark prints an imposition plan; it does not modify a PDF. Glyphtone writes a musical WAV from the phrase. Daytile renders a heatmap and independently prints a JSON summary of the same dated values. A fresh temporary directory keeps generated artifacts separate from source fixtures. Listen to the WAV, open the SVG, and inspect the printed plan before using them in a production creative workflow.

For scripts, inspect the command’s documented exit statuses and preserve its diagnostic output. A policy violation, an infeasible plan, malformed input, and an I/O error may have different meanings. Do not assume one kit-wide mapping for every nonzero result. A wrapper should stop or branch deliberately when a command fails; it should never convert an unrecognized error into success.

### The central mechanism

![Audio loop seams compare nearby candidates](docs/visuals/05-mechanism.svg)

**Waveform continuity at the wrap.** The illustration explains a domain relationship rather than reporting measured performance. Its values and geometry are schematic. Consult the relevant component implementation and tests for the exact algorithm, edge cases, thresholds, and supported inputs. The combined executable preserves those domain implementations instead of introducing a substitute algorithm during consolidation.

## Architecture

![In-process Rust command dispatch architecture](docs/visuals/02-architecture.svg)

Glyphtone retains its manual parser through `cli::run_args()`, including argument order, the `--` separator, and its original error behavior. Other components use Clap adapters.

The standalone binary calls the same component adapter as the root executable. This keeps behavior aligned while supporting both the kit installation and focused component development. There is no shell dispatch, subprocess dependency, runtime repository fetch, or requirement for sibling binaries on `PATH`.

| Repository location | Purpose |
|---|---|
| `Cargo.toml` / `Cargo.lock` | Workspace, path dependencies, release profile, and locked dependency graph |
| `src/main.rs` | Root command composition and dispatch |
| `crates/<tool>/src/lib.rs` | Component domain implementation |
| `crates/<tool>/src/cli.rs` | CLI adapter used by integrated and standalone commands |
| `crates/<tool>/src/main.rs` | Retained standalone entry point |
| `tests/` | Integration scenarios exercised through the combined executable |
| `crates/<tool>/tests/` | Retained component integration tests, where supplied |
| `docs/sources.json` | Original repositories, immutable revisions, licenses, and adaptation notes |
| `docs/visuals/` | Seven self-contained animated SVG explanations |
| `scripts/check.sh` | Formatting, linting, and workspace test checks |

Domain library code is retained from the recorded source revisions, with the CLI module exposed for integration. Release settings are centralized at the workspace root. Test adapters update binary lookup and fixture paths where needed while preserving original assertions. Source provenance makes those changes reviewable.

## Operating boundaries

![Scope boundaries and caller responsibilities](docs/visuals/06-boundaries.svg)

- Glyphtone keeps its original overwrite behavior.
- Foldmark plans pages; it does not rewrite PDFs.
- Illustrations do not imply shared media schemas.

This release does not add a live service, deployment, scheduler, autonomous agent, or background remediation loop. Execution begins when a caller invokes a command. Any policy enforcement, scheduling, approval, or downstream action belongs to the integrating application and must be explicitly implemented there.

Review findings in context. A report describes the supplied evidence under the selected contract; missing events, incorrect measurements, stale policies, or incomplete source data can undermine its usefulness. Existing overwrite protections and exceptional behaviors are retained rather than normalized into an undocumented shared policy.

Adoption is reversible: reinstall the original standalone tools and use their original invocation forms. No shared service or database migration is introduced by the consolidation. For executable rollback, install a previously verified kit commit with Cargo’s `--rev` option and `--force` when intentionally replacing an existing installation. Preserve a copy of important inputs and outputs independently of any binary upgrade.

## Verification and development

![Recorded verification and reproducible checks](docs/visuals/07-verification.svg)

The recorded Linux integration validation passed **77 tests**, formatting, strict Clippy, release compilation, and installation using Rust **1.100.1** on **December 4, 2026**. See [the validation record](docs/validation.md) for scope. This is a dated result, not a claim that every future revision or platform is verified.

Reproduce the checks for your checkout:

```bash
bash scripts/check.sh
cargo build --release --locked -p creative-utilities-kit
cargo install --path . --locked
creative-utilities-kit --help
```

The check script runs `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, and `cargo test --workspace --locked`. Tests include original component behavior, equivalent scenarios through root dispatch, nested help routes, and unknown-command rejection. They check outputs and failure paths, not only whether a command parses.

GitHub Actions runs the checks and builds a Linux executable artifact. Review the workflow result for the commit you intend to use. Passing tests establish compatibility with the checked scenarios; they are not independent certification of scientific correctness, operational safety, or security properties for every possible input.

To work on one component:

```bash
cargo test --locked -p caption-fit
cargo run --locked -p caption-fit -- --help
```

When contributing a behavior change, update its original tests and an appropriate root-dispatch scenario, then update the relevant component guide and this README when the public contract changes. Keep adapters thin. If proposing a cross-tool pipeline or common result schema, document field mappings and failure behavior explicitly before treating tools as interchangeable.

### Visual documentation

All seven diagrams are local SVG assets with native SVG geometry and CSS animation. They contain no JavaScript, external fonts, or remote resources. Each has a title and description, and `prefers-reduced-motion: reduce` disables motion without removing information. Motion illustrates flow and emphasis; no status or conclusion depends on watching an animation. Static viewers retain the complete diagram. See [visual validation](docs/visual-validation.md) for the rendering checks.

## Provenance and licensing

| Original project | Pinned source revision | Recorded license |
|---|---|---|
| [caption-fit](https://github.com/nicholas-ruest/caption-fit) | [`8b1b9124624c`](https://github.com/nicholas-ruest/caption-fit/tree/8b1b9124624c6995bc47ee5fde55db4f4235732e) | MIT |
| [loop-stitch](https://github.com/nicholas-ruest/loop-stitch) | [`6049e52bdec0`](https://github.com/nicholas-ruest/loop-stitch/tree/6049e52bdec0406ff34d5e8af1d2b64a1a2f6fb0) | MIT |
| [glyphtone](https://github.com/nicholas-ruest/glyphtone) | [`edc2a7bcf77d`](https://github.com/nicholas-ruest/glyphtone/tree/edc2a7bcf77da2aa895e99ec953825a357260c06) | MIT |
| [foldmark](https://github.com/nicholas-ruest/foldmark) | [`7bcc3f3cda7b`](https://github.com/nicholas-ruest/foldmark/tree/7bcc3f3cda7b67bbbbd6aec08e3ad9453bd29525) | MIT |
| [palette-guard](https://github.com/nicholas-ruest/palette-guard) | [`62e216ec706a`](https://github.com/nicholas-ruest/palette-guard/tree/62e216ec706a6cb13379c4bba5c532ab93013a3c) | MIT |
| [daytile](https://github.com/nicholas-ruest/daytile) | [`76fe0ef6fbf7`](https://github.com/nicholas-ruest/daytile/tree/76fe0ef6fbf7c30fa6cf84db537c2413cadc98b3) | MIT |

The integration is MIT licensed. Preserve each component’s original license notices, including dual-license notices where applicable. [docs/sources.json](docs/sources.json) records full source SHAs and adaptation notes; each `crates/<tool>/` directory retains its source documentation and license files. Original repositories remain independent and are not rewritten by this kit.

## Troubleshooting

| Symptom | What to check |
|---|---|
| Shell cannot find the kit | Confirm `cargo install` completed and Cargo’s bin directory is on `PATH`. |
| Cargo asks which binary to run | Use `cargo run -p creative-utilities-kit -- ...` to select the root package. |
| Example file cannot be found | Run from the repository root or adjust paths for your working directory. |
| Flag is rejected | Read `--help` for the selected component and nested action; flags are not global across tools. |
| Report contains a negative finding | Inspect the finding and original inputs; distinguish a valid rejection from an execution error. |
| Output already exists | Choose a fresh destination or use that component’s documented overwrite option when intentional. |
| Results differ after an upgrade | Compare commit, lockfile, toolchain, inputs, policy, and explicit options before comparing output. |
| SVG is static in a viewer | Check reduced-motion preferences and viewer CSS support; all explanatory content remains visible. |

For an issue report, include the kit commit, toolchain and OS, exact command, a minimal non-sensitive input, observed output, and expected behavior. Remove secrets and personal data before sharing fixtures. Reproducible examples make it possible to distinguish a component issue from a dispatch or documentation issue.
