#!/bin/bash
# Build the browser version into doom-spec/videos/play (served over Tailscale at /doom/play/).
set -eu; cd "$(dirname "$0")"; D=${DOOM_SPEC:-../../../doom-spec}; O=$D/videos/play; mkdir -p $O; cargo build --release
for w in freedoom1 freedoom2; do mkdir -p $O/$w; DOOM_EXPORT=$O/$w "${CARGO_TARGET_DIR:-target}/release/doom-wgpu" -iwad $D/iwads/$w.wad; done
cp web/index.html web/play.js web/poster.jpg $D/iwads/COPYING.txt $O/; du -sh $O
