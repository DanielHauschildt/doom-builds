#!/bin/bash
# Start one zero-shot build in an isolated sandbox: build.sh <user> <variant>   (task in ~user/task-<variant>.md)
set -eu
exec "$(dirname "$0")/run-isolated.sh" "$1" bash -c 'cd ~/work/'"$2"' && date -Is > ~/work/'"$2"'-start.txt
~/run-claude.sh -p "$(cat ~/task-'"$2"'.md)" --model claude-opus-5-5 --output-format stream-json --verbose < /dev/null > ~/work/'"$2"'-session.jsonl 2> ~/work/'"$2"'-session.err
echo "exit $?" > ~/work/'"$2"'-exit.txt; date -Is >> ~/work/'"$2"'-start.txt; cat ~/work/'"$2"'-exit.txt ~/work/'"$2"'-start.txt'
