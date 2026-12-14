#!/usr/bin/env bash
# Download the Freedoom 0.13.0 IWADs (BSD-3-Clause) into iwads/.
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p iwads
tmp=$(mktemp -d)
curl -sL -o "$tmp/f.zip" https://github.com/freedoom/freedoom/releases/download/v0.13.0/freedoom-0.13.0.zip
unzip -q -o "$tmp/f.zip" -d "$tmp"
cp "$tmp"/freedoom-0.13.0/*.wad "$tmp"/freedoom-0.13.0/COPYING.txt iwads/
rm -rf "$tmp"
sha256sum iwads/*.wad
