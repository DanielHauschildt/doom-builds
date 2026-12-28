# Companion as an MCP app, second build

Build `heldout-companion-mcp`, spec f4d7c6e, **one try, no message to the agent**, source unchanged. $107.13 (list price), 347 min,
2.18 M output tokens. The agent used helpers of its own for the review and a test game.

| Checked | Result |
|---|---|
| Its own tests | all pass, unchanged, with `IWAD1`/`IWAD2` set |
| Recordings | all 8 run to the end, in step with the reference pictures |
| Pictures | 90 % are identical to the reference in every pixel. The 3D view differs clearly (more than 150 pixels) in 602 of 38,889, 1.5 %: things show through a wall. The worst one differs in 9 % of its pixels |
| Page with the real server (`wrangler dev`, no translation) | works at the first try: look, guide, moves, speed, stop, world stands still, a click ends the takeover, permission, buttons |
| Autopilot, E1M1, skill 3 | finished in two orders, in the page through the real server and in its own test |
| Autopilot, E1M2, skill 3, going on from E1M1 | its own test: finished, but with 79 orders, 40,790 tics and 6 deaths |
| Report | 5,928 to 5,985 characters |
| First picture without the focus | shows the level |

Not checked: inside Claude itself, sound by ear. There is no music (not required).

## Things through walls: the same mistake in both builds

The first build had exactly the same 602 pictures. Both agents wrote this in WebAssembly text (`20_render.wat`, end of a wall part):

    (i32.and (i32.or (i32.and $sil 2) $maskedtexture) (i32.eqz ...))

`i32.and` works on bits. The flag gives 2, `i32.eqz` gives 1, and 2 AND 1 is 0. So the upper limit of a wall is never kept, and things
behind it are drawn. The spec isn't wrong; this is a trap of the language, so the hint belongs in `BUILD.md` of builds in WebAssembly text.
Checked in a scratch copy: with the flag turned into 0 or 1, no picture differs clearly, 99.5 % are identical and the largest difference is 45 pixels.
