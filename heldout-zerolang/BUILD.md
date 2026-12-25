# Freedoom engine in zerolang (x86-64 machine code as hex, checked by the zerolang verifier)

| Input | Value |
|---|---|
| Spec | doom-spec `29f9bd487eb945a8693b523e10d1fd7ba03b2439` |
| Variant | none, the game as specified |
| Model | `claude-opus-5-5` |
| Agent | Claude Code 2.1.358, sandbox of doom-spec `tools/sandbox` |
| Budget | $200 |
| Tools | zerolang 0.18.0 (vercel-labs/zerolang, release binaries `zero` and `guest-exec`) in `/opt/zerolang/bin`; its skill, docs, examples and catalog from tag v0.18.0 in `/opt/zerolang/share` |

## Task

Build a complete Freedoom engine in zerolang from the specification in ~/spec (read-only). Read ~/spec/README.md first. You have nothing else: no source code, no reference implementation, no reference outputs, and no internet except the model API.

zerolang is not a language: the program is Linux x86-64 machine code that you write as hex bytes in `.hex` files, and the `zero` tool verifies it (two decoders, control flow, loop termination, memory bounds, stack, allowed system calls) and runs it in its guest. Learn it from the files, not from memory: `export PATH=/opt/zerolang/bin:$PATH ZEROLANG_SKILLS_DIR=/opt/zerolang/share/skills`, then `zero skills get zerolang`, `/opt/zerolang/share/README.md`, the docs in `/opt/zerolang/share/content/docs`, and the examples (`render3d` writes a picture) and catalog bundles in `/opt/zerolang/share`.

The rules:
- Every instruction of the program is a byte you wrote in a `.hex` file, or an unchanged verified catalog bundle. No assembler, compiler or linker, and no script that produces instructions.
- Data that the spec gives as tables (spec/data) may be turned into data bytes by a script of yours; keep that script.
- The game is one zerolang project (or several that you explain), and `zero verify` and `zero test` accept it. Keep the verifier's checks on; where you need a documented exception, say which and why.
- The program uses only system calls that its project declares.

Work in the current folder (git init and commit as you go).

Required, in this priority order:
1. The game, exactly as specified: game logic, playing recordings (-playdemo, -timedemo, -nodraw), and the DEHACKED subset of spec/15 as far as the IWADs need it. Every recording inside the two game files must play to its end. Check the rules of each chapter against what your program does.
2. The software renderer, status bar and HUD per spec/09 and spec/10, and a way to write the picture of given game tics to files (for example PPM or PNG in an output folder) when run with `zero run-elf`.
3. Visuals you can play: the program also runs outside the guest as a normal static Linux executable, and then shows the game and takes the keyboard. First in a terminal (raw keyboard input, the picture drawn with 24-bit colour escape codes), then, as time allows, in an X11 window by speaking the X11 protocol over its Unix socket (no libraries). Menus and automap as far as time allows.
4. Recording games (-record) and sound effects per spec/11 (the display draws that sounds make matter for the face, even with no audio device).

When you are done, write REPORT.md: what is implemented, how big the program is (bytes, instructions), how you tested it, what the verifier refused and how you fixed it, which verifier exceptions you used, anything in the spec you found ambiguous or contradictory (section and your decision), and how to verify, run and play it. Stop when 1–3 are complete and self-checked.

## Artifact

The source is in `src/`: the `.hex` files and the zerolang project. REPORT.md in it says how to verify, run and play the game.
