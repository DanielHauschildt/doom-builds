// enemy.wgsl — monsters (chapter 06): waking, chasing, walking, attacks, deaths, bosses.

const DI_NODIR: i32 = 8;
const SKULLSPEED: i32 = 1310720;   // 20 units
const FATSPREAD: u32 = 0x08000000u;
const TRACEANGLE: u32 = 0x0C000000u;

fn dir_dx(d: i32) -> i32 {
  switch (d) { case 0: { return 65536; } case 1, 7: { return 47000; } case 3, 5: { return -47000; } case 4: { return -65536; } default: { return 0; } }
}
fn dir_dy(d: i32) -> i32 {
  switch (d) { case 2: { return 65536; } case 1, 3: { return 47000; } case 5, 7: { return -47000; } case 6: { return -65536; } default: { return 0; } }
}
fn dir_opposite(d: i32) -> i32 { if (d >= 8) { return DI_NODIR; } return (d + 4) & 7; }

// ---------------------------------------------------------------- leaves
fn A_FaceTarget(a: i32) {
  let t = mo[a].targ;
  if (t == -1) { return; }
  mo[a].flags = mo[a].flags & ~MF_AMBUSH;
  mo[a].angle = PointToAngle2(mo[a].x, mo[a].y, mo[t].x, mo[t].y);
  if ((mo[t].flags & MF_SHADOWED) != 0) { mo[a].angle = mo[a].angle + bitcast<u32>(P_SubRandom() << 21u); }
}

fn P_CheckMeleeRange(a: i32) -> bool {
  let pl = mo[a].targ;
  if (pl == -1) { return false; }
  let dist = AproxDistance(mo[pl].x - mo[a].x, mo[pl].y - mo[a].y);
  var reach = MELEERANGE - 20 * FRACUNIT + info(mo[pl].mtype, MI_RADIUS);
  if (G.gameversion < EXE_1_5) { reach = MELEERANGE; }
  if (dist >= reach) { return false; }
  if (!P_CheckSight(a, pl)) { return false; }
  return true;
}

fn P_CheckMissileRange(a: i32) -> bool {
  let t = mo[a].targ;
  if (!P_CheckSight(a, t)) { return false; }
  if ((mo[a].flags & MF_JUST_HURT) != 0) { mo[a].flags = mo[a].flags & ~MF_JUST_HURT; return true; }
  if (mo[a].reactiontime != 0) { return false; }
  var dist = AproxDistance(mo[a].x - mo[t].x, mo[a].y - mo[t].y) - 64 * FRACUNIT;
  let ty = mo[a].mtype;
  if (info(ty, MI_MELEESTATE) == 0) { dist = dist - 128 * FRACUNIT; }
  dist = dist >> 16u;
  if (ty == MT_ARCH_VILE) { if (dist > 14 * 64) { return false; } }
  if (ty == MT_REVENANT) { if (dist < 196) { return false; } dist = dist >> 1u; }
  if (ty == MT_CYBERDEMON || ty == MT_SPIDER_MASTERMIND || ty == MT_LOST_SOUL) { dist = dist >> 1u; }
  if (dist > 200) { dist = 200; }
  if (ty == MT_CYBERDEMON && dist > 160) { dist = 160; }
  if (P_Random() < dist) { return false; }
  return true;
}

fn P_LookForPlayers(a: i32, allaround: bool) -> bool {
  var c = 0;
  let stop = (mo[a].lastlook - 1) & 3;
  var any = false;
  for (var k = 0; k < 4; k++) { if (G.playeringame[k] != 0) { any = true; } }
  if (!any) { return false; }
  for (var guard = 0; guard < 64; guard++) {
    let ll = mo[a].lastlook;
    if (G.playeringame[ll] != 0) {
      if (c == 2 || ll == stop) { return false; }
      c = c + 1;
      let pm = G.players[ll].mo;
      var ok = G.players[ll].health > 0;
      if (ok && !P_CheckSight(a, pm)) { ok = false; }
      if (ok && !allaround) {
        let an = PointToAngle2(mo[a].x, mo[a].y, mo[pm].x, mo[pm].y) - mo[a].angle;
        if (an > ANG90 && an < ANG270) {
          let dist = AproxDistance(mo[pm].x - mo[a].x, mo[pm].y - mo[a].y);
          if (dist > MELEERANGE) { ok = false; }
        }
      }
      if (ok) { mo[a].targ = pm; return true; }
    }
    mo[a].lastlook = (ll + 1) & 3;
  }
  return false;
}

fn A_SkullAttack(a: i32) {
  let dest = mo[a].targ;
  if (dest == -1) { return; }
  mo[a].flags = mo[a].flags | MF_CHARGING;
  S_StartSound(a, info(mo[a].mtype, MI_ATTACKSOUND));
  A_FaceTarget(a);
  let an = fineidx(mo[a].angle);
  mo[a].momx = FixedMul(SKULLSPEED, finecosine(an));
  mo[a].momy = FixedMul(SKULLSPEED, finesine(an));
  var dist = AproxDistance(mo[dest].x - mo[a].x, mo[dest].y - mo[a].y);
  dist = dist / SKULLSPEED;
  if (dist < 1) { dist = 1; }
  mo[a].momz = (mo[dest].z + (mo[dest].height >> 1u) - mo[a].z) / dist;
}

fn A_Fire(a: i32) {
  let dest = mo[a].tracer;
  if (dest == -1) { return; }
  let src = mo[a].targ;
  if (src == -1) { return; }
  if (!P_CheckSight(src, dest)) { return; }
  let an = fineidx(mo[dest].angle);
  P_UnsetThingPosition(a);
  mo[a].x = mo[dest].x + FixedMul(24 * FRACUNIT, finecosine(an));
  mo[a].y = mo[dest].y + FixedMul(24 * FRACUNIT, finesine(an));
  mo[a].z = mo[dest].z;
  P_SetThingPosition(a);
}

fn A_Tracer(a: i32) {
  if ((G.gametic & 3) != 0) { return; }
  P_SpawnPuff(mo[a].x, mo[a].y, mo[a].z);
  let th = P_SpawnMobj(mo[a].x - mo[a].momx, mo[a].y - mo[a].momy, mo[a].z, MT_SMOKE);
  mo[th].momz = FRACUNIT;
  mo[th].tics = mo[th].tics - (P_Random() & 3);
  if (mo[th].tics < 1) { mo[th].tics = 1; }
  let dest = mo[a].tracer;
  if (dest == -1 || mo[dest].health <= 0) { return; }
  let exact = PointToAngle2(mo[a].x, mo[a].y, mo[dest].x, mo[dest].y);
  if (exact != mo[a].angle) {
    if (exact - mo[a].angle > 0x80000000u) {
      mo[a].angle = mo[a].angle - TRACEANGLE;
      if (exact - mo[a].angle < 0x80000000u) { mo[a].angle = exact; }
    } else {
      mo[a].angle = mo[a].angle + TRACEANGLE;
      if (exact - mo[a].angle > 0x80000000u) { mo[a].angle = exact; }
    }
  }
  let fi = fineidx(mo[a].angle);
  let speed = info(mo[a].mtype, MI_SPEED);
  mo[a].momx = FixedMul(speed, finecosine(fi));
  mo[a].momy = FixedMul(speed, finesine(fi));
  var dist = AproxDistance(mo[dest].x - mo[a].x, mo[dest].y - mo[a].y);
  dist = dist / speed;
  if (dist < 1) { dist = 1; }
  let slope = (mo[dest].z + 40 * FRACUNIT - mo[a].z) / dist;
  if (slope < mo[a].momz) { mo[a].momz = mo[a].momz - FRACUNIT / 8; } else { mo[a].momz = mo[a].momz + FRACUNIT / 8; }
}

fn A_Scream(a: i32) {
  let ds = info(mo[a].mtype, MI_DEATHSOUND);
  if (ds == 0) { return; }
  var s = ds;
  if (ds == SFX_PODTH1 || ds == SFX_PODTH2 || ds == SFX_PODTH3) { s = SFX_PODTH1 + P_Random() % 3; }
  else if (ds == SFX_BGDTH1 || ds == SFX_BGDTH2) { s = SFX_BGDTH1 + P_Random() % 2; }
  if (mo[a].mtype == MT_SPIDER_MASTERMIND || mo[a].mtype == MT_CYBERDEMON) { S_StartSound(-1, s); } else { S_StartSound(a, s); }
}

// true if another live object of the same type exists
fn other_alive_of_type(a: i32) -> bool {
  var th = G.th_head;
  for (var guard = 0; guard < 200000; guard++) {
    if (th == -1) { break; }
    if (th < MAXMOBJ && mo[th].removed == 0 && th != a && mo[th].mtype == mo[a].mtype && mo[th].health > 0) { return true; }
    th = th_next(th);
  }
  return false;
}

fn A_BossDeath(a: i32) {
  let t = mo[a].mtype;
  if (G.gamemode == GM_COMMERCIAL) {
    if (G.gamemap != 7) { return; }
    if (t != MT_MANCUBUS && t != MT_ARACHNOTRON) { return; }
  } else if (G.gameversion < EXE_ULTIMATE) {
    if (G.gamemap != 8) { return; }
    if (t == MT_BARON && G.gameepisode != 1) { return; }
  } else {
    switch (G.gameepisode) {
      case 1: { if (G.gamemap != 8 || t != MT_BARON) { return; } }
      case 2: { if (G.gamemap != 8 || t != MT_CYBERDEMON) { return; } }
      case 3: { if (G.gamemap != 8 || t != MT_SPIDER_MASTERMIND) { return; } }
      case 4: {
        if (G.gamemap == 6) { if (t != MT_CYBERDEMON) { return; } }
        else if (G.gamemap == 8) { if (t != MT_SPIDER_MASTERMIND) { return; } }
        else { return; }
      }
      default: { if (G.gamemap != 8) { return; } }
    }
  }
  var alive = false;
  for (var i = 0; i < 4; i++) { if (G.playeringame[i] != 0 && G.players[i].health > 0) { alive = true; } }
  if (!alive) { return; }
  if (other_alive_of_type(a)) { return; }
  if (G.gamemode == GM_COMMERCIAL) {
    if (G.gamemap == 7) {
      if (t == MT_MANCUBUS) { EV_DoFloor_tag(666, FL_LOWERFLOORTOLOWEST); return; }
      if (t == MT_ARACHNOTRON) { EV_DoFloor_tag(667, FL_RAISETOTEXTURE); return; }
    }
  } else {
    if (G.gameepisode == 1) { EV_DoFloor_tag(666, FL_LOWERFLOORTOLOWEST); return; }
    if (G.gameepisode == 4) {
      if (G.gamemap == 6) { EV_DoDoor_tag(666, DR_BLAZEOPEN); return; }
      if (G.gamemap == 8) { EV_DoFloor_tag(666, FL_LOWERFLOORTOLOWEST); return; }
    }
  }
  G_ExitLevel();
}

fn A_KeenDie(a: i32) {
  mo[a].flags = mo[a].flags & ~MF_SOLID;
  if (other_alive_of_type(a)) { return; }
  EV_DoDoor_tag(666, DR_OPEN);
}

fn A_BrainAwake() {
  G.numbraintargets = 0; G.braintargeton = 0;
  var th = G.th_head;
  for (var guard = 0; guard < 200000; guard++) {
    if (th == -1) { break; }
    if (th < MAXMOBJ && mo[th].removed == 0 && mo[th].mtype == MT_CUBE_TARGET && G.numbraintargets < 32) {
      G.braintargets[G.numbraintargets] = th; G.numbraintargets = G.numbraintargets + 1;
    }
    th = th_next(th);
  }
  S_StartSound(-1, SFX_BOSSIT);
}

// the simple actions that never reach a machine procedure
fn mobj_simple_action(a: i32, act: i32) {
  switch (act) {
    case ACT_FACE_TARGET: { A_FaceTarget(a); }
    case ACT_BECOME_PASSABLE: { mo[a].flags = mo[a].flags & ~MF_SOLID; }
    case ACT_DEATH_CRY: { A_Scream(a); }
    case ACT_GIB_SOUND: { S_StartSound(a, SFX_SLOP); }
    case ACT_PAIN_SOUND: { let ps = info(mo[a].mtype, MI_PAINSOUND); if (ps != 0) { S_StartSound(a, ps); } }
    case ACT_PLAYER_DEATH_CRY: {
      var s = SFX_PLDETH;
      if (G.gamemode == GM_COMMERCIAL && mo[a].health < -50) { s = SFX_PDIEHI; }
      S_StartSound(a, s);
    }
    case ACT_LAST_BOSS: { A_BossDeath(a); }
    case ACT_LAST_KEEN: { A_KeenDie(a); }
    case ACT_ICON_WAKES: { A_BrainAwake(); }
    case ACT_ICON_PAIN: { S_StartSound(-1, SFX_BOSPN); }
    case ACT_ICON_ENDS_LEVEL: { G_ExitLevel(); }
    case ACT_HOMING: { A_Tracer(a); }
    case ACT_LOST_SOUL_CHARGE: { A_SkullAttack(a); }
    case ACT_MANCUBUS_READY: { A_FaceTarget(a); S_StartSound(a, SFX_MANATK); }
    case ACT_REVENANT_SWING: { if (mo[a].targ != -1) { A_FaceTarget(a); S_StartSound(a, SFX_SKESWG); } }
    case ACT_ARCH_VILE_START: { S_StartSound(a, SFX_VILATK); }
    case ACT_FIRE_FOLLOWS: { A_Fire(a); }
    case ACT_FIRE_FOLLOWS_WITH_CRACKLE: { S_StartSound(a, SFX_FLAME); A_Fire(a); }
    case ACT_FIRE_STARTS: { S_StartSound(a, SFX_FLAMST); A_Fire(a); }
    case ACT_ARCH_VILE_MARK: {
      let t = mo[a].targ;
      if (t != -1) {
        A_FaceTarget(a);
        let fog = P_SpawnMobj(mo[t].x, mo[t].x, mo[t].z, MT_ARCH_VILE_FIRE);
        mo[a].tracer = fog;
        mo[fog].targ = a;
        mo[fog].tracer = t;
        A_Fire(fog);
      }
    }
    default: { }
  }
}

// ---------------------------------------------------------------- A_Look
fn act_look() {
  let a = ar[0];
  mo[a].threshold = 0;
  let targ = sectors[sector_of(a)].soundtarget;
  var see = false;
  if (targ != -1 && (mo[targ].flags & MF_SHOOTABLE) != 0) {
    mo[a].targ = targ;
    if ((mo[a].flags & MF_AMBUSH) != 0) { if (P_CheckSight(a, targ)) { see = true; } }
    else { see = true; }
  }
  if (!see) { if (!P_LookForPlayers(a, false)) { mret(0); return; } }
  let t = mo[a].mtype;
  let ss = info(t, MI_SEESOUND);
  if (ss != 0) {
    var s = ss;
    if (ss == SFX_POSIT1 || ss == SFX_POSIT2 || ss == SFX_POSIT3) { s = SFX_POSIT1 + P_Random() % 3; }
    else if (ss == SFX_BGSIT1 || ss == SFX_BGSIT2) { s = SFX_BGSIT1 + P_Random() % 2; }
    if (t == MT_SPIDER_MASTERMIND || t == MT_CYBERDEMON) { S_StartSound(-1, s); } else { S_StartSound(a, s); }
  }
  a2(a, info(t, MI_SEESTATE)); pc = L_SETSTATE;
}

// ---------------------------------------------------------------- A_Chase
const L_CHASE: i32 = 210;
const L_CHASE_2: i32 = 211;
const L_CHASE_3: i32 = 212;
const L_CHASE_4: i32 = 213;
fn p_chase() {
  enter(1); let a = ar[0]; SL(0, a);
  if (mo[a].reactiontime != 0) { mo[a].reactiontime = mo[a].reactiontime - 1; }
  if (mo[a].threshold != 0) {
    let t = mo[a].targ;
    if (G.gameversion > EXE_1_2 && (t == -1 || mo[t].health <= 0)) { mo[a].threshold = 0; }
    else { mo[a].threshold = mo[a].threshold - 1; }
  }
  if (mo[a].movedir < 8) {
    mo[a].angle = mo[a].angle & (7u << 29u);
    let delta = bitcast<i32>(mo[a].angle - (u32(mo[a].movedir) << 29u));
    if (delta > 0) { mo[a].angle = mo[a].angle - ANG45; }
    else if (delta < 0) { mo[a].angle = mo[a].angle + ANG45; }
  }
  let ty = mo[a].mtype;
  let t = mo[a].targ;
  if (t == -1 || (mo[t].flags & MF_SHOOTABLE) == 0) {
    if (P_LookForPlayers(a, true)) { mret(0); return; }
    a2(a, info(ty, MI_SPAWNSTATE)); mcall(L_SETSTATE, L_RET0); return;
  }
  if ((mo[a].flags & MF_JUST_ATTACKED) != 0) {
    mo[a].flags = mo[a].flags & ~MF_JUST_ATTACKED;
    if (G.gameskill != 4 && G.fastparm == 0) { a1(a); mcall(L_NEWCHASEDIR, L_RET0); return; }
    mret(0); return;
  }
  if (info(ty, MI_MELEESTATE) != 0 && P_CheckMeleeRange(a)) {
    let s = info(ty, MI_ATTACKSOUND);
    if (s != 0) { S_StartSound(a, s); }
    a2(a, info(ty, MI_MELEESTATE)); mcall(L_SETSTATE, L_RET0); return;
  }
  if (info(ty, MI_MISSILESTATE) != 0) {
    if (!(G.gameskill < 4 && G.fastparm == 0 && mo[a].movecount != 0)) {
      if (P_CheckMissileRange(a)) {
        a2(a, info(ty, MI_MISSILESTATE)); mcall(L_SETSTATE, L_CHASE_2); return;
      }
    }
  }
  if (G.netgame != 0 && mo[a].threshold == 0 && !P_CheckSight(a, mo[a].targ)) {
    if (P_LookForPlayers(a, true)) { mret(0); return; }
  }
  mo[a].movecount = mo[a].movecount - 1;
  if (mo[a].movecount < 0) { a1(a); mcall(L_NEWCHASEDIR, L_CHASE_4); return; }
  a1(a); mcall(L_MOVE, L_CHASE_3);
}
fn p_chase_2() { let a = L(0); mo[a].flags = mo[a].flags | MF_JUST_ATTACKED; mret(0); }
fn p_chase_3() {
  if (rv == 0) { a1(L(0)); mcall(L_NEWCHASEDIR, L_CHASE_4); return; }
  pc = L_CHASE_4;
}
fn p_chase_4() {
  let a = L(0);
  let s = info(mo[a].mtype, MI_ACTIVESOUND);
  if (s != 0 && P_Random() < 3) { S_StartSound(a, s); }
  mret(0);
}

// ---------------------------------------------------------------- P_Move, P_TryWalk, P_NewChaseDir
const L_MOVE: i32 = 220;
const L_MOVE_1: i32 = 221;
const L_MOVE_USE: i32 = 222;
const L_MOVE_USE_1: i32 = 223;
// a blocked monster uses the touched lines, last first (chapter 06 §4.1, rule 27)
fn p_move_use() {
  let n = G.numspechit;
  G.numspechit = n - 1;
  if (n == 0) { mret(L(1)); return; }
  if (n < 0 || n > MAXSPECHIT) { G.numspechit = -1; mret(L(1)); return; }
  a4(G.spechit[n - 1], L(0), 0, 1); mcall(L_LINESPECIAL, L_MOVE_USE_1);
}
fn p_move_use_1() { if (rv != 0) { SL(1, 1); } pc = L_MOVE_USE; }
fn p_move() {
  enter(2); let a = ar[0]; SL(0, a);
  let d = mo[a].movedir;
  if (d == DI_NODIR) { mret(0); return; }
  if (d < 0 || d > 8) { fatal_error_code(9101); mret(0); return; }
  let speed = info(mo[a].mtype, MI_SPEED);
  a3(a, mo[a].x + speed * dir_dx(d), mo[a].y + speed * dir_dy(d)); mcall(L_TRYMOVE, L_MOVE_1);
}
fn p_move_1() {
  let a = L(0);
  if (rv == 0) {
    if ((mo[a].flags & MF_FLOATS) != 0 && G.floatok != 0) {
      if (mo[a].z < G.tmfloorz) { mo[a].z = mo[a].z + FLOATSPEED; } else { mo[a].z = mo[a].z - FLOATSPEED; }
      mo[a].flags = mo[a].flags | MF_ADJUSTING_HEIGHT;
      mret(1); return;
    }
    if (G.numspechit == 0) { mret(0); return; }
    mo[a].movedir = DI_NODIR;
    SL(1, 0);
    pc = L_MOVE_USE; return;
  }
  mo[a].flags = mo[a].flags & ~MF_ADJUSTING_HEIGHT;
  if ((mo[a].flags & MF_FLOATS) == 0) { mo[a].z = mo[a].floorz; }
  mret(1);
}

const L_TRYWALK: i32 = 225;
const L_TRYWALK_1: i32 = 226;
fn p_trywalk() { enter(1); SL(0, ar[0]); a1(ar[0]); mcall(L_MOVE, L_TRYWALK_1); }
fn p_trywalk_1() {
  if (rv == 0) { mret(0); return; }
  mo[L(0)].movecount = P_Random() & 15;
  mret(1);
}

// frame: 0 actor, 1 olddir, 2 turnaround, 3 d1, 4 d2, 5 stage, 6 tdir, 7 step
const L_NEWCHASEDIR: i32 = 230;
const L_NCD_STEP: i32 = 231;
const L_NCD_RET: i32 = 232;
fn p_newchasedir() {
  enter(8);
  let a = ar[0]; SL(0, a);
  let t = mo[a].targ;
  if (t == -1) { fatal_error_code(9102); mret(0); return; }
  let olddir = mo[a].movedir;
  let turnaround = dir_opposite(olddir);
  SL(1, olddir); SL(2, turnaround);
  let dx = mo[t].x - mo[a].x;
  let dy = mo[t].y - mo[a].y;
  var d1 = DI_NODIR; var d2 = DI_NODIR;
  if (dx > 10 * FRACUNIT) { d1 = 0; } else if (dx < -10 * FRACUNIT) { d1 = 4; }
  if (dy < -10 * FRACUNIT) { d2 = 6; } else if (dy > 10 * FRACUNIT) { d2 = 2; }
  SL(3, d1); SL(4, d2); SL(6, dx); SL(7, dy);
  SL(5, 1);
  if (d1 != DI_NODIR && d2 != DI_NODIR) {
    var idx = 0;
    if (dy < 0) { idx = 2; }
    if (dx > 0) { idx = idx + 1; }
    var diag = 3;
    if (idx == 1) { diag = 1; } else if (idx == 2) { diag = 5; } else if (idx == 3) { diag = 7; }
    mo[a].movedir = diag;
    if (diag != turnaround) { a1(a); mcall(L_TRYWALK, L_NCD_RET); return; }
  }
  pc = L_NCD_STEP;
}
fn p_ncd_ret() { if (rv != 0) { mret(0); return; } pc = L_NCD_STEP; }
fn p_ncd_step() {
  let a = L(0);
  let turnaround = L(2);
  for (var guard = 0; guard < 32; guard++) {
    let stage = L(5);
    switch (stage) {
      case 1: {
        var d1 = L(3); var d2 = L(4);
        if (P_Random() > 200 || iabs(L(7)) > iabs(L(6))) { let tmp = d1; d1 = d2; d2 = tmp; }
        if (d1 == turnaround) { d1 = DI_NODIR; }
        if (d2 == turnaround) { d2 = DI_NODIR; }
        SL(3, d1); SL(4, d2);
        SL(5, 2);
        if (d1 != DI_NODIR) { mo[a].movedir = d1; a1(a); mcall(L_TRYWALK, L_NCD_RET); return; }
      }
      case 2: {
        SL(5, 3);
        let d2 = L(4);
        if (d2 != DI_NODIR) { mo[a].movedir = d2; a1(a); mcall(L_TRYWALK, L_NCD_RET); return; }
      }
      case 3: {
        SL(5, 4);
        let od = L(1);
        if (od != DI_NODIR) { mo[a].movedir = od; a1(a); mcall(L_TRYWALK, L_NCD_RET); return; }
      }
      case 4: {
        // tdir in slot 6, step in slot 7 (the deltas are no longer needed)
        if ((P_Random() & 1) != 0) { SL(6, 0); SL(7, 1); } else { SL(6, 7); SL(7, -1); }
        SL(5, 5);
      }
      case 5: {
        let td = L(6);
        if (td < 0 || td > 7) { SL(5, 6); }
        else {
          SL(6, td + L(7));
          if (td != turnaround) { mo[a].movedir = td; a1(a); mcall(L_TRYWALK, L_NCD_RET); return; }
        }
      }
      case 6: {
        SL(5, 7);
        if (turnaround != DI_NODIR) { mo[a].movedir = turnaround; a1(a); mcall(L_TRYWALK, L_NCD_RET); return; }
      }
      default: {
        mo[a].movedir = DI_NODIR;
        mret(0); return;
      }
    }
  }
  mo[a].movedir = DI_NODIR;
  mret(0);
}

// ---------------------------------------------------------------- claws, bites, simple missiles
// ar: actor, kind (0 imp, 1 demon, 2 cacodemon, 3 baron, 4 revenant punch, 5 cyberdemon, 6 arachnotron)
const L_MELMIS: i32 = 250;
fn p_melmis() {
  let a = ar[0]; let kind = ar[1];
  let t = mo[a].targ;
  if (t == -1) { mret(0); return; }
  if (kind != 3) { A_FaceTarget(a); }
  if (kind == 1 && G.gameversion < EXE_1_5) {
    let dmg = (P_Random() % 10 + 1) * 4;
    if (G.gameversion == EXE_1_2) { a5(a, bitcast<i32>(mo[a].angle), MELEERANGE, 0, dmg); pc = L_LINEATTACK; return; }
    a4(t, a, a, dmg); pc = L_DAMAGE; return;
  }
  if (kind <= 4 && P_CheckMeleeRange(a)) {
    var dmg = 0;
    switch (kind) {
      case 0: { S_StartSound(a, SFX_CLAW); dmg = (P_Random() % 8 + 1) * 3; }
      case 1: { dmg = (P_Random() % 10 + 1) * 4; }
      case 2: { dmg = (P_Random() % 6 + 1) * 10; }
      case 3: { S_StartSound(a, SFX_CLAW); dmg = (P_Random() % 8 + 1) * 10; }
      default: { dmg = (P_Random() % 10 + 1) * 6; S_StartSound(a, SFX_SKEPCH); }
    }
    a4(t, a, a, dmg); pc = L_DAMAGE; return;
  }
  var mt = -1;
  switch (kind) {
    case 0: { mt = MT_IMP_SHOT; }
    case 2: { mt = MT_CACODEMON_SHOT; }
    case 3: { mt = MT_BARON_SHOT; }
    case 5: { mt = MT_ROCKET; }
    case 6: { mt = MT_ARACHNOTRON_SHOT; }
    default: { }
  }
  if (mt == -1) { mret(0); return; }
  a3(a, t, mt); pc = L_SPAWNMISSILE;
}

// ---------------------------------------------------------------- bullets: ar actor, kind (0 zombieman, 1 shotgun guy / mastermind, 2 chaingunner / SS)
const L_MONGUN: i32 = 252;
const L_MONGUN_LOOP: i32 = 253;
fn p_mongun() {
  enter(4);
  let a = ar[0]; let kind = ar[1];
  SL(0, a);
  if (mo[a].targ == -1) { mret(0); return; }
  if (kind == 0) { A_FaceTarget(a); }
  else { S_StartSound(a, SFX_SHOTGN); A_FaceTarget(a); }
  let slope = P_AimLineAttack(a, mo[a].angle, MISSILERANGE);
  if (kind == 0) { S_StartSound(a, SFX_PISTOL); }
  SL(1, select(1, 3, kind == 1)); SL(2, bitcast<i32>(mo[a].angle)); SL(3, slope);
  pc = L_MONGUN_LOOP;
}
fn p_mongun_loop() {
  let n = L(1);
  if (n <= 0) { mret(0); return; }
  SL(1, n - 1);
  let an = bitcast<u32>(L(2)) + bitcast<u32>(P_SubRandom() << 20u);
  let dmg = (P_Random() % 5 + 1) * 3;
  a5(L(0), bitcast<i32>(an), MISSILERANGE, L(3), dmg); mcall(L_LINEATTACK, L_MONGUN_LOOP);
}

// keep firing: ar actor, threshold
const L_REFIRE: i32 = 254;
fn p_refire() {
  let a = ar[0]; let thr = ar[1];
  A_FaceTarget(a);
  if (P_Random() < thr) { mret(0); return; }
  let t = mo[a].targ;
  if (t == -1 || mo[t].health <= 0 || !P_CheckSight(a, t)) {
    a2(a, info(mo[a].mtype, MI_SEESTATE)); pc = L_SETSTATE; return;
  }
  mret(0);
}

// ---------------------------------------------------------------- mancubus volleys: ar actor, volley 1..3
const L_FATVOL: i32 = 255;
const L_FATVOL_1: i32 = 256;
const L_FATVOL_2: i32 = 257;
fn turn_missile(m: i32, delta: u32) {
  mo[m].angle = mo[m].angle + delta;
  let an = fineidx(mo[m].angle);
  let speed = info(mo[m].mtype, MI_SPEED);
  mo[m].momx = FixedMul(speed, finecosine(an));
  mo[m].momy = FixedMul(speed, finesine(an));
}
fn p_fatvol() {
  enter(2);
  let a = ar[0]; let v = ar[1];
  SL(0, a); SL(1, v);
  A_FaceTarget(a);
  if (v == 1) { mo[a].angle = mo[a].angle + FATSPREAD; }
  else if (v == 2) { mo[a].angle = mo[a].angle - FATSPREAD; }
  a3(a, mo[a].targ, MT_MANCUBUS_SHOT); mcall(L_SPAWNMISSILE, L_FATVOL_1);
}
fn p_fatvol_1() {
  let a = L(0);
  if (L(1) == 3) { turn_missile(rv, 0xFC000000u); }
  a3(a, mo[a].targ, MT_MANCUBUS_SHOT); mcall(L_SPAWNMISSILE, L_FATVOL_2);
}
fn p_fatvol_2() {
  let v = L(1);
  if (v == 1) { turn_missile(rv, FATSPREAD); }
  else if (v == 2) { turn_missile(rv, 0xF0000000u); }
  else { turn_missile(rv, FATSPREAD / 2u); }
  mret(0);
}

// ---------------------------------------------------------------- pain elemental: ar actor, angle
const L_SHOOTSKULL: i32 = 260;
const L_SHOOTSKULL_1: i32 = 261;
fn p_shootskull() {
  enter(2);
  let a = ar[0]; let angle = bitcast<u32>(ar[1]);
  var count = 0;
  var th = G.th_head;
  for (var guard = 0; guard < 200000; guard++) {
    if (th == -1) { break; }
    if (th < MAXMOBJ && mo[th].removed == 0 && mo[th].mtype == MT_LOST_SOUL) { count = count + 1; }
    th = th_next(th);
  }
  if (count > 20) { mret(0); return; }
  let an = fineidx(angle);
  let prestep = 4 * FRACUNIT + 3 * (info(mo[a].mtype, MI_RADIUS) + info(MT_LOST_SOUL, MI_RADIUS)) / 2;
  let x = mo[a].x + FixedMul(prestep, finecosine(an));
  let y = mo[a].y + FixedMul(prestep, finesine(an));
  let z = mo[a].z + 8 * FRACUNIT;
  let n = P_SpawnMobj(x, y, z, MT_LOST_SOUL);
  SL(0, a); SL(1, n);
  a3(n, mo[n].x, mo[n].y); mcall(L_TRYMOVE, L_SHOOTSKULL_1);
}
fn p_shootskull_1() {
  let a = L(0); let n = L(1);
  if (rv == 0) { a4(n, a, a, 10000); pc = L_DAMAGE; return; }
  mo[n].targ = mo[a].targ;
  A_SkullAttack(n);
  mret(0);
}
const L_PAINDIE_1: i32 = 263;
const L_PAINDIE_2: i32 = 264;
fn act_pain_death() {
  enter(1); let a = ar[0]; SL(0, a);
  mo[a].flags = mo[a].flags & ~MF_SOLID;
  a2(a, bitcast<i32>(mo[a].angle + ANG90)); mcall(L_SHOOTSKULL, L_PAINDIE_1);
}
fn p_paindie_1() { let a = L(0); a2(a, bitcast<i32>(mo[a].angle + ANG180)); mcall(L_SHOOTSKULL, L_PAINDIE_2); }
fn p_paindie_2() { let a = L(0); a2(a, bitcast<i32>(mo[a].angle + ANG270)); pc = L_SHOOTSKULL; }
fn act_pain_attack() {
  let a = ar[0];
  if (mo[a].targ == -1) { mret(0); return; }
  A_FaceTarget(a);
  a2(a, bitcast<i32>(mo[a].angle)); pc = L_SHOOTSKULL;
}

// ---------------------------------------------------------------- revenant launch
const L_REVLAUNCH_1: i32 = 266;
fn act_revenant_launch() {
  enter(1); let a = ar[0]; SL(0, a);
  if (mo[a].targ == -1) { mret(0); return; }
  A_FaceTarget(a);
  mo[a].z = mo[a].z + 16 * FRACUNIT;
  a3(a, mo[a].targ, MT_REVENANT_MISSILE); mcall(L_SPAWNMISSILE, L_REVLAUNCH_1);
}
fn p_revlaunch_1() {
  let a = L(0); let m = rv;
  mo[a].z = mo[a].z - 16 * FRACUNIT;
  mo[m].x = mo[m].x + mo[m].momx;
  mo[m].y = mo[m].y + mo[m].momy;
  mo[m].tracer = mo[a].targ;
  mret(0);
}

// ---------------------------------------------------------------- arch-vile: raising the dead (frame 0 actor, cursor 1..7)
const L_VILECHASE_LOOP: i32 = 268;
const L_VILECHASE_CHK: i32 = 269;
const L_VILECHASE_2: i32 = 270;
const L_VILECHASE_3: i32 = 271;
fn act_vile_chase() {
  enter(8); let a = ar[0]; SL(0, a);
  let d = mo[a].movedir;
  if (d == DI_NODIR) { a1(a); pc = L_CHASE; return; }
  let speed = info(mo[a].mtype, MI_SPEED);
  G.viletryx = mo[a].x + speed * dir_dx(d);
  G.viletryy = mo[a].y + speed * dir_dy(d);
  let xl = (G.viletryx - G.bmaporgx - MAXRADIUS * 2) >> MAPBLOCKSHIFT;
  let xh = (G.viletryx - G.bmaporgx + MAXRADIUS * 2) >> MAPBLOCKSHIFT;
  let yl = (G.viletryy - G.bmaporgy - MAXRADIUS * 2) >> MAPBLOCKSHIFT;
  let yh = (G.viletryy - G.bmaporgy + MAXRADIUS * 2) >> MAPBLOCKSHIFT;
  G.vileobj = a;
  cursor_init(1, xl, xh, yl, yh);
  pc = L_VILECHASE_LOOP;
}
fn p_vilechase_loop() {
  for (var guard = 0; guard < 1000000; guard++) {
    let t = cursor_next(1, false);
    if (t == -1) { a1(L(0)); pc = L_CHASE; return; }
    var ok = (mo[t].flags & MF_CORPSE) != 0 && mo[t].tics == -1 && info(mo[t].mtype, MI_RAISESTATE) != 0;
    if (ok) {
      let maxdist = info(mo[t].mtype, MI_RADIUS) + info(MT_ARCH_VILE, MI_RADIUS);
      if (iabs(mo[t].x - G.viletryx) > maxdist || iabs(mo[t].y - G.viletryy) > maxdist) { ok = false; }
    }
    if (ok) {
      G.corpsehit = t;
      mo[t].momx = 0; mo[t].momy = 0;
      mo[t].height = mo[t].height << 2u;
      a3(t, mo[t].x, mo[t].y); mcall(L_CHECKPOS, L_VILECHASE_CHK); return;
    }
    cursor_advance(1);
  }
}
fn p_vilechase_chk() {
  let t = L(7);
  mo[t].height = mo[t].height >> 2u;
  if (rv == 0) { cursor_advance(1); pc = L_VILECHASE_LOOP; return; }
  let a = L(0);
  let temp = mo[a].targ;
  mo[a].targ = t;
  A_FaceTarget(a);
  mo[a].targ = temp;
  a2(a, S_ARCH_VILE_HEAL_1); mcall(L_SETSTATE, L_VILECHASE_2);
}
fn p_vilechase_2() {
  let t = L(7);
  S_StartSound(t, SFX_SLOP);
  a2(t, info(mo[t].mtype, MI_RAISESTATE)); mcall(L_SETSTATE, L_VILECHASE_3);
}
fn p_vilechase_3() {
  let t = L(7);
  let ty = mo[t].mtype;
  mo[t].height = mo[t].height << 2u;
  mo[t].flags = info(ty, MI_FLAGS);
  mo[t].health = info(ty, MI_SPAWNHEALTH);
  mo[t].targ = -1;
  mret(0);
}

// ---------------------------------------------------------------- arch-vile blast
const L_VILEATK_1: i32 = 273;
fn act_vile_blast() {
  enter(2); let a = ar[0];
  let t = mo[a].targ;
  if (t == -1) { mret(0); return; }
  A_FaceTarget(a);
  if (!P_CheckSight(a, t)) { mret(0); return; }
  S_StartSound(a, SFX_BAREXP);
  SL(0, a); SL(1, t);
  a4(t, a, a, 20); mcall(L_DAMAGE, L_VILEATK_1);
}
fn p_vileatk_1() {
  let a = L(0); let t = L(1);
  mo[t].momz = 1000 * FRACUNIT / info(mo[t].mtype, MI_MASS);
  let an = fineidx(mo[a].angle);
  let fire = mo[a].tracer;
  if (fire == -1) { mret(0); return; }
  mo[fire].x = mo[t].x - FixedMul(24 * FRACUNIT, finecosine(an));
  mo[fire].y = mo[t].y - FixedMul(24 * FRACUNIT, finesine(an));
  a3(fire, a, 70); pc = L_RADIUS;
}

// ---------------------------------------------------------------- Icon of Sin
const L_SPAWNFLY: i32 = 275;
const L_SPAWNFLY_1: i32 = 276;
const L_SPAWNFLY_2: i32 = 277;
fn p_spawnfly() {
  enter(2);
  let a = ar[0];
  mo[a].reactiontime = mo[a].reactiontime - 1;
  if (mo[a].reactiontime != 0) { mret(0); return; }
  let tg = mo[a].targ;
  var tx = 0; var ty = 0; var tz = 0;
  if (tg != -1) { tx = mo[tg].x; ty = mo[tg].y; tz = mo[tg].z; }
  let fog = P_SpawnMobj(tx, ty, tz, MT_SPAWN_FIRE);
  S_StartSound(fog, SFX_TELEPT);
  let r = P_Random();
  var t = MT_BARON;
  if (r < 50) { t = MT_IMP; } else if (r < 90) { t = MT_DEMON; } else if (r < 120) { t = MT_SPECTRE; }
  else if (r < 130) { t = MT_PAIN_ELEMENTAL; } else if (r < 160) { t = MT_CACODEMON; } else if (r < 162) { t = MT_ARCH_VILE; }
  else if (r < 172) { t = MT_REVENANT; } else if (r < 192) { t = MT_ARACHNOTRON; } else if (r < 222) { t = MT_MANCUBUS; }
  else if (r < 246) { t = MT_HELL_KNIGHT; }
  let n = P_SpawnMobj(tx, ty, tz, t);
  SL(0, a); SL(1, n);
  if (P_LookForPlayers(n, true)) { a2(n, info(t, MI_SEESTATE)); mcall(L_SETSTATE, L_SPAWNFLY_1); return; }
  pc = L_SPAWNFLY_1;
}
fn p_spawnfly_1() { let n = L(1); a3(n, mo[n].x, mo[n].y); mcall(L_TELEMOVE, L_SPAWNFLY_2); }
fn p_spawnfly_2() { P_RemoveMobj(L(0)); mret(0); }

const L_BRAINSPIT_1: i32 = 279;
fn act_spit_cube() {
  enter(2);
  let a = ar[0];
  G.brain_easy = G.brain_easy ^ 1;
  if (G.gameskill <= 1 && G.brain_easy == 0) { mret(0); return; }
  let n = G.numbraintargets;
  if (n <= 0) { mret(0); return; }
  let targ = G.braintargets[G.braintargeton];
  G.braintargeton = (G.braintargeton + 1) % n;
  SL(0, a); SL(1, targ);
  a3(a, targ, MT_SPAWN_CUBE); mcall(L_SPAWNMISSILE, L_BRAINSPIT_1);
}
fn p_brainspit_1() {
  let a = L(0); let targ = L(1); let m = rv;
  mo[m].targ = targ;
  let my = mo[m].momy;
  let tics = st_tics(mo[m].state);
  if (my != 0 && tics != 0) { mo[m].reactiontime = ((mo[targ].y - mo[a].y) / my) / tics; }
  else { mo[m].reactiontime = 0; }
  S_StartSound(-1, SFX_BOSPIT);
  mret(0);
}

// death explosions: frame 0 actor, 1 x, 2 rocket
const L_BRAINSCREAM_LOOP: i32 = 281;
const L_BRAINSCREAM_1: i32 = 282;
const L_BRAINEXPL_1: i32 = 284;
fn act_icon_death_explosions() {
  enter(3); let a = ar[0]; SL(0, a); SL(1, mo[a].x - 196 * FRACUNIT);
  pc = L_BRAINSCREAM_LOOP;
}
fn brain_rocket(x: i32, y: i32) -> i32 {
  let z = 128 + P_Random() * 2 * FRACUNIT;
  let th = P_SpawnMobj(x, y, z, MT_ROCKET);
  mo[th].momz = P_Random() * 512;
  return th;
}
fn p_brainscream_loop() {
  let a = L(0); let x = L(1);
  if (x >= mo[a].x + 320 * FRACUNIT) { S_StartSound(-1, SFX_BOSDTH); mret(0); return; }
  let th = brain_rocket(x, mo[a].y - 320 * FRACUNIT);
  SL(2, th);
  a2(th, S_ICON_EXPLOSION_1); mcall(L_SETSTATE, L_BRAINSCREAM_1);
}
fn p_brainscream_1() {
  let th = L(2);
  mo[th].tics = mo[th].tics - (P_Random() & 7);
  if (mo[th].tics < 1) { mo[th].tics = 1; }
  SL(1, L(1) + 8 * FRACUNIT);
  pc = L_BRAINSCREAM_LOOP;
}
fn act_icon_explosion_again() {
  enter(1); let a = ar[0];
  let x = mo[a].x + P_SubRandom() * 2048;
  let th = brain_rocket(x, mo[a].y);
  SL(0, th);
  a2(th, S_ICON_EXPLOSION_1); mcall(L_SETSTATE, L_BRAINEXPL_1);
}
fn p_brainexpl_1() {
  let th = L(0);
  mo[th].tics = mo[th].tics - (P_Random() & 7);
  if (mo[th].tics < 1) { mo[th].tics = 1; }
  mret(0);
}

// ---------------------------------------------------------------- BFG rays (frame 0 shot, 1 i)
const L_BFGSPRAY_LOOP: i32 = 286;
fn act_bfg_rays() { enter(2); SL(0, ar[0]); SL(1, 0); pc = L_BFGSPRAY_LOOP; }
fn p_bfgspray_loop() {
  let m = L(0);
  for (var guard = 0; guard < 64; guard++) {
    let i = L(1);
    if (i >= 40) { mret(0); return; }
    SL(1, i + 1);
    let an = mo[m].angle - ANG45 + 0x01999999u * u32(i);
    let src = mo[m].targ;
    P_AimLineAttack(src, an, 16 * 64 * FRACUNIT);
    let lt = G.linetarget;
    if (lt == -1) { continue; }
    P_SpawnMobj(mo[lt].x, mo[lt].y, mo[lt].z + (mo[lt].height >> 2u), MT_BFG_HIT);
    var dmg = 0;
    for (var j = 0; j < 15; j++) { dmg = dmg + (P_Random() & 7) + 1; }
    a4(lt, src, src, dmg); mcall(L_DAMAGE, L_BFGSPRAY_LOOP); return;
  }
  mret(0);
}

// ---------------------------------------------------------------- object action entry points (L_ACT + action)
fn is_weapon_action(act: i32) -> bool {
  switch (act) {
    case ACT_BFG_CHARGE_SOUND, ACT_CHECK_RELOAD, ACT_CLOSE_SUPER_SHOTGUN, ACT_FIRE_BFG, ACT_FIRE_CHAINGUN, ACT_FIRE_PISTOL,
         ACT_FIRE_PLASMA, ACT_FIRE_ROCKET, ACT_FIRE_SHOTGUN, ACT_FIRE_SUPER_SHOTGUN, ACT_GUN_FLASH, ACT_LIGHT_1, ACT_LIGHT_2,
         ACT_LIGHT_OFF, ACT_LOAD_SUPER_SHOTGUN, ACT_LOWER_WEAPON, ACT_OPEN_SUPER_SHOTGUN, ACT_PUNCH, ACT_RAISE_WEAPON,
         ACT_REFIRE, ACT_SAW, ACT_WEAPON_READY: { return true; }
    default: { return false; }
  }
}
fn is_simple_mobj_action(act: i32) -> bool {
  switch (act) {
    case ACT_FACE_TARGET, ACT_BECOME_PASSABLE, ACT_DEATH_CRY, ACT_GIB_SOUND, ACT_PAIN_SOUND, ACT_PLAYER_DEATH_CRY,
         ACT_LAST_BOSS, ACT_LAST_KEEN, ACT_ICON_WAKES, ACT_ICON_PAIN, ACT_ICON_ENDS_LEVEL, ACT_HOMING, ACT_LOST_SOUL_CHARGE,
         ACT_MANCUBUS_READY, ACT_REVENANT_SWING, ACT_ARCH_VILE_START, ACT_FIRE_FOLLOWS, ACT_FIRE_FOLLOWS_WITH_CRACKLE,
         ACT_FIRE_STARTS, ACT_ARCH_VILE_MARK: { return true; }
    default: { return false; }
  }
}
// interface for procs_map.wgsl: simple actions run as leaves, the others through the machine
fn mobj_action_is_machine(act: i32) -> bool { return !is_weapon_action(act) && !is_simple_mobj_action(act) && act > 0 && act <= 74; }
fn mobj_action_leaf(m: i32, act: i32) { if (is_simple_mobj_action(act)) { mobj_simple_action(m, act); } }

fn act_chase() { pc = L_CHASE; }
fn act_chase_hoof() { S_StartSound(ar[0], SFX_HOOF); pc = L_CHASE; }
fn act_chase_metal() { S_StartSound(ar[0], SFX_METAL); pc = L_CHASE; }
fn act_chase_arach() { S_StartSound(ar[0], SFX_BSPWLK); pc = L_CHASE; }
fn act_zombieman_shot() { ar[1] = 0; pc = L_MONGUN; }
fn act_shotgun_guy_shot() { ar[1] = 1; pc = L_MONGUN; }
fn act_chaingunner_shot() { ar[1] = 2; pc = L_MONGUN; }
fn act_chaingunner_refire() { ar[1] = 40; pc = L_REFIRE; }
fn act_mastermind_refire() { ar[1] = 10; pc = L_REFIRE; }
fn act_imp_attack() { ar[1] = 0; pc = L_MELMIS; }
fn act_demon_bite() { ar[1] = 1; pc = L_MELMIS; }
fn act_cacodemon_attack() { ar[1] = 2; pc = L_MELMIS; }
fn act_baron_attack() { ar[1] = 3; pc = L_MELMIS; }
fn act_revenant_punch() { ar[1] = 4; pc = L_MELMIS; }
fn act_cyberdemon_rocket() { ar[1] = 5; pc = L_MELMIS; }
fn act_arachnotron_shot() { ar[1] = 6; pc = L_MELMIS; }
fn act_volley1() { ar[1] = 1; pc = L_FATVOL; }
fn act_volley2() { ar[1] = 2; pc = L_FATVOL; }
fn act_volley3() { ar[1] = 3; pc = L_FATVOL; }
fn act_explode() { let a = ar[0]; a3(a, mo[a].targ, 128); pc = L_RADIUS; }
fn act_cube_flies() { pc = L_SPAWNFLY; }
fn act_cube_flies_sound() { S_StartSound(ar[0], SFX_BOSCUB); pc = L_SPAWNFLY; }
