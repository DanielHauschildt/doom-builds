#!/bin/sh
# page.sh "<query>" "<steps>": opens the page with the address options and runs the steps of drive.py
cd "$(dirname "$0")"; U=file://$(cd ../../dist && pwd)/index.html
T=${T:-400} timeout 1200 python3 -u drive.py "$U$1" "$2" 2>&1 | cut -c1-600
