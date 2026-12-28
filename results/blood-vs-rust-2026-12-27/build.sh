#!/bin/bash
# Builds the five programs of the test with matching settings: ./build.sh <folder with freedoom1.wad and freedoom2.wad> <new output folder>
# Needs Linux x86-64, git, SDL2, Blood 0.0.22, llvm-profdata 21 for Blood (LLVM_PROFDATA), Rust and `rustup component add llvm-tools`
# (or RUST_PROFDATA=<llvm-profdata of Rust's own LLVM version>). Every program gets its own profile, recorded with
# freedoom1 DEMO2 and freedoom2 DEMO1. The source is the version tuned for drawing, before the work on real play.
set -euo pipefail
IWADS=$(realpath "$1"); mkdir "$2"; OUT=$(realpath "$2"); REPO=$(git -C "$(dirname "$0")" rev-parse --show-toplevel)
SOURCE=${SOURCE:-$(git -C "$REPO" log --format=%H --grep='^Faster drawing in Blood and Rust' | tail -1)}
RUST_PROFDATA=${RUST_PROFDATA:-$(rustc --print sysroot)/lib/rustlib/x86_64-unknown-linux-gnu/bin/llvm-profdata}
[ -x "$RUST_PROFDATA" ] || { echo "no llvm-profdata for Rust: $RUST_PROFDATA" >&2; exit 1; }
mkdir "$OUT/source" "$OUT/run"
git -C "$REPO" archive "$SOURCE" heldout-blood/src heldout-rust-recipe/src | tar x -C "$OUT/source"

rust() { # <name> <extra compiler flags>
  local work="$OUT/work-$1"; mkdir -p "$work/raw" "$work/run"
  cd "$OUT/source/heldout-rust-recipe/src"
  RUSTFLAGS="$2 -Cprofile-generate=$work/raw" cargo build --release --target-dir "$work/record"
  rm -f "$work"/raw/*
  cd "$work/run"
  "$work/record/release/doom-rs" -iwad "$IWADS/freedoom1.wad" -timedemo demo2
  "$work/record/release/doom-rs" -iwad "$IWADS/freedoom2.wad" -timedemo demo1
  "$RUST_PROFDATA" merge -o "$work/profile" "$work"/raw/*.profraw
  cd "$OUT/source/heldout-rust-recipe/src"
  RUSTFLAGS="$2 -Cprofile-use=$work/profile" cargo build --release --target-dir "$work/final"
  cp "$work/final/release/doom-rs" "$OUT/$1"
}
one() { # <name> <command...>: runs in the background, stops at the first error
  local name=$1; shift
  trap "echo '$name failed, see $OUT/$name.log' >&2" EXIT
  "$@" > "$OUT/$name.log" 2>&1
  trap - EXIT
  echo "$name built"
}
blood() { cd "$OUT/run"; DOOMWADDIR="$IWADS" "$OUT/source/heldout-blood/src/src/build-pgo.sh"; cp "$OUT/source/heldout-blood/src/src/ichor" "$OUT/blood"; }

one blood blood & jobs=($!)
one rust rust rust "" & jobs+=($!)
one rust-avx2 rust rust-avx2 "-Ctarget-cpu=x86-64-v3" & jobs+=($!)
one rust-checks rust rust-checks "-Coverflow-checks=on" & jobs+=($!)
one rust-both rust rust-both "-Ctarget-cpu=x86-64-v3 -Coverflow-checks=on" & jobs+=($!)
for j in "${jobs[@]}"; do wait "$j"; done
