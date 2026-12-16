# doom-builds

Code generated from the specification in the private repo `doom-spec`. The two are kept apart on purpose:
`doom-spec` holds the recipe, the reference hashes and the scoring tools, and this repo holds every engine built from it.
**Never give this repo to a build agent.** Agents get only a copy of `doom-spec/spec` (see `doom-spec/tools/sandbox`).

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

`heldout-*` folders stay exactly as the agent committed them. Scores: `doom-spec/results/scoreboard.md`.

The scripts expect both repos side by side; set `DOOM_SPEC` if `doom-spec` is elsewhere. `bin/` and `transcripts/` are local only.
License: GPLv2, see `LICENSE-GPLv2.txt`.
