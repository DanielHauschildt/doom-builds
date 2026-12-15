#!/bin/bash
# Pack source, start script and Freedoom into ../../videos/play/superhot.tar.gz (served over Tailscale).
set -eu; cd "$(dirname "$0")"; T=$(mktemp -d); P=$T/doom-superhot; mkdir $P
cp -r src Cargo.toml Cargo.lock play.sh README.md ../../iwads/freedoom1.wad ../../iwads/COPYING.txt $P/
tar -C $T -czf ../../videos/play/superhot.tar.gz doom-superhot; ls -la ../../videos/play/superhot.tar.gz
