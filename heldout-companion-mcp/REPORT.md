# Kestrel — report

Kestrel is a game engine for the Freedoom 0.13 files, written as hand-written WebAssembly text (one `.wasm`, about
18,400 lines of WAT in `src/wat/`), with the Companion variant: Claude can look at the game, guide the player and
play through MCP tools. JavaScript is glue only (page, Worker, Node hosts). License: GPLv2 (`assets/LICENSE-GPLv2.txt`,
`assets/KESTREL-NOTICE.txt`).

Build: `cd src && ./build.sh` → `dist/` (`worker.mjs`, `page.mjs` with the page and the wasm inlined as base64,
`wrangler.toml`, `assets/` with the license texts; `freedoom1.wad.gz` is added at publishing).
Tests: `cd src && ./test.sh` (`./test.sh quick` leaves out the long autopilot runs).

## What is implemented

**The game (spec 01–16).** Game loop with tics and ticcmds, fixed-point math and the random table, WAD and data
formats, map setup, objects, thinkers and states, movement, collision, sight, monsters and their AI, weapons, items and
damage, sectors and all line and sector specials of Doom and Doom II, intermission and finale, recordings (play and
record, including network recordings with several players), saved games, the Freedoom DEHACKED patches, game
versions by IWAD (Ultimate Doom for `freedoom1.wad`, Doom II 1.9 for `freedoom2.wad`).

**Picture and UI (spec 09, 10).** The 3D renderer (BSP, walls, flats, sprites, masked middles, fuzz, light
diminishing, colormaps), the status bar, the messages, the automap, all menus, the level-end screens and the
finale, the screen melt, border and view sizes, low detail.

**Sound (spec 11).** Sound effects mixed in WAT (8 channels, distance and stereo separation, pitch variation), played
through Web Audio. No music.

**Saved games and settings** are kept in the browser's `localStorage` where it is allowed.

**Companion (VARIANT).**
- §2 held world: without focus the world stands still unless an order runs; a hold begins only once the level has
  been seen.
- §3 the report (compact JSON, at most 6,000 characters, shortened as §3.1 says) and the picture as PNG.
- §4 the guide: route finding on a 16-unit grid over the whole level with doors, keys, lifts, switches, teleporters,
  damaging floors and steps that need something first (plans of up to two steps, then exploring); the trail on the
  floor (a band 16 units wide along the first 512 units of the route, brighter colors of the palette, fading out, with
  pulses moving away from the player at 8 units per tic, hidden like the floor itself), outlines in color 231/176, the
  hint text, the on-screen line, route and target on the automap.
- §5 orders for moves (exact turning as §5.2), goals, speed and stop; takeover and permission; the end reasons of
  §5.3; the limits of 1050 and 10500 tics; the standstill after a takeover; keys and buttons of the player.
- §6 the autopilot with goals go, clear, health, armor, ammo, weapon, finish and hold: walking routes, opening doors,
  using switches, riding lifts, fighting only when the shot can hit, picking weapons by distance, moving sideways in fights and stepping out of the line of missiles in sight, detours
  for health below 30 and when out of ammo, holding the place.
- Page (one self-contained HTML page, MCP Apps host handshake, sync loop with growing pauses, the controls "Let Claude
  play", "Hide the guide", "Help me", "Play for me", fullscreen) and Cloudflare Worker with one Durable Object per
  game (the `doom_*` tools, `doom_sync`, re-delivery of orders, answer timeouts, sessions).

## How it was tested

All tests are in `src/test/` and run by `src/test.sh`. IWADs come from `IWAD1`/`IWAD2`, else `~/spec/iwads/`.

| Test | What it checks |
|---|---|
| `tools/lint.py` | every function carries `;; spec NN §x`, `;; VARIANT-companion §x` or `;; glue` |
| `test/demos.test.mjs` | all 8 recordings of both IWADs play to their end with the known tic counts (a desync changes them); pictures every 300 tics go into contact sheets (`test/out/demo_*.png`), which were looked at: 3D view, status bar, border |
| `test/companion.test.mjs` | engine with a simulated clock: the world stands still between orders; a key ends a takeover mid-move; a 350-tic order ends in time when woken once per second; every tool focused and unfocused |
| `test/worker.test.mjs` | the Worker module in Node with stand-ins for assets and the Durable Object: MCP methods, schemas, argument checks, delivery/answer/re-delivery, timeouts, sessions |
| `test/page.test.mjs` | headless Chrome over the DevTools pipe, a stand-in host with a sandboxed frame and the content policy, the real Worker module of `dist/`; the WAD request goes over CDP to the Worker. Every tool with and without focus; a screenshot before any click; a key ends a takeover; the world stands still between orders; a 350-tic order answers after 10 s when the page is woken only once per second; an order whose delivery and whose answer were each lost once still ends well; the same key reports at the same tics give the same pictures in the page as in `play.mjs`; Claude's E1M1 play-through given again through Worker and page finishes the level |
| `test/claude.test.mjs` | replays Claude's E1M1 play-through (`test/claude-e1m1.json`) in Node |
| `test/autopilot.test.mjs` | the autopilot with "finish" again and again on E1M1 and E1M2, skill 3 |

As the last step, the repository was cloned afresh, `./build.sh` was run in the clone, and `test/page.test.mjs` passed
with that clone's `dist/`.

Independent review agents went through chapters 00–16 (in groups), VARIANT and BUILD against the code; their real
findings were fixed (among others: the item pickup flag test, the item respawn queue overlapping the thinker list,
par times, floor movers in saved games, the DEHACKED string marker, the music pause flag, the "nothing to stop"
answer, busy orders being queued instead of refused, the hold point between orders, detour thresholds, "clear the
area", exit lines in the shortened report, monsters after the player being cut from the things list).

## Speed

`play.mjs -timedemo` in Node 22, with a full picture every tic: 2,600–3,300 tics per second (E1M6 demo: 7,117 tics in
2.1 s), i.e. about 0.3–0.4 ms per tic including rendering. A report with its JSON takes well under 1 ms; a route
search over a whole level a few ms. The page runs at 35 tics per second and draws at the display's frame rate.

## Claude's test games

Played with `test/claude-cli.mjs` (one order per call, only the answers and pictures of the tools), E1M1, skill 3:

| Player | Orders | Tics | Health at the end | Result |
|---|---|---|---|---|
| Claude (Sonnet), first try, before the fixes below | 97 | ~1,530 | 15 | not finished: two doors "wouldn't open", lost in dead ends |
| Claude (Opus), after the fixes | 69 (65 moves, 4 looks) | 1,714 | 37 (lowest 13) | **finished**; 10 kills, shotgun found |

Where the players got stuck, and what was changed:
- "degrees to turn" for a door pointed at its nearest point, often a corner, so use hit the wall beside it. Places now
  face the middle of their nearest line.
- A door opened by the first use still showed as "closed door" in room to move; a second use closed it again. Doors
  in the places list now carry a `state` (`opening (using it again closes it)`, `closing`, `open`), and the
  `doom_move` description says to press use once and wait.
- An imp that was attacking was cut from the things list by 32 nearer bonus items. Monsters that are visible or after
  the player now always keep their place.
- The move description now gives measured distances (8n units walking, 16n running, strafing 8n/13n, turning
  3°/4.5° per tic) and uses the report's own key name "degrees to turn".

Remaining difficulty for a player with tools only: straight-line distances to places go through walls, so finding
the way around takes looking at pictures; the guide (`doom_guide`) shows the route but wasn't used in these games.

## Autopilot results

E1M1, skill 3: finished with "finish" given 2 times (1,205 tics, health 92 at the end, no deaths; `test/autopilot.test.mjs`).

E1M2, skill 3, carrying on from E1M1 as in `test/autopilot.test.mjs`: finished after 79 orders (40,790 tics of
orders, 6 deaths, each followed by a use-move to start the level again; health 44 at the end). The level needs the red
key from a ledge in the south, which is full of monsters, then the yellow key from a pillar lowered by a switch.
Most deaths happen in the south part with only fist and pistol. Started directly on E1M2 (`-warp 1 2 -skill 3`), it
finished after 13 orders (8,429 tics, no deaths, health 57). The test allows 120 orders per map. Fixes needed on the
way: doors thinner than a route cell (8-unit doors) were never opened; doors given up on and lines already used are
now tried again when nothing else is left; a lift line in the middle of a lift no longer sends it down again and again.

## What is missing

- Music (not required) and multiplayer over the network (recordings with several players do play).
- Recording while starting with `-loadgame`; `-dup` repeating the pause and save buttons; chat macros and some other
  rarely used settings; `modifiedgame` is never set; no fatal error for a map without a player start.
- Most version rules of Doom 1.2, Chex Quest and Final Doom (chapter 16) beyond what the two Freedoom IWADs need;
  the `introa` demo lump variant.
- Some small UI details reported by the reviews (none affecting the game state).
- Review points left open: a goal that is refused can still change the guide's target; a guide to the exit ends
  with "the level ended" rather than "reached"; the missile check uses a 45° view test; door places have no
  "does" text (only "state"); the hint is cut by bytes, not characters; the intermission report gives only health;
  in a hold the autopilot doesn't pick up health or ammo lying within 64 units; recordings always use version
  109 when recording.

## Ambiguities and decisions

| Where | Question | Decision |
|---|---|---|
| VARIANT §3.1 | "degrees to turn" to a place: to which point of a line? | to the middle of the nearest line of the place (distance stays to its nearest point), so that facing it lets use and shots reach it |
| VARIANT §3.1 | the written form of the report belongs to the build | added `state` for doors (opening/closing/open), since a moving door can't be told from a closed one otherwise |
| VARIANT §3.1 | a build may limit the length | at most 32 things (monsters that are visible or after the player first), 8 places plus all exit lines, 20 events; the report says what it left out |
| VARIANT §4.3 | the look of the trail is free | brightness from a table of palette colors blended toward white (up to 8/24), fading to 0 at 512 units, plus a pulse every 128 units |
| VARIANT §6.3 | "known" health, ammo and weapon items | every such item still in the level that the route can reach |
| VARIANT §6.3 | doors that open only from one side (spec 08: manual doors only from the front) | the route treats a door as passable from both sides; when the autopilot finds no line to use from where it stands, or the door doesn't open within 175 tics, that door counts as a wall for this level |
| VARIANT §6.3 | lifts that sink again when crossed (WR lift lines on the lift itself) | the autopilot waits on a moving floor only while it rises, and walks off when it starts sinking from the top or stands still |
| VARIANT §5.3 | a game order while another runs | refused by the engine with its sentence (the page doesn't queue it) |
| VARIANT §5.6 | the first click on the page catches the mouse (pointer lock) | during a takeover or the standstill after one it also counts as the player's button |
| VARIANT §2 | when may a hold begin | only after the first complete picture of the level (after the melt), so the first look always shows the level |
| BUILD | "play the first level as Claude would" | done by a Claude agent and by Claude itself through `test/claude-cli.mjs` (same engine, simulated clock, world held between orders); the recorded orders are then given again through the real Worker and page in Chrome |
| spec 14 | par times of Doom II and episode 4 | from the table, stored divided by 5 |
