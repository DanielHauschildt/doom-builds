# Paint DOOM, in GPU shaders (WGSL), for the browser

| Input | Value |
|---|---|
| Spec | doom-spec `1936b1c38eb2911215a97a18ffaa16d1515b1976` |
| Variant | `variants/paint.md` |
| Model | `claude-opus-5-5` |
| Agent | Claude Code 2.1.347, sandbox of doom-spec `tools/sandbox` |
| Tools | Rust 1.100.1 with wgpu 25 (native host), Google Chrome 159 (WebGPU) |

## Task

Build a complete engine in WGSL compute shaders for the DOOM variant specified in ~/spec (read-only). VARIANT.md holds the new rules and wins over everything else. It builds on VARIANT-views.md, which wins over the base game in spec/00-16. Read ~/spec/README.md first. You have nothing else: no source code, no reference implementation, no reference outputs, and no internet except the model API. The spec is authoritative: where it differs from what you know about DOOM, follow the spec. Rust crates are available offline only from the vendored set listed in ~/crates/Cargo.toml (use exactly those versions).

The same shaders run in two thin hosts: a web page (HTML and JavaScript, WebGPU), where people play, and a native command-line program (Rust with wgpu), which is used for checks. Work in the current folder (git init and commit as you go).

Language rules:
- All engine logic (simulation, renderer, status bar, HUD, menus, automap, sound mixing and sound-start logic, state hash) is WGSL that you write yourself, running in compute shaders with the game state in storage buffers. Do not compile it from another language and do not write a transpiler for it.
- The hosts may read and write files, parse the command line or the page address, load the WAD, DEHACKED and data/*.json bytes into buffers (decoding lumps into flat arrays is allowed), pass on input, dispatch shaders, read results back, show pictures and play the mixed sound. No simulation, rendering or random-number logic in a host.
- Scripts may only concatenate WGSL files, substitute named constants, turn data/*.json into arrays and put the page together.
- The native program is a cargo project with binary name doom-rs. Shaders and tables are inside the binary, so it runs from any folder.

About the GPUs: here both hosts run on software GPUs, so batch tics per submission and keep readbacks few. Players have real GPUs of laptops. Stay within WebGPU's default limits where you can, request only what the adapter offers, and keep a single dispatch short, so that a laptop's driver doesn't stop it. Chrome's shader compiler is stricter than wgpu's, so check the shaders in Chrome early.

Chrome for testing: `google-chrome --headless=new --no-sandbox --enable-unsafe-webgpu --enable-unsafe-swiftshader --use-webgpu-adapter=swiftshader --allow-file-access-from-files --user-data-dir=<new folder> --remote-debugging-pipe`, with a file:// address. Local network ports are blocked, so there is no local web server and no debugging port. Control the page over the pipe: the DevTools protocol on file descriptors 3 (in) and 4 (out), each message ended by a zero byte. Reading the page with --dump-dom is too early for WebGPU.

Required, in this priority order:
1. Game logic and headless demo playback, exactly as specified, with every command-line option that spec/14 requires (-iwad, -playdemo with a lump or a file, -nodraw, -statehash, -statedump, -maxtics, -framedump, -videoout) and the DEHACKED subset of spec/15. The engine will be scored outside this sandbox by comparing its -statehash output tic by tic against a reference, section K included, for the 8 built-in demos of iwads/freedoom1.wad and iwads/freedoom2.wad (DEMO1..DEMO4), and for 9 recordings made for this variant. Those show painting, diving, surrenders, storms, being covered, giving up and levels won, with all weapons, on several maps and skills. You don't have them, so make recordings of your own that reach all of this, and check every rule of VARIANT.md against what your engine does. This is done with the native program.
2. All four views with the look of VARIANT.md, with -view, also for -framedump and -videoout. There is no reference for pictures. They are judged by eye, by people who watch videos and play the game. So write pictures of many moments in each view, convert them to PNG, look at them yourself, compare them with the rules, and fix what is wrong or ugly. Look at painted floors near and far, the edges of paint, splats on walls and on doors, monsters partly covered and surrendered with their flags, diving, being covered, your shots and theirs, dark rooms, and the texts on the screen.
3. The page: `make-page.sh` writes the folder `dist/` with `index.html` and everything it needs. It must work from any plain web server, under any path, and without special server headers. It loads the IWAD named in the address (`?iwad=<address>`), or `freedoom2.wad` next to the page if there is none, and also lets the player choose a file. The address options `warp`, `skill`, `view` and `demo` do what the command-line options do. Keyboard and mouse (with pointer lock), including diving and the controls of all views, menus, automap, sound, and saved games kept in the browser. It runs at 35 tics per second on a normal laptop GPU and shows a clear message if WebGPU is missing. Check in Chrome that the page gives the same state hashes as the native program for at least two demos, look at screenshots, and test playing with scripted input.
4. Sound effects per spec/11 (the display draws that sounds make matter for the face, even with no audio device), with -audioout <file.wav> writing 11025 Hz stereo s16 audio in sync with -videoout (315 sample frames per video frame), and in the page.

When you are done, write REPORT.md: what is implemented, how you tested it, speed, which device limits the page needs, anything in the spec or the variants you found ambiguous or contradictory (section and your decision). Stop when 1-4 are complete and self-checked.

## Artifact

The source code is in `src/`. These commands, run there, make the game:

```
./make-page.sh          # the page: dist/. Put an IWAD next to it as freedoom2.wad and serve the folder
cargo build --release   # the native program for checks: target/release/doom-rs, start it with -iwad <file>
```
