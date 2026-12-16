//! Per-tic state hash and JSON state dump (spec 14).
use crate::game::*;
use std::fmt::Write;

const OFFSET: u32 = 0x811C_9DC5;

/// Receives every hashed field with its name; either hashes or prints it.
trait Sink {
    fn v(&mut self, name: &str, v: i32);
    fn open(&mut self) {}
    fn close(&mut self) {}
}
struct Fnv(u32);
impl Sink for Fnv {
    #[inline]
    fn v(&mut self, _: &str, v: i32) { for b in v.to_le_bytes() { self.0 = (self.0 ^ b as u32).wrapping_mul(0x0100_0193); } }
}
struct Json { out: String, first: bool, inner: bool }
impl Sink for Json {
    fn v(&mut self, name: &str, v: i32) {
        if !self.first { self.out.push(','); }
        self.first = false;
        if self.inner { let _ = write!(self.out, "\"{}\":{}", name, v); } else { let _ = write!(self.out, "{{\"{}\":{}}}", name, v); }
    }
    fn open(&mut self) {
        if !self.first { self.out.push(','); }
        self.out.push('{');
        self.first = true;
        self.inner = true;
    }
    fn close(&mut self) { self.out.push('}'); self.first = false; self.inner = false; }
}
macro_rules! f { ($h:expr, $($n:literal = $v:expr),* $(,)?) => { { $( $h.v($n, $v as i32); )* } } }

impl Game {
    /// Map from mobj id to its position in the thinker list (-1 = removed), plus the ids in order.
    fn mobj_index(&self) -> (Vec<i32>, Vec<usize>) {
        let mut idx = vec![-1; self.mobjs.len()];
        let mut ids = vec![];
        for t in &self.thinkers {
            if let Think::Mobj(m) = *t {
                if self.mobjs[m].removed { continue; }
                idx[m] = ids.len() as i32;
                ids.push(m);
            }
        }
        (idx, ids)
    }
    fn sec_p(&self, h: &mut impl Sink, idx: &dyn Fn(usize) -> i32) {
        for i in 0..4 {
            h.open();
            h.v("ingame", self.playeringame[i] as i32);
            if self.playeringame[i] {
                let p = &self.players[i];
                let m = &self.mobjs[p.mo];
                f!(h, "playerstate" = p.playerstate, "mo" = idx(p.mo), "mo.x" = m.x, "mo.y" = m.y, "mo.z" = m.z, "mo.angle" = m.angle,
                    "mo.momx" = m.momx, "mo.momy" = m.momy, "mo.momz" = m.momz, "viewz" = p.viewz, "viewheight" = p.viewheight,
                    "deltaviewheight" = p.deltaviewheight, "bob" = p.bob, "health" = p.health, "armorpoints" = p.armorpoints,
                    "armortype" = p.armortype, "readyweapon" = p.readyweapon, "pendingweapon" = p.pendingweapon);
                for k in 0..4 { h.v(&format!("ammo{}", k), p.ammo[k]); }
                for k in 0..4 { h.v(&format!("maxammo{}", k), p.maxammo[k]); }
                for k in 0..9 { h.v(&format!("weaponowned{}", k), p.weaponowned[k] as i32); }
                for k in 0..6 { h.v(&format!("cards{}", k), p.cards[k] as i32); }
                for k in 0..6 { h.v(&format!("powers{}", k), p.powers[k]); }
                f!(h, "backpack" = p.backpack, "killcount" = p.killcount, "itemcount" = p.itemcount, "secretcount" = p.secretcount,
                    "damagecount" = p.damagecount, "bonuscount" = p.bonuscount, "extralight" = p.extralight, "fixedcolormap" = p.fixedcolormap,
                    "refire" = p.refire, "attackdown" = p.attackdown, "usedown" = p.usedown, "cheats" = p.cheats, "attacker" = idx(p.attacker));
                for k in 0..2 {
                    let s = &p.psprites[k];
                    h.v(&format!("psp{}.state", k), if s.state == 0 { -1 } else { s.state });
                    h.v(&format!("psp{}.tics", k), s.tics);
                    h.v(&format!("psp{}.sx", k), s.sx);
                    h.v(&format!("psp{}.sy", k), s.sy);
                }
            }
            h.close();
        }
    }
    fn sec_m(&self, h: &mut impl Sink, ids: &[usize], idx: &dyn Fn(usize) -> i32) {
        h.v("count", ids.len() as i32);
        for &i in ids {
            let m = &self.mobjs[i];
            h.open();
            f!(h, "type" = m.ty, "x" = m.x, "y" = m.y, "z" = m.z, "angle" = m.angle, "momx" = m.momx, "momy" = m.momy, "momz" = m.momz,
                "floorz" = m.floorz, "ceilingz" = m.ceilingz, "radius" = m.radius, "height" = m.height, "health" = m.health, "state" = m.state,
                "tics" = m.tics, "sprite" = m.sprite, "frame" = m.frame, "flags" = m.flags, "movedir" = m.movedir, "movecount" = m.movecount,
                "reactiontime" = m.reactiontime, "threshold" = m.threshold, "lastlook" = m.lastlook, "target" = idx(m.target),
                "tracer" = idx(m.tracer), "player" = if m.player == NIL { -1 } else { m.player as i32 });
            h.close();
        }
    }
    fn sec_s(&self, h: &mut impl Sink, idx: &dyn Fn(usize) -> i32) {
        for s in &self.sectors {
            h.open();
            f!(h, "floorheight" = s.floorheight, "ceilingheight" = s.ceilingheight, "lightlevel" = s.lightlevel, "special" = s.special, "tag" = s.tag,
                "floorpic" = s.floorpic, "ceilingpic" = s.ceilingpic, "specialdata" = s.specialdata != NIL, "soundtraversed" = s.soundtraversed,
                "soundtarget" = idx(s.soundtarget));
            h.close();
        }
    }
    fn sec_l(&self, h: &mut impl Sink) {
        for l in &self.lines {
            h.open();
            f!(h, "special" = l.special, "flags" = l.flags & !0x100);
            h.close();
        }
        for s in &self.sides {
            h.open();
            f!(h, "textureoffset" = s.textureoffset, "rowoffset" = s.rowoffset, "toptexture" = s.top, "bottomtexture" = s.bottom, "midtexture" = s.mid);
            h.close();
        }
    }
    fn sec_t(&self, h: &mut impl Sink) {
        for t in &self.thinkers {
            let Think::Spec(i) = *t else { continue };
            let s = &self.specs[i];
            if s.func == Func::Removed { continue; }
            h.open();
            match &s.k {
                SpecKind::Door(d) => f!(h, "kind" = 1, "type" = d.ty, "sector" = d.sector, "topheight" = d.topheight, "speed" = d.speed,
                    "direction" = d.direction, "topwait" = d.topwait, "topcountdown" = d.topcountdown),
                SpecKind::Floor(d) => f!(h, "kind" = 2, "type" = d.ty, "crush" = d.crush, "sector" = d.sector, "direction" = d.direction,
                    "newspecial" = d.newspecial, "texture" = d.texture, "floordestheight" = d.dest, "speed" = d.speed),
                SpecKind::Ceiling(d) => f!(h, "kind" = 3, "type" = d.ty, "sector" = d.sector, "bottomheight" = d.bottom, "topheight" = d.top,
                    "speed" = d.speed, "crush" = d.crush, "direction" = d.direction, "tag" = d.tag, "olddirection" = d.olddirection),
                SpecKind::Plat(d) => f!(h, "kind" = 4, "sector" = d.sector, "speed" = d.speed, "low" = d.low, "high" = d.high, "wait" = d.wait,
                    "count" = d.count, "status" = d.status, "oldstatus" = d.oldstatus, "crush" = d.crush, "tag" = d.tag, "type" = d.ty),
                SpecKind::Flash(d) => f!(h, "kind" = 5, "sector" = d.sector, "count" = d.count, "maxlight" = d.maxlight, "minlight" = d.minlight,
                    "maxtime" = d.t1, "mintime" = d.t2),
                SpecKind::Strobe(d) => f!(h, "kind" = 6, "sector" = d.sector, "count" = d.count, "minlight" = d.minlight, "maxlight" = d.maxlight,
                    "darktime" = d.t1, "brighttime" = d.t2),
                SpecKind::Glow(d) => f!(h, "kind" = 7, "sector" = d.sector, "minlight" = d.minlight, "maxlight" = d.maxlight, "direction" = d.t1),
                SpecKind::Flicker(d) => f!(h, "kind" = 8, "sector" = d.sector, "count" = d.count, "maxlight" = d.maxlight, "minlight" = d.minlight),
            }
            h.close();
        }
        h.v("numspechit", self.numspechit);
    }

    pub fn hash_line(&self) -> String {
        let (index, ids) = self.mobj_index();
        let idx = |p: usize| if p == NIL { -1 } else { index[p] };
        let mut h = [Fnv(OFFSET), Fnv(OFFSET), Fnv(OFFSET), Fnv(OFFSET), Fnv(OFFSET), Fnv(OFFSET)];
        h[0].v("", self.prndindex as i32);
        self.sec_p(&mut h[1], &idx);
        self.sec_m(&mut h[2], &ids, &idx);
        self.sec_s(&mut h[3], &idx);
        self.sec_l(&mut h[4]);
        self.sec_t(&mut h[5]);
        let mut all = Fnv(OFFSET);
        for v in [self.leveltime, self.gametic, self.gameepisode, self.gamemap] { all.v("", v); }
        for s in &h { all.v("", s.0 as i32); }
        format!(
            "{} E{}M{} {} R={:02x} P={:08x} M={:08x} S={:08x} L={:08x} T={:08x} ALL={:08x}\n",
            self.gametic, self.gameepisode, self.gamemap, self.leveltime, self.prndindex, h[1].0, h[2].0, h[3].0, h[4].0, h[5].0, all.0
        )
    }
    pub fn dump_json(&self) -> String {
        let (index, ids) = self.mobj_index();
        let idx = |p: usize| if p == NIL { -1 } else { index[p] };
        let mut out = format!(
            "{{\"gametic\":{},\"leveltime\":{},\"gameepisode\":{},\"gamemap\":{},\"R\":{}",
            self.gametic, self.leveltime, self.gameepisode, self.gamemap, self.prndindex
        );
        for sec in ["P", "M", "S", "L", "T"] {
            let mut j = Json { out: String::new(), first: true, inner: false };
            match sec {
                "P" => self.sec_p(&mut j, &idx),
                "M" => self.sec_m(&mut j, &ids, &idx),
                "S" => self.sec_s(&mut j, &idx),
                "L" => self.sec_l(&mut j),
                _ => self.sec_t(&mut j),
            }
            let _ = write!(out, ",\n\"{}\":[{}]", sec, j.out);
        }
        out.push_str("}\n");
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fnv() {
        let mut h = Fnv(OFFSET);
        h.v("", 0x64636261); // "abcd"
        assert_eq!(h.0, 0xce3479bd);
    }
}

#[cfg(feature = "base-game")]
impl Game {
    /// One-line play summary for the base-game check.
    pub fn trace(&self) -> String {
        let mut s = format!("{} gs{} E{}M{} lt{} k{}/{}", self.gametic, self.gamestate, self.gameepisode, self.gamemap, self.leveltime,
            self.players.iter().map(|p| p.killcount).sum::<i32>(), self.totalkills);
        for i in 0..4 {
            if self.playeringame[i] {
                let p = &self.players[i];
                let m = &self.mobjs[p.mo];
                s += &format!(" | hp{} ar{} w{} am{:?} k{} i{} s{} @{},{}", p.health, p.armorpoints, p.readyweapon, p.ammo, p.killcount, p.itemcount, p.secretcount, m.x >> 16, m.y >> 16);
            }
        }
        s
    }
}
