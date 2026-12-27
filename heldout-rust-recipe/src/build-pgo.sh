#!/bin/sh
# Builds target/release/doom-rs with profile-guided optimization (PGO).
# The profile is recorded from two recordings only (freedoom1 DEMO2, freedoom2 DEMO1), played with
# -timedemo and every picture drawn, so the other six recordings stay independent for measuring.
# The plain `cargo build --release` keeps working without this script.
set -e
cd "$(dirname "$0")"
IWADS=${IWADS:-$HOME/spec/iwads}
PROFDATA="$(rustc --print sysroot)/lib/rustlib/x86_64-unknown-linux-gnu/bin/llvm-profdata"
PGO_DIR="$PWD/target/pgo-data"
GEN_TARGET="$PWD/target/pgo-gen"

rm -rf "$PGO_DIR"
mkdir -p "$PGO_DIR"

# 1. instrumented build, in its own target directory
RUSTFLAGS="-Cprofile-generate=$PGO_DIR" CARGO_TARGET_DIR="$GEN_TARGET" cargo build --release

# 2. record the profile (build scripts compiled with the flag may have written profiles: drop them)
rm -f "$PGO_DIR"/*.profraw
"$GEN_TARGET/release/doom-rs" -iwad "$IWADS/freedoom1.wad" -timedemo demo2
"$GEN_TARGET/release/doom-rs" -iwad "$IWADS/freedoom2.wad" -timedemo demo1

# 3. merge
"$PROFDATA" merge -o "$PGO_DIR/merged.profdata" "$PGO_DIR"/*.profraw

# 4. optimized build in the usual place
RUSTFLAGS="-Cprofile-use=$PGO_DIR/merged.profdata" cargo build --release
echo "PGO build done: target/release/doom-rs"
