#!/bin/bash
# Pack source, start script and Freedoom into doom-spec/videos/play/superhot.tar.gz (served over Tailscale).
set -eu; cd "$(dirname "$0")"; D=${DOOM_SPEC:-../../../doom-spec}; T=$(mktemp -d); P=$T/doom-superhot; mkdir $P
cp -r src Cargo.toml Cargo.lock play.sh README.md $D/iwads/freedoom1.wad $D/iwads/COPYING.txt $P/
tar -C $T -czf $D/videos/play/superhot.tar.gz doom-superhot; ls -la $D/videos/play/superhot.tar.gz
