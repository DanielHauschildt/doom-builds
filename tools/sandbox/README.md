# Held-out build sandbox

The final proof that the spec is complete: a fresh agent builds an engine from **only**
`spec/`, `data/` and the Freedoom IWADs. The scorer keeps every reference output outside
the sandbox and scores the result afterwards, **zero-shot** (no feedback to the agent).

## Isolation, enforced by the system

| Layer | Mechanism | Verified |
|---|---|---|
| Separate user | `doombuild` (uid 1002); `/home/daniel.hauschildt` is 750, `/tmp/claude-1000` is 700 | `ls`/`cat` → Permission denied |
| No Doom files readable | `find / -iname '*doom*' -o -iname '*.wad' …` as `doombuild` | only unrelated system files |
| Network | `/usr/local/sbin/doombuild-firewall` (systemd `doombuild-firewall.service`): iptables owner match, the uid may only connect to `127.0.0.1:8899`; IPv6 rejected | direct GitHub/Anthropic and local ports blocked |
| Domain allowlist | tinyproxy on `127.0.0.1:8899` (`/etc/tinyproxy/tinyproxy.conf`, `/etc/tinyproxy/filter`, AppArmor local rule) allowing only `api.anthropic.com`, `console.anthropic.com`, `platform.claude.com`, `claude.ai`, `statsig.anthropic.com` | GitHub, crates.io, Google → refused |
| Crates | offline, vendored set in `/home/doombuild/crates/vendor` (`sdl2 0.37` with `raw-window-handle`, `wgpu 25`, `pollster`, `bytemuck`, `hound`); `~/.cargo/config.toml` replaces crates.io, `net.offline = true` | offline build OK |
| Claude Code | `~/run-claude.sh`: `--strict-mcp-config` with no servers; WebSearch, WebFetch, RemoteTrigger, SendMessage, ListAgents, DesignSync and Cron* disallowed (also denied in settings); copied claude.ai login | agent's own `curl github.com` fails |

Toolchains: Rust 1.100 (rustup, user-local), gforth, node 22 + `wat2wasm`, SDL2 dev
libraries and ffmpeg (system). The GPU is llvmpipe (software Vulkan), so WGSL runs, but
slowly.

## Run

1. Export: copy `spec/` (without `CHANGELOG.md`), `data/`, `LICENSE-GPLv2.txt`, the Freedoom
   IWADs and a held-out README to `/home/doombuild/work/` (owned by `doombuild`).
2. As `doombuild`: `~/run-claude.sh -p "<task>"` with the build task for one language.
3. As the scorer: copy the finished build out and run it against `reference-hashes/` and
   `reference-frames/` with `tools/compare-hashes.py` / `tools/compare-frames.py`.

## Parallel builds

One user per build: `doombuild` (WAT), `doombuild2` (WGSL), `doombuild3` (Forth).

- `add-sandbox.sh <user> <credentials>` creates a user with the same toolchains, crates,
  read-only spec and firewall chain. It copies only the short-lived access token, not the
  refresh token, so a sandbox can't rotate the owner's login. Builds must finish before
  that token expires.
- `run-isolated.sh` gives the user a private `/tmp`, `/var/tmp` and `/dev/shm` and hides
  other users' processes. `build.sh <user> <variant>` starts a build with it.
- `reset.sh` wipes `doombuild` between builds. Archive the build first.

Builds that share the machine and the plan's rate limits can slow each other down, so
their wall-clock times are not directly comparable with the Rust run, which ran alone.

## Vanilla runs

Use a **new** user per run (`add-sandbox.sh`), start Claude with `run-vanilla.sh`, and check
the `init` event of the session before trusting the result: `skills` and `mcp_servers`
empty, `memory_paths` null, tools only Agent, Bash, Edit, Read, Write.

Tested on `doombuild4`: that holds, and no account skills were synced. Four built-in Claude
Code plugins still load, and the account email is still in the context.

The first held-out builds (Rust, WAT, WGSL, Forth; spec `heldout-v1`) used `run-claude.sh`,
which is less strict: the skill list was visible and auto-memory was on. No build had called
a skill, and all memory folders were empty when checked (2026-12-15 ~06:40; the Rust folder
was wiped before this check).

None of this removes what the model learned in training.
