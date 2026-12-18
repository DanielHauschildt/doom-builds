#!/bin/sh
cd /home/doombuild58/work/neural && timeout 3000 python3 src/build.py ~/spec/iwads/freedoom2.wad MAP03 build/map03 "$@" 2>&1 | grep -v "^    "
