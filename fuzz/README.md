# Fuzzing

Coverage-guided fuzz targets for the JSONX parser, built with
[`cargo-fuzz`](https://github.com/rust-fuzz/cargo-fuzz) / libfuzzer.

libfuzzer needs the sanitizer instrumentation that only ships with a **nightly**
toolchain, so run everything from the project's nightly dev shell:

```sh
nix develop .#nightly
```

(`cargo-fuzz` is already provided by that shell.)

## Targets

| Target      | Invariant |
|-------------|-----------|
| `parse`     | Parsing arbitrary bytes (`from_slice` / `from_str`) never panics, overflows the stack, or hangs. |
| `roundtrip` | Any value the parser accepts re-serializes and parses back to an **equal** value (compact *and* pretty). |
| `partial`   | `from_str_partial`'s reported offset is a valid char boundary, and the consumed prefix parses as the same single value. |

## Running

```sh
# build all targets
cargo fuzz build

# fuzz one target for 60s. libfuzzer only writes new inputs to its FIRST corpus
# dir, so discoveries land in the gitignored fuzz/corpus/<target>/ while
# fuzz/seeds is read in read-only — never pass fuzz/seeds first or it gets bloated.
cargo fuzz run parse     fuzz/corpus/parse     fuzz/seeds -- -max_total_time=60
cargo fuzz run roundtrip fuzz/corpus/roundtrip fuzz/seeds -- -max_total_time=60
cargo fuzz run partial   fuzz/corpus/partial   fuzz/seeds -- -max_total_time=60
```

`fuzz/seeds/` holds a handful (7) of small, valid JSONX documents covering plain
JSON, the relaxed syntax (unquoted keys, trailing commas) and every typed
constructor (`int8`…`uint64`, `datetime`, `ip`, `ipport`, `bytes`). They are
read-only inputs that bootstrap coverage of the extended grammar, which random
bytes almost never reach on their own — these are the only fuzz files meant to be
committed. The growing, mutable corpus that libfuzzer discovers lives in
`fuzz/corpus/<target>/` and is gitignored (delete it any time to reclaim disk).

Crashing inputs are written to `fuzz/artifacts/<target>/`; reproduce one with:

```sh
cargo fuzz run <target> fuzz/artifacts/<target>/<crash-file>
```
