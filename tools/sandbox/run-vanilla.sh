#!/bin/bash
# Vanilla Claude Code in a sandbox: built-in tools and stock prompt only. Installed as ~/run-vanilla.sh.
# No memory, CLAUDE.md, skills, plugins, hooks, MCP, web or cross-session tools.
export PATH=$HOME/.local/bin:$HOME/.cargo/bin:$PATH
export HTTPS_PROXY=http://127.0.0.1:8899 HTTP_PROXY=http://127.0.0.1:8899
export CLAUDE_CODE_DISABLE_AUTO_MEMORY=1
export CLAUDE_CODE_PRINT_BG_WAIT_CEILING_MS=0   # wait for background work; the default stops it after 10 min
exec claude --safe-mode --disable-slash-commands --strict-mcp-config --mcp-config '{"mcpServers":{}}' \
  --tools Bash Read Write Edit Agent --dangerously-skip-permissions "$@"
