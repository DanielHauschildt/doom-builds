# doom-builds

Every DOOM engine that an agent built from the DOOM recipe, with the exact inputs of each build.
The recipe (spec, data, variants and tools) is public at [DanielHauschildt/doom-recipe](https://github.com/DanielHauschildt/doom-recipe).
How and why: [Can it generate DOOM?](https://danielhauschildt.com/posts/20261221152000-can-it-generate-doom/)

**About the spec commits.** Each `BUILD.md` names the commit of `doom-spec`, the private working repo of the recipe, that the build was made from.
`doom-recipe` is a cleaned export of it with its own history, so those commit ids are not in it; its tags `spec-v1` to `spec-v9`
are the published spec versions. The reference hashes and the scoring checks stay private, so that no build agent can see them.

Four steps: **spec → variant → build → artifact** (`doom-spec/variants/README.md`). Spec and variant are in `doom-spec`. Each folder here is
one build with its artifact:

- **`BUILD.md`**: the technical side. It names the variant, the commit of `doom-spec`, the language, the tools, the task, and the command that
  makes the game.
- **`src/`**: the source code that an agent wrote from build, variant and spec, unchanged. The game is made from it and isn't stored.

**To build a game again**, copy its `BUILD.md` to a new folder, such as `heldout-views-2/`, commit it, and run
`doom-spec/tools/start-build.sh views-2 <new user>`. A fresh agent gets `BUILD.md`, the variant, the spec and the Freedoom IWADs, and nothing else.
The code will differ each time. The behavior must not, and the state check of the spec shows whether it does.

**For a new game**, write its behavior in `doom-spec/variants`, then a `BUILD.md` that names it.

**Never give `src/` to a build agent.**


| Folder | What |
|---|---|
| `heldout-{rust,wat,wgsl,forth}` | Zero-shot sandbox builds from the spec alone |
| `heldout-{superhot,necromancer,noir}` | The same, with one override chapter |
| `heldout-{fortran,prolog}` | Zero-shot sandbox builds from spec v3 |
| `heldout-plain-monsters` | Rust, from a spec with the monsters chapter in plain words |
| `heldout-pure-spec` | Rust, from the pure spec: behavior only, no code in it |
| `heldout-changed` | Rust, from the pure spec with 28 changed rules (doom-spec `tests/changed-rules`) |
| `heldout-views` | Rust, from the pure spec with the override Views: third person, isometric and from above |
| `heldout-{noir,colorwar}-fortran` | The variants Noir and Color War in Fortran |
| `heldout-{doom,noir,colorwar}-web` | The original game, Noir and Color War in GPU shaders, with a page for the browser |
| `heldout-fast` | Rust, the original game, as fast as possible on one named machine |
| `heldout-fast-relaxed` | Rust, as fast as possible, with the variant relaxed-display (same game, looser pictures) |
| `heldout-colorwar` | Rust, the variant Color War: shoot color, monsters surrender. All four views |
| `heldout-{superhot,necromancer}-v3` | The two overrides, rebuilt from spec v3 |
| `heldout-rattle` | Rattle, the Rust dialect (Hellgate) |
| `heldout-rattle-rt` | Plain Rattle (`.rt`) with machine-checked proofs (Rattlebones) |
| `heldout-blood` | Blood (blood-lang.org): effects at the edges, overflow traps (ichor) |
| `heldout-blood-fast` | Blood, the original game, as fast as possible on one named machine, no window (ichor-fast) |
| `heldout-zerolang` | zerolang: x86-64 machine code typed as hex, checked by the zerolang verifier, terminal and X11 (Zerodoom) |
| `heldout-speedrun` | Rust, the variant Speedrun: a ghost of your best run (Ghostrun) |
| [`heldout-companion-mcp`](heldout-companion-mcp/README.md) | WebAssembly text, the variant Companion: DOOM as an MCP app, Claude guides and plays. One try. **Play it in Claude:** its README says how to run it on your computer |
| `heldout-control` | Control built **without** the spec, from the model's memory |
| `rust` | Development build, tuned against the reference. Not proof of anything |
| `play-wgsl`, `play-superhot` | Playable copies with hand-made changes. Not scored |

`rust` and the two `play-*` folders break the rule and can't be rebuilt this way; their `BUILD.md` says why. `src/` in the `heldout-*` folders stays exactly as the agent committed it. 

The scripts expect both repos side by side; set `DOOM_SPEC` if `doom-spec` is elsewhere. `bin/` and `transcripts/` are local only.
License: GPLv2, see `LICENSE-GPLv2.txt`.

**To play a Rust build on another computer**, run `./package.sh colorwar colorwar-doom.zip`, copy the file there, unpack it and start `./play.sh`.
