// sim_machine.wgsl — the simulation as an explicit stack machine.
// WGSL has no recursion, but the rules call each other in cycles (damage -> death -> state action -> blast -> damage ...).
// Every rule that can lead back into such a cycle is a "machine function": it keeps its locals in a frame of the
// stack below and is resumed at a program counter (pc) after a call returns. Rules that never call back are plain
// WGSL functions ("leaves"). GPLv2.

const NL: i32 = 16;          // locals per frame
const MAXDEPTH: i32 = 192;
// The stack lives in gs.m (struct Mach in defs.wgsl), so the machine can continue in another pipeline:
// the functions are spread over several pipelines (groups) to keep each shader small enough to compile
// quickly; each group runs until the function on top of the stack belongs to another group.

fn L(i: i32) -> i32 { return gs.m.l[gs.m.sp * NL + i]; }
fn SL(i: i32, v: i32) { gs.m.l[gs.m.sp * NL + i] = v; }
fn call(f: i32, resume: i32, a: i32, b: i32, c: i32, d: i32) {
  gs.m.pc[gs.m.sp] = resume;
  if (gs.m.sp + 1 >= MAXDEPTH) { fatal(200, f, gs.m.sp); return; }
  gs.m.sp += 1;
  gs.m.f[gs.m.sp] = f; gs.m.pc[gs.m.sp] = 0;
  let o = gs.m.sp * NL;
  gs.m.l[o] = a; gs.m.l[o + 1] = b; gs.m.l[o + 2] = c; gs.m.l[o + 3] = d;
  for (var i = 4; i < NL; i++) { gs.m.l[o + i] = 0; }
}
fn ret(v: i32) { gs.m.rv = v; gs.m.sp -= 1; }
// replace the current frame by another function with the same locals (tail call)
fn tail(f: i32) { gs.m.f[gs.m.sp] = f; gs.m.pc[gs.m.sp] = 0; }

// machine function ids
const F_TICKER: i32 = 1;
const F_PLAYERTHINK: i32 = 2;
const F_MOVEPSP: i32 = 3;
const F_SETPSP: i32 = 4;       // (player, position, state)
const F_SETSTATE: i32 = 5;     // (mobj, state) -> 0 if removed
const F_MOBJTHINK: i32 = 6;
const F_XYMOVE: i32 = 7;
const F_ZMOVE: i32 = 8;
const F_EXPLODE: i32 = 9;
const F_DAMAGE: i32 = 10;      // (target, inflictor, source, damage)
const F_KILL: i32 = 11;        // (source, target)
const F_TRYMOVE: i32 = 12;     // (mobj, x, y) -> bool
const F_CHECKPOS: i32 = 13;    // (mobj, x, y) -> bool
const F_TELEPORT: i32 = 14;    // (line, side, mobj)
const F_TELEMOVE: i32 = 15;    // (mobj, x, y) -> bool
const F_SLIDE: i32 = 16;       // (mobj)
const F_LINEATTACK: i32 = 18;  // (t1, angle, distance, slope) + L4 damage
const F_SPAWNMISSILE: i32 = 19; // (source, dest, type) -> mobj
const F_PLAYERMISSILE: i32 = 20; // (source, type)
const F_CHECKMSPAWN: i32 = 21; // (mobj)
const F_RADIUS: i32 = 22;      // (spot, source, damage)
const F_CHANGESECTOR: i32 = 23; // (sector, crunch) -> nofit
const F_MOVEPLANE: i32 = 24;   // (sector, speed, dest, crush) + L4 floorOrCeiling, L5 direction -> result
const F_T_DOOR: i32 = 25;
const F_T_FLOOR: i32 = 26;
const F_T_CEIL: i32 = 27;
const F_T_PLAT: i32 = 28;
const F_MONMOVE: i32 = 30;     // P_Move (actor) -> bool
const F_TRYWALK: i32 = 31;
const F_NEWCHASEDIR: i32 = 32;
const F_RESPAWN: i32 = 33;     // nightmare respawn (mobj)
const F_FIREWEAPON: i32 = 35;  // (player)
const F_CHECKAMMO: i32 = 36;   // (player) -> bool
const F_BRINGUP: i32 = 37;     // (player)
const F_GUNSHOT: i32 = 38;     // (mobj, accurate)
const F_PAINSHOOT: i32 = 39;   // (actor, angle)
const F_ACTION: i32 = 40;      // (mobj, action)
const F_PACTION: i32 = 41;     // (player, psp, action)
const F_SPECSECTOR: i32 = 42;  // (player)
const F_SIGHT: i32 = 45;       // (t1, t2) -> 0/1
const F_AIM: i32 = 46;         // (t1, angle, distance) -> slope
const F_AIM3: i32 = 47;        // (mo) -> slope, angle in gs.g.aim_angle
const F_LOOK: i32 = 48;        // (actor, allaround) -> 0/1
const F_MELEERANGE: i32 = 49;  // (actor) -> 0/1
const F_MISSILERANGE: i32 = 50;// (actor) -> 0/1
const F_FIREFOLLOW: i32 = 51;  // (fire)
const F_A_BASE: i32 = 100;
const F_TICBODY: i32 = 52;     // rebirths, commands, level tic, sound decisions     // + action number: the action functions

fn is_removed(m: i32) -> bool { return gs.thinker_kind[1 + m] != TK_MOBJ; }

// run the machine while the top function belongs to this pipeline's group
fn machine_run() {
  if (gs.m.running == 0 || gs.g.error != 0) { return; }
  for (var steps = 0; steps < 20000; steps++) {   // a long tic continues in the next dispatch
    if (gs.m.sp < 0) { gs.m.running = 0; return; }
    if (gs.g.error != 0) { io.error = gs.g.error; io.errarg[0] = gs.g.errarg[0]; io.errarg[1] = gs.g.errarg[1]; return; }
    // each pipeline has its own dispatch() with the functions it contains (sim_g*.wgsl); a function may be
    // in several groups. Stop when the top function isn't here: another pipeline of the round continues.
    if (!dispatch(gs.m.f[gs.m.sp])) { gs.m.switches += 1; return; }
  }
}
