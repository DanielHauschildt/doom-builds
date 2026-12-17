//! Chapter 06 — OWNER: agent B. Monsters: noise, waking, looking, reach, walking, chasing, attacks, pain and death,
//! last boss of a level, Icon of Sin.
use super::mobj::*;
use super::*;
use crate::defs::*;
use crate::info::*;

pub const DI_NODIR: i32 = 8;
const XSPEED: [Fixed; 8] = [FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000, 0, 47000];
const YSPEED: [Fixed; 8] = [0, 47000, FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000];
const OPPOSITE: [i32; 9] = [4, 5, 6, 7, 0, 1, 2, 3, 8];
const DIAGS: [i32; 4] = [3, 1, 5, 7];
const SKULLSPEED: Fixed = 20 * FRACUNIT;
const FATSPREAD: Angle = ANG90 / 8;
const TRACEANGLE: Angle = 0x0c00_0000;

fn fast(w: &World) -> bool {
    is_nightmare(w) || w.opts.fastparm
}

// ---------------------------------------------------------------- §1 noise

/// Noise of a shot (ch06 §1).
pub fn noise_alert(w: &mut World, target: MobjId, emitter: MobjId) {
    w.validcount = w.validcount.wrapping_add(1);
    let sec = mobj_sector(w, emitter);
    recursive_sound(w, sec, 0, target);
}

fn recursive_sound(w: &mut World, sec: usize, soundblocks: i32, target: MobjId) {
    {
        let s = &mut w.level.sectors[sec];
        if s.validcount == w.validcount && s.soundtraversed <= soundblocks + 1 {
            return;
        }
        s.validcount = w.validcount;
        s.soundtraversed = soundblocks + 1;
        s.soundtarget = Some(target);
    }
    let (start, count) = (w.level.sectors[sec].line_start, w.level.sectors[sec].line_count);
    for i in 0..count {
        let li = w.level.sector_lines[start + i];
        let line = &w.level.lines[li];
        if line.flags & crate::level::ML_TWOSIDED == 0 {
            continue;
        }
        // opening (without touching the last opening, ch05 §0.2)
        if line.sidenum[1] == -1 {
            continue;
        }
        let front = w.level.sides[line.sidenum[0] as usize].sector;
        let back = w.level.sides[line.sidenum[1] as usize].sector;
        let (fs, bs) = (&w.level.sectors[front], &w.level.sectors[back]);
        let top = fs.ceilingheight.min(bs.ceilingheight);
        let bottom = fs.floorheight.max(bs.floorheight);
        if top.wrapping_sub(bottom) <= 0 {
            continue;
        }
        let other = if front == sec { back } else { front };
        if line.flags & crate::level::ML_SOUNDBLOCK != 0 {
            if soundblocks == 0 {
                recursive_sound(w, other, 1, target);
            }
        } else {
            recursive_sound(w, other, soundblocks, target);
        }
    }
}

// ---------------------------------------------------------------- §3 reach

/// Within melee reach (ch06 §3.1) of the object's target.
pub fn check_melee_range(w: &mut World, actor: MobjId) -> bool {
    let pl = match w.mobjs[actor].target {
        Some(t) => t,
        None => return false,
    };
    let dist = approx_distance(w.mobjs[pl].x.wrapping_sub(w.mobjs[actor].x), w.mobjs[pl].y.wrapping_sub(w.mobjs[actor].y));
    let reach = if w.opts.version == GameVersion::V1_2 {
        MELEERANGE
    } else {
        MELEERANGE - 20 * FRACUNIT + w.info.mobjinfo[w.mobjs[pl].typ].radius
    };
    if dist >= reach {
        return false;
    }
    sight::check_sight(w, actor, pl)
}

/// Deciding to shoot (ch06 §3.2).
fn check_missile_range(w: &mut World, actor: MobjId) -> bool {
    let t = w.mobjs[actor].target.unwrap();
    if !sight::check_sight(w, actor, t) {
        return false;
    }
    if w.mobjs[actor].flags & MF_JUSTHIT != 0 {
        w.mobjs[actor].flags &= !MF_JUSTHIT;
        return true;
    }
    if w.mobjs[actor].reactiontime != 0 {
        return false;
    }
    let a = &w.mobjs[actor];
    let typ = a.typ;
    let mut dist = approx_distance(a.x.wrapping_sub(w.mobjs[t].x), a.y.wrapping_sub(w.mobjs[t].y)).wrapping_sub(64 * FRACUNIT);
    if w.info.mobjinfo[typ].meleestate == 0 {
        dist = dist.wrapping_sub(128 * FRACUNIT);
    }
    dist >>= 16;
    if typ == MT_ARCH_VILE && dist > 14 * 64 {
        return false;
    }
    if typ == MT_REVENANT {
        if dist < 196 {
            return false;
        }
        dist >>= 1;
    }
    if typ == MT_CYBERDEMON || typ == MT_SPIDER_MASTERMIND || typ == MT_LOST_SOUL {
        dist >>= 1;
    }
    if dist > 200 {
        dist = 200;
    }
    if typ == MT_CYBERDEMON && dist > 160 {
        dist = 160;
    }
    w.p_random() >= dist
}

// ---------------------------------------------------------------- §4 walking

/// Taking a step (ch06 §4.1).
pub fn p_move(w: &mut World, actor: MobjId) -> bool {
    let dir = w.mobjs[actor].movedir;
    if dir == DI_NODIR {
        return false;
    }
    if !(0..8).contains(&dir) {
        crate::wad::fatal("Weird actor->movedir!");
    }
    let speed = w.info.mobjinfo[w.mobjs[actor].typ].speed;
    let tryx = w.mobjs[actor].x.wrapping_add(speed.wrapping_mul(XSPEED[dir as usize]));
    let tryy = w.mobjs[actor].y.wrapping_add(speed.wrapping_mul(YSPEED[dir as usize]));
    if !map::try_move(w, actor, tryx, tryy) {
        if w.mobjs[actor].flags & MF_FLOAT != 0 && w.floatok {
            let tf = w.tmfloorz;
            let m = &mut w.mobjs[actor];
            if m.z < tf {
                m.z = m.z.wrapping_add(FLOATSPEED);
            } else {
                m.z = m.z.wrapping_sub(FLOATSPEED);
            }
            m.flags |= MF_INFLOAT;
            return true;
        }
        if w.numspechit <= 0 {
            return false;
        }
        w.mobjs[actor].movedir = DI_NODIR;
        let mut good = false;
        while w.numspechit > 0 {
            w.numspechit -= 1;
            let ld = w.spechit[w.numspechit as usize];
            if spec::use_special_line(w, actor, ld, 0) {
                good = true;
            }
        }
        w.numspechit = -1;
        return good;
    }
    let m = &mut w.mobjs[actor];
    m.flags &= !MF_INFLOAT;
    if m.flags & MF_FLOAT == 0 {
        m.z = m.floorz;
    }
    true
}

/// Trying a direction (ch06 §4.2).
fn try_walk(w: &mut World, actor: MobjId) -> bool {
    if !p_move(w, actor) {
        return false;
    }
    let r = w.p_random() & 15;
    w.mobjs[actor].movecount = r;
    true
}

/// Choosing a new direction (ch06 §4.3).
pub fn new_chase_dir(w: &mut World, actor: MobjId) {
    let t = match w.mobjs[actor].target {
        Some(t) => t,
        None => crate::wad::fatal("P_NewChaseDir: called with no target"),
    };
    let olddir = w.mobjs[actor].movedir;
    let turnaround = if (0..=8).contains(&olddir) { OPPOSITE[olddir as usize] } else { DI_NODIR };
    let deltax = w.mobjs[t].x.wrapping_sub(w.mobjs[actor].x);
    let deltay = w.mobjs[t].y.wrapping_sub(w.mobjs[actor].y);
    let mut d = [0i32; 3];
    d[1] = if deltax > 10 * FRACUNIT {
        0
    } else if deltax < -10 * FRACUNIT {
        4
    } else {
        DI_NODIR
    };
    d[2] = if deltay < -10 * FRACUNIT {
        6
    } else if deltay > 10 * FRACUNIT {
        2
    } else {
        DI_NODIR
    };
    if d[1] != DI_NODIR && d[2] != DI_NODIR {
        let idx = (((deltay < 0) as usize) << 1) + (deltax > 0) as usize;
        w.mobjs[actor].movedir = DIAGS[idx];
        if DIAGS[idx] != turnaround && try_walk(w, actor) {
            return;
        }
    }
    if w.p_random() > 200 || deltay.wrapping_abs() > deltax.wrapping_abs() {
        d.swap(1, 2);
    }
    if d[1] == turnaround {
        d[1] = DI_NODIR;
    }
    if d[2] == turnaround {
        d[2] = DI_NODIR;
    }
    if d[1] != DI_NODIR {
        w.mobjs[actor].movedir = d[1];
        if try_walk(w, actor) {
            return;
        }
    }
    if d[2] != DI_NODIR {
        w.mobjs[actor].movedir = d[2];
        if try_walk(w, actor) {
            return;
        }
    }
    if olddir != DI_NODIR {
        w.mobjs[actor].movedir = olddir;
        if try_walk(w, actor) {
            return;
        }
    }
    if w.p_random() & 1 != 0 {
        for tdir in 0..=7 {
            if tdir != turnaround {
                w.mobjs[actor].movedir = tdir;
                if try_walk(w, actor) {
                    return;
                }
            }
        }
    } else {
        for tdir in (0..=7).rev() {
            if tdir != turnaround {
                w.mobjs[actor].movedir = tdir;
                if try_walk(w, actor) {
                    return;
                }
            }
        }
    }
    if turnaround != DI_NODIR {
        w.mobjs[actor].movedir = turnaround;
        if try_walk(w, actor) {
            return;
        }
    }
    w.mobjs[actor].movedir = DI_NODIR;
}

// ---------------------------------------------------------------- §2 looking

/// Looking for a player (ch06 §2.1). Only players' bodies are found (VARIANT §6).
pub fn look_for_players(w: &mut World, actor: MobjId, allaround: bool) -> bool {
    let mut c = 0;
    let stop = (w.mobjs[actor].lastlook - 1) & 3;
    loop {
        let ll = w.mobjs[actor].lastlook;
        if w.playeringame[ll as usize] {
            let examined = c;
            c += 1;
            if examined == 2 || ll == stop {
                return false;
            }
            let pl = ll as usize;
            let ok = (|| {
                if w.players[pl].health <= 0 {
                    return None;
                }
                let pmo = w.players[pl].mo?;
                if !sight::check_sight(w, actor, pmo) {
                    return None;
                }
                if !allaround {
                    let a = &w.mobjs[actor];
                    let b = &w.mobjs[pmo];
                    let an = point_to_angle2(a.x, a.y, b.x, b.y).wrapping_sub(a.angle);
                    if an > ANG90 && an < ANG270 {
                        let dist = approx_distance(b.x.wrapping_sub(a.x), b.y.wrapping_sub(a.y));
                        if dist > MELEERANGE {
                            return None;
                        }
                    }
                }
                Some(pmo)
            })();
            if let Some(pmo) = ok {
                w.mobjs[actor].target = Some(pmo);
                return true;
            }
        }
        w.mobjs[actor].lastlook = (ll + 1) & 3;
    }
}

/// `look for a target` (ch06 §2).
pub fn a_look(w: &mut World, actor: MobjId) {
    w.mobjs[actor].threshold = 0;
    let sec = mobj_sector(w, actor);
    let mut seeyou = false;
    if let Some(targ) = w.level.sectors[sec].soundtarget {
        if w.mobjs[targ].flags & MF_SHOOTABLE != 0 {
            w.mobjs[actor].target = Some(targ);
            if w.mobjs[actor].flags & MF_AMBUSH != 0 {
                if sight::check_sight(w, actor, targ) {
                    seeyou = true;
                }
            } else {
                seeyou = true;
            }
        }
    }
    if !seeyou && !look_for_players(w, actor, false) {
        return;
    }
    let typ = w.mobjs[actor].typ;
    let seesound = w.info.mobjinfo[typ].seesound;
    if seesound != 0 {
        let sound = match seesound {
            SFX_POSIT1 | SFX_POSIT2 | SFX_POSIT3 => SFX_POSIT1 + (w.p_random() % 3) as usize,
            SFX_BGSIT1 | SFX_BGSIT2 => SFX_BGSIT1 + (w.p_random() % 2) as usize,
            s => s,
        };
        if typ == MT_SPIDER_MASTERMIND || typ == MT_CYBERDEMON {
            w.start_sound(None, sound);
        } else {
            w.start_sound(Some(actor), sound);
        }
    }
    let ss = w.info.mobjinfo[typ].seestate;
    set_mobj_state(w, actor, ss);
}

// ---------------------------------------------------------------- §5 chasing

/// `chase` (ch06 §5).
pub fn a_chase(w: &mut World, actor: MobjId) {
    {
        let a = &mut w.mobjs[actor];
        if a.reactiontime != 0 {
            a.reactiontime -= 1;
        }
    }
    if w.mobjs[actor].threshold != 0 {
        let gone = match w.mobjs[actor].target {
            None => true,
            Some(t) => w.mobjs[t].health <= 0,
        };
        if w.opts.version != GameVersion::V1_2 && gone {
            w.mobjs[actor].threshold = 0;
        } else {
            w.mobjs[actor].threshold -= 1;
        }
    }
    {
        let a = &mut w.mobjs[actor];
        if (0..8).contains(&a.movedir) {
            a.angle &= 7 << 29;
            let delta = a.angle.wrapping_sub((a.movedir as u32) << 29) as i32;
            if delta > 0 {
                a.angle = a.angle.wrapping_sub(ANG90 / 2);
            } else if delta < 0 {
                a.angle = a.angle.wrapping_add(ANG90 / 2);
            }
        }
    }
    let typ = w.mobjs[actor].typ;
    let lost = match w.mobjs[actor].target {
        None => true,
        Some(t) => w.mobjs[t].flags & MF_SHOOTABLE == 0,
    };
    if lost {
        if look_for_players(w, actor, true) {
            return;
        }
        let s = w.info.mobjinfo[typ].spawnstate;
        set_mobj_state(w, actor, s);
        return;
    }
    if w.mobjs[actor].flags & MF_JUSTATTACKED != 0 {
        w.mobjs[actor].flags &= !MF_JUSTATTACKED;
        if !fast(w) {
            new_chase_dir(w, actor);
        }
        return;
    }
    let (melee, missile, attacksound, activesound) = {
        let i = &w.info.mobjinfo[typ];
        (i.meleestate, i.missilestate, i.attacksound, i.activesound)
    };
    if melee != 0 && check_melee_range(w, actor) {
        if attacksound != 0 {
            w.start_sound(Some(actor), attacksound);
        }
        set_mobj_state(w, actor, melee);
        return;
    }
    if missile != 0 && (fast(w) || w.mobjs[actor].movecount == 0) && check_missile_range(w, actor) {
        set_mobj_state(w, actor, missile);
        w.mobjs[actor].flags |= MF_JUSTATTACKED;
        return;
    }
    if w.opts.netgame && w.mobjs[actor].threshold == 0 {
        let t = w.mobjs[actor].target.unwrap();
        if !sight::check_sight(w, actor, t) && look_for_players(w, actor, true) {
            return;
        }
    }
    w.mobjs[actor].movecount = w.mobjs[actor].movecount.wrapping_sub(1);
    if w.mobjs[actor].movecount < 0 || !p_move(w, actor) {
        new_chase_dir(w, actor);
    }
    if activesound != 0 && w.p_random() < 3 {
        w.start_sound(Some(actor), activesound);
    }
}

// ---------------------------------------------------------------- §6 attacks

/// Facing the target (ch06 §6.1). A host only loses the flag ambush (VARIANT §5).
pub fn a_face_target(w: &mut World, actor: MobjId) {
    if w.mobjs[actor].possessor.is_some() {
        w.mobjs[actor].flags &= !MF_AMBUSH;
        return;
    }
    let t = match w.mobjs[actor].target {
        Some(t) => t,
        None => return,
    };
    w.mobjs[actor].flags &= !MF_AMBUSH;
    let (tx, ty, tshadow) = (w.mobjs[t].x, w.mobjs[t].y, w.mobjs[t].flags & MF_SHADOW != 0);
    let a = point_to_angle2(w.mobjs[actor].x, w.mobjs[actor].y, tx, ty);
    w.mobjs[actor].angle = a;
    if tshadow {
        let s = w.p_spread(21) as u32;
        w.mobjs[actor].angle = a.wrapping_add(s);
    }
}

fn has_target(w: &World, actor: MobjId) -> bool {
    w.mobjs[actor].target.is_some()
}

/// One monster bullet: spread first, then damage, then the shot (ch06 §6.2).
fn monster_bullet(w: &mut World, actor: MobjId, bangle: Angle, slope: Fixed) {
    let angle = bangle.wrapping_add(w.p_spread(20) as u32);
    let damage = (w.p_random() % 5 + 1) * 3;
    map::line_attack(w, actor, angle, MISSILERANGE, slope, damage);
}

pub fn a_pos_attack(w: &mut World, actor: MobjId) {
    if !has_target(w, actor) {
        return;
    }
    a_face_target(w, actor);
    let angle = w.mobjs[actor].angle;
    let slope = map::aim_line_attack(w, actor, angle, MISSILERANGE);
    w.start_sound(Some(actor), SFX_PISTOL);
    monster_bullet(w, actor, angle, slope);
}

pub fn a_spos_attack(w: &mut World, actor: MobjId) {
    if !has_target(w, actor) {
        return;
    }
    w.start_sound(Some(actor), SFX_SHOTGN);
    a_face_target(w, actor);
    let bangle = w.mobjs[actor].angle;
    let slope = map::aim_line_attack(w, actor, bangle, MISSILERANGE);
    for _ in 0..3 {
        monster_bullet(w, actor, bangle, slope);
    }
}

pub fn a_cpos_attack(w: &mut World, actor: MobjId) {
    if !has_target(w, actor) {
        return;
    }
    w.start_sound(Some(actor), SFX_SHOTGN);
    a_face_target(w, actor);
    let bangle = w.mobjs[actor].angle;
    let slope = map::aim_line_attack(w, actor, bangle, MISSILERANGE);
    monster_bullet(w, actor, bangle, slope);
}

/// Keeping on firing (ch06 §6.2), with 40 or 10.
pub fn a_refire(w: &mut World, actor: MobjId, chance: i32) {
    a_face_target(w, actor);
    if w.p_random() < chance {
        return;
    }
    let stop = match w.mobjs[actor].target {
        None => true,
        Some(t) => w.mobjs[t].health <= 0 || !sight::check_sight(w, actor, t),
    };
    if stop {
        let s = w.info.mobjinfo[w.mobjs[actor].typ].seestate;
        set_mobj_state(w, actor, s);
    }
}

pub fn a_bspi_attack(w: &mut World, actor: MobjId) {
    if !has_target(w, actor) {
        return;
    }
    a_face_target(w, actor);
    let t = w.mobjs[actor].target;
    spawn_missile(w, actor, t, MT_ARACHNOTRON_SHOT);
}

fn melee_damage(w: &mut World, actor: MobjId, dmg: i32) {
    let t = w.mobjs[actor].target;
    if let Some(t) = t {
        inter::damage_mobj(w, t, Some(actor), Some(actor), dmg);
    }
}

pub fn a_troop_attack(w: &mut World, actor: MobjId) {
    if !has_target(w, actor) {
        return;
    }
    a_face_target(w, actor);
    if check_melee_range(w, actor) {
        w.start_sound(Some(actor), SFX_CLAW);
        let d = (w.p_random() % 8 + 1) * 3;
        melee_damage(w, actor, d);
        return;
    }
    let t = w.mobjs[actor].target;
    spawn_missile(w, actor, t, MT_IMP_SHOT);
}

pub fn a_sarg_attack(w: &mut World, actor: MobjId) {
    if !has_target(w, actor) {
        return;
    }
    a_face_target(w, actor);
    let v12 = w.opts.version == GameVersion::V1_2;
    if !v12 && !check_melee_range(w, actor) {
        return;
    }
    let d = (w.p_random() % 10 + 1) * 4;
    if v12 {
        let angle = w.mobjs[actor].angle;
        map::line_attack(w, actor, angle, MELEERANGE, 0, d);
    } else {
        melee_damage(w, actor, d);
    }
}

pub fn a_head_attack(w: &mut World, actor: MobjId) {
    if !has_target(w, actor) {
        return;
    }
    a_face_target(w, actor);
    if check_melee_range(w, actor) {
        let d = (w.p_random() % 6 + 1) * 10;
        melee_damage(w, actor, d);
        return;
    }
    let t = w.mobjs[actor].target;
    spawn_missile(w, actor, t, MT_CACODEMON_SHOT);
}

pub fn a_cyber_attack(w: &mut World, actor: MobjId) {
    if !has_target(w, actor) {
        return;
    }
    a_face_target(w, actor);
    let t = w.mobjs[actor].target;
    spawn_missile(w, actor, t, MT_ROCKET);
}

pub fn a_bruis_attack(w: &mut World, actor: MobjId) {
    if !has_target(w, actor) {
        return;
    }
    if check_melee_range(w, actor) {
        w.start_sound(Some(actor), SFX_CLAW);
        let d = (w.p_random() % 8 + 1) * 10;
        melee_damage(w, actor, d);
        return;
    }
    let t = w.mobjs[actor].target;
    spawn_missile(w, actor, t, MT_BARON_SHOT);
}

/// Revenant launch (ch06 §6.4).
pub fn a_skel_missile(w: &mut World, actor: MobjId) {
    if !has_target(w, actor) {
        return;
    }
    a_face_target(w, actor);
    w.mobjs[actor].z = w.mobjs[actor].z.wrapping_add(16 * FRACUNIT);
    let t = w.mobjs[actor].target;
    let mo = spawn_missile(w, actor, t, MT_REVENANT_MISSILE);
    w.mobjs[actor].z = w.mobjs[actor].z.wrapping_sub(16 * FRACUNIT);
    let m = &mut w.mobjs[mo];
    m.x = m.x.wrapping_add(m.momx);
    m.y = m.y.wrapping_add(m.momy);
    m.tracer = t;
}

/// The homing missile in flight (ch06 §6.4).
pub fn a_tracer(w: &mut World, actor: MobjId) {
    if w.gametic & 3 != 0 {
        return;
    }
    let (x, y, z) = (w.mobjs[actor].x, w.mobjs[actor].y, w.mobjs[actor].z);
    spawn_puff(w, x, y, z);
    let (mx, my) = (w.mobjs[actor].momx, w.mobjs[actor].momy);
    let th = spawn_mobj(w, x.wrapping_sub(mx), y.wrapping_sub(my), z, MT_SMOKE);
    w.mobjs[th].momz = FRACUNIT;
    let r = w.p_random() & 3;
    {
        let t = &mut w.mobjs[th];
        t.tics = t.tics.wrapping_sub(r);
        if t.tics < 1 {
            t.tics = 1;
        }
    }
    let dest = match w.mobjs[actor].tracer {
        Some(d) if w.mobjs[d].health > 0 => d,
        _ => return,
    };
    let (dx, dy, dz) = (w.mobjs[dest].x, w.mobjs[dest].y, w.mobjs[dest].z);
    let exact = point_to_angle2(x, y, dx, dy);
    let speed = w.info.mobjinfo[w.mobjs[actor].typ].speed;
    let a = &mut w.mobjs[actor];
    if exact != a.angle {
        if exact.wrapping_sub(a.angle) > 0x8000_0000 {
            a.angle = a.angle.wrapping_sub(TRACEANGLE);
            if exact.wrapping_sub(a.angle) < 0x8000_0000 {
                a.angle = exact;
            }
        } else {
            a.angle = a.angle.wrapping_add(TRACEANGLE);
            if exact.wrapping_sub(a.angle) > 0x8000_0000 {
                a.angle = exact;
            }
        }
    }
    let f = fine(a.angle);
    a.momx = fixed_mul(speed, finecosine(f));
    a.momy = fixed_mul(speed, finesine(f));
    let mut dist = approx_distance(dx.wrapping_sub(a.x), dy.wrapping_sub(a.y));
    dist = if speed != 0 { dist.wrapping_div(speed) } else { 0 };
    if dist < 1 {
        dist = 1;
    }
    let slope = dz.wrapping_add(40 * FRACUNIT).wrapping_sub(a.z).wrapping_div(dist);
    if slope < a.momz {
        a.momz = a.momz.wrapping_sub(FRACUNIT / 8);
    } else {
        a.momz = a.momz.wrapping_add(FRACUNIT / 8);
    }
}

pub fn a_skel_whoosh(w: &mut World, actor: MobjId) {
    if !has_target(w, actor) {
        return;
    }
    a_face_target(w, actor);
    w.start_sound(Some(actor), SFX_SKESWG);
}

pub fn a_skel_fist(w: &mut World, actor: MobjId) {
    if !has_target(w, actor) {
        return;
    }
    a_face_target(w, actor);
    if check_melee_range(w, actor) {
        let d = (w.p_random() % 10 + 1) * 6;
        w.start_sound(Some(actor), SFX_SKEPCH);
        melee_damage(w, actor, d);
    }
}

pub fn a_fat_raise(w: &mut World, actor: MobjId) {
    a_face_target(w, actor);
    w.start_sound(Some(actor), SFX_MANATK);
}

fn turn_missile(w: &mut World, mo: MobjId, delta: Angle, add: bool) {
    let speed = w.info.mobjinfo[w.mobjs[mo].typ].speed;
    let m = &mut w.mobjs[mo];
    m.angle = if add { m.angle.wrapping_add(delta) } else { m.angle.wrapping_sub(delta) };
    let f = fine(m.angle);
    m.momx = fixed_mul(speed, finecosine(f));
    m.momy = fixed_mul(speed, finesine(f));
}

/// Mancubus volleys 1 to 3 (ch06 §6.5).
pub fn a_fat_attack(w: &mut World, actor: MobjId, volley: i32) {
    a_face_target(w, actor);
    let t = w.mobjs[actor].target;
    match volley {
        1 => {
            w.mobjs[actor].angle = w.mobjs[actor].angle.wrapping_add(FATSPREAD);
            spawn_missile(w, actor, t, MT_MANCUBUS_SHOT);
            let mo = spawn_missile(w, actor, t, MT_MANCUBUS_SHOT);
            turn_missile(w, mo, FATSPREAD, true);
        }
        2 => {
            w.mobjs[actor].angle = w.mobjs[actor].angle.wrapping_sub(FATSPREAD);
            spawn_missile(w, actor, t, MT_MANCUBUS_SHOT);
            let mo = spawn_missile(w, actor, t, MT_MANCUBUS_SHOT);
            turn_missile(w, mo, FATSPREAD * 2, false);
        }
        _ => {
            let mo = spawn_missile(w, actor, t, MT_MANCUBUS_SHOT);
            turn_missile(w, mo, FATSPREAD / 2, false);
            let mo = spawn_missile(w, actor, t, MT_MANCUBUS_SHOT);
            turn_missile(w, mo, FATSPREAD / 2, true);
        }
    }
}

/// Arch-vile chase: raising the dead (ch06 §6.6), then chasing.
pub fn a_vile_chase(w: &mut World, actor: MobjId) {
    let dir = w.mobjs[actor].movedir;
    if dir != DI_NODIR && (0..8).contains(&dir) {
        let speed = w.info.mobjinfo[w.mobjs[actor].typ].speed;
        let tryx = w.mobjs[actor].x.wrapping_add(speed.wrapping_mul(XSPEED[dir as usize]));
        let tryy = w.mobjs[actor].y.wrapping_add(speed.wrapping_mul(YSPEED[dir as usize]));
        let (ox, oy) = (w.level.bmaporgx, w.level.bmaporgy);
        let xl = tryx.wrapping_sub(ox).wrapping_sub(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
        let xh = tryx.wrapping_sub(ox).wrapping_add(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
        let yl = tryy.wrapping_sub(oy).wrapping_sub(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
        let yh = tryy.wrapping_sub(oy).wrapping_add(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
        let vile_radius = w.info.mobjinfo[MT_ARCH_VILE].radius;
        for bx in xl..=xh {
            for by in yl..=yh {
                let mut corpsehit: Option<MobjId> = None;
                let mut f = |w: &mut World, thing: MobjId| -> bool {
                    let m = &w.mobjs[thing];
                    if m.flags & MF_CORPSE == 0 || m.tics != -1 {
                        return true;
                    }
                    let info = &w.info.mobjinfo[m.typ];
                    if info.raisestate == S_NONE {
                        return true;
                    }
                    let maxdist = info.radius.wrapping_add(vile_radius);
                    if m.x.wrapping_sub(tryx).wrapping_abs() > maxdist || m.y.wrapping_sub(tryy).wrapping_abs() > maxdist {
                        return true;
                    }
                    let (x, y) = {
                        let m = &mut w.mobjs[thing];
                        m.momx = 0;
                        m.momy = 0;
                        m.height = m.height.wrapping_shl(2);
                        (m.x, m.y)
                    };
                    let check = map::check_position(w, thing, x, y);
                    w.mobjs[thing].height >>= 2;
                    if !check {
                        return true;
                    }
                    corpsehit = Some(thing);
                    false
                };
                if !maputl::block_things_iterator(w, bx, by, &mut f) {
                    if let Some(c) = corpsehit {
                        raise_corpse(w, actor, c);
                        return;
                    }
                }
            }
        }
    }
    a_chase(w, actor);
}

fn raise_corpse(w: &mut World, actor: MobjId, corpse: MobjId) {
    let temp = w.mobjs[actor].target;
    w.mobjs[actor].target = Some(corpse);
    a_face_target(w, actor);
    w.mobjs[actor].target = temp;
    set_mobj_state(w, actor, S_ARCH_VILE_HEAL_1);
    w.start_sound(Some(corpse), SFX_SLOP);
    let typ = w.mobjs[corpse].typ;
    let rs = w.info.mobjinfo[typ].raisestate;
    set_mobj_state(w, corpse, rs);
    let (flags, health) = (w.info.mobjinfo[typ].flags, w.info.mobjinfo[typ].spawnhealth);
    let c = &mut w.mobjs[corpse];
    c.height = c.height.wrapping_shl(2);
    c.flags = flags;
    c.health = health;
    c.target = None;
}

/// Keeping the fire on the victim (ch06 §6.6).
pub fn a_fire(w: &mut World, actor: MobjId) {
    let dest = match w.mobjs[actor].tracer {
        Some(d) => d,
        None => return,
    };
    // without an arch-vile (only after loading a saved game) the fire can't follow
    let target = match w.mobjs[actor].target {
        Some(t) => t,
        None => return,
    };
    if !sight::check_sight(w, target, dest) {
        return;
    }
    let (dx, dy, dz, da) = (w.mobjs[dest].x, w.mobjs[dest].y, w.mobjs[dest].z, w.mobjs[dest].angle);
    maputl::unset_thing_position(w, actor);
    {
        let a = &mut w.mobjs[actor];
        a.x = dx.wrapping_add(fixed_mul(24 * FRACUNIT, finecosine(fine(da))));
        a.y = dy.wrapping_add(fixed_mul(24 * FRACUNIT, finesine(fine(da))));
        a.z = dz;
    }
    maputl::set_thing_position(w, actor);
}

/// Marking the victim (ch06 §6.6).
pub fn a_vile_target(w: &mut World, actor: MobjId) {
    let t = match w.mobjs[actor].target {
        Some(t) => t,
        None => return,
    };
    a_face_target(w, actor);
    // y = the target's x: an original mistake that must be kept
    let (tx, tz) = (w.mobjs[t].x, w.mobjs[t].z);
    let fog = spawn_mobj(w, tx, tx, tz, MT_ARCH_VILE_FIRE);
    w.mobjs[actor].tracer = Some(fog);
    w.mobjs[fog].target = Some(actor);
    w.mobjs[fog].tracer = Some(t);
    a_fire(w, fog);
}

/// The blast (ch06 §6.6).
pub fn a_vile_attack(w: &mut World, actor: MobjId) {
    let t = match w.mobjs[actor].target {
        Some(t) => t,
        None => return,
    };
    a_face_target(w, actor);
    if !sight::check_sight(w, actor, t) {
        return;
    }
    w.start_sound(Some(actor), SFX_BAREXP);
    inter::damage_mobj(w, t, Some(actor), Some(actor), 20);
    let mass = w.info.mobjinfo[w.mobjs[t].typ].mass;
    w.mobjs[t].momz = if mass != 0 { (1000 * FRACUNIT).wrapping_div(mass) } else { 0 };
    let an = fine(w.mobjs[actor].angle);
    let fire = match w.mobjs[actor].tracer {
        Some(f) => f,
        None => return,
    };
    let (tx, ty) = (w.mobjs[t].x, w.mobjs[t].y);
    {
        let f = &mut w.mobjs[fire];
        f.x = tx.wrapping_sub(fixed_mul(24 * FRACUNIT, finecosine(an)));
        f.y = ty.wrapping_sub(fixed_mul(24 * FRACUNIT, finesine(an)));
    }
    map::radius_attack(w, fire, Some(actor), 70);
}

/// Lost soul charge (ch06 §6.7).
pub fn a_skull_attack(w: &mut World, actor: MobjId) {
    let dest = match w.mobjs[actor].target {
        Some(t) => t,
        None => return,
    };
    w.mobjs[actor].flags |= MF_SKULLFLY;
    let snd = w.info.mobjinfo[w.mobjs[actor].typ].attacksound;
    w.start_sound(Some(actor), snd);
    a_face_target(w, actor);
    let (dx, dy, dz, dh) = (w.mobjs[dest].x, w.mobjs[dest].y, w.mobjs[dest].z, w.mobjs[dest].height);
    let a = &mut w.mobjs[actor];
    let an = fine(a.angle);
    a.momx = fixed_mul(SKULLSPEED, finecosine(an));
    a.momy = fixed_mul(SKULLSPEED, finesine(an));
    let mut dist = approx_distance(dx.wrapping_sub(a.x), dy.wrapping_sub(a.y));
    dist /= SKULLSPEED;
    if dist < 1 {
        dist = 1;
    }
    a.momz = dz.wrapping_add(dh >> 1).wrapping_sub(a.z).wrapping_div(dist);
}

/// Spitting one lost soul (ch06 §6.8).
fn pain_shoot_skull(w: &mut World, actor: MobjId, angle: Angle) {
    let count = w.mobj_ids().iter().filter(|&&i| w.mobjs[i].typ == MT_LOST_SOUL).count();
    if count > 20 {
        return;
    }
    let an = fine(angle);
    let prestep = (4 * FRACUNIT).wrapping_add(
        3i32.wrapping_mul(w.info.mobjinfo[w.mobjs[actor].typ].radius.wrapping_add(w.info.mobjinfo[MT_LOST_SOUL].radius)) / 2,
    );
    let a = &w.mobjs[actor];
    let x = a.x.wrapping_add(fixed_mul(prestep, finecosine(an)));
    let y = a.y.wrapping_add(fixed_mul(prestep, finesine(an)));
    let z = a.z.wrapping_add(8 * FRACUNIT);
    let newmobj = spawn_mobj(w, x, y, z, MT_LOST_SOUL);
    let (nx, ny) = (w.mobjs[newmobj].x, w.mobjs[newmobj].y);
    if !map::try_move(w, newmobj, nx, ny) {
        inter::damage_mobj(w, newmobj, Some(actor), Some(actor), 10000);
        return;
    }
    w.mobjs[newmobj].target = w.mobjs[actor].target;
    a_skull_attack(w, newmobj);
}

pub fn a_pain_attack(w: &mut World, actor: MobjId) {
    if !has_target(w, actor) {
        return;
    }
    a_face_target(w, actor);
    let a = w.mobjs[actor].angle;
    pain_shoot_skull(w, actor, a);
}

pub fn a_pain_die(w: &mut World, actor: MobjId) {
    a_fall(w, actor);
    let a = w.mobjs[actor].angle;
    pain_shoot_skull(w, actor, a.wrapping_add(ANG90));
    pain_shoot_skull(w, actor, a.wrapping_add(ANG180));
    pain_shoot_skull(w, actor, a.wrapping_add(ANG270));
}

// ---------------------------------------------------------------- §7 pain and death

pub fn a_pain(w: &mut World, actor: MobjId) {
    let s = w.info.mobjinfo[w.mobjs[actor].typ].painsound;
    if s != 0 {
        w.start_sound(Some(actor), s);
    }
}

pub fn a_fall(w: &mut World, actor: MobjId) {
    w.mobjs[actor].flags &= !MF_SOLID;
}

pub fn a_scream(w: &mut World, actor: MobjId) {
    let typ = w.mobjs[actor].typ;
    let ds = w.info.mobjinfo[typ].deathsound;
    let sound = match ds {
        0 => return,
        SFX_PODTH1 | SFX_PODTH2 | SFX_PODTH3 => SFX_PODTH1 + (w.p_random() % 3) as usize,
        SFX_BGDTH1 | SFX_BGDTH2 => SFX_BGDTH1 + (w.p_random() % 2) as usize,
        s => s,
    };
    if typ == MT_SPIDER_MASTERMIND || typ == MT_CYBERDEMON {
        w.start_sound(None, sound);
    } else {
        w.start_sound(Some(actor), sound);
    }
}

pub fn a_player_scream(w: &mut World, actor: MobjId) {
    let sound = if w.commercial() && w.mobjs[actor].health < -50 { SFX_PDIEHI } else { SFX_PLDETH };
    w.start_sound(Some(actor), sound);
}

pub fn a_explode(w: &mut World, actor: MobjId) {
    let t = w.mobjs[actor].target;
    map::radius_attack(w, actor, t, 128);
}

/// Last boss of a level (ch06 §7.1, ch16 §16.5.2).
pub fn a_boss_death(w: &mut World, actor: MobjId) {
    let typ = w.mobjs[actor].typ;
    let (ep, map) = (w.opts.episode, w.opts.map);
    if w.commercial() {
        if map != 7 {
            return;
        }
        if typ != MT_MANCUBUS && typ != MT_ARACHNOTRON {
            return;
        }
    } else if w.opts.version < GameVersion::Ultimate {
        if map != 8 {
            return;
        }
        if typ == MT_BARON && ep != 1 {
            return;
        }
    } else {
        match ep {
            1 => {
                if map != 8 || typ != MT_BARON {
                    return;
                }
            }
            2 => {
                if map != 8 || typ != MT_CYBERDEMON {
                    return;
                }
            }
            3 => {
                if map != 8 || typ != MT_SPIDER_MASTERMIND {
                    return;
                }
            }
            4 => match map {
                6 => {
                    if typ != MT_CYBERDEMON {
                        return;
                    }
                }
                8 => {
                    if typ != MT_SPIDER_MASTERMIND {
                        return;
                    }
                }
                _ => return,
            },
            _ => {
                if map != 8 {
                    return;
                }
            }
        }
    }
    if !(0..MAXPLAYERS).any(|i| w.playeringame[i] && w.players[i].health > 0) {
        return;
    }
    for id in w.mobj_ids() {
        if id != actor && w.mobjs[id].typ == typ && w.mobjs[id].health > 0 {
            return;
        }
    }
    if w.commercial() {
        if map == 7 {
            if typ == MT_MANCUBUS {
                spec::boss_special(w, 666, spec::BossSpecial::FloorLowerToLowest);
                return;
            }
            if typ == MT_ARACHNOTRON {
                spec::boss_special(w, 667, spec::BossSpecial::FloorRaiseToTexture);
                return;
            }
        }
    } else {
        match ep {
            1 => {
                spec::boss_special(w, 666, spec::BossSpecial::FloorLowerToLowest);
                return;
            }
            4 => match map {
                6 => {
                    spec::boss_special(w, 666, spec::BossSpecial::DoorBlazeOpen);
                    return;
                }
                8 => {
                    spec::boss_special(w, 666, spec::BossSpecial::FloorLowerToLowest);
                    return;
                }
                _ => {}
            },
            _ => {}
        }
    }
    w.exit_request = Some(false);
}

/// Commander Keen (ch06 §7.1).
pub fn a_keen_die(w: &mut World, actor: MobjId) {
    a_fall(w, actor);
    let typ = w.mobjs[actor].typ;
    for id in w.mobj_ids() {
        if id != actor && w.mobjs[id].typ == typ && w.mobjs[id].health > 0 {
            return;
        }
    }
    spec::boss_special(w, 666, spec::BossSpecial::DoorOpen);
}

// ---------------------------------------------------------------- §8 Icon of Sin

pub fn a_brain_awake(w: &mut World, _actor: MobjId) {
    w.braintargets.clear();
    w.braintargeton = 0;
    for id in w.mobj_ids() {
        if w.mobjs[id].typ == MT_CUBE_TARGET {
            w.braintargets.push(id);
        }
    }
    w.start_sound(None, SFX_BOSSIT);
}

fn brain_explosion(w: &mut World, x: Fixed, y: Fixed) {
    let z = 128i32.wrapping_add(w.p_random().wrapping_mul(2 * FRACUNIT));
    let th = spawn_mobj(w, x, y, z, MT_ROCKET);
    let r = w.p_random();
    w.mobjs[th].momz = r.wrapping_mul(512);
    set_mobj_state(w, th, S_ICON_EXPLOSION_1);
    let r = w.p_random() & 7;
    let t = &mut w.mobjs[th];
    t.tics = t.tics.wrapping_sub(r);
    if t.tics < 1 {
        t.tics = 1;
    }
}

pub fn a_brain_scream(w: &mut World, actor: MobjId) {
    let (mx, my) = (w.mobjs[actor].x, w.mobjs[actor].y);
    let mut x = mx.wrapping_sub(196 * FRACUNIT);
    while x < mx.wrapping_add(320 * FRACUNIT) {
        let y = my.wrapping_sub(320 * FRACUNIT);
        brain_explosion(w, x, y);
        x = x.wrapping_add(FRACUNIT * 8);
    }
    w.start_sound(None, SFX_BOSDTH);
}

pub fn a_brain_explode(w: &mut World, actor: MobjId) {
    let x = w.mobjs[actor].x.wrapping_add(w.p_spread(11));
    let y = w.mobjs[actor].y;
    brain_explosion(w, x, y);
}

pub fn a_brain_spit(w: &mut World, actor: MobjId) {
    w.brain_easy = !w.brain_easy;
    if w.opts.skill <= 1 && !w.brain_easy {
        return;
    }
    if w.braintargets.is_empty() {
        return;
    }
    let n = w.braintargets.len();
    let targ = w.braintargets[w.braintargeton % n];
    w.braintargeton = (w.braintargeton + 1) % n;
    let newmobj = spawn_missile(w, actor, Some(targ), MT_SPAWN_CUBE);
    w.mobjs[newmobj].target = Some(targ);
    let momy = w.mobjs[newmobj].momy;
    let stics = w.info.states[w.mobjs[newmobj].state].tics;
    let dy = w.mobjs[targ].y.wrapping_sub(w.mobjs[actor].y);
    let q = if momy != 0 { dy.wrapping_div(momy) } else { 0 };
    w.mobjs[newmobj].reactiontime = if stics != 0 { q.wrapping_div(stics) } else { 0 };
    w.start_sound(None, SFX_BOSPIT);
}

pub fn a_spawn_fly(w: &mut World, actor: MobjId) {
    w.mobjs[actor].reactiontime = w.mobjs[actor].reactiontime.wrapping_sub(1);
    if w.mobjs[actor].reactiontime != 0 {
        return;
    }
    let (tx, ty, tz) = match w.mobjs[actor].target {
        Some(t) => (w.mobjs[t].x, w.mobjs[t].y, w.mobjs[t].z),
        None => (0, 0, 0),
    };
    let fog = spawn_mobj(w, tx, ty, tz, MT_SPAWN_FIRE);
    w.start_sound(Some(fog), SFX_TELEPT);
    let r = w.p_random();
    let typ = if r < 50 {
        MT_IMP
    } else if r < 90 {
        MT_DEMON
    } else if r < 120 {
        MT_SPECTRE
    } else if r < 130 {
        MT_PAIN_ELEMENTAL
    } else if r < 160 {
        MT_CACODEMON
    } else if r < 162 {
        MT_ARCH_VILE
    } else if r < 172 {
        MT_REVENANT
    } else if r < 192 {
        MT_ARACHNOTRON
    } else if r < 222 {
        MT_MANCUBUS
    } else if r < 246 {
        MT_HELL_KNIGHT
    } else {
        MT_BARON
    };
    let newmobj = spawn_mobj(w, tx, ty, tz, typ);
    if look_for_players(w, newmobj, true) {
        let ss = w.info.mobjinfo[typ].seestate;
        set_mobj_state(w, newmobj, ss);
    }
    let (nx, ny) = (w.mobjs[newmobj].x, w.mobjs[newmobj].y);
    map::teleport_move(w, newmobj, nx, ny);
    remove_mobj(w, actor);
}
