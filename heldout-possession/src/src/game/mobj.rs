//! Chapter 04 — OWNER: agent B.
//! Objects: creation and removal, states, the object's turn (sideways and vertical movement, monsters coming back),
//! missiles, puffs and blood, placing the things of a map, players' bodies, items coming back, starting values.
use super::*;
use crate::defs::*;
use crate::info::*;

pub const GRAVITY: Fixed = FRACUNIT;
pub const MAXMOVE: Fixed = 30 * FRACUNIT;
pub const STOPSPEED: Fixed = 0x1000;
pub const FRICTION: Fixed = 0xe800;
pub const FLOATSPEED: Fixed = 4 * FRACUNIT;
pub const ITEMQUESIZE: usize = 128;
pub const BODYQUESIZE: usize = 32;

#[inline]
pub fn is_nightmare(w: &World) -> bool {
    w.opts.skill == 4
}

/// Angle of a map entry (ch04 §5.2 step 13).
#[inline]
pub fn mapthing_angle(mt: &MapThing) -> Angle {
    ANG45.wrapping_mul((mt.angle as i32 / 45) as u32)
}

/// The first type with this thing number (ch04 §5.2 step 6).
pub fn find_type(w: &World, num: i32) -> Option<usize> {
    w.info.mobjinfo.iter().position(|m| m.doomednum == num)
}

/// Floor height of the sector that contains a point.
pub fn floor_at(w: &World, x: Fixed, y: Fixed) -> Fixed {
    let ss = w.level.point_in_subsector(x, y);
    w.level.sectors[w.level.subsectors[ss].sector].floorheight
}

/// Sector of an object (from its subsector).
#[inline]
pub fn mobj_sector(w: &World, id: MobjId) -> usize {
    w.level.subsectors[w.mobjs[id].subsector].sector
}

/// Create an object (ch04 §3.1). z may be ONFLOORZ / ONCEILINGZ.
pub fn spawn_mobj(w: &mut World, x: Fixed, y: Fixed, z: Fixed, typ: usize) -> MobjId {
    let info = &w.info.mobjinfo[typ];
    let st = &w.info.states[info.spawnstate];
    let mut m = Mobj {
        typ,
        x,
        y,
        radius: info.radius,
        height: info.height,
        flags: info.flags,
        health: info.spawnhealth,
        reactiontime: if is_nightmare(w) { 0 } else { info.reactiontime },
        state: info.spawnstate,
        tics: st.tics,
        sprite: st.sprite,
        frame: st.frame,
        ..Default::default()
    };
    let ihead = info.height;
    m.lastlook = w.p_random() % 4;
    m.subsector = w.level.point_in_subsector(x, y);
    let id = w.mobjs.len();
    w.mobjs.push(m);
    map_set_position(w, id);
    let sec = mobj_sector(w, id);
    let (fh, ch) = (w.level.sectors[sec].floorheight, w.level.sectors[sec].ceilingheight);
    let mo = &mut w.mobjs[id];
    mo.floorz = fh;
    mo.ceilingz = ch;
    mo.z = if z == ONFLOORZ {
        fh
    } else if z == ONCEILINGZ {
        ch.wrapping_sub(ihead)
    } else {
        z
    };
    w.add_thinker(Thinker::Mobj(id));
    id
}

#[inline]
fn map_set_position(w: &mut World, id: MobjId) {
    maputl::set_thing_position(w, id);
}

/// Remove an object (ch04 §3.2).
pub fn remove_mobj(w: &mut World, id: MobjId) {
    if w.mobjs[id].removed {
        return;
    }
    let m = &w.mobjs[id];
    if m.flags & MF_SPECIAL != 0 && m.flags & MF_DROPPED == 0 && m.typ != MT_INVULNERABILITY && m.typ != MT_PARTIAL_INVISIBILITY
    {
        let sp = m.spawnpoint;
        w.itemrespawnque.push_back((sp, w.leveltime));
        while w.itemrespawnque.len() > ITEMQUESIZE - 1 {
            w.itemrespawnque.pop_front();
        }
    }
    maputl::unset_thing_position(w, id);
    w.stop_sound(SoundOrigin::Mobj(id));
    w.mobjs[id].removed = true;
    // VARIANT §7: a host that is removed ends the possession (step 2 doesn't apply: it is no longer in the level)
    if let Some(p) = w.mobjs[id].possessor {
        possess::end_possession(w, p, true);
    }
}

/// Enter a state (ch04 §2). Returns false if the object was removed.
pub fn set_mobj_state(w: &mut World, id: MobjId, state: usize) -> bool {
    let mut state = state;
    let mut count = 0usize;
    loop {
        if state == S_NONE {
            w.mobjs[id].state = S_NONE;
            remove_mobj(w, id);
            return false;
        }
        count += 1;
        if count > w.info.states.len() + 1 {
            crate::wad::fatal("endless chain of states with duration 0");
        }
        let (tics, sprite, frame, action, next) = {
            let st = &w.info.states[state];
            (st.tics, st.sprite, st.frame, st.action, st.next)
        };
        {
            let m = &mut w.mobjs[id];
            m.state = state;
            m.tics = tics;
            m.sprite = sprite;
            m.frame = frame;
        }
        if action != crate::action::Action::None {
            actions::mobj_action(w, id, action);
        }
        state = next;
        if w.mobjs[id].tics != 0 {
            return true;
        }
    }
}

/// An object's turn (ch04 §4).
pub fn mobj_thinker(w: &mut World, id: MobjId) {
    {
        let m = &w.mobjs[id];
        if m.momx != 0 || m.momy != 0 || m.flags & MF_SKULLFLY != 0 {
            xy_movement(w, id);
            if w.mobjs[id].removed {
                return;
            }
        }
    }
    {
        let m = &w.mobjs[id];
        if m.z != m.floorz || m.momz != 0 {
            z_movement(w, id);
            if w.mobjs[id].removed {
                return;
            }
        }
    }
    let m = &mut w.mobjs[id];
    if m.tics != -1 {
        m.tics -= 1;
        if m.tics == 0 {
            let next = w.info.states[m.state].next;
            set_mobj_state(w, id, next);
        }
    } else {
        // coming back to life (ch04 §8.1)
        if m.flags & MF_COUNTKILL == 0 {
            return;
        }
        if !w.opts.respawnmonsters {
            return;
        }
        m.movecount = m.movecount.wrapping_add(1);
        if m.movecount < 12 * TICRATE {
            return;
        }
        if w.leveltime & 31 != 0 {
            return;
        }
        if w.p_random() > 4 {
            return;
        }
        nightmare_respawn(w, id);
    }
}

/// Sideways movement (ch04 §4.1).
fn xy_movement(w: &mut World, id: MobjId) {
    if w.mobjs[id].momx == 0 && w.mobjs[id].momy == 0 {
        if w.mobjs[id].flags & MF_SKULLFLY != 0 {
            let m = &mut w.mobjs[id];
            m.flags &= !MF_SKULLFLY;
            m.momx = 0;
            m.momy = 0;
            m.momz = 0;
            let s = w.info.mobjinfo[m.typ].spawnstate;
            set_mobj_state(w, id, s);
        }
        return;
    }
    let player = w.mobjs[id].player;
    {
        let m = &mut w.mobjs[id];
        m.momx = m.momx.clamp(-MAXMOVE, MAXMOVE);
        m.momy = m.momy.clamp(-MAXMOVE, MAXMOVE);
    }
    let mut xmove = w.mobjs[id].momx;
    let mut ymove = w.mobjs[id].momy;
    loop {
        let (x, y) = (w.mobjs[id].x, w.mobjs[id].y);
        let (ptryx, ptryy);
        if xmove > MAXMOVE / 2 || ymove > MAXMOVE / 2 {
            ptryx = x.wrapping_add(xmove / 2);
            ptryy = y.wrapping_add(ymove / 2);
            xmove >>= 1;
            ymove >>= 1;
        } else {
            ptryx = x.wrapping_add(xmove);
            ptryy = y.wrapping_add(ymove);
            xmove = 0;
            ymove = 0;
        }
        if w.mobjs[id].removed {
            return;
        }
        if !map::try_move(w, id, ptryx, ptryy) {
            if w.mobjs[id].player.is_some() {
                map::slide_move(w, id);
            } else if w.mobjs[id].flags & MF_MISSILE != 0 {
                if let Some(cl) = w.ceilingline {
                    if let Some(bs) = w.level.lines[cl].backsector {
                        if w.level.sectors[bs].ceilingpic == w.skyflatnum {
                            remove_mobj(w, id);
                            return;
                        }
                    }
                }
                explode_missile(w, id);
            } else {
                w.mobjs[id].momx = 0;
                w.mobjs[id].momy = 0;
            }
        }
        if xmove == 0 && ymove == 0 {
            break;
        }
    }

    // slowing down
    if let Some(p) = player {
        if w.players[p].cheats & CF_NOMOMENTUM != 0 {
            w.mobjs[id].momx = 0;
            w.mobjs[id].momy = 0;
            return;
        }
    }
    let m = &w.mobjs[id];
    if m.flags & (MF_MISSILE | MF_SKULLFLY) != 0 {
        return;
    }
    if m.z > m.floorz {
        return;
    }
    if m.flags & MF_CORPSE != 0
        && (m.momx > FRACUNIT / 4 || m.momx < -FRACUNIT / 4 || m.momy > FRACUNIT / 4 || m.momy < -FRACUNIT / 4)
        && m.floorz != w.level.sectors[mobj_sector(w, id)].floorheight
    {
        return;
    }
    let still = |p: usize| -> bool {
        // VARIANT §4: while the player has a host, the command counts as forward 0 and sideways 0
        let pl = &w.players[p];
        pl.host.is_some() || (pl.cmd.forwardmove == 0 && pl.cmd.sidemove == 0)
    };
    if m.momx > -STOPSPEED
        && m.momx < STOPSPEED
        && m.momy > -STOPSPEED
        && m.momy < STOPSPEED
        && (player.is_none() || still(player.unwrap()))
    {
        if let Some(p) = player {
            if let Some(body) = w.players[p].mo {
                let s = w.mobjs[body].state;
                if (S_PLAYER_CHASE_1..=S_PLAYER_CHASE_4).contains(&s) {
                    set_mobj_state(w, body, S_PLAYER);
                }
            }
        }
        w.mobjs[id].momx = 0;
        w.mobjs[id].momy = 0;
    } else {
        let m = &mut w.mobjs[id];
        m.momx = fixed_mul(m.momx, FRICTION);
        m.momy = fixed_mul(m.momy, FRICTION);
    }
}

/// Vertical movement (ch04 §4.2).
fn z_movement(w: &mut World, id: MobjId) {
    // steps up
    if let Some(p) = w.mobjs[id].player {
        let m = &w.mobjs[id];
        if m.z < m.floorz {
            let d = m.floorz.wrapping_sub(m.z);
            let pl = &mut w.players[p];
            pl.viewheight = pl.viewheight.wrapping_sub(d);
            pl.deltaviewheight = (VIEWHEIGHT.wrapping_sub(pl.viewheight)) >> 3;
        }
    }
    {
        let m = &mut w.mobjs[id];
        m.z = m.z.wrapping_add(m.momz);
    }
    // floating
    let (flags, target, possessor) = (w.mobjs[id].flags, w.mobjs[id].target, w.mobjs[id].possessor);
    if possessor.is_some() {
        // VARIANT §5: a floating host keeps 32 units above its floor
        if flags & MF_FLOAT != 0 && flags & (MF_SKULLFLY | MF_INFLOAT) == 0 {
            let m = &mut w.mobjs[id];
            let goal = m.floorz.wrapping_add(32 * FRACUNIT);
            if goal.wrapping_sub(m.z) > FLOATSPEED {
                m.z = m.z.wrapping_add(FLOATSPEED);
            } else if m.z.wrapping_sub(goal) > FLOATSPEED {
                m.z = m.z.wrapping_sub(FLOATSPEED);
            }
        }
    } else if flags & MF_FLOAT != 0 {
        if let Some(t) = target {
            if flags & (MF_SKULLFLY | MF_INFLOAT) == 0 {
                let (tx, ty, tz) = (w.mobjs[t].x, w.mobjs[t].y, w.mobjs[t].z);
                let m = &mut w.mobjs[id];
                let dist = approx_distance(m.x.wrapping_sub(tx), m.y.wrapping_sub(ty));
                let delta = tz.wrapping_add(m.height >> 1).wrapping_sub(m.z);
                if delta < 0 && dist < delta.wrapping_mul(3).wrapping_neg() {
                    m.z = m.z.wrapping_sub(FLOATSPEED);
                } else if delta > 0 && dist < delta.wrapping_mul(3) {
                    m.z = m.z.wrapping_add(FLOATSPEED);
                }
            }
        }
    }
    let ultimate = w.opts.version >= GameVersion::Ultimate;
    if w.mobjs[id].z <= w.mobjs[id].floorz {
        // on or below the floor
        if ultimate && w.mobjs[id].flags & MF_SKULLFLY != 0 {
            let m = &mut w.mobjs[id];
            m.momz = m.momz.wrapping_neg();
        }
        if w.mobjs[id].momz < 0 {
            if let Some(p) = w.mobjs[id].player {
                if w.mobjs[id].momz < -GRAVITY * 8 {
                    w.players[p].deltaviewheight = w.mobjs[id].momz >> 3;
                    w.start_sound(Some(id), SFX_OOF);
                }
            }
            w.mobjs[id].momz = 0;
        }
        {
            let m = &mut w.mobjs[id];
            m.z = m.floorz;
            if !ultimate && m.flags & MF_SKULLFLY != 0 {
                m.momz = m.momz.wrapping_neg();
            }
        }
        let m = &w.mobjs[id];
        if m.flags & MF_MISSILE != 0 && m.flags & MF_NOCLIP == 0 {
            explode_missile(w, id);
            return;
        }
    } else if w.mobjs[id].flags & MF_NOGRAVITY == 0 {
        let m = &mut w.mobjs[id];
        if m.momz == 0 {
            m.momz = -GRAVITY * 2;
        } else {
            m.momz = m.momz.wrapping_sub(GRAVITY);
        }
    }
    let m = &mut w.mobjs[id];
    if m.z.wrapping_add(m.height) > m.ceilingz {
        if m.momz > 0 {
            m.momz = 0;
        }
        m.z = m.ceilingz.wrapping_sub(m.height);
        if m.flags & MF_SKULLFLY != 0 {
            m.momz = m.momz.wrapping_neg();
        }
        if m.flags & MF_MISSILE != 0 && m.flags & MF_NOCLIP == 0 {
            explode_missile(w, id);
        }
    }
}

/// A monster comes back (ch04 §8.1 steps 5–10).
fn nightmare_respawn(w: &mut World, id: MobjId) {
    let sp = w.mobjs[id].spawnpoint;
    let x = (sp.x as i32) << FRACBITS;
    let y = (sp.y as i32) << FRACBITS;
    if !map::check_position(w, id, x, y) {
        return;
    }
    let (ox, oy) = (w.mobjs[id].x, w.mobjs[id].y);
    let fz = floor_at(w, ox, oy);
    let fog = spawn_mobj(w, ox, oy, fz, MT_TELEPORT_FOG);
    w.start_sound(Some(fog), SFX_TELEPT);
    let fz = floor_at(w, x, y);
    let fog = spawn_mobj(w, x, y, fz, MT_TELEPORT_FOG);
    w.start_sound(Some(fog), SFX_TELEPT);
    let typ = w.mobjs[id].typ;
    let z = if w.info.mobjinfo[typ].flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
    let mo = spawn_mobj(w, x, y, z, typ);
    let m = &mut w.mobjs[mo];
    m.spawnpoint = sp;
    m.angle = mapthing_angle(&sp);
    if sp.options & 8 != 0 {
        m.flags |= MF_AMBUSH;
    }
    m.reactiontime = 18;
    remove_mobj(w, id);
}

/// Shortening a duration (ch04 §6): one draw, remainder by 4 (or `mask`+1) subtracted, at least 1.
fn shorten_tics(w: &mut World, id: MobjId, mask: i32) {
    let r = w.p_random() & mask;
    let m = &mut w.mobjs[id];
    m.tics = m.tics.wrapping_sub(r);
    if m.tics < 1 {
        m.tics = 1;
    }
}

/// Bullet puff (ch04 §6.3).
pub fn spawn_puff(w: &mut World, x: Fixed, y: Fixed, z: Fixed) {
    let z = z.wrapping_add(w.p_spread(10));
    let th = spawn_mobj(w, x, y, z, MT_BULLET_PUFF);
    w.mobjs[th].momz = FRACUNIT;
    shorten_tics(w, th, 3);
    if w.attackrange == MELEERANGE {
        set_mobj_state(w, th, S_BULLET_PUFF_3);
    }
}

/// Blood (ch04 §6.4).
pub fn spawn_blood(w: &mut World, x: Fixed, y: Fixed, z: Fixed, damage: i32) {
    let z = z.wrapping_add(w.p_spread(10));
    let th = spawn_mobj(w, x, y, z, MT_BLOOD);
    w.mobjs[th].momz = FRACUNIT * 2;
    shorten_tics(w, th, 3);
    if (9..=12).contains(&damage) {
        set_mobj_state(w, th, S_BLOOD_2);
    } else if damage < 9 {
        set_mobj_state(w, th, S_BLOOD_3);
    }
}

/// The launch check (ch04 §6.2).
fn check_missile_spawn(w: &mut World, th: MobjId) {
    shorten_tics(w, th, 3);
    let (x, y) = {
        let m = &mut w.mobjs[th];
        m.x = m.x.wrapping_add(m.momx >> 1);
        m.y = m.y.wrapping_add(m.momy >> 1);
        m.z = m.z.wrapping_add(m.momz >> 1);
        (m.x, m.y)
    };
    if !map::try_move(w, th, x, y) {
        explode_missile(w, th);
    }
}

/// A missile explodes (ch04 §6.1).
pub fn explode_missile(w: &mut World, id: MobjId) {
    {
        let m = &mut w.mobjs[id];
        m.momx = 0;
        m.momy = 0;
        m.momz = 0;
    }
    let typ = w.mobjs[id].typ;
    let ds = w.info.mobjinfo[typ].deathstate;
    set_mobj_state(w, id, ds);
    shorten_tics(w, id, 3);
    w.mobjs[id].flags &= !MF_MISSILE;
    let snd = w.info.mobjinfo[typ].deathsound;
    if snd != 0 {
        w.start_sound(Some(id), snd);
    }
}

/// A monster's missile (ch04 §6.2), launched at `dest`. Without a destination it flies as if at an
/// unshadowed object at 0,0,0 (ch06 §6.5). A host launches by the player's rule (VARIANT §5).
pub fn spawn_missile(w: &mut World, source: MobjId, dest: Option<MobjId>, typ: usize) -> MobjId {
    if w.mobjs[source].possessor.is_some() {
        return spawn_player_missile(w, source, typ);
    }
    let (sx, sy, sz) = (w.mobjs[source].x, w.mobjs[source].y, w.mobjs[source].z);
    let th = spawn_mobj(w, sx, sy, sz.wrapping_add(32 * FRACUNIT), typ);
    let snd = w.info.mobjinfo[typ].seesound;
    if snd != 0 {
        w.start_sound(Some(th), snd);
    }
    w.mobjs[th].target = Some(source);
    let (dx, dy, dz, dshadow) = match dest {
        Some(d) => {
            let m = &w.mobjs[d];
            (m.x, m.y, m.z, m.flags & MF_SHADOW != 0)
        }
        None => (0, 0, 0, false),
    };
    let mut an = point_to_angle2(sx, sy, dx, dy);
    if dshadow {
        an = an.wrapping_add(w.p_spread(20) as u32);
    }
    let speed = w.info.mobjinfo[typ].speed;
    {
        let m = &mut w.mobjs[th];
        m.angle = an;
        m.momx = fixed_mul(speed, finecosine(fine(an)));
        m.momy = fixed_mul(speed, finesine(fine(an)));
    }
    let mut dist = approx_distance(dx.wrapping_sub(sx), dy.wrapping_sub(sy));
    dist = if speed != 0 { dist.wrapping_div(speed) } else { 0 };
    if dist < 1 {
        dist = 1;
    }
    w.mobjs[th].momz = dz.wrapping_sub(sz).wrapping_div(dist);
    check_missile_spawn(w, th);
    th
}

/// A player's missile (ch04 §6.2), also for a host (VARIANT §5). Returns the missile.
pub fn spawn_player_missile(w: &mut World, source: MobjId, typ: usize) -> MobjId {
    let sangle = w.mobjs[source].angle;
    let mut an = sangle;
    let mut slope = map::aim_line_attack(w, source, an, 16 * 64 * FRACUNIT);
    if w.linetarget.is_none() {
        an = an.wrapping_add(1 << 26);
        slope = map::aim_line_attack(w, source, an, 16 * 64 * FRACUNIT);
        if w.linetarget.is_none() {
            an = an.wrapping_sub(2 << 26);
            slope = map::aim_line_attack(w, source, an, 16 * 64 * FRACUNIT);
        }
        if w.linetarget.is_none() {
            an = sangle;
            slope = 0;
        }
    }
    let (x, y, z) = (w.mobjs[source].x, w.mobjs[source].y, w.mobjs[source].z.wrapping_add(32 * FRACUNIT));
    let th = spawn_mobj(w, x, y, z, typ);
    let snd = w.info.mobjinfo[typ].seesound;
    if snd != 0 {
        w.start_sound(Some(th), snd);
    }
    let speed = w.info.mobjinfo[typ].speed;
    {
        let m = &mut w.mobjs[th];
        m.target = Some(source);
        m.angle = an;
        m.momx = fixed_mul(speed, finecosine(fine(an)));
        m.momy = fixed_mul(speed, finesine(fine(an)));
        m.momz = fixed_mul(speed, slope);
    }
    check_missile_spawn(w, th);
    th
}

/// Place one thing of the map (ch04 §5.2), including player starts and deathmatch starts.
pub fn spawn_map_thing(w: &mut World, mthing: crate::level::MapThing) {
    let num = mthing.typ as i32;
    if num == 11 {
        if w.deathmatchstarts.len() < 10 {
            w.deathmatchstarts.push(mthing);
        }
        return;
    }
    if num <= 0 {
        return;
    }
    if num <= 4 {
        w.playerstarts[(num - 1) as usize] = Some(mthing);
        if w.opts.deathmatch == 0 {
            spawn_player(w, mthing);
        }
        return;
    }
    let options = mthing.options as i32;
    if !w.opts.netgame && options & 16 != 0 {
        return;
    }
    let bit: i32 = match w.opts.skill {
        0 => 1,
        4 => 4,
        s => 1i32.wrapping_shl(((s - 1) & 31) as u32),
    };
    if options & bit == 0 {
        return;
    }
    let typ = match find_type(w, num) {
        Some(t) => t,
        None => crate::wad::fatal(&format!("P_SpawnMapThing: Unknown type {} at ({}, {})", num, mthing.x, mthing.y)),
    };
    let tflags = w.info.mobjinfo[typ].flags;
    if w.opts.deathmatch != 0 && tflags & MF_NOTDMATCH != 0 {
        return;
    }
    if w.opts.nomonsters && (typ == MT_LOST_SOUL || tflags & MF_COUNTKILL != 0) {
        return;
    }
    let x = (mthing.x as i32) << FRACBITS;
    let y = (mthing.y as i32) << FRACBITS;
    let z = if tflags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
    let id = spawn_mobj(w, x, y, z, typ);
    w.mobjs[id].spawnpoint = mthing;
    if w.mobjs[id].tics > 0 {
        let r = w.p_random();
        let m = &mut w.mobjs[id];
        m.tics = 1 + r % m.tics;
    }
    let f = w.mobjs[id].flags;
    if f & MF_COUNTKILL != 0 {
        w.totalkills += 1;
    }
    if f & MF_COUNTITEM != 0 {
        w.totalitems += 1;
    }
    let m = &mut w.mobjs[id];
    m.angle = mapthing_angle(&mthing);
    if options & 8 != 0 {
        m.flags |= MF_AMBUSH;
    }
}

/// Create a player's body at a start (ch04 §7.1).
pub fn spawn_player(w: &mut World, mthing: crate::level::MapThing) {
    let pnum = mthing.typ as i32 - 1;
    if !(0..MAXPLAYERS as i32).contains(&pnum) {
        return;
    }
    let p = pnum as usize;
    if !w.playeringame[p] {
        return;
    }
    if w.players[p].playerstate == PlayerState::Reborn {
        player_reborn(w, p);
    }
    let x = (mthing.x as i32) << FRACBITS;
    let y = (mthing.y as i32) << FRACBITS;
    let mo = spawn_mobj(w, x, y, ONFLOORZ, MT_PLAYER);
    let health = w.players[p].health;
    {
        let m = &mut w.mobjs[mo];
        if p > 0 {
            m.flags = m.flags.wrapping_add((p as u32) << MF_TRANSSHIFT);
        }
        m.angle = mapthing_angle(&mthing);
        m.player = Some(p);
        m.health = health;
    }
    {
        let pl = &mut w.players[p];
        pl.mo = Some(mo);
        pl.playerstate = PlayerState::Live;
        pl.refire = 0;
        pl.message = None;
        pl.damagecount = 0;
        pl.bonuscount = 0;
        pl.extralight = 0;
        pl.fixedcolormap = 0;
        pl.viewheight = VIEWHEIGHT;
    }
    pspr::setup_psprites(w, p);
    if w.opts.deathmatch != 0 {
        w.players[p].cards = [true; NUMCARDS];
    }
    if p == w.opts.consoleplayer {
        w.hud_start_request = true;
    }
}

/// Fog shift of a start, by direction (ch04 §7.2 table), raw.
const FOG_SHIFT: [(Fixed, Fixed); 8] = [
    (1310700, 500),
    (926460, 927160),
    (-500, 1310700),
    (-927160, 926460),
    (500, 876761216),
    (1311720, -1309700),
    (500, 500),
    (927160, 1311720),
];

/// Testing a start (ch04 §7.2, and the loading test of §7.3).
fn check_spot(w: &mut World, p: usize, mt: &MapThing) -> bool {
    let x = (mt.x as i32) << FRACBITS;
    let y = (mt.y as i32) << FRACBITS;
    let old = match w.players[p].mo {
        None => {
            // while loading: only bodies of players with lower numbers count
            for i in 0..p {
                if !w.playeringame[i] {
                    continue;
                }
                if let Some(b) = w.players[i].mo {
                    if w.mobjs[b].x == x && w.mobjs[b].y == y {
                        return false;
                    }
                }
            }
            return true;
        }
        Some(o) => o,
    };
    if !map::check_position(w, old, x, y) {
        return false;
    }
    // the old body joins the queue of bodies
    let slot = w.bodyqueslot;
    if slot >= BODYQUESIZE {
        let victim = w.bodyque[slot % BODYQUESIZE];
        remove_mobj(w, victim);
    }
    if w.bodyque.len() < BODYQUESIZE {
        w.bodyque.resize(BODYQUESIZE, usize::MAX);
    }
    w.bodyque[slot % BODYQUESIZE] = old;
    w.bodyqueslot += 1;
    let dir = ((mt.angle as i32 / 45) as u32 & 7) as usize;
    let (sx, sy) = FOG_SHIFT[dir];
    let fz = floor_at(w, x, y);
    let fog = spawn_mobj(w, x.wrapping_add(sx), y.wrapping_add(sy), fz, MT_TELEPORT_FOG);
    if w.players[w.opts.consoleplayer].viewz != 1 {
        w.start_sound(Some(fog), SFX_TELEPT);
    }
    true
}

/// A start of a player: the remembered one, or x, y, angle 0 (ch04 §7.2).
fn player_start(w: &World, p: usize) -> MapThing {
    let mut mt = w.playerstarts[p].unwrap_or_default();
    mt.typ = p as i16 + 1;
    mt
}

/// Deathmatch body (ch04 §7.3). Returns false if no body could be created.
fn deathmatch_spawn_player(w: &mut World, p: usize, loading: bool) -> bool {
    let selections = w.deathmatchstarts.len();
    if selections < 4 {
        crate::wad::fatal(&format!("Only {} deathmatch spots, 4 required", selections));
    }
    for _ in 0..20 {
        let i = (w.p_random() as usize) % selections;
        let mt = w.deathmatchstarts[i];
        if check_spot(w, p, &mt) {
            w.deathmatchstarts[i].typ = p as i16 + 1;
            let mt = w.deathmatchstarts[i];
            spawn_player(w, mt);
            return true;
        }
    }
    match w.playerstarts[p] {
        Some(_) => {
            let mt = player_start(w, p);
            spawn_player(w, mt);
            true
        }
        None => {
            if loading {
                crate::wad::fatal(&format!("No start for player {}", p + 1));
            }
            false
        }
    }
}

/// Reborn in a network game (ch04 §7.2, §7.3). Called by the game loop.
pub fn reborn_in_netgame(w: &mut World, player: usize) {
    if let Some(old) = w.players[player].mo {
        w.mobjs[old].player = None;
    }
    if w.opts.deathmatch != 0 {
        deathmatch_spawn_player(w, player, false);
        return;
    }
    let own = player_start(w, player);
    if check_spot(w, player, &own) {
        spawn_player(w, own);
        return;
    }
    for i in 0..MAXPLAYERS {
        let mut mt = player_start(w, i);
        if check_spot(w, player, &mt) {
            mt.typ = player as i16 + 1;
            spawn_player(w, mt);
            return;
        }
    }
    spawn_player(w, own);
}

/// Deathmatch body at level start (ch04 §5.1 step 1, §7.3, test while loading). Called by the level start
/// for each player in the game, in order of number.
pub fn deathmatch_spawn_at_load(w: &mut World, player: usize) {
    if !w.playeringame[player] {
        return;
    }
    w.players[player].mo = None;
    deathmatch_spawn_player(w, player, true);
}

/// One item may come back (ch04 §8.2). Only called in deathmatch mode 2.
pub fn respawn_specials(w: &mut World) {
    if w.opts.deathmatch != 2 {
        return;
    }
    let (mt, time) = match w.itemrespawnque.front() {
        Some(e) => *e,
        None => return,
    };
    if w.leveltime.wrapping_sub(time) < 30 * 35 {
        return;
    }
    let x = (mt.x as i32) << FRACBITS;
    let y = (mt.y as i32) << FRACBITS;
    let fz = floor_at(w, x, y);
    let fog = spawn_mobj(w, x, y, fz, MT_ITEM_FOG);
    w.start_sound(Some(fog), SFX_ITMBK);
    let typ = match find_type(w, mt.typ as i32) {
        Some(t) => t,
        None => crate::wad::fatal(&format!("P_RespawnSpecials: unknown type {}", mt.typ)),
    };
    let z = if w.info.mobjinfo[typ].flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
    let mo = spawn_mobj(w, x, y, z, typ);
    w.mobjs[mo].spawnpoint = mt;
    w.mobjs[mo].angle = mapthing_angle(&mt);
    w.itemrespawnque.pop_front();
}

/// Starting values of a player (ch04 §7.4).
pub fn player_reborn(w: &mut World, player: usize) {
    let old = std::mem::take(&mut w.players[player]);
    let p = &mut w.players[player];
    p.frags = old.frags;
    p.killcount = old.killcount;
    p.itemcount = old.itemcount;
    p.secretcount = old.secretcount;
    p.usedown = true;
    p.attackdown = true;
    p.playerstate = PlayerState::Live;
    p.health = w.info.initial_health;
    p.readyweapon = WP_PISTOL;
    p.pendingweapon = WP_PISTOL;
    p.weaponowned[WP_FIST] = true;
    p.weaponowned[WP_PISTOL] = true;
    p.ammo[AM_CLIP] = w.info.initial_bullets;
    p.maxammo = [200, 50, 300, 50];
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn angles_of_map_entries() {
        let mt = |a: i16| MapThing { angle: a, ..Default::default() };
        assert_eq!(mapthing_angle(&mt(-90)), ANG270);
        assert_eq!(mapthing_angle(&mt(90)), ANG90);
        assert_eq!(mapthing_angle(&mt(89)), ANG45);
        assert_eq!(mapthing_angle(&mt(-44)), 0);
    }
}
