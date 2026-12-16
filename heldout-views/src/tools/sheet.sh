#!/bin/sh
# Contact sheet of a demo: sheet.sh <view> <game file> <demo> <first picture> <distance> <columns>x<rows> <out.png> [more options]
v=$1 w=$2 d=$3 f=$4 s=$5 t=$6 o=$7; shift 7
size=320x200; [ "$v" != 0 ] && size=640x400
n=$(( ${t%x*} * ${t#*x} ))
bin=$(dirname "$0")/../target/release/doom-rs
tmp=$(mktemp -u).rgb; mkfifo "$tmp"
"$bin" -iwad "$w" -playdemo "$d" -view "$v" -videoout "$tmp" -maxtics $(( f + s * n + 2 )) "$@" &
ffmpeg -loglevel error -y -f rawvideo -pix_fmt rgb24 -s $size -i "$tmp" -vf "select='gte(n,$f)*not(mod(n-$f,$s))',tile=$t" -frames:v 1 -update 1 "$o"
wait; rm -f "$tmp"
