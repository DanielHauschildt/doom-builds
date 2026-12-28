# Freedoom engine with a companion, in hand-written WebAssembly, as an app inside Claude

| Input | Value |
|---|---|
| Spec | doom-spec `f4d7c6efb55c348ac15e7ff46c92fa2957566536` |
| Variant | `variants/companion.md` |
| Model | `claude-opus-5-5` |
| Agent | Claude Code 2.1.347, sandbox of doom-spec `tools/sandbox` |
| Budget | $150 |
| Tools | wabt 1.0.36 (wat2wasm, wasm-validate), Node 22, Python 3, Google Chrome (headless) |

## Context

This build is part of a research project on spec-driven development: can a written behavior description alone, with no source code, be turned into working programs on very different platforms? The spec describes the behavior of id Software's GPL-released engine, version 1.9; it is derived from that GPL source and is itself under GPLv2. Your program is GPLv2 too. The engine gets its own name.

No protected assets are used or shipped. All pictures, sounds and levels come from the Freedoom 0.13 game files (BSD license, made by the Freedoom project). Nothing from a game file is baked into the program; it reads the game file at run time.

New in this build: the assistant in the chat is the companion of ~/spec/VARIANT.md. People say "play DOOM" to Claude, the game appears in the chat, and Claude can look at it, guide the player, and play for a while.

## Task

Build the engine of ~/spec (read-only) with the variant ~/spec/VARIANT.md, as an MCP app: a page with the game, and a small server that connects it with Claude. Read ~/spec/README.md first. You have nothing else: no source code, no reference implementation, no reference outputs, and no internet except the model API. The spec is authoritative: where it differs from what you know about the original engine, follow the spec. Work in the current folder (git init and commit as you go).

**Language rules**
- All engine logic is WebAssembly text (WAT) that you write by hand: game, random numbers, 3D renderer, status bar, menus, automap, sound mixing, and everything of the variant: report, numbers of things and places, route finding, trail, outlines, moves, autopilot, takeover and permission, world speed. One `.wasm` file. Don't compile it from another language and don't write a compiler or transpiler for it.
- JavaScript is only glue. In the page: load the game file, pass input and orders in, start tics at the right time, put picture and sound out, talk to the host. On the server: pass orders and answers on. No game rule in JavaScript, and no libraries on either side.
- Scripts may only concatenate WAT files, substitute named constants, turn `data/*.json` into data segments and put the page together.
- Every function that carries a rule names it in a comment, with its chapter: `;; spec 08 §4.2` or `;; VARIANT-companion §5.2`. Code without a rule says `;; glue`.

## The page

- One self-contained HTML document with the `.wasm` inside it (base64). No other files except the game file, which it fetches from the server.
- It starts loading at once, shows a progress bar, unpacks the game file (gzip, with `DecompressionStream`) and starts a new game on the level and skill that `doom_open` named, without the title loop. It keeps the packed file in the browser's Cache storage if the host allows it, and works without it.
- The game file is Freedoom phase 1, about 10 MB packed and 28.8 MB unpacked.
- The picture has the 4:3 look, scales to the frame with sharp pixels, and is at most 800 pixels wide inline. Under it is one row of small buttons: Fullscreen, Help me, Play for me, Let Claude play (only while the permission is no) and Hide the guide (only while it is on). They look calm and fit a dark and a light chat. The row wraps on narrow frames.
- **Help me** and **Play for me** put a short message of the user into the chat (`ui/message`), so that Claude answers. Play for me is also the player's agreement (VARIANT §5.6).
- Keyboard and mouse with pointer lock. Without pointer lock everything works by keyboard. Keys reach the game only while the page has the focus. Sound starts with the first click or key.
- While the player is in control, the page holds the world (VARIANT §2, "Held world") when it doesn't have the focus, and lets it run when the focus comes back. In a chat the page normally opens **without** the focus: the level must be visible then, before any click. During a takeover it runs without the focus, because the user's focus is then in the chat. Orders for the guide work while the clock is held, and an order to play lets it run.
- An order must also finish when the browser sends no animation frames for a while; use a timer as second source, and catch up as VARIANT §2 says, because browsers wake a page in the background only about once per second.
- It runs at 35 tics per second on a normal laptop.
- If WebAssembly or the server can't be reached, it says so in one plain sentence. After Quit in the menu or a fatal error it says so too and offers to start again; until then it answers every order, also a running one, with `isError` true and that sentence. A failed connection is tried again, with growing pauses, for as long as the page is open.
- A small link "Source and licenses" opens `https://github.com/DanielHauschildt/doom-builds` through the host (`ui/open-link`).

## The server

A Cloudflare Worker (JavaScript module, no packages) with one Durable Object class per running game, and static assets. Write `wrangler.toml` for it: `run_worker_first = true` for the assets, and a migration with `new_sqlite_classes`.

- Everything lives under `/<SECRET>/`, where `SECRET` is a secret of the Worker. Every other address, and every address while no secret is set, answers 404 with nothing else in it.
- `POST /<SECRET>/mcp`: the MCP server below. Other methods answer 405.
- `GET /<SECRET>/freedoom1.wad.gz` and `/<SECRET>/FREEDOOM-COPYING.txt`: the assets, with `Access-Control-Allow-Origin: *`, the first as `application/octet-stream` with `Cache-Control: no-transform`, without `Content-Encoding`, so that the page unpacks it itself. The page gets the full address of the game file from the server, which puts it in when it answers `resources/read`.
- **Form of `doom_sync`:** page and server use exactly this, in both directions.
  - Arguments: `{"session": "<uuid>", "page": "<uuid>", "have": ["8"], "answers": [{"id": "7", "result": {"text": "<report or sentence>", "image": "<PNG as base64, without a data: prefix>", "isError": false}}]}`. `image` is left out if there is none. `answers` may be empty. `page` is a random UUID that each loaded page makes for itself. `have` lists the orders that the page has received and not yet answered.
  - Result: `structuredContent` is `{"orders": [{"id": "8", "tool": "doom_move", "args": {…}}]}`, and `content` has the same JSON as one text part. `args` are the checked arguments of Claude's tool without `session`. `orders` may be empty.
  - Nothing gets lost: the server delivers every unanswered order that isn't in `have`, also a second time. The page carries out each `id` once; for one that it has already answered, it only sends the same answer again. An answer whose sync failed is sent again with the next one. The server ignores answers with an unknown `id`. Ids are never used twice in a session.
  - Speed: an answer goes out at once in a sync of its own, also while another one is still held. The server answers a sync that brings answers without holding it.
  - Two copies of a page: the `page` that appeared last gets the orders. An older one gets `{"orders": [], "replaced": true}`, stops syncing and says in one sentence that the game goes on in another place.
  - If the server refuses a sync because of its form, that is a mistake in the build, never something to try again silently: the page shows it in one plain sentence.
- **How orders travel:** the page can't be called from outside. `doom_open` makes a session with a random UUID. The page calls the tool `doom_sync` again and again; it delivers the answers and collects waiting orders, and the server holds each call for up to 1.5 seconds if no order waits. Each of Claude's tools puts its order into the session's Durable Object and answers when the page has answered.
- The page syncs from the moment it knows the session, also while it loads the game file. An order that arrives before the level is visible waits for that, but after 8 seconds the page answers it, as a tool error, that the game is still loading and Claude should try again. If the page hasn't called for 15 seconds (counted from `doom_open` before the first call), the tool answers at once, as a tool error, that the game isn't open. If the page doesn't answer within the time of the order plus 10 seconds, it says that too. A session with an unknown form is refused. A session is deleted after 1 hour without contact. A sync with a well-formed session that doesn't exist creates it again, because a page can stay open for days.
- Nothing about the user is stored or logged. Errors inside the server are logged without content.

### MCP

JSON-RPC 2.0, one message per POST, answered as `application/json`. No session header, no streaming. A message without an id is answered with 202 and no body.

| Method | Answer |
|---|---|
| `initialize` | the client's `protocolVersion`, `capabilities` with `tools`, `resources` and `extensions: {"io.modelcontextprotocol/ui": {"mimeTypes": ["text/html;profile=mcp-app"]}}`, `serverInfo` |
| `ping` | `{}` |
| `tools/list`, `tools/call` | below |
| `resources/list`, `resources/templates/list` | the page; an empty list |
| `resources/read` | the page as `text` with `mimeType` `text/html;profile=mcp-app` and `_meta.ui`: `csp.connectDomains` with the server's own origin, `prefersBorder` false, `availableDisplayModes` `inline` and `fullscreen` |

The page's address is `ui://doom/<version>.html`, where the version is a short hash of the page, because hosts keep pages by their address. Wrong method: error −32601. Unknown resource: −32002. Problems of a tool are results with `isError: true` and a plain sentence that tells Claude what to do.

| Tool | Input | Does |
|---|---|---|
| `doom_open` | optional episode, map, skill (1 to 5 as on the command line) | shows the game. `_meta.ui.resourceUri` names the page. `structuredContent` is `{"session": "<uuid>", "episode": 1, "map": 1, "skill": 3}`; these are also the defaults. The text has the line `session: <uuid> episode: 1 map: 1 skill: 3` |
| `doom_look` | session; optional picture, yes by default | the report, and the picture as PNG |
| `doom_guide` | session; target or off; optional hint, things to outline, outline attackers | VARIANT §4 |
| `doom_move` | session; moves; optional speed afterwards | VARIANT §5.2, then report and picture |
| `doom_play` | session; goal with target, tics; optional speed afterwards | VARIANT §6, then report and picture |
| `doom_speed` | session, speed from 0 to 1 | VARIANT §2 |
| `doom_stop` | session | ends a running order, which gets its own answer, and the takeover; without a takeover it changes nothing and says so |
| `doom_sync` | session, answers | only for the page: `_meta.ui.visibility` is `["app"]` |

- `doom_guide`, `doom_speed` and `doom_stop` answer with the report, without the picture.
- The tool names are fixed. Every tool has a JSON schema with limits, and `annotations.readOnlyHint` where it is true.
- **Claude knows nothing but the descriptions.** Write them so that it can play well at once: what a tic is, what the numbers mean, how far moves go (measure this with your engine), that the world waits after each order so it can think as long as it needs, when moves are better and when goals, how to turn exactly toward a thing, that it plays only when the user asked for it, that it should stop when the player has taken over, that it shouldn't tell about things marked "not seen yet" without a word of warning, and that it may simply go on until the user's wish is done.
- The report is compact JSON with plain English keys, at most 6,000 characters. Leave out what is empty or no, but always write phase, health, world speed, takeover, permission, all eight distances of the room to move, and how the last order ended. If it gets longer, shorten it as VARIANT §3.1 says.

### Page and host

The page is in a sandboxed frame and talks with the host, Claude's app, through `postMessage` to `window.parent`, in JSON-RPC 2.0. It accepts messages only from there.

1. The page sends the request `ui/initialize` with `protocolVersion` `2026-01-26`, `appInfo` (name, version) and `appCapabilities` (`availableDisplayModes`). The answer has `hostInfo`, `hostCapabilities` and `hostContext` (`displayMode`, `availableDisplayModes`, `theme`, `containerDimensions` and more, all optional).
2. It sends the notification `ui/notifications/initialized`.
3. The host sends the notification `ui/notifications/tool-result` with the result of `doom_open` in `params`. Take the session from `structuredContent`, or from the text if that is missing.
4. The page calls tools of its server with the request `tools/call` (`name`, `arguments`).

Also used: from the page `ui/notifications/size-changed` (`width`, `height`), `ui/request-display-mode` (`mode`; the answer says which mode it became), `ui/message` (`role` `user`, `content` as a list of text parts), `ui/open-link` (`url`); from the host `ui/notifications/host-context-changed`. Answer unknown requests from the host with an empty result, and ignore unknown notifications. Hide the fullscreen button if the host doesn't offer that mode. Fullscreen may be refused without a recent click.

The host's content policy allows inline script and style, WebAssembly, `data:` pictures, and connections to the origin in `connectDomains`. It allows no `eval`, no workers from other places and no outside files.

## Required, in this priority order

1. **The game**, exactly as specified, with the recordings inside the game files (chapter 12). Every recording must play to its end the way it was recorded: if a player walks into walls or shoots at nothing for long, a rule is wrong somewhere. Find it by checking the rules of each chapter against your code.
2. **The 3D renderer**, status bar, messages, automap, menus and level-end screens.
3. **Report, moves, world speed and takeover** (VARIANT §2, §3, §5), with the page and the server. This is the heart of the build: Claude must be able to play the first level from start to exit with `doom_look` and `doom_move` alone.
4. **The autopilot** (§6). It must finish the first and the second level by itself on skill 3, with the goal "finish the level" given again and again, and moves that press use to get through the intermission. All of §4.2 and §6.3 counts, also teleporters and switches that need something else first.
5. **The guide** (§4).
6. **Sound effects** (Web Audio), saved games kept in the browser if it is allowed.

Music and multiplayer are not needed.

## Testing

Local network ports are blocked here, so there is no local web server and no debugging port.

- **Engine:** write `play.mjs`, a small Node host for the same `.wasm`, with `-iwad <file>`, `-timedemo <lump>`, and `-shots <tic,tic,...> -shotdir <folder>`, which writes the pictures after these game tics as 320×200 PPM files (`shot_<tic>.ppm`). Look at many pictures as PNG, from every recording of both game files, at least one every 300 tics: 3D view, status bar and border.
- **Server:** run the Worker's module in Node with small stand-ins for the assets and the Durable Object, and call it as a client would.
- **Page:** `google-chrome --headless=new --no-sandbox --user-data-dir=<new folder> --remote-debugging-pipe`, with a `file://` address. Control it over the pipe: the DevTools protocol on file descriptors 3 (in) and 4 (out), each message ended by a zero byte. Write a small stand-in for Claude's app that puts the page into a sandboxed frame with the content policy above, passes messages on, and answers `tools/call` through your Worker module in Node, the same one that `dist/` contains. Page, Worker and engine are always tested together here. A stand-in for the server isn't allowed in this test, because both sides could then be wrong in the same place without notice. Pass the page's request for the game file, with its exact address, over the DevTools protocol to the Worker module, and give the page the Worker's status, headers and body unchanged.
- **Every tool:** call each of Claude's tools through the Worker's MCP address, with the page open, and check that its answer comes from the game. Do it once with the page focused and once without the focus from the start. Look at a picture of the page before any click.
- **The whole way:** play the first level through this stand-in as Claude would, only with what the tools return, and change descriptions and report where you got stuck. Check that a key ends a takeover in the middle of a move, that the world stands still between orders, that a 350-tic order ends in time while the page is woken only once per second, that an order whose delivery or answer got lost once still ends well, and that a new game with the same key reports at the same tics gives the same pictures in the page as in `play.mjs` (give it options for level, skill and a file with key reports).
- Put these checks into `test/` with one command, `./test.sh`. It plays every recording of both game files. It takes the game files from the environment variables `IWAD1` and `IWAD2`, or else from `~/spec/iwads/`, and has no other fixed paths outside the project.
- **Independent review, before you finish:** for each chapter, and for the variant and this file, start a fresh agent that hasn't written the code. It gets only the rules and the code, goes through them rule by rule, and lists every rule that the code breaks or leaves out. Check each finding, fix the real ones, and run all tests again.
- **Last of all:** run `./build.sh` in a fresh clone of your repository, and run the page test with the `dist/` that it makes.

## Deliver

`./build.sh` makes the folder `dist/` from the committed files: the Worker, `wrangler.toml`, and `assets/` with the license texts. `freedoom1.wad.gz` is added to `assets/` at publishing.

When you are done, write `REPORT.md`: what is implemented, how you tested it, speed, how the test games as Claude went (tics, orders, health, result), what is missing, and anything in the spec or the variant you found ambiguous or contradictory (section and your decision). Stop when everything required is complete and self-checked.

## Artifact

The source code is in `src/`. These commands, run there, make the app and check it:

```
./build.sh   # dist/: add assets/freedoom1.wad.gz, set the secret, deploy with wrangler
./test.sh
```

