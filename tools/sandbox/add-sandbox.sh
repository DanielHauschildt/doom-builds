#!/bin/bash
# Create another isolated build user next to doombuild: add-sandbox.sh <new-user> <claude-credentials.json> [spec-dir]
# Copies toolchains, crates and the read-only spec. Copies only the short-lived ACCESS token, so the
# sandbox cannot rotate the owner's login.
set -eu
[ "$(id -u)" = 0 ] || { echo "run with sudo" >&2; exit 1; }
U=$1; CRED=$2; SRC=/home/doombuild; H=/home/$U; SPEC=${3:-$SRC/spec}
[ ! -e "$H/spec" ] || { echo "$U already has a spec; use a new user" >&2; exit 1; }
id "$U" >/dev/null 2>&1 || useradd -m -s /bin/bash "$U"
chmod 700 "$H"
# Network first: same allowlist chain as doombuild (proxy on 127.0.0.1:8899 only).
for T in iptables ip6tables; do
  $T -C OUTPUT -m owner --uid-owner "$U" -j DOOMBUILD 2>/dev/null || $T -I OUTPUT 1 -m owner --uid-owner "$U" -j DOOMBUILD
done
mkdir -p "$H/.claude" "$H/.local/bin" "$H/work"
cp -a "$SRC/.rustup" "$SRC/.cargo" "$SRC/crates" "$H/"
cp "$SRC/.local/bin/claude" "$H/.local/bin/"; cp "$SRC/run-claude.sh" "$SRC/.bashrc" "$SRC/.profile" "$H/"
cp "$SRC/.claude/settings.json" "$H/.claude/"
sed -i "s#/home/doombuild/#$H/#g" "$H/.cargo/config.toml"
(umask 077; python3 -I - "$CRED" > "$H/.claude/.credentials.json" <<'PY'
import json,sys
c=json.load(open(sys.argv[1]))["claudeAiOauth"]; c["refreshToken"]=""
json.dump({"claudeAiOauth":c},sys.stdout)
PY
)
chown -R "$U:$U" "$H"
cp -r "$SPEC" "$H/spec"; chown -R root:"$U" "$H/spec"; chmod -R a-w,g+rX "$H/spec"
