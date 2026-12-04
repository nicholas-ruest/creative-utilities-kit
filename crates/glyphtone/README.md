# Glyphtone

Glyphtone turns a phrase into a tiny musical postcard. Every alphanumeric
character becomes a note, spaces become full rests, punctuation becomes half
rests, and capital letters receive a gentle accent. The mapping is deterministic:
the same text and settings always produce the same WAV file.

It is useful for audible signatures, short game cues, playful message sharing,
and learning how PCM synthesis works. Composition, oscillators, envelopes, WAV
encoding, the CLI, and tests are all implemented in safe Rust with no runtime
dependencies.

## Install

Glyphtone requires Rust 1.85 or newer.

```bash
cargo install --git https://github.com/nicholas-ruest/glyphtone
```

Or clone the repository and run it directly:

```bash
git clone https://github.com/nicholas-ruest/glyphtone.git
cd glyphtone
cargo run --release -- "Hello from Rust"
```

## Use

Create a bright default melody:

```bash
glyphtone "Meet me under the old oak" --output oak.wav
```

Create a lower, softer minor melody:

```bash
glyphtone \
  --root D \
  --scale natural-minor \
  --wave triangle \
  --bpm 78 \
  --octave 3 \
  --output examples/hello-glyphtone.wav \
  "Hello, Glyphtone."
```

Compose a longer UTF-8 message from a file:

```bash
glyphtone --text-file note.txt --wave soft-square --gain 0.55 -o note.wav
```

Run `glyphtone --help` for every option. Available scales are
`major-pentatonic`, `minor-pentatonic`, `major`, and `natural-minor`; available
waveforms are `sine`, `triangle`, and `soft-square`.

## How the mapping works

- ASCII letters map by alphabet position, digits by numeric value, and other
  Unicode alphanumeric characters by their stable Unicode scalar value.
- Values wrap through the chosen scale; they never produce out-of-scale notes.
- The requested root and octave place the scale in pitch space.
- A short attack/release envelope brings every note to silence at both ends,
  preventing hard discontinuities between glyphs.
- Output is mono 16-bit PCM WAV, readable by ordinary media players and editors.

Glyphtone is intentionally a deterministic sonifier, not a MIDI sequencer or a
full music-production system. It does not normalize Unicode-equivalent spellings,
add harmony, or write compressed audio formats.

## Verify

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
cargo build --release
cargo package --allow-dirty
```

CI repeats the required checks on stable Rust and the declared Rust 1.85 minimum.

## License

MIT. See [LICENSE](LICENSE).
