# Play DOOM inside Claude

An MCP app: the game runs in the chat, and Claude can look at it, light the way, and play for you.
An agent wrote the engine by hand in WebAssembly text, from the [DOOM recipe](https://github.com/DanielHauschildt/doom-recipe), in one try.
`src/` is its code, unchanged. `local.mjs` was added afterwards, so that it runs on your computer without a Cloudflare account.

## Run it on your computer

You need Node 22 or newer, Python 3 and [wabt](https://github.com/WebAssembly/wabt) (macOS: `brew install wabt`, Debian/Ubuntu: `sudo apt install wabt`).

```sh
git clone https://github.com/DanielHauschildt/doom-builds
cd doom-builds/heldout-companion-mcp
node local.mjs
```

The first start builds the game and downloads [Freedoom](https://freedoom.github.io) 0.13 (24 MB). Then it prints two things: the address of
the local MCP server, and the finished config for Claude Desktop.

## Add it to Claude Desktop

1. Run `node local.mjs` once, as above. Copy the config that it prints, then stop it with Ctrl+C.
2. In Claude Desktop, open **Settings → Developer → Edit Config**. This opens the folder with `claude_desktop_config.json`.
3. Paste the config into that file and save it. It looks like this, with your own paths:

   ```json
   {
     "mcpServers": {
       "doom": {
         "command": "/path/to/node",
         "args": ["/path/to/doom-builds/heldout-companion-mcp/local.mjs", "--stdio"]
       }
     }
   }
   ```

   If the file already has `mcpServers`, add only the `"doom"` part to it.
4. Quit Claude Desktop completely and open it again. It starts the server by itself; no terminal has to stay open.
5. Start a new chat and write: **Open DOOM on easy.**

**Why not "Add custom connector" with the localhost address?** Claude opens those addresses from Anthropic's servers, not from your computer,
so it can't reach `localhost`. The config file is the way for local servers.

## Use the local address in other apps

For apps that connect to MCP servers from your own computer, keep `node local.mjs` running and use:

```
http://127.0.0.1:8666/doom/mcp
```

The game only appears in apps that support MCP Apps. Another port: `PORT=8667 node local.mjs`. The server answers only on your own computer.

## Put it online as a connector

With your own Cloudflare account it becomes an address that works as a custom connector:

```sh
sh src/build.sh
cp src/build/freedoom1.wad.gz src/dist/assets/     # made by the first "node local.mjs"
cd src/dist
echo "SECRET=$(openssl rand -hex 24)" > ../build/secrets.env
npx wrangler deploy --secrets-file ../build/secrets.env
```

The connector's address is `https://doom-companion.<your name>.workers.dev/<SECRET>/mcp`. Keep it private: whoever has it can use your server.
Add it in Claude under **Settings → Connectors → Add custom connector**.

## Things to say

- "Show me the way to the exit"
- "How can I open the door?"
- "This game is too hard for me. Can you finish the level?"

Press any key to take the game back from Claude.

## If something doesn't work

- **The server doesn't appear:** quit Claude Desktop completely, not only its window. Its logs are in `~/Library/Logs/Claude` (macOS) or `%APPDATA%\Claude\logs` (Windows).
- **"Not set up yet" in the log:** run `node local.mjs` once in a terminal.
- **Build again:** `node local.mjs --build`.
- **Windows:** not tested. The build needs `sh`, for example from Git for Windows, and Python as `python3`.

## License

The program is GPLv2 (`src/LICENSE-GPLv2.txt`). Levels, pictures and sounds are from Freedoom (BSD, `src/assets/FREEDOOM-COPYING.txt`).
