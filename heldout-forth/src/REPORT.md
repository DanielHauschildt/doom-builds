# DOOM engine in Forth: report

About 5,500 lines of Forth in `src/`, for gforth 0.7.3 (64-bit). All engine logic and file I/O is Forth, with no C
interface. Python is used only to turn `data/*.json` into tables (`tools/gen_tables.py` → `gen/`) and to check output.

**The main limit of this report:** there was no reference implementation or reference output. Every check below is a
self-check. Equality with the original, for state hashes and for pixels, has *not* been confirmed.

## Implemented

| Priority | State |
|---|---|
| 1. Simulation, headless demos | Complete, with all options of ch. 14, the IWAD `DEHACKED` subset of ch. 15 and the version rules of ch. 16 (`-gameversion`) |
| 2. Renderer, status bar, HUD | Complete: BSP, walls, floors and ceilings, sky, sprites, fuzz, palettes, border, all view sizes, low detail; `-framedump`, `-videoout` |
| 3. Sound effects | Complete: channels, priorities, distance and stereo, `M_Random` calls, mixer; `-audioout` |
| 4. Front end | Playable in a 24-bit colour terminal: menus, automap, intermission, finale texts, cast call, title loop, cheats |

**Not implemented:** savegames (the load and save menu entries show a message), music (effects only), sound
in the terminal (only `-audioout` is audible), demo recording, network play, PWADs (`-file`), config file. The quit
prompt is one text of my own instead of the original list. The `Cheat` block in DEHACKED is ignored, as ch. 15 allows.

### Use

    ./doom-forth -iwad freedoom1.wad -playdemo DEMO1 -nodraw -statehash out.txt
    ./doom-forth -iwad freedoom1.wad -playdemo DEMO1 -videoout v.rgb -audioout a.wav
    ./doom-forth -iwad freedoom2.wad -warp 1 -skill 4        # play in the terminal

Extra options: `-screenblocks 3..11 -detail 0|1 -gameversion V -nodeh -warp -skill -fast -respawn -nomonsters`.
Terminal keys: arrows/WASD move, Ctrl or F fire, Space/E use, 1–8 weapons, R run on/off, P pause, Tab map, Esc menu,
Ctrl-C quit. A terminal of 160×51 characters or larger is best.

## Tests

| Check | Result |
|---|---|
| All 8 demos play to the end marker with the line counts of the spec (`tools/alldemos.sh`) | 7117/7089/6042/3136 and 2664/5444/2743/4662, all equal |
| Same demos with video and audio (`tools/rendercheck.sh`) | all 8 hash files identical to the `-nodraw` ones; frames = lines − 1; audio = 315 × frames |
| Deliberate errors at places where the spec names the first differing tic | first difference at exactly those tics: 5098 (freedoom2 DEMO2), 18 (freedoom2 DEMO1), 5177–5188 (freedoom1 DEMO2) |
| Spec reference values (`tests/unit.fs`) | 54 checks, 0 failures |
| `-nodeh` | every demo diverges; see ambiguity 2 |
| `-framedump 500` against `-videoout` | identical to video frame index 499, the frame of that tic |
| `-statedump`, demo from a file, fresh clone in another directory | valid JSON; hashes identical |
| Frames for `-screenblocks` 3–11 × `-detail` 0/1, and contact sheets of the demos | checked by eye only |
| Level exits, intermission, finale, cast, automap, menus (`tests/flow.fs`) | checked by eye only, on MAP06, MAP30, E1M3, E3M8 |
| Terminal play through a pseudo-terminal (`tests/pty_play.py`) | title, new game, moving, firing, map and quit work; 35 fps. Never played by a person in a real terminal |

Speed on this machine, 8 demos in parallel: headless all done in 28 s; with video and audio about 100 frames/s each.

Not covered by the demos, so less certain: monsters, items and specials that no demo uses, `-gameversion` values other
than the default, `-fast`, `-respawn`, `-nomonsters`.

## Ambiguities and contradictions in the spec

1. **Ch. 14, example line** `1205 E1M1 1204`. With the hash taken after the ticker and before `gametic` is
   incremented, gametic is *smaller* than leveltime. I followed the text: the first line is gametic 0, leveltime 1.
2. **Ch. 15, "Affects sync?" and Verification.** The fullbright frame changes are marked "no (rendering only)" and
   `-nodeh` is said to diverge at the first super shotgun shot. But `mobj.frame` is hashed (ch. 14, M), so the hash
   differs as soon as a patched monster frame appears, even in freedoom1, which has no super shotgun
   (DEMO1, line 90: one object, frame 32773 against 5). There only section M differs, so play is unaffected. The raw
   value with bit 0x8000 is hashed.
3. **Ch. 14, "exactly one frame per hashed tic"** against "no frame for the first tic of a level". The second, more
   specific rule wins: N lines give N − 1 frames. `-audioout` skips the same tic so that it stays in sync.
4. **Ch. 16 §16.8 and ch. 13 against earlier chapters** (P_ZMovement, `numspechit` ending at −1, stairs with
   crush 10, next-highest-floor, and others). Ch. 16 and 13 win, as ch. 16 says.
5. **Ch. 11 §11.5.2 (linuxdoom mixer) against §11.5.1, §11.5.3 and §11.5.4 (DMX behaviour).** I used the volume and
   pan formulas of 11.5.2 with the recommended DMX behaviour: sample rate honoured, 16 padding samples skipped at each
   end, voices stop and update, no pitch shift. The `M_Random` calls are always made. The mixer works in blocks of 315
   frames, not 512, as ch. 14 and the task need. 3 channels are used.
6. **Screen melt and `M_Random`.** The melt takes its random numbers at the first *displayed* frame, so after the second
   tic. This shifts the status bar face. Only the last frame of a tic counts for the video, so the melt itself does
   not appear there.
7. **Ch. 9, reads past the end of a patch or texture column.** The original reads whatever memory follows. I return
   zeros, so single pixels can differ from the original there.
8. **Ch. 10, erasing HUD text.** I redraw the border behind the text every frame instead of tracking when it is needed.
   I expect the same picture.
9. **freedoom2 DEMO3** has extra bytes after the end marker. They are ignored.
