use crate::defs::*;
use crate::fixed::*;
use crate::tables::*;
use crate::wad::Wad;

pub const GAME_DOOM2: i32 = 2;

pub struct WbPlayer { pub inn: bool, pub skills: i32, pub sitems: i32, pub ssecret: i32, pub stime: i32, pub frags: [i32; 4] }
pub struct WbStart { pub epsd: i32, pub didsecret: bool, pub last: i32, pub next: i32, pub maxkills: i32, pub maxitems: i32, pub maxsecret: i32, pub maxfrags: i32, pub partime: i32, pub pnum: usize, pub plyr: [WbPlayer; 4] }

pub struct Game {
    pub wad: Wad,
    pub commercial: bool,      // Doom II
    pub retail: bool,          // Ultimate Doom
    pub shareware: bool,
    pub ultimate_version: bool, // version >= Ultimate
    pub states: Vec<State>,
    pub mobjinfo: Vec<MobjInfo>,
    pub weaponinfo: Vec<WeaponInfo>,
    pub texts: crate::dehacked::Texts,
    pub tex: crate::textures::TexData,
    // random
    pub rndindex: usize,
    pub prndindex: usize,
    // game flags
    pub gameskill: i32, pub gameepisode: i32, pub gamemap: i32,
    pub deathmatch: i32, pub netgame: bool, pub respawnparm: bool, pub fastparm: bool, pub nomonsters: bool,
    pub respawnmonsters: bool,
    pub playeringame: [bool; 4], pub consoleplayer: usize, pub displayplayer: usize,
    pub players: [Player; 4],
    pub playerstarts: [MapThing; 4],
    pub deathmatchstarts: Vec<MapThing>,
    pub gametic: i32, pub leveltime: i32,
    pub gamestate: GameState, pub gameaction: GameAction,
    pub paused: bool,
    pub demoplayback: bool,
    pub secretexit: bool,
    pub totalkills: i32, pub totalitems: i32, pub totalsecret: i32,
    pub wminfo: WbStart,
    pub levelstarttic: i32,
    pub draw: bool,
    pub level_serial: u32,
    pub sides_version: u32,
    pub trans_version: u32,
    // level
    pub vertexes: Vec<Vertex>,
    pub sectors: Vec<Sector>, pub numsectors: usize,
    pub sides: Vec<Side>,
    pub lines: Vec<Line>,
    pub segs: Vec<Seg>,
    pub subsectors: Vec<Subsector>,
    pub nodes: Vec<Node>,
    pub cnodes: Vec<CNode>,
    pub sightsegs: Vec<SightSeg>,
    pub line_vc: Vec<i32>,
    pub pis_cache: Vec<std::cell::Cell<(i32, i32, u32)>>,
    pub pis_grid: Vec<u32>, pub pis_gw: i32, pub pis_gh: i32, pub pis_ox: i64, pub pis_oy: i64,
    pub linebuffer: Vec<u32>,
    pub blockmaplump: Vec<i16>,
    pub bmaporgx: Fixed, pub bmaporgy: Fixed, pub bmapwidth: i32, pub bmapheight: i32,
    pub blocklinks: Vec<u32>,
    pub rejectmatrix: Vec<u8>,
    // objects
    pub mobjs: Vec<Mobj>,
    pub thinkers: Vec<Thinker>,
    pub movers: Vec<Mover>,
    pub thinkers_dirty: bool,
    // p_map globals
    pub tmthing: u32, pub tmflags: i32, pub tmx: Fixed, pub tmy: Fixed,
    pub tmbbox: [Fixed; 4],
    pub tmfloorz: Fixed, pub tmceilingz: Fixed, pub tmdropoffz: Fixed,
    pub ceilingline: u32,
    pub spechit: Vec<u32>, pub numspechit: i32,
    pub floatok: bool,
    pub opentop: Fixed, pub openbottom: Fixed, pub openrange: Fixed, pub lowfloor: Fixed,
    pub validcount: i32,
    pub crushchange: i32, pub nofit: i32,
    pub bombsource: u32, pub bombspot: u32, pub bombdamage: i32,
    pub linetarget: u32, pub shootthing: u32, pub shootz: Fixed, pub la_damage: i32,
    pub attackrange: Fixed, pub aimslope: Fixed, pub topslope: Fixed, pub bottomslope: Fixed,
    pub bulletslope: Fixed,
    pub intercepts: Vec<Intercept>,
    pub trace: DivLine,
    pub onground: bool,
    pub usething: u32,
    pub slidemo: u32, pub bestslidefrac: Fixed, pub bestslideline: u32, pub tmxmove: Fixed, pub tmymove: Fixed,
    pub soundtarget: u32,
    pub viletryx: Fixed, pub viletryy: Fixed, pub corpsehit: u32,
    // sight
    pub sightzstart: Fixed, pub st_topslope: Fixed, pub st_bottomslope: Fixed, pub strace: DivLine, pub t2x: Fixed, pub t2y: Fixed,
    // specials
    pub activeceilings: [u32; 30],
    pub activeplats: [u32; 30],
    pub buttonlist: [Button; 16],
    pub linespeciallist: Vec<u32>,
    pub level_timer: bool, pub level_time_count: i32,
    pub switchlist: Vec<i32>,
    pub anims: Vec<(bool, i32, i32, i32)>, // istexture, basepic, numpics, speed
    pub texturetranslation: Vec<i32>,
    pub flattranslation: Vec<i32>,
    pub skyflatnum: i32,
    pub skytexture: i32,
    pub itemrespawnque: [MapThing; 128], pub itemrespawntime: [i32; 128], pub iquehead: usize, pub iquetail: usize,
    pub bodyque: [u32; 32], pub bodyqueslot: usize,
    pub braintargets: Vec<u32>, pub braintargeton: usize, pub brain_easy: i32,
    pub timelimit: i32,
    // demo
    pub demo: Vec<u8>, pub demo_p: usize, pub demo_ended: bool,
    pub defdemoname: String,
    // ui-ish state needed by logic
    pub wipe_pending: bool,
    pub automapactive: bool,
    pub menuactive: bool,
    pub wi: crate::wi::WiState,
    pub fin: crate::finale::FinaleState,
    pub hud: crate::hud::HudState,
    pub st: crate::stbar::StState,
    pub last_hash_line: Option<String>,
    pub player_on_level_start: [bool; 4],
    pub st_refresh_needed: bool,
    pub in_change_sector: bool,
    pub infighting: bool,
    pub bfgcells: i32,
    pub maxhealth: i32,
    pub maxarmor: i32,
    pub soulsphere_health: i32,
    pub maxsoulsphere: i32,
    pub megasphere_health: i32,
    pub player_started: [bool; 4],
    pub turbodetected: [bool; 4],
    pub automap_hides_view: bool,
    pub initial_health: i32,
    pub initial_bullets: i32,
}

impl Game {
    // ---------- random ----------
    #[inline]
    pub fn p_random(&mut self) -> i32 {
        self.prndindex = (self.prndindex + 1) & 0xff;
        RNDTABLE[self.prndindex] as i32
    }
    #[inline]
    pub fn m_random(&mut self) -> i32 {
        self.rndindex = (self.rndindex + 1) & 0xff;
        RNDTABLE[self.rndindex] as i32
    }
    pub fn clear_random(&mut self) { self.rndindex = 0; self.prndindex = 0; }

    // ---------- thinkers ----------
    pub fn add_mover(&mut self, kind: MoverKind) -> u32 {
        let idx = self.movers.len() as u32;
        let th = self.thinkers.len() as u32;
        self.movers.push(Mover { kind, removed: false, th });
        self.thinkers.push(Thinker::Mover(idx));
        idx
    }
    pub fn remove_mover(&mut self, idx: u32) {
        let m = &mut self.movers[idx as usize];
        if m.removed { return; }
        m.removed = true;
        self.thinkers[m.th as usize] = Thinker::Removed;
        self.thinkers_dirty = true;
    }

    pub fn run_thinkers(&mut self) {
        let mut i = 0;
        while i < self.thinkers.len() {
            match self.thinkers[i] {
                Thinker::Mobj(m) => self.mobj_thinker(m),
                Thinker::Mover(v) => self.mover_think(v),
                Thinker::Removed => {}
            }
            i += 1;
        }
        self.compact_thinkers();
    }

    pub fn compact_thinkers(&mut self) {
        if !self.thinkers_dirty { return; }
        let mut j = 0;
        for i in 0..self.thinkers.len() {
            let t = self.thinkers[i];
            match t {
                Thinker::Removed => continue,
                Thinker::Mobj(m) => self.mobjs[m as usize].th = j as u32,
                Thinker::Mover(v) => self.movers[v as usize].th = j as u32,
            }
            self.thinkers[j] = t;
            j += 1;
        }
        self.thinkers.truncate(j);
        self.thinkers_dirty = false;
    }

    // ---------- geometry helpers ----------
    pub fn point_in_subsector(&self, x: Fixed, y: Fixed) -> u32 {
        if self.cnodes.is_empty() { return 0; }
        let h = (((x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77)) >> 20) as usize;
        let c = self.pis_cache[h].get();
        if c.0 == x && c.1 == y && c.2 != u32::MAX { return c.2; }
        let cx = ((x as i64 - self.pis_ox) >> 23) as i32;
        let cy = ((y as i64 - self.pis_oy) >> 23) as i32;
        let mut nodenum = if cx >= 0 && cy >= 0 && cx < self.pis_gw && cy < self.pis_gh {
            self.pis_grid[(cy * self.pis_gw + cx) as usize]
        } else { (self.cnodes.len() - 1) as u32 };
        while nodenum & NF_SUBSECTOR == 0 {
            let node = &self.cnodes[nodenum as usize];
            nodenum = node.children[node.side(x, y)];
        }
        let ss = nodenum & !NF_SUBSECTOR;
        self.pis_cache[h].set((x, y, ss));
        ss
    }
    #[inline]
    pub fn mobj_sector(&self, m: u32) -> u32 { self.subsectors[self.mobjs[m as usize].subsector as usize].sector }

    // ---------- thing position ----------
    pub fn set_thing_position(&mut self, t: u32) {
        let (x, y, flags) = { let m = &self.mobjs[t as usize]; (m.x, m.y, m.flags) };
        let ss = self.point_in_subsector(x, y);
        self.mobjs[t as usize].subsector = ss;
        if flags & MF_NOSECTOR == 0 {
            let sec = self.subsectors[ss as usize].sector as usize;
            let head = self.sectors[sec].thinglist;
            {
                let m = &mut self.mobjs[t as usize];
                m.sprev = NIL;
                m.snext = head;
            }
            if head != NIL { self.mobjs[head as usize].sprev = t; }
            self.sectors[sec].thinglist = t;
        }
        if flags & MF_NOBLOCKMAP == 0 {
            let bx = x.wrapping_sub(self.bmaporgx) >> MAPBLOCKSHIFT;
            let by = y.wrapping_sub(self.bmaporgy) >> MAPBLOCKSHIFT;
            if bx >= 0 && by >= 0 && bx < self.bmapwidth && by < self.bmapheight {
                let idx = (by * self.bmapwidth + bx) as usize;
                if idx < self.blocklinks.len() {
                    let head = self.blocklinks[idx];
                    {
                        let m = &mut self.mobjs[t as usize];
                        m.bprev = NIL;
                        m.bnext = head;
                    }
                    if head != NIL { self.mobjs[head as usize].bprev = t; }
                    self.blocklinks[idx] = t;
                    return;
                }
            }
            let m = &mut self.mobjs[t as usize];
            m.bnext = NIL;
            m.bprev = NIL;
        }
    }

    pub fn unset_thing_position(&mut self, t: u32) {
        let (flags, snext, sprev, bnext, bprev, ss, x, y) = {
            let m = &self.mobjs[t as usize];
            (m.flags, m.snext, m.sprev, m.bnext, m.bprev, m.subsector, m.x, m.y)
        };
        if flags & MF_NOSECTOR == 0 {
            if snext != NIL { self.mobjs[snext as usize].sprev = sprev; }
            if sprev != NIL { self.mobjs[sprev as usize].snext = snext; }
            else {
                let sec = self.subsectors[ss as usize].sector as usize;
                self.sectors[sec].thinglist = snext;
            }
        }
        if flags & MF_NOBLOCKMAP == 0 {
            if bnext != NIL { self.mobjs[bnext as usize].bprev = bprev; }
            if bprev != NIL { self.mobjs[bprev as usize].bnext = bnext; }
            else {
                let bx = x.wrapping_sub(self.bmaporgx) >> MAPBLOCKSHIFT;
                let by = y.wrapping_sub(self.bmaporgy) >> MAPBLOCKSHIFT;
                if bx >= 0 && by >= 0 && bx < self.bmapwidth && by < self.bmapheight {
                    let idx = (by * self.bmapwidth + bx) as usize;
                    if idx < self.blocklinks.len() { self.blocklinks[idx] = bnext; }
                }
            }
        }
    }

    // ---------- mobj ----------
    pub fn spawn_mobj(&mut self, x: Fixed, y: Fixed, z: Fixed, typ: usize) -> u32 {
        let info = self.mobjinfo[typ];
        let reaction = if self.gameskill != 4 { info.reactiontime } else { 0 };
        let lastlook = self.p_random() % 4;
        let st = self.states[info.spawnstate as usize];
        let idx = self.mobjs.len() as u32;
        let th = self.thinkers.len() as u32;
        self.mobjs.push(Mobj {
            x, y, z: 0, snext: NIL, sprev: NIL, bnext: NIL, bprev: NIL, angle: 0,
            sprite: st.sprite, frame: st.frame, subsector: 0, floorz: 0, ceilingz: 0,
            radius: info.radius, height: info.height, momx: 0, momy: 0, momz: 0, validcount: 0,
            typ, tics: st.tics, state: info.spawnstate, flags: info.flags, health: info.spawnhealth,
            movedir: 0, movecount: 0, target: NIL, reactiontime: reaction, threshold: 0, player: -1,
            lastlook, spawnpoint: MapThing::default(), tracer: NIL, removed: false, th,
        });
        self.set_thing_position(idx);
        let sec = self.mobj_sector(idx) as usize;
        let (fl, ce) = (self.sectors[sec].floorheight, self.sectors[sec].ceilingheight);
        let m = &mut self.mobjs[idx as usize];
        m.floorz = fl;
        m.ceilingz = ce;
        m.z = if z == ONFLOORZ { fl } else if z == ONCEILINGZ { ce.wrapping_sub(info.height) } else { z };
        self.thinkers.push(Thinker::Mobj(idx));
        idx
    }

    pub fn remove_mobj(&mut self, t: u32) {
        let (flags, typ, sp) = { let m = &self.mobjs[t as usize]; (m.flags, m.typ, m.spawnpoint) };
        if flags & MF_SPECIAL != 0 && flags & MF_DROPPED == 0 && typ != mt::MT_INVULNERABILITY && typ != mt::MT_PARTIAL_INVISIBILITY {
            self.itemrespawnque[self.iquehead] = sp;
            self.itemrespawntime[self.iquehead] = self.leveltime;
            self.iquehead = (self.iquehead + 1) & 127;
            if self.iquehead == self.iquetail { self.iquetail = (self.iquetail + 1) & 127; }
        }
        self.unset_thing_position(t);
        let m = &mut self.mobjs[t as usize];
        if m.removed { return; }
        m.removed = true;
        let th = m.th as usize;
        self.thinkers[th] = Thinker::Removed;
        self.thinkers_dirty = true;
    }

    /// returns false if the mobj was removed
    pub fn set_mobj_state(&mut self, t: u32, mut state: i32) -> bool {
        loop {
            if state == 0 {
                self.mobjs[t as usize].state = 0;
                self.remove_mobj(t);
                return false;
            }
            let st = self.states[state as usize];
            {
                let m = &mut self.mobjs[t as usize];
                m.state = state;
                m.tics = st.tics;
                m.sprite = st.sprite;
                m.frame = st.frame;
            }
            if st.action != Action::None { self.mobj_action(st.action, t); }
            state = st.next;
            if self.mobjs[t as usize].tics != 0 { break; }
        }
        true
    }

    pub fn mobj_thinker(&mut self, t: u32) {
        let ti = t as usize;
        if self.mobjs[ti].momx != 0 || self.mobjs[ti].momy != 0 || self.mobjs[ti].flags & MF_SKULLFLY != 0 {
            self.xy_movement(t);
            if self.mobjs[ti].removed { return; }
        }
        if self.mobjs[ti].z != self.mobjs[ti].floorz || self.mobjs[ti].momz != 0 {
            self.z_movement(t);
            if self.mobjs[ti].removed { return; }
        }
        if self.mobjs[ti].tics != -1 {
            self.mobjs[ti].tics -= 1;
            if self.mobjs[ti].tics == 0 {
                let next = self.states[self.mobjs[ti].state as usize].next;
                self.set_mobj_state(t, next);
            }
        } else {
            if self.mobjs[ti].flags & MF_COUNTKILL == 0 { return; }
            if !self.respawnmonsters { return; }
            self.mobjs[ti].movecount += 1;
            if self.mobjs[ti].movecount < 12 * 35 { return; }
            if self.leveltime & 31 != 0 { return; }
            if self.p_random() > 4 { return; }
            self.nightmare_respawn(t);
        }
    }

    fn xy_movement(&mut self, mo: u32) {
        let mi = mo as usize;
        if self.mobjs[mi].momx == 0 && self.mobjs[mi].momy == 0 {
            if self.mobjs[mi].flags & MF_SKULLFLY != 0 {
                let m = &mut self.mobjs[mi];
                m.flags &= !MF_SKULLFLY;
                m.momx = 0; m.momy = 0; m.momz = 0;
                let ss = self.mobjinfo[m.typ].spawnstate;
                self.set_mobj_state(mo, ss);
            }
            return;
        }
        let player = self.mobjs[mi].player;
        const MAXMOVE: i32 = 30 * FRACUNIT;
        {
            let m = &mut self.mobjs[mi];
            m.momx = m.momx.clamp(-MAXMOVE, MAXMOVE);
            m.momy = m.momy.clamp(-MAXMOVE, MAXMOVE);
        }
        let mut xmove = self.mobjs[mi].momx;
        let mut ymove = self.mobjs[mi].momy;
        loop {
            let (ptryx, ptryy);
            if xmove > MAXMOVE / 2 || ymove > MAXMOVE / 2 {
                ptryx = self.mobjs[mi].x.wrapping_add(xmove / 2);
                ptryy = self.mobjs[mi].y.wrapping_add(ymove / 2);
                xmove >>= 1;
                ymove >>= 1;
            } else {
                ptryx = self.mobjs[mi].x.wrapping_add(xmove);
                ptryy = self.mobjs[mi].y.wrapping_add(ymove);
                xmove = 0;
                ymove = 0;
            }
            if !self.try_move(mo, ptryx, ptryy) {
                if self.mobjs[mi].player >= 0 {
                    self.slide_move(mo);
                } else if self.mobjs[mi].flags & MF_MISSILE != 0 {
                    let cl = self.ceilingline;
                    if cl != NIL {
                        let bs = self.lines[cl as usize].backsector;
                        if bs != NIL && self.sectors[bs as usize].ceilingpic == self.skyflatnum {
                            self.remove_mobj(mo);
                            return;
                        }
                    }
                    self.explode_missile(mo);
                } else {
                    self.mobjs[mi].momx = 0;
                    self.mobjs[mi].momy = 0;
                }
            }
            if xmove == 0 && ymove == 0 { break; }
        }
        // slow down
        if player >= 0 && self.players[player as usize].cheats & CF_NOMOMENTUM != 0 {
            self.mobjs[mi].momx = 0;
            self.mobjs[mi].momy = 0;
            return;
        }
        let m = &self.mobjs[mi];
        if m.flags & (MF_MISSILE | MF_SKULLFLY) != 0 { return; }
        if m.z > m.floorz { return; }
        if m.flags & MF_CORPSE != 0 {
            if m.momx > FRACUNIT / 4 || m.momx < -FRACUNIT / 4 || m.momy > FRACUNIT / 4 || m.momy < -FRACUNIT / 4 {
                let sec = self.subsectors[m.subsector as usize].sector as usize;
                if m.floorz != self.sectors[sec].floorheight { return; }
            }
        }
        const STOPSPEED: i32 = 0x1000;
        const FRICTION: i32 = 0xe800;
        let still = m.momx > -STOPSPEED && m.momx < STOPSPEED && m.momy > -STOPSPEED && m.momy < STOPSPEED;
        let nocmd = player < 0 || { let c = &self.players[player as usize].cmd; c.forwardmove == 0 && c.sidemove == 0 };
        if still && nocmd {
            if player >= 0 {
                let pmo = self.players[player as usize].mo;
                let st = self.mobjs[pmo as usize].state;
                if ((st - s::S_PLAYER_CHASE_1) as u32) < 4 {
                    self.set_mobj_state(pmo, s::S_PLAYER);
                }
            }
            self.mobjs[mi].momx = 0;
            self.mobjs[mi].momy = 0;
        } else {
            let m = &mut self.mobjs[mi];
            m.momx = fmul(m.momx, FRICTION);
            m.momy = fmul(m.momy, FRICTION);
        }
    }

    fn z_movement(&mut self, mo: u32) {
        let mi = mo as usize;
        let player = self.mobjs[mi].player;
        if player >= 0 && self.mobjs[mi].z < self.mobjs[mi].floorz {
            let d = self.mobjs[mi].floorz.wrapping_sub(self.mobjs[mi].z);
            let p = &mut self.players[player as usize];
            p.viewheight = p.viewheight.wrapping_sub(d);
            p.deltaviewheight = (VIEWHEIGHT - p.viewheight) >> 3;
        }
        {
            let m = &mut self.mobjs[mi];
            m.z = m.z.wrapping_add(m.momz);
        }
        let target = self.mobjs[mi].target;
        if self.mobjs[mi].flags & MF_FLOAT != 0 && target != NIL {
            let m = &self.mobjs[mi];
            if m.flags & MF_SKULLFLY == 0 && m.flags & MF_INFLOAT == 0 {
                let t = &self.mobjs[target as usize];
                let dist = approx_distance(m.x.wrapping_sub(t.x), m.y.wrapping_sub(t.y));
                let delta = t.z.wrapping_add(m.height >> 1).wrapping_sub(m.z);
                if delta < 0 && dist < delta.wrapping_mul(3).wrapping_neg() {
                    self.mobjs[mi].z -= 4 * FRACUNIT;
                } else if delta > 0 && dist < delta.wrapping_mul(3) {
                    self.mobjs[mi].z += 4 * FRACUNIT;
                }
            }
        }
        if self.mobjs[mi].z <= self.mobjs[mi].floorz {
            let correct_bounce = self.ultimate_version;
            if correct_bounce && self.mobjs[mi].flags & MF_SKULLFLY != 0 {
                self.mobjs[mi].momz = self.mobjs[mi].momz.wrapping_neg();
            }
            if self.mobjs[mi].momz < 0 {
                if player >= 0 && self.mobjs[mi].momz < -8 * FRACUNIT {
                    self.players[player as usize].deltaviewheight = self.mobjs[mi].momz >> 3;
                    self.start_sound_mobj(mo, sfx::OOF);
                }
                self.mobjs[mi].momz = 0;
            }
            self.mobjs[mi].z = self.mobjs[mi].floorz;
            if !correct_bounce && self.mobjs[mi].flags & MF_SKULLFLY != 0 {
                self.mobjs[mi].momz = self.mobjs[mi].momz.wrapping_neg();
            }
            if self.mobjs[mi].flags & MF_MISSILE != 0 && self.mobjs[mi].flags & MF_NOCLIP == 0 {
                self.explode_missile(mo);
                return;
            }
        } else if self.mobjs[mi].flags & MF_NOGRAVITY == 0 {
            let m = &mut self.mobjs[mi];
            if m.momz == 0 { m.momz = -2 * FRACUNIT; } else { m.momz -= FRACUNIT; }
        }
        if self.mobjs[mi].z.wrapping_add(self.mobjs[mi].height) > self.mobjs[mi].ceilingz {
            let m = &mut self.mobjs[mi];
            if m.momz > 0 { m.momz = 0; }
            m.z = m.ceilingz.wrapping_sub(m.height);
            if m.flags & MF_SKULLFLY != 0 { m.momz = m.momz.wrapping_neg(); }
            if m.flags & MF_MISSILE != 0 && m.flags & MF_NOCLIP == 0 {
                self.explode_missile(mo);
            }
        }
    }

    fn nightmare_respawn(&mut self, mobj: u32) {
        let sp = self.mobjs[mobj as usize].spawnpoint;
        let x = (sp.x as i32) << FRACBITS;
        let y = (sp.y as i32) << FRACBITS;
        if !self.check_position(mobj, x, y) { return; }
        let (ox, oy) = (self.mobjs[mobj as usize].x, self.mobjs[mobj as usize].y);
        let fl = self.sectors[self.mobj_sector(mobj) as usize].floorheight;
        let mo = self.spawn_mobj(ox, oy, fl, mt::MT_TELEPORT_FOG);
        self.start_sound_mobj(mo, sfx::TELEPT);
        let ss = self.point_in_subsector(x, y);
        let fl2 = self.sectors[self.subsectors[ss as usize].sector as usize].floorheight;
        let mo = self.spawn_mobj(x, y, fl2, mt::MT_TELEPORT_FOG);
        self.start_sound_mobj(mo, sfx::TELEPT);
        let typ = self.mobjs[mobj as usize].typ;
        let z = if self.mobjinfo[typ].flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mo = self.spawn_mobj(x, y, z, typ);
        let m = &mut self.mobjs[mo as usize];
        m.spawnpoint = sp;
        m.angle = ANG45.wrapping_mul((sp.angle as i32 / 45) as u32);
        if sp.options & 8 != 0 { m.flags |= MF_AMBUSH; }
        m.reactiontime = 18;
        self.remove_mobj(mobj);
    }

    pub fn spawn_puff(&mut self, x: Fixed, y: Fixed, z: Fixed) {
        let a = self.p_random();
        let b = self.p_random();
        let z = z.wrapping_add((a - b) << 10);
        let th = self.spawn_mobj(x, y, z, mt::MT_BULLET_PUFF);
        self.mobjs[th as usize].momz = FRACUNIT;
        let r = self.p_random() & 3;
        let m = &mut self.mobjs[th as usize];
        m.tics -= r;
        if m.tics < 1 { m.tics = 1; }
        if self.attackrange == 64 * FRACUNIT { self.set_mobj_state(th, s::S_BULLET_PUFF_3); }
    }

    pub fn spawn_blood(&mut self, x: Fixed, y: Fixed, z: Fixed, damage: i32) {
        let a = self.p_random();
        let b = self.p_random();
        let z = z.wrapping_add((a - b) << 10);
        let th = self.spawn_mobj(x, y, z, mt::MT_BLOOD);
        self.mobjs[th as usize].momz = FRACUNIT * 2;
        let r = self.p_random() & 3;
        let m = &mut self.mobjs[th as usize];
        m.tics -= r;
        if m.tics < 1 { m.tics = 1; }
        if damage <= 12 && damage >= 9 { self.set_mobj_state(th, s::S_BLOOD_2); }
        else if damage < 9 { self.set_mobj_state(th, s::S_BLOOD_3); }
    }

    pub fn check_missile_spawn(&mut self, th: u32) {
        let r = self.p_random() & 3;
        let ti = th as usize;
        {
            let m = &mut self.mobjs[ti];
            m.tics -= r;
            if m.tics < 1 { m.tics = 1; }
            m.x = m.x.wrapping_add(m.momx >> 1);
            m.y = m.y.wrapping_add(m.momy >> 1);
            m.z = m.z.wrapping_add(m.momz >> 1);
        }
        let (x, y) = (self.mobjs[ti].x, self.mobjs[ti].y);
        if !self.try_move(th, x, y) { self.explode_missile(th); }
    }

    pub fn explode_missile(&mut self, mo: u32) {
        let mi = mo as usize;
        self.mobjs[mi].momx = 0; self.mobjs[mi].momy = 0; self.mobjs[mi].momz = 0;
        let typ = self.mobjs[mi].typ;
        self.set_mobj_state(mo, self.mobjinfo[typ].deathstate);
        let r = self.p_random() & 3;
        let m = &mut self.mobjs[mi];
        m.tics -= r;
        if m.tics < 1 { m.tics = 1; }
        m.flags &= !MF_MISSILE;
        let ds = self.mobjinfo[typ].deathsound;
        if ds != 0 { self.start_sound_mobj(mo, ds); }
    }

    /// source/dest may be NIL (treated as an object at 0,0,0 of height 0)
    pub fn spawn_missile(&mut self, source: u32, dest: u32, typ: usize) -> u32 {
        let (sx, sy, sz) = { let s = &self.mobjs[source as usize]; (s.x, s.y, s.z) };
        let (dx, dy, dz, dflags) = if dest != NIL { let d = &self.mobjs[dest as usize]; (d.x, d.y, d.z, d.flags) } else { (0, 0, 0, 0) };
        let th = self.spawn_mobj(sx, sy, sz.wrapping_add(32 * FRACUNIT), typ);
        let ss = self.mobjinfo[typ].seesound;
        if ss != 0 { self.start_sound_mobj(th, ss); }
        self.mobjs[th as usize].target = source;
        let mut an = point_to_angle2(sx, sy, dx, dy);
        if dflags & MF_SHADOW != 0 {
            let a = self.p_random();
            let b = self.p_random();
            an = an.wrapping_add(((a - b) << 20) as u32);
        }
        let speed = self.mobjinfo[typ].speed;
        let fa = (an >> ANGLETOFINESHIFT) as usize;
        let mut dist = approx_distance(dx.wrapping_sub(sx), dy.wrapping_sub(sy));
        dist /= speed;
        if dist < 1 { dist = 1; }
        let m = &mut self.mobjs[th as usize];
        m.angle = an;
        m.momx = fmul(speed, finecosine(fa));
        m.momy = fmul(speed, finesine(fa));
        m.momz = dz.wrapping_sub(sz) / dist;
        self.check_missile_spawn(th);
        th
    }

    pub fn spawn_player_missile(&mut self, source: u32, typ: usize) {
        let mut an = self.mobjs[source as usize].angle;
        let mut slope = self.aim_line_attack(source, an, 16 * 64 * FRACUNIT);
        if self.linetarget == NIL {
            an = an.wrapping_add(1 << 26);
            slope = self.aim_line_attack(source, an, 16 * 64 * FRACUNIT);
            if self.linetarget == NIL {
                an = an.wrapping_sub(2 << 26);
                slope = self.aim_line_attack(source, an, 16 * 64 * FRACUNIT);
            }
            if self.linetarget == NIL {
                an = self.mobjs[source as usize].angle;
                slope = 0;
            }
        }
        let (x, y, z) = { let s = &self.mobjs[source as usize]; (s.x, s.y, s.z.wrapping_add(32 * FRACUNIT)) };
        let th = self.spawn_mobj(x, y, z, typ);
        let ss = self.mobjinfo[typ].seesound;
        if ss != 0 { self.start_sound_mobj(th, ss); }
        let speed = self.mobjinfo[typ].speed;
        let fa = (an >> ANGLETOFINESHIFT) as usize;
        let m = &mut self.mobjs[th as usize];
        m.target = source;
        m.angle = an;
        m.momx = fmul(speed, finecosine(fa));
        m.momy = fmul(speed, finesine(fa));
        m.momz = fmul(speed, slope);
        self.check_missile_spawn(th);
    }

    // ---------- map things ----------
    pub fn spawn_player(&mut self, mthing: MapThing) {
        if mthing.typ < 1 || mthing.typ > 4 { return; }
        let pn = (mthing.typ - 1) as usize;
        if !self.playeringame[pn] { return; }
        if self.players[pn].playerstate == PST_REBORN { self.player_reborn(pn); }
        let x = (mthing.x as i32) << FRACBITS;
        let y = (mthing.y as i32) << FRACBITS;
        let mobj = self.spawn_mobj(x, y, ONFLOORZ, mt::MT_PLAYER);
        {
            let m = &mut self.mobjs[mobj as usize];
            if mthing.typ > 1 { m.flags |= ((mthing.typ - 1) as i32) << MF_TRANSSHIFT; }
            m.angle = ANG45.wrapping_mul((mthing.angle as i32 / 45) as u32);
            m.player = pn as i32;
            m.health = self.players[pn].health;
        }
        {
            let p = &mut self.players[pn];
            p.mo = mobj;
            p.playerstate = PST_LIVE;
            p.refire = 0;
            p.message = None;
            p.damagecount = 0;
            p.bonuscount = 0;
            p.extralight = 0;
            p.fixedcolormap = 0;
            p.viewheight = VIEWHEIGHT;
        }
        self.setup_psprites(pn);
        if self.deathmatch != 0 { for i in 0..6 { self.players[pn].cards[i] = true; } }
        if pn == self.consoleplayer {
            self.st_start();
            self.hu_start();
        }
    }

    pub fn player_reborn(&mut self, pn: usize) {
        let old = std::mem::take(&mut self.players[pn]);
        let p = &mut self.players[pn];
        p.frags = old.frags;
        p.killcount = old.killcount;
        p.itemcount = old.itemcount;
        p.secretcount = old.secretcount;
        p.mo = NIL;
        p.attacker = NIL;
        p.usedown = true;
        p.attackdown = true;
        p.playerstate = PST_LIVE;
        p.health = 100;
        p.readyweapon = WP_PISTOL;
        p.pendingweapon = WP_PISTOL;
        p.weaponowned[WP_FIST as usize] = true;
        p.weaponowned[WP_PISTOL as usize] = true;
        p.ammo[AM_CLIP] = 50;
        p.health = self.initial_health;
        p.ammo[AM_CLIP] = self.initial_bullets;
        p.maxammo = [200, 50, 300, 50];
    }

    pub fn spawn_map_thing(&mut self, mthing: MapThing) {
        if mthing.typ == 11 {
            if self.deathmatchstarts.len() < 10 { self.deathmatchstarts.push(mthing); }
            return;
        }
        if mthing.typ <= 0 { return; }
        if mthing.typ <= 4 {
            self.playerstarts[(mthing.typ - 1) as usize] = mthing;
            if self.deathmatch == 0 { self.spawn_player(mthing); }
            return;
        }
        if !self.netgame && (mthing.options & 16) != 0 { return; }
        let bit: i32 = if self.gameskill == 0 { 1 } else if self.gameskill == 4 { 4 } else if self.gameskill < 0 { 1 << 30 } else { 1 << (self.gameskill - 1) };
        if (mthing.options as i32) & bit == 0 { return; }
        let mut i = 0;
        while i < NUMMOBJTYPES { if self.mobjinfo[i].doomednum == mthing.typ as i32 { break; } i += 1; }
        if i == NUMMOBJTYPES { crate::fatal(&format!("P_SpawnMapThing: Unknown type {} at ({}, {})", mthing.typ, mthing.x, mthing.y)); }
        if self.deathmatch != 0 && self.mobjinfo[i].flags & MF_NOTDMATCH != 0 { return; }
        if self.nomonsters && (i == mt::MT_LOST_SOUL || self.mobjinfo[i].flags & MF_COUNTKILL != 0) { return; }
        let x = (mthing.x as i32) << FRACBITS;
        let y = (mthing.y as i32) << FRACBITS;
        let z = if self.mobjinfo[i].flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let mobj = self.spawn_mobj(x, y, z, i);
        self.mobjs[mobj as usize].spawnpoint = mthing;
        if self.mobjs[mobj as usize].tics > 0 {
            let r = self.p_random();
            let m = &mut self.mobjs[mobj as usize];
            m.tics = 1 + (r % m.tics);
        }
        let fl = self.mobjs[mobj as usize].flags;
        if fl & MF_COUNTKILL != 0 { self.totalkills += 1; }
        if fl & MF_COUNTITEM != 0 { self.totalitems += 1; }
        let m = &mut self.mobjs[mobj as usize];
        m.angle = ANG45.wrapping_mul((mthing.angle as i32 / 45) as u32);
        if mthing.options & 8 != 0 { m.flags |= MF_AMBUSH; }
    }
}

/// compact split for walking the tree
#[derive(Clone, Copy, Default)]
pub struct CNode { pub x: Fixed, pub y: Fixed, pub dx: Fixed, pub dy: Fixed, pub children: [u32; 2] }

impl CNode {
    /// the side every point of the rectangle [x0,x1]x[y0,y1] (raw units) gets from `side`, if it is the same for all
    pub fn rect_side(&self, x0: i64, y0: i64, x1: i64, y1: i64) -> Option<usize> {
        let (nx, ny) = (self.x as i64, self.y as i64);
        if self.dx == 0 {
            if x1 <= nx { return Some((self.dy > 0) as usize); }
            if x0 > nx { return Some((self.dy < 0) as usize); }
            return None;
        }
        if self.dy == 0 {
            if y1 <= ny { return Some((self.dx < 0) as usize); }
            if y0 > ny { return Some((self.dx > 0) as usize); }
            return None;
        }
        let (dx0, dx1, dy0, dy1) = (x0 - nx, x1 - nx, y0 - ny, y1 - ny);
        let lim = 1i64 << 31;
        if dx0 < -lim || dx1 >= lim || dy0 < -lim || dy1 >= lim { return None; }
        // the signs of dx and dy must not change inside the rectangle
        if (dx0 < 0) != (dx1 < 0) || (dy0 < 0) != (dy1 < 0) { return None; }
        let (sdx, sdy) = (dx0 < 0, dy0 < 0);
        let neg = |v: i32| v < 0;
        if neg(self.dy) ^ neg(self.dx) ^ sdx ^ sdy {
            return Some(if neg(self.dy) ^ sdx { 1 } else { 0 });
        }
        let (ldx, ldy) = ((self.dx >> FRACBITS) as i64, (self.dy >> FRACBITS) as i64);
        let mut mn = i64::MAX;
        let mut mx = i64::MIN;
        for &px in &[dx0, dx1] {
            for &py in &[dy0, dy1] {
                let d = ldy * px - py * ldx;
                mn = mn.min(d);
                mx = mx.max(d);
            }
        }
        if mn >= 65536 { Some(0) } else if mx <= 0 { Some(1) } else { None }
    }

    #[inline(always)]
    pub fn side(&self, x: Fixed, y: Fixed) -> usize {
        if self.dx == 0 {
            if x <= self.x { return (self.dy > 0) as usize; }
            return (self.dy < 0) as usize;
        }
        if self.dy == 0 {
            if y <= self.y { return (self.dx < 0) as usize; }
            return (self.dx > 0) as usize;
        }
        let dx = x.wrapping_sub(self.x);
        let dy = y.wrapping_sub(self.y);
        if ((self.dy ^ self.dx ^ dx ^ dy) as u32) & 0x8000_0000 != 0 {
            if ((self.dy ^ dx) as u32) & 0x8000_0000 != 0 { return 1; }
            return 0;
        }
        let left = fmul(self.dy >> FRACBITS, dx);
        let right = fmul(dy, self.dx >> FRACBITS);
        if right < left { 0 } else { 1 }
    }
}

#[inline]
pub fn build_pis_grid(g: &mut Game) {
    g.pis_grid.clear();
    if g.cnodes.is_empty() { g.pis_gw = 0; g.pis_gh = 0; return; }
    g.pis_ox = g.bmaporgx as i64;
    g.pis_oy = g.bmaporgy as i64;
    g.pis_gw = g.bmapwidth.max(0);
    g.pis_gh = g.bmapheight.max(0);
    let root = (g.cnodes.len() - 1) as u32;
    for cy in 0..g.pis_gh {
        for cx in 0..g.pis_gw {
            let x0 = g.pis_ox + ((cx as i64) << 23);
            let y0 = g.pis_oy + ((cy as i64) << 23);
            let (x1, y1) = (x0 + (1 << 23) - 1, y0 + (1 << 23) - 1);
            let mut n = root;
            if x0 < i32::MIN as i64 || x1 > i32::MAX as i64 || y0 < i32::MIN as i64 || y1 > i32::MAX as i64 { g.pis_grid.push(n); continue; }
            while n & NF_SUBSECTOR == 0 {
                match g.cnodes[n as usize].rect_side(x0, y0, x1, y1) {
                    Some(sd) => n = g.cnodes[n as usize].children[sd],
                    None => break,
                }
            }
            g.pis_grid.push(n);
        }
    }
}

#[inline]
pub fn point_on_node_side(x: Fixed, y: Fixed, node: &Node) -> usize {
    if node.dx == 0 {
        if x <= node.x { return (node.dy > 0) as usize; }
        return (node.dy < 0) as usize;
    }
    if node.dy == 0 {
        if y <= node.y { return (node.dx < 0) as usize; }
        return (node.dx > 0) as usize;
    }
    let dx = x.wrapping_sub(node.x);
    let dy = y.wrapping_sub(node.y);
    if ((node.dy ^ node.dx ^ dx ^ dy) as u32) & 0x8000_0000 != 0 {
        if ((node.dy ^ dx) as u32) & 0x8000_0000 != 0 { return 1; }
        return 0;
    }
    let left = fmul(node.dy >> FRACBITS, dx);
    let right = fmul(dy, node.dx >> FRACBITS);
    if right < left { 0 } else { 1 }
}

impl Game {
    pub fn new(wad: Wad, draw: bool) -> Box<Game> {
        let commercial = wad.check_num("MAP01") >= 0;
        let retail = !commercial && wad.check_num("E4M1") >= 0;
        let registered = !commercial && wad.check_num("E3M1") >= 0;
        let shareware = !commercial && !registered;
        let mut states = STATES.to_vec();
        let mobjinfo = MOBJINFO.to_vec();
        let mut weaponinfo = WEAPONINFO.to_vec();
        let mut texts = crate::dehacked::Texts::default();
        if wad.check_num("FREEDOOM") >= 0 && wad.check_num("DEHACKED") >= 0 {
            let d = wad.lump_by_name("DEHACKED").to_vec();
            texts = crate::dehacked::apply(&d, &mut states, &mut weaponinfo).texts;
        }
        let tex = crate::textures::TexData::load(&wad);
        let skyflatnum = tex.flat_num(&wad, b"F_SKY1");
        let empty_mt = MapThing::default();
        let mut g = Box::new(Game {
            wad, commercial, retail, shareware, ultimate_version: retail || commercial && false,
            states, mobjinfo, weaponinfo, texts, tex,
            rndindex: 0, prndindex: 0,
            gameskill: 0, gameepisode: 1, gamemap: 1, deathmatch: 0, netgame: false, respawnparm: false, fastparm: false, nomonsters: false,
            respawnmonsters: false, playeringame: [false; 4], consoleplayer: 0, displayplayer: 0,
            players: Default::default(), playerstarts: [empty_mt; 4], deathmatchstarts: Vec::new(),
            gametic: 0, leveltime: 0, gamestate: GameState::DemoScreen, gameaction: GameAction::Nothing,
            paused: false, demoplayback: false, secretexit: false, totalkills: 0, totalitems: 0, totalsecret: 0,
            wminfo: WbStart { epsd: 0, didsecret: false, last: 0, next: 0, maxkills: 0, maxitems: 0, maxsecret: 0, maxfrags: 0, partime: 0, pnum: 0,
                plyr: std::array::from_fn(|_| WbPlayer { inn: false, skills: 0, sitems: 0, ssecret: 0, stime: 0, frags: [0; 4] }) },
            levelstarttic: 0, draw, level_serial: 0, sides_version: 0, trans_version: 0,
            vertexes: Vec::new(), sectors: Vec::new(), numsectors: 0, sides: Vec::new(), lines: Vec::new(), segs: Vec::new(),
            subsectors: Vec::new(), nodes: Vec::new(), cnodes: Vec::new(), sightsegs: Vec::new(), line_vc: Vec::new(), pis_cache: vec![std::cell::Cell::new((0, 0, u32::MAX)); 4096], pis_grid: Vec::new(), pis_gw: 0, pis_gh: 0, pis_ox: 0, pis_oy: 0, linebuffer: Vec::new(), blockmaplump: Vec::new(),
            bmaporgx: 0, bmaporgy: 0, bmapwidth: 0, bmapheight: 0, blocklinks: Vec::new(), rejectmatrix: Vec::new(),
            mobjs: Vec::new(), thinkers: Vec::new(), movers: Vec::new(), thinkers_dirty: false,
            tmthing: NIL, tmflags: 0, tmx: 0, tmy: 0, tmbbox: [0; 4], tmfloorz: 0, tmceilingz: 0, tmdropoffz: 0,
            ceilingline: NIL, spechit: Vec::new(), numspechit: 0, floatok: false,
            opentop: 0, openbottom: 0, openrange: 0, lowfloor: 0, validcount: 0, crushchange: 0, nofit: 0,
            bombsource: NIL, bombspot: NIL, bombdamage: 0, linetarget: NIL, shootthing: NIL, shootz: 0, la_damage: 0,
            attackrange: 0, aimslope: 0, topslope: 0, bottomslope: 0, bulletslope: 0, intercepts: Vec::new(),
            trace: DivLine::default(), onground: false, usething: NIL, slidemo: NIL, bestslidefrac: 0, bestslideline: NIL,
            tmxmove: 0, tmymove: 0, soundtarget: NIL, viletryx: 0, viletryy: 0, corpsehit: NIL,
            sightzstart: 0, st_topslope: 0, st_bottomslope: 0, strace: DivLine::default(), t2x: 0, t2y: 0,
            activeceilings: [NIL; 30], activeplats: [NIL; 30],
            buttonlist: [Button { line: NIL, where_: 0, btexture: 0, btimer: 0, soundorg: NIL }; 16],
            linespeciallist: Vec::new(), level_timer: false, level_time_count: 0,
            switchlist: Vec::new(), anims: Vec::new(), texturetranslation: Vec::new(), flattranslation: Vec::new(),
            skyflatnum, skytexture: 0,
            itemrespawnque: [empty_mt; 128], itemrespawntime: [0; 128], iquehead: 0, iquetail: 0,
            bodyque: [NIL; 32], bodyqueslot: 0, braintargets: Vec::new(), braintargeton: 0, brain_easy: 0, timelimit: 0,
            demo: Vec::new(), demo_p: 0, demo_ended: false, defdemoname: String::new(),
            wipe_pending: false, automapactive: false, menuactive: false,
            wi: Default::default(), fin: Default::default(), hud: Default::default(), st: Default::default(),
            last_hash_line: None, player_on_level_start: [false; 4], st_refresh_needed: false,
            in_change_sector: false, infighting: false, bfgcells: 40, maxhealth: 200, maxarmor: 200,
            soulsphere_health: 100, maxsoulsphere: 200, megasphere_health: 200, player_started: [false; 4],
            turbodetected: [false; 4], automap_hides_view: false, initial_health: 100, initial_bullets: 50,
        });
        g.ultimate_version = g.retail;
        for p in g.players.iter_mut() { p.mo = NIL; p.attacker = NIL; }
        g.init_switches_and_anims();
        g.st_init();
        g
    }

    fn init_switches_and_anims(&mut self) {
        let episode = if self.commercial { 3 } else if self.retail || !self.shareware { 2 } else { 1 };
        self.switchlist.clear();
        for (off, on, game) in SWITCHES.iter() {
            if *game <= episode {
                let a = self.tex.texture_num(off.as_bytes());
                let b = self.tex.texture_num(on.as_bytes());
                self.switchlist.push(a);
                self.switchlist.push(b);
            }
        }
        let ntex = self.tex.textures.len();
        self.texturetranslation = (0..ntex as i32 + 1).collect();
        let nflat = (self.tex.numflats.max(0) + 1) as i32;
        self.flattranslation = (0..nflat).collect();
        self.anims.clear();
        for (istex, first, last, speed) in ANIMDEFS.iter() {
            let (base, pic);
            if *istex {
                let f = self.tex.check_texture(first.as_bytes());
                if f < 0 { continue; }
                base = f;
                pic = self.tex.texture_num(last.as_bytes());
            } else {
                let fl = self.wad.check_num(first);
                if fl < 0 { continue; }
                base = self.tex.flat_num(&self.wad, first.as_bytes());
                pic = self.tex.flat_num(&self.wad, last.as_bytes());
            }
            let num = pic - base + 1;
            if num < 2 { crate::fatal(&format!("P_InitPicAnims: bad cycle from {} to {}", first, last)); }
            self.anims.push((*istex, base, num, *speed));
        }
    }
}

/// Per-seg data needed by the sight trace, packed densely (static for a level).
#[derive(Clone, Copy, Default)]
pub struct SightSeg { pub x1: Fixed, pub y1: Fixed, pub x2: Fixed, pub y2: Fixed, pub line: u32, pub fs: u32, pub bs: u32, pub solid: bool }

pub fn build_sightsegs(g: &mut Game) {
    g.line_vc = vec![0; g.lines.len()];
    let mut v = Vec::with_capacity(g.segs.len());
    for seg in &g.segs {
        let l = &g.lines[seg.linedef as usize];
        let a = &g.vertexes[l.v1 as usize];
        let b = &g.vertexes[l.v2 as usize];
        v.push(SightSeg { x1: a.x, y1: a.y, x2: b.x, y2: b.y, line: seg.linedef, fs: seg.frontsector, bs: seg.backsector,
            solid: l.sidenum[1] == -1 || seg.backsector == crate::defs::NIL || l.flags & crate::defs::ML_TWOSIDED == 0 });
    }
    g.sightsegs = v;
}
