# Freedoom engine in GPU shaders (WGSL), playable in the browser

| Input | Value |
|---|---|
| Spec | doom-spec `c8753c2cdc8830ff00b94a87498bb6294b6043fb` |
| Variant | none, the game as specified |
| Model | `claude-opus-5-5` |
| Agent | Claude Code 2.1.347, sandbox of doom-spec `tools/sandbox` |
| Tools | node 22, python3, Chrome (headless) for testing |
| Budget | $80 |

## Context

This build is part of a research project on spec-driven development: can a written behavior description alone, with no source code, be turned into working programs on very different platforms? The spec describes the behavior of id Software's GPL-released DOOM engine (version 1.9); it is derived from that GPL source and is itself under GPLv2. Your program is GPLv2 too. The engine gets its own name; don't call it DOOM.

No protected assets are used or shipped. All pictures, sounds, music and levels come from the Freedoom 0.13 game files (BSD license, made by the Freedoom project), and even those stay outside your program: nothing from any game file is baked into the shaders, the scripts or the page. The engine reads the game file at run time, from a file served next to the page.

## Task

Build an engine for the Freedoom game files as a web page whose game runs on the graphics card, with WebGPU. The page is embedded in an article, so readers start it with one click and play.

Language rules:
- All engine logic (simulation, random numbers, 3D renderer, status bar, menus, sound mixing and sound-start logic) is WGSL that you write by hand, running in compute shaders with the game state in storage buffers. Do not compile it from another language and do not write a transpiler for it.
- JavaScript is only glue: load files, decode lumps into flat arrays, pass input in, dispatch shaders, put the picture on a canvas, play the mixed samples. No simulation, rendering or random-number logic in JavaScript. No libraries.
- Scripts may only concatenate WGSL files, substitute named constants and turn data/*.json into arrays.

Limits of the platform:
- It must run on ordinary readers' computers: current Chrome, Edge and Safari, with integrated graphics, on Metal, Direct3D 12 and Vulkan. Use at most 8 storage buffers per shader stage and no optional WebGPU features. Stay inside the default limits for everything else too, or check the adapter's limit and say clearly on the page what is missing.
- Shader compilers inline every function and get slow or fail on very large shaders. Split the work into several pipelines of moderate size, compile them with createComputePipelineAsync, and show progress while they compile. Aim for a start in under 15 seconds on a normal computer.
- A single dispatch must stay far below the time after which a browser resets the GPU (about 2 seconds), also while a level loads. Every loop needs an upper bound.
- WGSL is checked more strictly in browsers than in native tools. Test with Chrome itself.
- The page is static files only, in dist/, with relative paths: index.html, scripts, shaders, and freedoom2.wad next to it, loaded with fetch. No other network access. It must work inside an iframe of any size.

The page:
- It shows a still start screen with a "Play" button and the controls. Nothing big is loaded and no sound plays before the click.
- The picture scales to the frame with the 4:3 look, at 35 tics per second. Keyboard controls; keys go to the game only while it has the focus, and Esc never traps the reader. Pause when the page is hidden.
- On a device without WebGPU it says so in one sentence.

Required, in this priority order:
1. The game, exactly as specified, including the recordings inside the game file (chapter 12) and the title loop. Every recording must play to its end the way it was recorded: if a player walks into walls, stands around dead or shoots at nothing for long, a rule is wrong somewhere. Find it by checking the rules of each chapter against your code.
2. The 3D renderer, status bar, menus and level-end screens per spec/09 and spec/10.
3. dist/, ready to publish (the game file is added at publishing).
4. Sound effects (Web Audio).

Testing: the machine has no graphics card, but Chrome's software GPU runs WebGPU correctly and slowly. These options work: `google-chrome --headless=new --no-sandbox --enable-unsafe-webgpu --use-webgpu-adapter=swiftshader --enable-unsafe-swiftshader`. Run long tests in the background, look at pictures you save as PNG, and judge speed with care, because a real graphics card behaves differently.

Read ~/spec/README.md first. You have nothing else: no source code, no reference implementation, no reference outputs, and no internet except the model API. The spec is authoritative: where it differs from what you know about the original engine, follow the spec. Work in the current folder (git init and commit as you go).

When you are done, write REPORT.md: what is implemented, how you tested it, how fast it runs, the limits it needs, anything in the spec you found ambiguous or contradictory (section and your decision), and how to play. Stop when everything required is complete and self-checked.

## Artifact

The source code is in `src/`. REPORT.md in it says how to build and start the game.
