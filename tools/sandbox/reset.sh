#!/bin/bash
# Wipe everything a previous build left in the sandbox, so the next one starts blind.
# Archive the build FIRST. Keeps: login, settings, toolchains, crates, the read-only spec.
set -eu
[ "$(id -u)" = 0 ] || { echo "run with sudo" >&2; exit 1; }
H=/home/doombuild
if pgrep -u doombuild >/dev/null; then echo "doombuild still has running processes" >&2; pgrep -u doombuild -a >&2; exit 1; fi
rm -rf "$H/work" "$H/score" "$H/.cache" "$H"/task-*.md
find "$H/.claude" -mindepth 1 -maxdepth 1 ! -name .credentials.json ! -name settings.json -exec rm -rf {} +
find /tmp /var/tmp /dev/shm -mindepth 1 -maxdepth 1 -user doombuild -exec rm -rf {} +
install -d -o doombuild -g doombuild "$H/work"
echo "left in $H:"; ls -A "$H" "$H/.claude" "$H/work"
echo "files owned by doombuild outside its home:"; find /tmp /var/tmp /dev/shm -user doombuild 2>/dev/null | wc -l
