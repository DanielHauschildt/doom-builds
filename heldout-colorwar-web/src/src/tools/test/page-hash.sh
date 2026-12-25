#!/bin/sh
# page-hash.sh <iwad file in dist> <demo lump> <out>: the check lines of the page for a recording
cd "$(dirname "$0")"; U=file://$(cd ../../dist && pwd)/index.html
T=900 timeout 1000 python3 -u drive.py "$U?iwad=$1&demo=$2&hash" "until window.paint&&paint.stopped ;; js paint.stopped+' '+paint.lines.length+' '+paint.errors;; save $3 paint.lines.join('\n')+'\n'"
