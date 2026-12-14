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
