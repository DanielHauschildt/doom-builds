#!/bin/sh
# regenerate src/stubs.s with placeholders for every undefined symbol (development aid)
cd "$(dirname "$0")/.."
: > src/stubs.s
./build.sh "$@" 2>&1 | sed -n "s/.*Symbol '\([A-Za-z_0-9]*\)' is undefined.*/\1/p" | sort -u > build/undef.txt
{
echo '; generated placeholders'
echo '.segment "BSS"'
while read s; do echo "$s: .res 16"; done < build/undef.txt
echo '.segment "CODE"'
} > src/stubs.s
wc -l < build/undef.txt
