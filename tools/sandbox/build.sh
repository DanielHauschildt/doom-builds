#!/bin/bash
# Start one zero-shot build in an isolated sandbox: build.sh <user> <variant> [vanilla]   (task in ~user/task-<variant>.md)
# With 'vanilla', Claude starts through run-vanilla.sh (no memory, skills, MCP) and a $60 budget cap.
set -eu
RUN="run-claude.sh"; [ "${3:-}" = vanilla ] && RUN="run-vanilla.sh --max-budget-usd 60"
exec "$(dirname "$0")/run-isolated.sh" "$1" bash -c 'cd ~/work/'"$2"' && date -Is > ~/work/'"$2"'-start.txt
~/'"$RUN"' -p "$(cat ~/task-'"$2"'.md)" --model claude-opus-5-5 --output-format stream-json --verbose < /dev/null > ~/work/'"$2"'-session.jsonl 2> ~/work/'"$2"'-session.err
echo "exit $?" > ~/work/'"$2"'-exit.txt; date -Is >> ~/work/'"$2"'-start.txt; cat ~/work/'"$2"'-exit.txt ~/work/'"$2"'-start.txt'
