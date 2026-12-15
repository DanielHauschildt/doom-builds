#!/bin/bash
# Score a collected Rust build: score.sh <variant> <label> <reference-hash-dir> <reference-frame-dir>. Hashes, frames, videos.
set -u
V=$1; L=$2; D=$(cd "$(dirname "$0")/../.." && pwd); RH=$(realpath "$3"); RF=$(realpath "$4"); B=$D/results/bin/heldout-$V
X=$(mktemp -d "${TMPDIR:-/tmp}/score-$V.XXXX"); mkdir -p "$D/results/heldout-$V-hashes" "$D/videos/heldout-$V" "$D/videos/compare-heldout-$V"
one(){ w=$1; d=$2; n=$w-DEMO$d; x=$X/$n; E="-c:v libx264 -threads 6 -preset slow -crf 26 -g 35 -pix_fmt yuv420p -movflags +faststart -c:a aac -b:a 128k"; R="-f rawvideo -pix_fmt rgb24 -s 320x200 -r 35"
timeout 900 "$B" -iwad "$D/iwads/$w.wad" -playdemo DEMO$d -statehash $x.txt -videoout $x.rgb -audioout $x.wav >$x.log 2>&1 </dev/null; r=$?
cp $x.txt "$D/results/heldout-$V-hashes/$w-$d.txt"
echo "$n exit=$r $(python3 "$D/tools/compare-hashes.py" "$RH/$n.txt" $x.txt 2>&1 | tail -3 | tr '\n' ' ') | $(python3 "$D/tools/compare-frames.py" "$RF/$n.rgb" $x.rgb --diff $x.diff 2>&1 | tail -1)"
A="-i $x.wav"; [ -s $x.wav ] || A="-f lavfi -i anullsrc=r=11025:cl=stereo -shortest"
ffmpeg -nostdin -loglevel error -y $R -i $x.rgb $A -vf scale=1280:960:flags=neighbor $E "$D/videos/heldout-$V/$n.mp4"
ffmpeg -nostdin -loglevel error -y $R -i "$RF/$n.rgb" $R -i $x.rgb $R -i $x.diff $A -filter_complex "[0]scale=640:480:flags=neighbor,drawtext=text='Reference':x=8:y=8:fontcolor=white:box=1:boxcolor=black@0.6[a];[1]scale=640:480:flags=neighbor,drawtext=text='$L':x=8:y=8:fontcolor=white:box=1:boxcolor=black@0.6[b];[2]scale=640:480:flags=neighbor,drawtext=text='Differences (red)':x=8:y=8:fontcolor=white:box=1:boxcolor=black@0.6[c];[a][b][c]hstack=3[v]" -map "[v]" -map 3:a $E "$D/videos/compare-heldout-$V/$n.mp4"
: > $x.rgb; : > $x.diff; }
for w in freedoom1 freedoom2; do for d in 1 2 3 4; do one $w $d & done; done | sort | tee "$D/results/heldout-$V-scores.txt"
