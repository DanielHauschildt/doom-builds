# Paint DOOM, in Rust, standalone recipe

| Input | Value |
|---|---|
| Spec | doom-spec `b8a3e1c075168c74cb0a4cb70d8075a09d73695a` |
| Variant | `variants/paint.md` |
| Test interface | `checks/state-check.md checks/variants/paint-state-check.md` |
| Model | `claude-opus-5-5` |
| Agent | Claude Code 2.1.347, sandbox of doom-spec `tools/sandbox` |
| Tools | Rust 1.100.1, SDL2 2.32.10 |

## Task

Build a complete engine in Rust for the DOOM variant specified in ~/spec (read-only). VARIANT.md holds the new rules and wins over everything else. It builds on VARIANT-views.md, which wins over the base game in spec/. Read ~/spec/README.md first. TEST-INTERFACE.md describes output the program must also be able to write, for testing outside this sandbox; it is not part of the game. You have nothing else: no source code, no reference implementation, no reference outputs, and no internet except the model API. The spec is authoritative: where it differs from what you know about DOOM, follow the spec. Rust crates are available offline only from the vendored set listed in ~/crates/Cargo.toml (use exactly those versions, or none).

Work in the current folder (a cargo project, binary name doom-rs; git init and commit as you go). Keep the game, the drawing and the window separate, so that the game and the drawing don't depend on SDL2 and could later also run in a browser.

Required, in this priority order:
1. Game logic and headless demo playback, exactly as specified, with every command-line option that TEST-INTERFACE.md requires (-iwad, -playdemo with a lump or a file, -nodraw, -statehash, -statedump, -maxtics, -framedump, -videoout) and the DEHACKED subset of spec/15. The engine will be scored outside this sandbox by comparing its -statehash output, section K included, tic by tic against a reference: for the 8 built-in demos of iwads/freedoom1.wad and iwads/freedoom2.wad (DEMO1..DEMO4), and for 9 recordings made for this variant. Those show painting, diving, surrenders, storms, being covered, giving up and levels won, with all weapons, on several maps and skills. You don't have them, so make recordings of your own that reach all of this, and check every rule of VARIANT.md against what your engine does.
2. All four views with the look of VARIANT.md, with -view, also for -framedump and -videoout. There is no reference for pictures. They are judged by eye: by people who watch videos and play the game. So write pictures of many moments in each view, convert them to PNG, look at them yourself, compare them with the rules, and fix what is wrong or ugly. Look at painted floors near and far, the edges of paint, splats on walls and on doors, monsters partly covered and surrendered with their flags, diving, being covered, your shots and theirs, dark rooms, and the texts on the screen.
3. A playable SDL2 window with keyboard and mouse, including diving, the controls of all views, menus, automap and saved games. Test it with scripted input. People will play it, so it must run smoothly at 35 tics per second in every view.
4. Sound effects per spec/11 (the display draws that sounds make matter for the face, even with no audio device), in the window and with -audioout <file.wav> writing 11025 Hz stereo s16 audio in sync with -videoout (315 sample frames per video frame).

When you are done, write REPORT.md: what is implemented, how you tested it, speed of each view, anything in the spec or the variants you found ambiguous or contradictory (section and your decision). Stop when 1-4 are complete and self-checked.

## Artifact

The source code is in `src/`. This command, run there, makes the game:

```
cargo build --release   # needs SDL2. The game: target/release/doom-rs
```

Start it with `-iwad <file>`.
