//! Chapter 07 §4–§7 — OWNER: agent B. Getting things, items, damage, death (with VARIANT §6).
use super::mobj::*;
use super::*;
use crate::defs::*;
use crate::info::*;

pub const BONUSADD: i32 = 6;
const CLIPAMMO: [i32; NUMAMMO] = [10, 4, 20, 1];

// sprite numbers (sprites.json)
const SPR_ARM1: i32 = 55;
const SPR_ARM2: i32 = 56;
const SPR_BON1: i32 = 60;
const SPR_BON2: i32 = 61;
const SPR_BKEY: i32 = 62;
const SPR_RKEY: i32 = 63;
const SPR_YKEY: i32 = 64;
const SPR_BSKU: i32 = 65;
const SPR_RSKU: i32 = 66;
const SPR_YSKU: i32 = 67;
const SPR_STIM: i32 = 68;
const SPR_MEDI: i32 = 69;
const SPR_SOUL: i32 = 70;
const SPR_PINV: i32 = 71;
const SPR_PSTR: i32 = 72;
const SPR_PINS: i32 = 73;
const SPR_MEGA: i32 = 74;
const SPR_SUIT: i32 = 75;
const SPR_PMAP: i32 = 76;
const SPR_PVIS: i32 = 77;
const SPR_CLIP: i32 = 78;
const SPR_AMMO: i32 = 79;
const SPR_ROCK: i32 = 80;
const SPR_BROK: i32 = 81;
const SPR_CELL: i32 = 82;
const SPR_CELP: i32 = 83;
const SPR_SHEL: i32 = 84;
const SPR_SBOX: i32 = 85;
const SPR_BPAK: i32 = 86;
const SPR_BFUG: i32 = 87;
const SPR_MGUN: i32 = 88;
const SPR_CSAW: i32 = 89;
const SPR_LAUN: i32 = 90;
const SPR_PLAS: i32 = 91;
const SPR_SHOT: i32 = 92;
const SPR_SGN2: i32 = 93;

// ---------------------------------------------------------------- §4 getting things

/// Ammo (ch07 §4.1). `num` loads, 0 = half a load.
pub fn give_ammo(w: &mut World, p: usize, ammo: usize, num: i32) -> bool {
    if ammo == AM_NOAMMO {
        return false;
    }
    if ammo >= NUMAMMO {
        crate::wad::fatal(&format!("P_GiveAmmo: bad type {ammo}"));
    }
    let skill = w.opts.skill;
    let pl = &mut w.players[p];
    if pl.ammo[ammo] == pl.maxammo[ammo] {
        return false;
    }
    let mut num = if num != 0 { num.wrapping_mul(CLIPAMMO[ammo]) } else { CLIPAMMO[ammo] / 2 };
    if skill == 0 || skill == 4 {
        num <<= 1;
    }
    let oldammo = pl.ammo[ammo];
    pl.ammo[ammo] = pl.ammo[ammo].wrapping_add(num);
    if pl.ammo[ammo] > pl.maxammo[ammo] {
        pl.ammo[ammo] = pl.maxammo[ammo];
    }
    if oldammo != 0 {
        return true;
    }
    let rw = pl.readyweapon;
    match ammo {
        AM_CLIP => {
            if rw == WP_FIST {
                pl.pendingweapon = if pl.weaponowned[WP_CHAINGUN] { WP_CHAINGUN } else { WP_PISTOL };
            }
        }
        AM_SHELL => {
            if (rw == WP_FIST || rw == WP_PISTOL) && pl.weaponowned[WP_SHOTGUN] {
                pl.pendingweapon = WP_SHOTGUN;
            }
        }
        AM_CELL => {
            if (rw == WP_FIST || rw == WP_PISTOL) && pl.weaponowned[WP_PLASMA] {
                pl.pendingweapon = WP_PLASMA;
            }
        }
        AM_MISL => {
            if rw == WP_FIST && pl.weaponowned[WP_MISSILE] {
                pl.pendingweapon = WP_MISSILE;
            }
        }
        _ => {}
    }
    true
}

/// Weapons (ch07 §4.2).
pub fn give_weapon(w: &mut World, p: usize, weapon: usize, dropped: bool) -> bool {
    let ammo = w.info.weapons[weapon].ammo;
    if w.opts.netgame && w.opts.deathmatch != 2 && !dropped {
        if w.players[p].weaponowned[weapon] {
            return false;
        }
        w.players[p].bonuscount += BONUSADD;
        w.players[p].weaponowned[weapon] = true;
        if w.opts.deathmatch != 0 {
            give_ammo(w, p, ammo, 5);
        } else {
            give_ammo(w, p, ammo, 2);
        }
        w.players[p].pendingweapon = weapon;
        if p == w.opts.consoleplayer {
            w.start_sound(None, SFX_WPNUP);
        }
        return false;
    }
    let gaveammo = if ammo != AM_NOAMMO { give_ammo(w, p, ammo, if dropped { 1 } else { 2 }) } else { false };
    let pl = &mut w.players[p];
    let gaveweapon = if pl.weaponowned[weapon] {
        false
    } else {
        pl.weaponowned[weapon] = true;
        pl.pendingweapon = weapon;
        true
    };
    gaveweapon || gaveammo
}

/// Health (ch07 §4.3).
pub fn give_body(w: &mut World, p: usize, num: i32) -> bool {
    if w.players[p].health >= MAXHEALTH {
        return false;
    }
    let pl = &mut w.players[p];
    pl.health = (pl.health + num).min(MAXHEALTH);
    let h = pl.health;
    if let Some(b) = pl.mo {
        w.mobjs[b].health = h;
    }
    true
}

/// Armor (ch07 §4.3).
pub fn give_armor(w: &mut World, p: usize, armortype: i32) -> bool {
    let pl = &mut w.players[p];
    let hits = armortype * 100;
    if pl.armorpoints >= hits {
        return false;
    }
    pl.armortype = armortype;
    pl.armorpoints = hits;
    true
}

fn give_card(w: &mut World, p: usize, card: usize) {
    let pl = &mut w.players[p];
    if pl.cards[card] {
        return;
    }
    pl.bonuscount = BONUSADD;
    pl.cards[card] = true;
}

/// Give a power as by its item (ch07 §4.3; used by cheats, ch01 §9.4). Returns false if not given.
pub fn give_power(w: &mut World, player: usize, power: usize) -> bool {
    match power {
        PW_INVULNERABILITY => {
            w.players[player].powers[power] = INVULNTICS;
            true
        }
        PW_INVISIBILITY => {
            w.players[player].powers[power] = INVISTICS;
            if let Some(b) = w.players[player].mo {
                w.mobjs[b].flags |= MF_SHADOW;
            }
            true
        }
        PW_INFRARED => {
            w.players[player].powers[power] = INFRATICS;
            true
        }
        PW_IRONFEET => {
            w.players[player].powers[power] = IRONTICS;
            true
        }
        PW_STRENGTH => {
            give_body(w, player, 100);
            w.players[player].powers[power] = 1;
            true
        }
        _ => {
            if w.players[player].powers[power] != 0 {
                return false;
            }
            w.players[player].powers[power] = 1;
            true
        }
    }
}

// ---------------------------------------------------------------- §5 items

/// An object that picks up items touches an item (ch07 §5.1).
pub fn touch_special_thing(w: &mut World, special: MobjId, toucher: MobjId) {
    let delta = w.mobjs[special].z.wrapping_sub(w.mobjs[toucher].z);
    if delta > w.mobjs[toucher].height || delta < -8 * FRACUNIT {
        return;
    }
    let mut sound = SFX_ITEMUP;
    let p = match w.mobjs[toucher].player {
        Some(p) => p,
        None => return,
    };
    if w.mobjs[toucher].health <= 0 {
        return;
    }
    let getpow = if w.opts.version == GameVersion::V1_2 { SFX_ITEMUP } else { SFX_GETPOW };
    let dropped = w.mobjs[special].flags & MF_DROPPED != 0;
    let msg: &str;
    macro_rules! need {
        ($e:expr) => {
            if !$e {
                return;
            }
        };
    }
    let sprite = w.mobjs[special].sprite;
    match sprite {
        SPR_ARM1 => {
            need!(give_armor(w, p, 1));
            msg = "pickup green armor";
        }
        SPR_ARM2 => {
            need!(give_armor(w, p, 2));
            msg = "pickup blue armor";
        }
        SPR_BON1 => {
            let pl = &mut w.players[p];
            pl.health = (pl.health + 1).min(200);
            let h = pl.health;
            if let Some(b) = pl.mo {
                w.mobjs[b].health = h;
            }
            msg = "pickup health bonus";
        }
        SPR_BON2 => {
            let pl = &mut w.players[p];
            pl.armorpoints = (pl.armorpoints + 1).min(200);
            if pl.armortype == 0 {
                pl.armortype = 1;
            }
            msg = "pickup armor bonus";
        }
        SPR_SOUL => {
            let pl = &mut w.players[p];
            pl.health = (pl.health + 100).min(200);
            let h = pl.health;
            if let Some(b) = pl.mo {
                w.mobjs[b].health = h;
            }
            msg = "pickup soulsphere";
            sound = getpow;
        }
        SPR_MEGA => {
            if !w.commercial() {
                return;
            }
            w.players[p].health = 200;
            if let Some(b) = w.players[p].mo {
                w.mobjs[b].health = 200;
            }
            give_armor(w, p, 2);
            msg = "pickup megasphere";
            sound = getpow;
        }
        SPR_BKEY | SPR_YKEY | SPR_RKEY | SPR_BSKU | SPR_YSKU | SPR_RSKU => {
            let (card, key) = match sprite {
                SPR_BKEY => (0, "pickup blue keycard"),
                SPR_YKEY => (1, "pickup yellow keycard"),
                SPR_RKEY => (2, "pickup red keycard"),
                SPR_BSKU => (3, "pickup blue skull key"),
                SPR_YSKU => (4, "pickup yellow skull key"),
                _ => (5, "pickup red skull key"),
            };
            if !w.players[p].cards[card] {
                let t = w.text(key);
                w.players[p].message = Some(t);
            }
            give_card(w, p, card);
            if w.opts.netgame {
                return;
            }
            msg = "";
        }
        SPR_STIM => {
            need!(give_body(w, p, 10));
            msg = "pickup stimpack";
        }
        SPR_MEDI => {
            need!(give_body(w, p, 25));
            msg = if w.players[p].health < 25 { "pickup medikit when badly hurt" } else { "pickup medikit" };
        }
        SPR_PINV => {
            need!(give_power(w, p, PW_INVULNERABILITY));
            msg = "pickup invulnerability";
            sound = getpow;
        }
        SPR_PSTR => {
            need!(give_power(w, p, PW_STRENGTH));
            msg = "pickup berserk pack";
            if w.players[p].readyweapon != WP_FIST {
                w.players[p].pendingweapon = WP_FIST;
            }
            sound = getpow;
        }
        SPR_PINS => {
            need!(give_power(w, p, PW_INVISIBILITY));
            msg = "pickup partial invisibility";
            sound = getpow;
        }
        SPR_SUIT => {
            need!(give_power(w, p, PW_IRONFEET));
            msg = "pickup radiation suit";
            sound = getpow;
        }
        SPR_PMAP => {
            need!(give_power(w, p, PW_ALLMAP));
            msg = "pickup computer map";
            sound = getpow;
        }
        SPR_PVIS => {
            need!(give_power(w, p, PW_INFRARED));
            msg = "pickup light visor";
            sound = getpow;
        }
        SPR_CLIP => {
            need!(give_ammo(w, p, AM_CLIP, if dropped { 0 } else { 1 }));
            msg = "pickup clip";
        }
        SPR_AMMO => {
            need!(give_ammo(w, p, AM_CLIP, 5));
            msg = "pickup box of bullets";
        }
        SPR_ROCK => {
            need!(give_ammo(w, p, AM_MISL, 1));
            msg = "pickup rocket";
        }
        SPR_BROK => {
            need!(give_ammo(w, p, AM_MISL, 5));
            msg = "pickup box of rockets";
        }
        SPR_CELL => {
            need!(give_ammo(w, p, AM_CELL, 1));
            msg = "pickup energy cell";
        }
        SPR_CELP => {
            need!(give_ammo(w, p, AM_CELL, 5));
            msg = "pickup cell pack";
        }
        SPR_SHEL => {
            need!(give_ammo(w, p, AM_SHELL, 1));
            msg = "pickup shells";
        }
        SPR_SBOX => {
            need!(give_ammo(w, p, AM_SHELL, 5));
            msg = "pickup box of shells";
        }
        SPR_BPAK => {
            if !w.players[p].backpack {
                for i in 0..NUMAMMO {
                    w.players[p].maxammo[i] = w.players[p].maxammo[i].wrapping_mul(2);
                }
                w.players[p].backpack = true;
            }
            for i in 0..NUMAMMO {
                give_ammo(w, p, i, 1);
            }
            msg = "pickup backpack";
        }
        SPR_BFUG => {
            need!(give_weapon(w, p, WP_BFG, false));
            msg = "pickup BFG";
            sound = SFX_WPNUP;
        }
        SPR_MGUN => {
            need!(give_weapon(w, p, WP_CHAINGUN, dropped));
            msg = "pickup chaingun";
            sound = SFX_WPNUP;
        }
        SPR_CSAW => {
            need!(give_weapon(w, p, WP_CHAINSAW, false));
            msg = "pickup chainsaw";
            sound = SFX_WPNUP;
        }
        SPR_LAUN => {
            need!(give_weapon(w, p, WP_MISSILE, false));
            msg = "pickup rocket launcher";
            sound = SFX_WPNUP;
        }
        SPR_PLAS => {
            need!(give_weapon(w, p, WP_PLASMA, false));
            msg = "pickup plasma rifle";
            sound = SFX_WPNUP;
        }
        SPR_SHOT => {
            need!(give_weapon(w, p, WP_SHOTGUN, dropped));
            msg = "pickup shotgun";
            sound = SFX_WPNUP;
        }
        SPR_SGN2 => {
            need!(give_weapon(w, p, WP_SUPERSHOTGUN, dropped));
            msg = "pickup super shotgun";
            sound = SFX_WPNUP;
        }
        _ => crate::wad::fatal("P_SpecialThing: Unknown gettable thing"),
    }
    if !msg.is_empty() {
        let t = w.text(msg);
        w.players[p].message = Some(t);
    }
    if w.mobjs[special].flags & MF_COUNTITEM != 0 {
        w.players[p].itemcount += 1;
    }
    remove_mobj(w, special);
    w.players[p].bonuscount += BONUSADD;
    if p == w.opts.consoleplayer {
        w.start_sound(None, sound);
    }
}

// ---------------------------------------------------------------- §6 damage, §7 death

/// Death (ch07 §7), with the variant's credit rule (VARIANT §6) and the end of a possession (VARIANT §7).
pub fn kill_mobj(w: &mut World, source: Option<MobjId>, target: MobjId) {
    {
        let t = &mut w.mobjs[target];
        t.flags &= !(MF_SHOOTABLE | MF_FLOAT | MF_SKULLFLY);
        if t.typ != MT_LOST_SOUL {
            t.flags &= !MF_NOGRAVITY;
        }
        t.flags |= MF_CORPSE | MF_DROPOFF;
        t.height >>= 2;
    }
    let tflags = w.mobjs[target].flags;
    let tplayer = w.mobjs[target].player;
    // the player credited for the attacker: its own player, or the possessing player of a host
    let splayer = source.and_then(|s| w.mobjs[s].possessor.or(w.mobjs[s].player));
    if let Some(sp) = splayer {
        if tflags & MF_COUNTKILL != 0 {
            w.players[sp].killcount += 1;
        }
        if let Some(tp) = tplayer {
            w.players[sp].frags[tp] += 1;
        }
    } else if !w.opts.netgame && tflags & MF_COUNTKILL != 0 {
        w.players[0].killcount += 1;
    }
    if let Some(tp) = tplayer {
        if source.is_none() {
            w.players[tp].frags[tp] += 1;
        }
        w.mobjs[target].flags &= !MF_SOLID;
        w.players[tp].playerstate = PlayerState::Dead;
        pspr::drop_weapon(w, tp);
        if tp == w.opts.consoleplayer {
            w.automap_close_request = true;
        }
    }
    let typ = w.mobjs[target].typ;
    let (spawnhealth, xdeath, death) = {
        let i = &w.info.mobjinfo[typ];
        (i.spawnhealth, i.xdeathstate, i.deathstate)
    };
    if w.mobjs[target].health < spawnhealth.wrapping_neg() && xdeath != 0 {
        set_mobj_state(w, target, xdeath);
    } else {
        set_mobj_state(w, target, death);
    }
    let r = w.p_random() & 3;
    {
        let t = &mut w.mobjs[target];
        t.tics = t.tics.wrapping_sub(r);
        if t.tics < 1 {
            t.tics = 1;
        }
    }
    let chex = w.opts.version == GameVersion::Chex || w.opts.mission == GameMission::Chex;
    let item = match typ {
        MT_SS_SOLDIER | MT_ZOMBIEMAN => Some(MT_CLIP),
        MT_SHOTGUN_GUY => Some(MT_SHOTGUN_PICKUP),
        MT_CHAINGUNNER => Some(MT_CHAINGUN_PICKUP),
        _ => None,
    };
    if let (Some(item), false) = (item, chex) {
        let (x, y) = (w.mobjs[target].x, w.mobjs[target].y);
        let mo = spawn_mobj(w, x, y, ONFLOORZ, item);
        w.mobjs[mo].flags |= MF_DROPPED;
    }
    // VARIANT §7: the death of a host ends the possession right after the death rule
    if let Some(p) = w.mobjs[target].possessor {
        possess::end_possession(w, p, true);
    }
}

/// Dealing damage (ch07 §6), with the variant's rules (VARIANT §6).
pub fn damage_mobj(w: &mut World, target: MobjId, inflictor: Option<MobjId>, source: Option<MobjId>, damage: i32) {
    let mut damage = damage;
    if w.mobjs[target].flags & MF_SHOOTABLE == 0 || w.mobjs[target].health <= 0 {
        return;
    }
    if w.mobjs[target].flags & MF_SKULLFLY != 0 {
        let t = &mut w.mobjs[target];
        t.momx = 0;
        t.momy = 0;
        t.momz = 0;
    }
    let player = w.mobjs[target].player;
    let host_of = w.mobjs[target].possessor;
    if player.is_some() && w.opts.skill == 0 {
        damage >>= 1;
    }
    let host_amount = damage;
    // push
    if let Some(inf) = inflictor {
        let saw = match source.and_then(|s| w.mobjs[s].player) {
            Some(sp) => w.players[sp].readyweapon == WP_CHAINSAW,
            None => false,
        };
        if w.mobjs[target].flags & MF_NOCLIP == 0 && !saw {
            let (ix, iy, iz) = (w.mobjs[inf].x, w.mobjs[inf].y, w.mobjs[inf].z);
            let t = &w.mobjs[target];
            let mut ang = point_to_angle2(ix, iy, t.x, t.y);
            let mass = w.info.mobjinfo[t.typ].mass;
            let mut thrust = damage.wrapping_mul(FRACUNIT >> 3).wrapping_mul(100);
            thrust = if mass != 0 { thrust.wrapping_div(mass) } else { 0 };
            if damage < 40 && damage > t.health && t.z.wrapping_sub(iz) > 64 * FRACUNIT && w.p_random() & 1 != 0 {
                ang = ang.wrapping_add(ANG180);
                thrust = thrust.wrapping_mul(4);
            }
            let f = fine(ang);
            let t = &mut w.mobjs[target];
            t.momx = t.momx.wrapping_add(fixed_mul(thrust, finecosine(f)));
            t.momy = t.momy.wrapping_add(fixed_mul(thrust, finesine(f)));
        }
    }
    let mut body_hurt: Option<usize> = None;
    if let Some(p) = player {
        let sec = mobj_sector(w, target);
        if w.level.sectors[sec].special == 11 && damage >= w.mobjs[target].health {
            damage = w.mobjs[target].health - 1;
        }
        let pl = &mut w.players[p];
        if damage < 1000 && (pl.cheats & CF_GODMODE != 0 || pl.powers[PW_INVULNERABILITY] != 0) {
            return;
        }
        if pl.armortype != 0 {
            let mut saved = if pl.armortype == 1 { damage / 3 } else { damage / 2 };
            if pl.armorpoints <= saved {
                saved = pl.armorpoints;
                pl.armortype = 0;
            }
            pl.armorpoints -= saved;
            damage -= saved;
        }
        let old = pl.health;
        pl.health = pl.health.wrapping_sub(damage);
        if pl.health < 0 {
            pl.health = 0;
        }
        if pl.health < old {
            body_hurt = Some(p);
        }
        pl.attacker = source;
        pl.damagecount = pl.damagecount.wrapping_add(damage);
        if pl.damagecount > 100 {
            pl.damagecount = 100;
        }
    }
    damage_rest(w, target, source, damage, host_of.is_some());
    // VARIANT §6: a hurt host makes the player's screen and face react
    if let Some(p) = host_of {
        let pl = &mut w.players[p];
        pl.damagecount = pl.damagecount.wrapping_add(host_amount).min(100);
        pl.attacker = source;
    }
    // VARIANT §6: a hurt body ends the possession at the end of the rule
    if let Some(p) = body_hurt {
        if w.players[p].host.is_some() {
            possess::end_possession(w, p, true);
        }
    }
}

/// Steps 6–9 of ch07 §6.
fn damage_rest(w: &mut World, target: MobjId, source: Option<MobjId>, damage: i32, is_host: bool) {
    w.mobjs[target].health = w.mobjs[target].health.wrapping_sub(damage);
    if w.mobjs[target].health <= 0 {
        kill_mobj(w, source, target);
        return;
    }
    let typ = w.mobjs[target].typ;
    let (painchance, painstate, spawnstate, seestate) = {
        let i = &w.info.mobjinfo[typ];
        (i.painchance, i.painstate, i.spawnstate, i.seestate)
    };
    if w.p_random() < painchance && w.mobjs[target].flags & MF_SKULLFLY == 0 {
        w.mobjs[target].flags |= MF_JUSTHIT;
        set_mobj_state(w, target, painstate);
    }
    w.mobjs[target].reactiontime = 0;
    if is_host {
        return;
    }
    let t = &w.mobjs[target];
    if (t.threshold == 0 || typ == MT_ARCH_VILE)
        && source.is_some()
        && (source != Some(target) || w.opts.version == GameVersion::V1_2)
        && w.mobjs[source.unwrap()].typ != MT_ARCH_VILE
    {
        let t = &mut w.mobjs[target];
        t.target = source;
        t.threshold = 100;
        if t.state == spawnstate && seestate != S_NONE {
            set_mobj_state(w, target, seestate);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn world(skill: i32) -> World {
        let opts = GameOptions {
            mode: GameMode::Commercial,
            mission: GameMission::Doom2,
            version: GameVersion::V1_9,
            skill,
            episode: 1,
            map: 1,
            netgame: false,
            deathmatch: 0,
            nomonsters: false,
            respawnparm: false,
            fastparm: false,
            respawnmonsters: false,
            consoleplayer: 0,
            displayplayer: 0,
            timelimit: 0,
        };
        let mut w = World::new(crate::info::Info::load(), opts);
        w.playeringame[0] = true;
        w.players[0].playerstate = PlayerState::Reborn;
        player_reborn(&mut w, 0);
        w
    }
    #[test]
    fn ammo_rules() {
        let mut w = world(2);
        assert_eq!(w.players[0].ammo[AM_CLIP], 50);
        assert!(w.players[0].attackdown && w.players[0].usedown);
        // half a load from a dropped clip
        assert!(give_ammo(&mut w, 0, AM_CLIP, 0));
        assert_eq!(w.players[0].ammo[AM_CLIP], 55);
        // shells for the first time: shotgun not owned, no change
        w.players[0].pendingweapon = WP_NOCHANGE;
        assert!(give_ammo(&mut w, 0, AM_SHELL, 1));
        assert_eq!(w.players[0].pendingweapon, WP_NOCHANGE);
        // exactly at the maximum: refused
        w.players[0].ammo[AM_CLIP] = 200;
        assert!(!give_ammo(&mut w, 0, AM_CLIP, 5));
        w.players[0].ammo[AM_CLIP] = 199;
        assert!(give_ammo(&mut w, 0, AM_CLIP, 5));
        assert_eq!(w.players[0].ammo[AM_CLIP], 200);
        // nightmare doubles
        let mut w = world(4);
        w.players[0].ammo[AM_MISL] = 0;
        w.players[0].readyweapon = WP_FIST;
        w.players[0].weaponowned[WP_MISSILE] = true;
        assert!(give_ammo(&mut w, 0, AM_MISL, 1));
        assert_eq!(w.players[0].ammo[AM_MISL], 2);
        assert_eq!(w.players[0].pendingweapon, WP_MISSILE);
        // half a load of rockets is 0, still a success
        assert!(give_ammo(&mut w, 0, AM_MISL, 0));
    }
    #[test]
    fn weapons_and_powers() {
        let mut w = world(2);
        assert!(give_weapon(&mut w, 0, WP_SHOTGUN, false));
        assert_eq!(w.players[0].ammo[AM_SHELL], 8);
        assert_eq!(w.players[0].pendingweapon, WP_SHOTGUN);
        assert!(give_weapon(&mut w, 0, WP_SHOTGUN, true));
        assert_eq!(w.players[0].ammo[AM_SHELL], 12);
        assert!(give_weapon(&mut w, 0, WP_CHAINSAW, false));
        assert!(!give_weapon(&mut w, 0, WP_CHAINSAW, false));
        assert!(give_power(&mut w, 0, PW_ALLMAP));
        assert!(!give_power(&mut w, 0, PW_ALLMAP));
        assert!(give_power(&mut w, 0, PW_INFRARED));
        assert_eq!(w.players[0].powers[PW_INFRARED], 4200);
        assert!(!give_armor(&mut w, 0, 0));
        assert!(give_armor(&mut w, 0, 1));
        assert_eq!(w.players[0].armorpoints, 100);
        assert!(!give_armor(&mut w, 0, 1));
        assert!(give_armor(&mut w, 0, 2));
    }
}
