#!/bin/bash
# Checks the list of VARIANT.md §9: tests/rules.sh <iwad>
D=$(mktemp -d); H=$(cd "$(dirname "$0")/.." && pwd); cp -p "$H"/src/*.f90 "$H"/src/*.inc "$H"/src/Makefile "$D"/; cp "$H"/tests/rules.f90 "$D"/main.f90
make -j8 -C "$D" doom 2>&1 | grep -B8 "^Error\|\*\*\*"; "$D"/doom -iwad "$1" -map "${2:-1}" -nodraw -headless; rm -rf "$D"
