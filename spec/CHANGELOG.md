# Spec changelog

Every spec fix found by a build's desync goes here: date, build, demo, tic, section, cause, fix.

## Rust build — spec issues

Found while building `builds/rust` (doom-rs) from the spec. Format: tic / section / what was unclear / what I did.

1. **freedoom2 DEMO1, tic 18, section T (ch05 P_TryMove, ch14 T).** ch05 writes the special-line
   loop as `while numspechit > 0: numspechit--` and calls the C value of −1 afterwards
   "harmless because every user resets it first". But `numspechit` is hashed at the end of
   section T, and the reference shows −1 after every successful non-teleport `P_TryMove`
   (C `while (numspechit--)`). Fix: emulate the post-decrement exactly (leave −1). With this
   change freedoom2 DEMO1 went from 18 to all 2664 tics.
2. **freedoom2 DEMO2, tic 5098, section M (ch04 P_ZMovement).** The spec negates `momz` of a
   skull-flying lost soul *before* the `momz < 0` landing test (a real bounce). The reference
   keeps that order only for Ultimate DOOM (retail, freedoom1); for DOOM II / v1.9 the
   negation happens *after* `momz` was zeroed and `z := floorz`, so a charging soul that hits
   the floor ends with `momz = 0` (no bounce). Located by brute-forcing single-field changes
   against the reference M hash (mobj 397 `momz`: 0 vs 16384). Fix: bounce-before only when
   `gamemode == retail`, otherwise negate after the landing code.
3. **freedoom1 DEMO2, tics 5177–5188, section T (ch08 §8.3 EV_BuildStairs, ch13 #25).** The
   spec (and the coordinator note) say the unset stair fields are zero. The reference T hash
   only matches with `crush = 10` for every stair step (type, newspecial, texture = 0); found by
   brute-forcing the stair thinker fields against the reference hash at tics 5177, 5186 and
   5188. Fix: stair floors get `crush = 10`. Consequence: rising stairs call
   `P_ChangeSector(sector, true)` (they can damage things), but since `crush != 1` a blocked
   step still backs off. The spec should state this value (or the reference should zero it).
4. **ch08 / ch14 T: mover enum values.** ch14 hashes `type` of doors, floors and ceilings "as
   their integer value", but the spec never lists the numeric values of `vldoor_e`, `floor_e`
   or `ceiling_e` (plats are listed in §10). I used the linuxdoom declaration order: doors
   normal=0, close30ThenOpen, close, open, raiseIn5Mins, blazeRaise, blazeOpen, blazeClose;
   floors lowerFloor=0, lowerFloorToLowest, turboLower, raiseFloor, raiseFloorToNearest,
   raiseToTexture, lowerAndChange, raiseFloor24, raiseFloor24AndChange, raiseFloorCrush,
   raiseFloorTurbo, donutRaise, raiseFloor512; ceilings lowerToFloor=0, raiseToHighest,
   lowerAndCrush, crushAndRaise, fastCrushAndRaise, silentCrushAndRaise. All 8 demos agree.
5. **ch08 §2 vs ch13 #9: P_FindNextHighestFloor.** ch08 gives the linuxdoom stop-at-20 rule,
   ch13 the DOS 22-entry rule. Used ch13 (it says it wins). No demo exercises it.
6. **ch08 §16 quirk 14: EV_VerticalDoor aliasing.** Described via byte offsets of the DOS
   struct layout. Implemented as a field map: `door.direction` read/written on a ceiling →
   `speed`, on a floor → `newspecial`, on a plat → `wait`. Not exercised by the demos.
7. **ch08 §8.2 lowerAndChange loop.** When the loop bound (from the reassigned neighbour
   sector) exceeds the original sector's line count, the original reads past the list. I stop
   the loop there. Not exercised by the demos.
8. **ch09 §3.1 R_GenerateComposite, post clipped at the top.** When `originy + topdelta < 0`
   the spec shortens `count` and sets `position = 0`, but does not say where the copied bytes
   come from. I copy from the start of the post data (source pointer not advanced), which
   matches the literal "copy `count` bytes" reading. No Freedoom texture seems affected.
9. **ch14 "Frame output" / ch09 §5: view size for frame dumps.** The spec does not say which
   `screenblocks`/`detaillevel` the reference frames use. I default to the config defaults
   (screenblocks 9, high detail) and added `-screenblocks N` and `-detail 0|1`.
10. **ch14 "Frame output" / ch09 §14: wipe frames.** "Last frame displayed after that tic"
    during a melt is the fully revealed end screen (the melt loop runs until `done`), so I
    skip drawing intermediate melt steps and only consume the 320 `M_Random` calls of
    `wipe_initMelt`.

11. **ch10 §10.1.4 status-bar widgets: "redraw every frame" is not equivalent.** The spec says
    redrawing STBAR plus all widgets each frame gives the same pixels as the incremental
    st_lib drawing. It does not: `STlib_updateMultIcon` erases the *old* patch rectangle by
    copying from the background buffer (screen 4 = STBAR only), so when a weapon number changes
    from grey to yellow the STARMS panel pixels under the old digit's rectangle are replaced by
    STBAR pixels (dark), and the smaller yellow digit is drawn on that. Found with the frame
    reference (freedoom2 DEMO1, arms "3", every frame after the shotgun pickup). I implemented
    the incremental model: refresh = STBAR(+STFB) into screen 4, copy, draw all widgets; otherwise
    numbers erase+redraw, multicons erase old rect + draw when changed, percent signs and
    STARMS only on refresh.
12. **ch09 §6.4 R_ScaleFromGlobalAngle: shift of `anglea`/`angleb`.** The spec says ARITHMETIC
    shift of a signed int (so `angleb = 0x80000000` reads `finesine[-4096] = finetangent[0]`,
    a huge negative value). The reference behaves as an unsigned (logical) shift
    (`finesine[4096]`): with the arithmetic shift a one-column seg whose normal is exactly
    opposite the view direction got scale 64.0 and left a wrong-light column (freedoom2 DEMO1
    frames 254–259). I use `(angle as u32) >> 19`.
13. **ch10 §10.1.2 faceback patch.** "`STFB%d` of `consoleplayer`" is loaded in `ST_Init` at
    startup, when `consoleplayer` is still 0 for `-playdemo`; the demo header's consoleplayer
    is set later. The reference always shows `STFB0` (green) in netdemos recorded from
    player 2/3 (freedoom1 DEMO3/DEMO4, freedoom2 DEMO2: ~0.8 % of pixels in every frame). I
    take the faceback number from consoleplayer at renderer init.
14. **ch09 §3.1 reads past the end of a composite texture block.** The spec defines such reads
    as 0. The reference returns real heap bytes (e.g. the byte right after STEP4's 512-byte
    composite is consistently 40 = 0x28, which looks like the low byte of the next zone block's
    size field 0x228 = 512+40 header). Wall columns of short composite textures (16-high STEP
    textures) read texel 16 or 127 past the block. Not reproducible without emulating the zone
    allocator; left as 0. Remaining freedoom2 DEMO1 differences (33 frames, 1–13 pixels each)
    are all this case.

15. **ch11 §11.4 S_AdjustSoundParams volume rounding.** The spec computes
    `vol := (snd_SfxVolume * ((S_CLIPPING_DIST - approx_dist) >> 16)) / S_ATTENUATOR`, i.e. the
    distance term truncated to whole units first. With that formula a sound at 1183.5 units gets
    vol 0 (rejected, no `M_Random`), but the reference starts it (one extra `M_Random`, the
    status-bar face drifts: freedoom2 DEMO3 frames from ~539, freedoom1 DEMO2 from 800). A scan
    showed the reference matches `((snd_SfxVolume * (S_CLIPPING_DIST - approx_dist)) >> 16) /
    S_ATTENUATOR` computed in 64 bits (no early truncation), with snd_SfxVolume = 64, on all 8
    demos; internal volumes 72..86 with the spec formula fit some demos but not all. Implemented
    the 64-bit form for the normal case; the map-8 formula is left as specified (not exercised).

16. **ch08 §12.4 button countdown sound.** The spec says that when a button timer runs out,
    `sfx_swtchn` is played at the slot's `soundorg` (the front sector's sound origin). The
    reference consumes **no** `M_Random` for this sound in all 3 cases in the demos
    (freedoom1 DEMO1 tic 6745, freedoom1 DEMO4 tics 2224 and 2460; the listener was 31, 34
    and 573 units from that sector origin, so a real positional sound would have been
    audible and would have made one pitch `M_Random` call). With the call, the status-bar
    face drifts (freedoom1 DEMO1 from frame ~6772, DEMO4 from ~2227); without it the frames
    match. So the reference behaves as if `S_AdjustSoundParams` rejects the origin (it is
    not the sector's `soundorg`; a position far from the map is consistent with this). I do
    not start the button-return sound at all (no S_StopSound, no channel, no `M_Random`).
    The initial switch sound (§12.2, origin `buttonlist[0].soundorg`) is not affected.

## Round 1 spec fixes

Applied 2026-12-14 from ch16 §16.8 and the "Rust build — spec issues" list above.

- ch04, P_ZMovement: skull-fly momz negation gated on `gameversion >= exe_ultimate`, else after `z := floorz`.
- ch05, P_TryMove pseudocode: loop is the post-decrement `while (numspechit--)`, ends at −1.
- ch05, P_TryMove notes: −1 after a teleport is not harmless; it is hashed.
- ch06, A_BossDeath: per-episode switch marked as the >= Ultimate rule; pointer to ch16 §16.5.2.
- ch06, P_CheckMeleeRange / A_Chase / A_SargAttack: marked as >= 1.5 rules; v1.2 differs (ch16 §16.5.3–5).
- ch08, §8.3 EV_BuildStairs: stairs set `type = lowerFloor`, `crush = 10`.
- ch08, §17: stair `crush` exception to zero-initialization; stairs damage but back off.
- ch08, §2 P_FindNextHighestFloor: reference 22-entry rule (ch13 #9); empty list per version; §16 item 23 aligned.
- ch08, §5 item 4 and §16 item 25: MAXLINEANIMS overflow is a fatal error (66 for v1.2).
- ch08, §14 EV_Teleport: `z := floorz` skipped for `exe_final`.
- ch08, §10.1 T_PlatRaise: raiseToNearestAndChange removed only if `gameversion > exe_doom_1_2`.
- ch08, §8.2 turboLower / lowerAndChange: v1.2 differences noted.
- ch01, §7.1 G_InitNew: episode clamp replaced with the ch16 §16.5.17 version-based rule.
- ch01, §10.2 D_DoAdvanceDemo: modulus keyed on `exe_ultimate`/`exe_final`; page 4 CREDIT if >= Ultimate.
- ch01, §3.2 IWAD detection: mission from file name, mode from E4M1/E3M1 lumps.
- ch12, §1.1 and §1.3: demo version check is `G_VanillaVersionCode()`; 110 rejected; 0–4 only under v1.2.
- ch08, §7 (CHANGELOG #4): added numeric values of vldoor_e, floor_e, ceiling_e (linuxdoom declaration order; ch16 has no list, marked as such).
- ch08, §16 quirk 14 (CHANGELOG #6): added field-map form of the EV_VerticalDoor aliasing.
- ch08, §8.2 lowerAndChange (CHANGELOG #7): loop guard when the bound exceeds the original line count.
- ch09, §3.1 R_GenerateComposite (CHANGELOG #8): clipped posts copy from the start of the post data.
- ch09, §14 wipe (CHANGELOG #10): frame after a melt tic is the fully revealed end screen; still consume 320 M_Random.
- ch14, Frame output (CHANGELOG #9): default screenblocks 9, high detail, `-screenblocks` / `-detail` overrides.
- ch16, §16.8: added "Applied to chapters on 2026-12-14."
- Skipped: ch13 #1, #25, #26, #27 (already fixed); CHANGELOG #1, #2, #3, #5 are covered by §16.8 items.

## Round 2 (folded into chapters)

Applied 2026-12-15. Each Rust-build item checked against Chocolate Doom's source and the
reference instrumentation (`tools/reference/`: zeroed PU_LEVSPEC, GS_LEVEL-only frame capture).
Chapters no longer point to this file, reference hashes/frames or `tools/reference`.

- #1 numspechit −1 → ch05 P_TryMove, ch13 #27 (round 1). Verified yes (`while (numspechit--)`).
- #2 lost-soul bounce → ch04 P_ZMovement, ch16 §16.5.1 (round 1). Verified yes (`gameversion >= exe_ultimate`).
- #3 stair crush 10 → ch08 §8.3/§17, ch13 #25, ch16 §16.6.1 (round 1). Verified yes
  (`STAIRS_UNINITIALIZED_CRUSH_FIELD_VALUE`). ch08 §17 now states zero-filled special thinkers as a rule.
- #4 mover enum values → ch08 §7. Verified yes (p_spec.h order); "not from the reference" hedge removed.
- #5 P_FindNextHighestFloor → ch08 §2. Corrected: pseudocode now the reference rule incl. the
  h == 21 "height := floor" overwrite (was only in ch13 #9); linuxdoom rule demoted to a note.
- #6 EV_VerticalDoor aliasing → ch08 §16 quirk 14. Verified yes for plats (Chocolate writes
  `plat->wait`); ceiling/floor field map is the DOS layout. Citation removed.
- #7 lowerAndChange over-read → ch08 §8.2. Corrected: the original has no guard; it reads the
  next sectors' entries of the shared P_GroupLines buffer; stop only past `totallines`. ch13 #32.
- #8 clipped composite post → ch09 §3.1. Verified yes (source pointer not advanced).
- #9 frame view size → ch14 Frame output. Verified yes (Chocolate defaults screenblocks 9,
  detailLevel 0); added frames only in GS_LEVEL.
- #10 wipe frames → ch09 §14. Verified yes (no tics run during the melt; only the last frame per tic kept).
- #11 status bar incremental drawing → ch10 §10.1.4. Verified yes (screen 4 = STBAR(+STFB) only;
  numbers redraw every frame, icons on change, STARMS/percent only on refresh). ch13 #31.
- #12 R_ScaleFromGlobalAngle shift → ch09 §6.4. Verified yes: `anglea`/`angleb` are `angle_t`
  (the spec's "int, arithmetic shift" was wrong). ch13 #30.
- #13 STFB0 in netdemos → ch10 §10.1.2. Verified yes (loaded in ST_Init at startup, consoleplayer 0).
- #14 composite over-read → ch09 §3.1 (deterministic zone-header approximation), ch13 §13.2 test 4
  (accepted divergence; acceptance = all demos hash-synced and ≥ 98 % frames identical per demo).
  Not reproducible exactly.
- #15 sound volume → ch11 §11.4. Corrected: the build's 64-bit-no-truncation explanation was
  wrong; the real cause is `S_CLOSE_DIST = 200` (`S_ATTENUATOR = 1000`) in DOS/Chocolate vs 160
  (1040) in linuxdoom. The truncating formula stays. ch13 #28.
- #16 button return sound → ch08 §12.4. Corrected: the sound is not suppressed; the original
  passes `&buttonlist[i].soundorg`, so the origin is read from the following bytes ≈ map (0,0)
  (64-bit: x = next slot's btimer, y = 0) and is usually out of range. ch13 #29. Also fixed
  ch08 §12.2 "audio-only" (a NULL origin still consumes the pitch M_Random).
- Distant-wall single-column differences (freedoom2 DEMO2 f2075, DEMO3 f597/f1273): ch09
  R_StoreWallRange / R_RenderSegLoop / R_PointToDist / R_InitTextureMapping / R_DrawColumn /
  R_AddLine / SlopeDiv re-checked against r_segs.c, r_main.c, r_bsp.c, r_draw.c, tables.c: no
  difference found. Listed as open in ch13 §13.2.
- Also: ch13 §13.2/§13.3 rewritten so reference data are scorer-only; ch13 §13.4 and ch14
  no longer mention the Rust build or README; ch16 §16.7 CHANGELOG citations removed.

## v2 (2026-12-15): hints removed, overrides added

- Removed everything that came from the reference comparison: demo line counts and known frame
  differences (13.2, 13.3), three desync tics (16.7).
- 14: the printed gametic is the value before the increment; fixed the example line.
- 15: the fullbright frame patches change the hash, because `mobj.frame` is hashed. Found by
  the held-out Forth and WAT builds.
- `overrides/`: SUPERHOT, NECROMANCER and NOIR, each a chapter 17 that wins over 01-16.

## v3 (2026-12-15): two errors found by the override builds

- 01 §8.3: the fog of a respawning player uses the DOS signed-index bug. The chapter had the clean
  version. First seen in freedoom1 DEMO2 under SUPERHOT and NECROMANCER, at tic 1289 in both.
- 14: only the first tic of the demo has no frame, not the first tic of every level.
