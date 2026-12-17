// State check (spec 14)
use crate::defs::*;
use crate::game::Game;

pub struct Fnv(pub u32);
impl Fnv {
    pub fn new() -> Fnv { Fnv(0x811C9DC5) }
    #[inline]
    pub fn w(&mut self, v: i32) {
        for b in (v as u32).to_le_bytes() {
            self.0 ^= b as u32;
            self.0 = self.0.wrapping_mul(0x01000193);
        }
    }
    #[inline]
    pub fn b(&mut self, v: bool) { self.w(v as i32) }
}

impl Game {
    fn mobj_numbers(&self) -> Vec<i32> {
        let mut nums = vec![-1i32; self.mobjs.len()];
        let mut n = 0;
        for (i, m) in self.mobjs.iter().enumerate() {
            if !m.removed { nums[i] = n; n += 1; }
        }
        nums
    }

    pub fn state_hash_line(&self, gametic_before: i32) -> String {
        let nums = self.mobj_numbers();
        let r = |m: u32| -> i32 { if m == NIL || (m as usize) >= nums.len() { -1 } else { nums[m as usize] } };
        // P
        let mut p = Fnv::new();
        for i in 0..4 {
            p.b(self.playeringame[i]);
            if !self.playeringame[i] { continue; }
            let pl = &self.players[i];
            p.w(pl.playerstate);
            p.w(r(pl.mo));
            if pl.mo != NIL && (pl.mo as usize) < self.mobjs.len() {
                let m = &self.mobjs[pl.mo as usize];
                p.w(m.x); p.w(m.y); p.w(m.z); p.w(m.angle as i32); p.w(m.momx); p.w(m.momy); p.w(m.momz);
            } else {
                for _ in 0..7 { p.w(0); }
            }
            p.w(pl.viewz); p.w(pl.viewheight); p.w(pl.deltaviewheight); p.w(pl.bob);
            p.w(pl.health); p.w(pl.armorpoints); p.w(pl.armortype);
            p.w(pl.readyweapon); p.w(pl.pendingweapon);
            for a in pl.ammo { p.w(a); }
            for a in pl.maxammo { p.w(a); }
            for w in pl.weaponowned { p.b(w); }
            for c in pl.cards { p.b(c); }
            for pw in pl.powers { p.w(pw); }
            p.b(pl.backpack);
            p.w(pl.killcount); p.w(pl.itemcount); p.w(pl.secretcount);
            p.w(pl.damagecount); p.w(pl.bonuscount); p.w(pl.extralight); p.w(pl.fixedcolormap);
            p.w(pl.refire); p.b(pl.attackdown); p.b(pl.usedown);
            p.w(pl.cheats); p.w(r(pl.attacker));
            for ps in pl.psprites.iter() { p.w(ps.state); p.w(ps.tics); p.w(ps.sx); p.w(ps.sy); }
        }
        // M
        let mut m = Fnv::new();
        let count = nums.iter().filter(|&&n| n >= 0).count();
        m.w(count as i32);
        for mo in self.mobjs.iter() {
            if mo.removed { continue; }
            m.w(mo.typ as i32); m.w(mo.x); m.w(mo.y); m.w(mo.z); m.w(mo.angle as i32);
            m.w(mo.momx); m.w(mo.momy); m.w(mo.momz); m.w(mo.floorz); m.w(mo.ceilingz);
            m.w(mo.radius); m.w(mo.height); m.w(mo.health); m.w(mo.state); m.w(mo.tics);
            m.w(mo.sprite); m.w(mo.frame); m.w(mo.flags); m.w(mo.movedir); m.w(mo.movecount);
            m.w(mo.reactiontime); m.w(mo.threshold); m.w(mo.lastlook);
            m.w(r(mo.target)); m.w(r(mo.tracer)); m.w(mo.player);
        }
        // S
        let mut s = Fnv::new();
        for sec in self.sectors[..self.numsectors].iter() {
            s.w(sec.floorheight); s.w(sec.ceilingheight); s.w(sec.lightlevel); s.w(sec.special); s.w(sec.tag);
            s.w(sec.floorpic); s.w(sec.ceilingpic); s.b(sec.specialdata != NIL); s.w(sec.soundtraversed); s.w(r(sec.soundtarget));
        }
        // L
        let mut l = Fnv::new();
        for ln in self.lines.iter() { l.w(ln.special); l.w(ln.flags & !ML_MAPPED); }
        for sd in self.sides.iter() { l.w(sd.textureoffset); l.w(sd.rowoffset); l.w(sd.toptexture); l.w(sd.bottomtexture); l.w(sd.midtexture); }
        // T
        let mut t = Fnv::new();
        for mv in self.movers.iter() {
            if mv.removed { continue; }
            match &mv.kind {
                MoverKind::Door(d) => { t.w(1); t.w(d.typ); t.w(d.sector as i32); t.w(d.topheight); t.w(d.speed); t.w(d.direction); t.w(d.topwait); t.w(d.topcountdown); }
                MoverKind::Floor(f) => { t.w(2); t.w(f.typ); t.w(f.crush); t.w(f.sector as i32); t.w(f.direction); t.w(f.newspecial); t.w(f.texture); t.w(f.floordestheight); t.w(f.speed); }
                MoverKind::Ceiling(c) => { t.w(3); t.w(c.typ); t.w(c.sector as i32); t.w(c.bottomheight); t.w(c.topheight); t.w(c.speed); t.w(c.crush); t.w(c.direction); t.w(c.tag); t.w(c.olddirection); }
                MoverKind::Plat(p) => { t.w(4); t.w(p.sector as i32); t.w(p.speed); t.w(p.low); t.w(p.high); t.w(p.wait); t.w(p.count); t.w(p.status); t.w(p.oldstatus); t.w(p.crush); t.w(p.tag); t.w(p.typ); }
                MoverKind::Flash(f) => { t.w(5); t.w(f.sector as i32); t.w(f.count); t.w(f.maxlight); t.w(f.minlight); t.w(f.maxtime); t.w(f.mintime); }
                MoverKind::Strobe(f) => { t.w(6); t.w(f.sector as i32); t.w(f.count); t.w(f.minlight); t.w(f.maxlight); t.w(f.darktime); t.w(f.brighttime); }
                MoverKind::Glow(g) => { t.w(7); t.w(g.sector as i32); t.w(g.minlight); t.w(g.maxlight); t.w(g.direction); }
                MoverKind::Fire(f) => { t.w(8); t.w(f.sector as i32); t.w(f.count); t.w(f.maxlight); t.w(f.minlight); }
            }
        }
        t.w(self.numspechit);
        let rr = self.prndindex as i32;
        let mut rh = Fnv::new();
        rh.w(rr);
        let mut all = Fnv::new();
        all.w(self.leveltime); all.w(gametic_before); all.w(self.gameepisode); all.w(self.gamemap);
        all.w(rh.0 as i32); all.w(p.0 as i32); all.w(m.0 as i32); all.w(s.0 as i32); all.w(l.0 as i32); all.w(t.0 as i32);
        format!("{} E{}M{} {} R={:02x} P={:08x} M={:08x} S={:08x} L={:08x} T={:08x} ALL={:08x}\n",
            gametic_before, self.gameepisode, self.gamemap, self.leveltime, rr, p.0, m.0, s.0, l.0, t.0, all.0)
    }
}

impl Game {
    pub fn state_dump_json(&self) -> String {
        let mut s = String::from("{\n \"mobjs\": [\n");
        let mut first = true;
        for (i, mo) in self.mobjs.iter().enumerate() {
            if mo.removed { continue; }
            if !first { s.push_str(",\n"); }
            first = false;
            s.push_str(&format!("  {{\"idx\":{},\"type\":{},\"x\":{},\"y\":{},\"z\":{},\"angle\":{},\"momx\":{},\"momy\":{},\"momz\":{},\"floorz\":{},\"ceilingz\":{},\"health\":{},\"state\":{},\"tics\":{},\"flags\":{},\"movedir\":{},\"movecount\":{},\"reactiontime\":{},\"threshold\":{},\"lastlook\":{},\"target\":{},\"tracer\":{}}}",
                i, mo.typ, mo.x, mo.y, mo.z, mo.angle, mo.momx, mo.momy, mo.momz, mo.floorz, mo.ceilingz, mo.health, mo.state, mo.tics, mo.flags, mo.movedir, mo.movecount, mo.reactiontime, mo.threshold, mo.lastlook, mo.target as i32, mo.tracer as i32));
        }
        s.push_str("\n ],\n \"prndindex\": ");
        s.push_str(&self.prndindex.to_string());
        s.push_str("\n}\n");
        s
    }
}
