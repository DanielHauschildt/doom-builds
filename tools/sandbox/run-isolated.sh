#!/bin/bash
# Run a command as a sandbox user with private /tmp, /var/tmp, /dev/shm and no view of other users' processes.
# run-isolated.sh <user> <command...>
set -eu
U=$1; shift
exec systemd-run --quiet --pipe --wait --collect --uid="$U" --gid="$U" \
  -p PrivateTmp=yes -p TemporaryFileSystem=/dev/shm:mode=1777 -p ProtectProc=invisible -p NoNewPrivileges=yes \
  -E HOME=/home/"$U" -E USER="$U" -E LANG=C.UTF-8 -p WorkingDirectory=/home/"$U" "$@"
