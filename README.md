# doom-builds

Code generated from the specification in the private repo `doom-spec`. The two are kept apart on purpose:
`doom-spec` holds the recipe, the reference hashes and the scoring tools, and this repo holds every engine built from it.

Each build is a folder with two things:

- **`BUILD.md`**, the only input besides the spec: which version of the spec, which extra rules or behavior, which language, and the task.
- **`src/`**, everything the agent made from it, unchanged.

**To rebuild a game**, copy its `BUILD.md` to a new folder, such as `heldout-views-2/`, commit it, and run
`doom-spec/tools/start-build.sh views-2 <new user>`. A fresh agent gets `BUILD.md`, the spec version named in it and the Freedoom IWADs, and
nothing else. The code will differ each time. The behavior must not, and the state check of the spec shows whether it does.

**For a new game**, write the new behavior as a chapter in `doom-spec/spec/overrides`, then a `BUILD.md` that names it.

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
| `heldout-{superhot,necromancer}-v3` | The two overrides, rebuilt from spec v3 |
| `heldout-control` | Control built **without** the spec, from the model's memory |
| `rust` | Development build, tuned against the reference. Not proof of anything |
| `play-wgsl`, `play-superhot` | Playable copies with hand-made changes. Not scored |

`rust` and the two `play-*` folders break the rule and can't be rebuilt this way; their `BUILD.md` says why. `src/` in the `heldout-*` folders stays exactly as the agent committed it. Scores: `doom-spec/results/scoreboard.md`.

The scripts expect both repos side by side; set `DOOM_SPEC` if `doom-spec` is elsewhere. `bin/` and `transcripts/` are local only.
License: GPLv2, see `LICENSE-GPLv2.txt`.
