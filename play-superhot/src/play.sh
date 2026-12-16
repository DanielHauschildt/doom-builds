#!/bin/bash
# Builds the game the first time, then starts it. Extra options are passed on, e.g. ./play.sh -warp 1 3 -skill 4
set -eu; cd "$(dirname "$0")"
need() { echo "Missing: $1. Install it with:  $2"; exit 1; }
if [ "$(uname)" = Darwin ]; then how="brew install rust sdl2"; else how="sudo apt install cargo libsdl2-dev"; fi
command -v cargo >/dev/null || need "Rust" "$how"
command -v sdl2-config >/dev/null || need "SDL2" "$how"
export LIBRARY_PATH="$(sdl2-config --prefix)/lib${LIBRARY_PATH:+:$LIBRARY_PATH}"
cargo build --release
W=freedoom1.wad; [ -f $W ] || W=${DOOM_SPEC:-../../../doom-spec}/iwads/$W
[ $# -gt 0 ] || set -- -warp 1 1 -skill 3
case " $* " in *" -iwad "*) ;; *) set -- -iwad "$W" "$@";; esac
exec "${CARGO_TARGET_DIR:-target}/release/doom-rs" "$@"
