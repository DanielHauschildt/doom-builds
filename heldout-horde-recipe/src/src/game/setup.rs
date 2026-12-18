//! Program start (game file, version, patch, textures) and level loading (chapter 03).
use super::fixed::*;
use super::info::*;
use super::level::*;
use super::wad::*;
use super::*;

impl Game {
    /// Builds the game from the command line. Errors are fatal.
    pub fn new(opts: Options, iwad_path: &str) -> Result<Game, String> {
        let mut wad = Wad::default();
        wad.add_file(iwad_path)?;
        let fname = std::path::Path::new(iwad_path).file_name().map(|f| f.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
        // 16.2.1 game by file name
        let mut kind = match fname.as_str() {
            "doom2.wad" | "doom2f.wad" | "freedoom2.wad" | "freedm.wad" => Some(GameKind::Doom2),
            "plutonia.wad" => Some(GameKind::Plutonia),
            "tnt.wad" => Some(GameKind::Tnt),
            "doom.wad" | "doom1.wad" | "freedoom1.wad" => Some(GameKind::Doom),
            "chex.wad" => Some(GameKind::Chex),
            "hacx.wad" => Some(GameKind::Hacx),
            _ => None,
        };
        if kind.is_none() {
            for l in &wad.lumps {
                let n = name_str(&l.name);
                if n == "MAP01" {
                    kind = Some(GameKind::Doom2);
                    break;
                }
                if n == "E1M1" {
                    kind = Some(GameKind::Doom);
                    break;
                }
            }
        }
        let mut kind = kind.ok_or_else(|| "Unknown or invalid IWAD file.".to_string())?;
        let has_notfirst = |w: &Wad, n: &str| w.find(n).map(|i| i > 0).unwrap_or(false);
        let mut edition = match kind {
            GameKind::Doom | GameKind::Chex => {
                if has_notfirst(&wad, "E4M1") {
                    Edition::Retail
                } else if has_notfirst(&wad, "E3M1") {
                    Edition::Registered
                } else {
                    Edition::Shareware
                }
            }
            _ => Edition::Commercial,
        };
        if edition == Edition::Commercial {
            if let Some(p) = opts.value("-pack") {
                kind = match p.to_ascii_lowercase().as_str() {
                    "doom2" => GameKind::Doom2,
                    "tnt" => GameKind::Tnt,
                    "plutonia" => GameKind::Plutonia,
                    _ => return Err(format!("Invalid parameter '{}' for -pack", p)),
                };
            }
        }
        let version = if let Some(v) = opts.value("-gameversion") {
            match v.as_str() {
                "1.2" => Version::V12,
                "1.5" => Version::V15,
                "1.666" => Version::V1666,
                "1.7" => Version::V17,
                "1.8" => Version::V18,
                "1.9" => Version::V19,
                "hacx" => Version::Hacx,
                "ultimate" => Version::Ultimate,
                "final" => Version::Final,
                "final2" => Version::Final2,
                "chex" => Version::Chex,
                _ => return Err(format!("Unknown game version '{}'", v)),
            }
        } else {
            match (kind, edition) {
                (GameKind::Chex, _) => Version::Chex,
                (GameKind::Hacx, _) => Version::Hacx,
                (GameKind::Doom, Edition::Retail) => Version::Ultimate,
                (GameKind::Tnt, _) | (GameKind::Plutonia, _) => Version::Final,
                _ => {
                    let mut v = Version::V19;
                    for d in ["DEMO1", "DEMO2", "DEMO3"] {
                        if let Some(i) = wad.find(d) {
                            if i == 0 {
                                continue;
                            }
                            let b = wad.lump(i).first().copied().unwrap_or(255);
                            let r = match b {
                                0..=4 => Some(Version::V12),
                                106 => Some(Version::V1666),
                                107 => Some(Version::V17),
                                108 => Some(Version::V18),
                                109 => Some(Version::V19),
                                _ => None,
                            };
                            if let Some(r) = r {
                                v = r;
                                break;
                            }
                        }
                    }
                    v
                }
            }
        };
        if version < Version::Ultimate && edition == Edition::Retail {
            edition = Edition::Registered;
        }
        if version < Version::Final && matches!(kind, GameKind::Tnt | GameKind::Plutonia) {
            kind = GameKind::Doom2;
        }
        let mut info = Info::load();
        if !opts.has("-nodeh") {
            if wad.find("FREEDOOM").is_some() || kind == GameKind::Hacx {
                if let Some(d) = wad.get("DEHACKED") {
                    let d = d.to_vec();
                    info.apply_dehacked(&d, opts.has("-nocheats"));
                }
            }
        }
        // added files
        let mut i = 0;
        while i < opts.args.len() {
            if opts.args[i].eq_ignore_ascii_case("-file") {
                let mut j = i + 1;
                while j < opts.args.len() && !opts.args[j].starts_with('-') {
                    let f = opts.args[j].trim_start_matches('~').to_string();
                    if edition == Edition::Shareware && wad.find("FREEDOOM").is_none() {
                        return Err("You cannot -file with the shareware version. Register!".into());
                    }
                    if let Err(e) = wad.add_file(&f) {
                        eprintln!("{}", e);
                    }
                    j += 1;
                }
                break;
            }
            i += 1;
        }
        let mut g = Game {
            info,
            wad,
            opts,
            edition,
            version,
            kind,
            rng: Rng::default(),
            players: Default::default(),
            playeringame: [true, false, false, false],
            consoleplayer: 0,
            displayplayer: 0,
            gameskill: 0,
            gameepisode: 0,
            gamemap: 0,
            prevskill: 0,
            gamestate: GameState::DemoScreen,
            gameaction: GameAction::Nothing,
            deathmatch: 0,
            netgame: false,
            respawnparm: false,
            fastparm: false,
            nomonsters: false,
            respawnmonsters: false,
            paused: false,
            usergame: false,
            timingdemo: false,
            nodrawers: false,
            singledemo: false,
            viewactive: true,
            lvl: Level::default(),
            leveltime: 0,
            gametic: 0,
            totalkills: 0,
            totalitems: 0,
            totalsecret: 0,
            wminfo: WbStart::default(),
            tm: Tm::default(),
            validcount: 1,
            textures: Vec::new(),
            firstflat: 0,
            numflats: 0,
            texturetranslation: Vec::new(),
            flattranslation: Vec::new(),
            anims: Vec::new(),
            switchlist: Vec::new(),
            skyflatnum: 0,
            skytexture: 0,
            levelstarts: [MapThing::default(); 4],
            levelstart_seen: [false; 4],
            levelstarttic: 0,
            secretexit: false,
            d_skill: 2,
            d_episode: 1,
            d_map: 1,
            next_map_unchanged: 1,
            brain_flip: false,
            savegameslot: 0,
            savedescription: String::new(),
            sendpause: false,
            sendsave: false,
            demo: Default::default(),
            horde: Default::default(),
            ui: Default::default(),
            snd: Default::default(),
            consistancy: [[0; 128]; 4],
            timelimit: 0,
            turbo_scale: 100,
            ticdup: 1,
            exit_code: None,
            quit_message: None,
            cheat_state: Default::default(),
            wipe_pending: false,
            demosequence: -1,
            pagetic: 0,
            pagename: String::new(),
            advancedemo: false,
            savegame_dir: ".".into(),
            loadgame_slot: -1,
            fatal: None,
            netcmds: Default::default(),
            screenshot_pending: false,
            devparm: false,
        };
        g.init_textures()?;
        g.init_flats()?;
        g.init_anims()?;
        g.init_switches()?;
        Ok(g)
    }

    fn init_textures(&mut self) -> Result<(), String> {
        let pnames = self.wad.get("PNAMES").ok_or("no PNAMES")?.to_vec();
        let _np = i32le(&pnames, 0);
        let mut defs = Vec::new();
        for tl in ["TEXTURE1", "TEXTURE2"] {
            let Some(d) = self.wad.get(tl) else { continue };
            let d = d.to_vec();
            let n = i32le(&d, 0) as usize;
            for i in 0..n {
                let off = i32le(&d, 4 + i * 4) as usize;
                if off > d.len() {
                    return Err(format!("R_InitTextures: bad texture directory in {}", tl));
                }
                let name = norm8(&d[off..off + 8]);
                let width = i16le(&d, off + 12) as i32;
                let height = i16le(&d, off + 14) as i32;
                let pc = i16le(&d, off + 20) as i32;
                let mut patches = Vec::new();
                for p in 0..pc.max(0) as usize {
                    let po = off + 22 + p * 10;
                    patches.push((i16le(&d, po) as i32, i16le(&d, po + 2) as i32, i16le(&d, po + 4) as i32));
                }
                defs.push(TextureDef { name, width, height, patches });
            }
        }
        self.textures = defs;
        self.texturetranslation = (0..self.textures.len() as i32 + 1).collect();
        // sky
        Ok(())
    }

    /// Lump number of patch `i` in PNAMES
    pub fn pname_lump(&self, i: i32) -> Option<usize> {
        let p = self.wad.get("PNAMES")?;
        let n = i32le(p, 0);
        if i < 0 || i >= n {
            return None;
        }
        let o = 4 + i as usize * 8;
        self.wad.find8(&p[o..o + 8])
    }

    fn init_flats(&mut self) -> Result<(), String> {
        let s = self.wad.find("F_START").ok_or("no F_START")?;
        let e = self.wad.find("F_END").ok_or("no F_END")?;
        self.firstflat = s as i32 + 1;
        self.numflats = e as i32 - 1 - self.firstflat + 1;
        self.flattranslation = (0..self.numflats + 1).collect();
        self.skyflatnum = self.flat_num(b"F_SKY1");
        Ok(())
    }

    fn init_anims(&mut self) -> Result<(), String> {
        let defs = self.info.anims.clone();
        for a in defs {
            if a.is_texture {
                let Some(first) = self.texture_num_check(a.first.as_bytes()) else { continue };
                let last = self.texture_num_check(a.last.as_bytes()).ok_or_else(|| format!("missing texture {}", a.last))?;
                let n = last - first + 1;
                if n < 2 {
                    return Err(format!("P_InitPicAnims: bad cycle from {} to {}", a.first, a.last));
                }
                self.anims.push((true, first, n));
            } else {
                if self.wad.find(&a.first).is_none() {
                    continue;
                }
                let first = self.flat_num(a.first.as_bytes());
                let last = self.flat_num_check(a.last.as_bytes()).ok_or_else(|| format!("missing flat {}", a.last))?;
                let n = last - first + 1;
                if n < 2 {
                    return Err(format!("P_InitPicAnims: bad cycle from {} to {}", a.first, a.last));
                }
                self.anims.push((false, first, n));
            }
        }
        Ok(())
    }

    fn init_switches(&mut self) -> Result<(), String> {
        let episode = match self.edition {
            Edition::Shareware => 1,
            Edition::Registered | Edition::Retail => 2,
            Edition::Commercial => 3,
        };
        let sw = self.info.switches.clone();
        for (off, on, game) in sw {
            if game <= episode {
                let a = self.texture_num_check(off.as_bytes()).ok_or_else(|| format!("R_TextureNumForName: {} not found", off))?;
                let b = self.texture_num_check(on.as_bytes()).ok_or_else(|| format!("R_TextureNumForName: {} not found", on))?;
                self.switchlist.push(a);
                self.switchlist.push(b);
            }
        }
        Ok(())
    }

    pub fn map_name(&self, episode: i32, map: i32) -> String {
        if self.edition == Edition::Commercial {
            format!("MAP{:02}", map)
        } else {
            format!("E{}M{}", episode, map)
        }
    }

    /// Chapter 03 §3: level start (called from G_DoLoadLevel).
    pub fn p_setup_level(&mut self) {
        // 1
        self.totalkills = 0;
        self.totalitems = 0;
        self.totalsecret = 0;
        self.wminfo.maxfrags = 0;
        self.wminfo.partime = 180;
        for p in self.players.iter_mut() {
            p.killcount = 0;
            p.secretcount = 0;
            p.itemcount = 0;
        }
        // 2
        self.players[self.consoleplayer].viewz = 1;
        // 3
        self.s_start_level();
        // 4
        self.lvl = Level::default();
        self.horde = Default::default();
        // 5
        let name = self.map_name(self.gameepisode, self.gamemap);
        let Some(lumpnum) = self.wad.find(&name) else { self.fatal(&format!("W_GetNumForName: {} not found!", name)) };
        self.leveltime = 0;
        // 6
        self.load_map(lumpnum);
        // 7
        self.spawn_map_things();
        // 8
        if self.deathmatch != 0 {
            for i in 0..4 {
                if self.playeringame[i] {
                    self.players[i].mo = None;
                    self.g_deathmatch_spawn_player(i);
                }
            }
        }
        // 9
        self.lvl.itemrespawnque.clear();
        // 10
        self.p_spawn_specials();
    }

    fn load_map(&mut self, lumpnum: usize) {
        let get = |k: usize| self.wad.lump(lumpnum + k).to_vec();
        let things = get(1);
        let linedefs = get(2);
        let sidedefs = get(3);
        let vertexes = get(4);
        let segs = get(5);
        let ssectors = get(6);
        let nodes = get(7);
        let sectors = get(8);
        let reject = get(9);
        let blockmap = get(10);
        let l = &mut self.lvl;
        // blockmap
        let bm: Vec<i16> = (0..blockmap.len() / 2).map(|i| i16le(&blockmap, i * 2)).collect();
        l.bmaporgx = (bm[0] as i32) << FRACBITS;
        l.bmaporgy = (bm[1] as i32) << FRACBITS;
        l.bmapwidth = bm[2] as i32;
        l.bmapheight = bm[3] as i32;
        l.blocklinks = vec![None; (l.bmapwidth.max(0) * l.bmapheight.max(0)) as usize];
        l.blockmap = bm;
        // vertexes
        for i in 0..vertexes.len() / 4 {
            l.vertexes.push(Vertex { x: (i16le(&vertexes, i * 4) as i32) << 16, y: (i16le(&vertexes, i * 4 + 2) as i32) << 16 });
        }
        // sectors
        let mut secs = Vec::new();
        for i in 0..sectors.len() / 26 {
            let o = i * 26;
            secs.push(Sector {
                floorheight: (i16le(&sectors, o) as i32) << 16,
                ceilingheight: (i16le(&sectors, o + 2) as i32) << 16,
                floorpic: 0,
                ceilingpic: 0,
                lightlevel: i16le(&sectors, o + 20) as i32,
                special: i16le(&sectors, o + 22) as i32,
                tag: i16le(&sectors, o + 24) as i32,
                ..Default::default()
            });
        }
        for i in 0..secs.len() {
            let o = i * 26;
            secs[i].floorpic = self.flat_num(&sectors[o + 4..o + 12]);
            secs[i].ceilingpic = self.flat_num(&sectors[o + 12..o + 20]);
        }
        let l = &mut self.lvl;
        l.sectors = secs;
        // sides
        let mut sides = Vec::new();
        for i in 0..sidedefs.len() / 30 {
            let o = i * 30;
            sides.push(Side {
                textureoffset: (i16le(&sidedefs, o) as i32) << 16,
                rowoffset: (i16le(&sidedefs, o + 2) as i32) << 16,
                toptexture: 0,
                bottomtexture: 0,
                midtexture: 0,
                sector: i16le(&sidedefs, o + 28) as u16 as usize,
            });
        }
        for i in 0..sides.len() {
            let o = i * 30;
            sides[i].toptexture = self.texture_num(&sidedefs[o + 4..o + 12]);
            sides[i].bottomtexture = self.texture_num(&sidedefs[o + 12..o + 20]);
            sides[i].midtexture = self.texture_num(&sidedefs[o + 20..o + 28]);
        }
        let l = &mut self.lvl;
        l.sides = sides;
        // lines
        for i in 0..linedefs.len() / 14 {
            let o = i * 14;
            let v1 = i16le(&linedefs, o) as u16 as usize;
            let v2 = i16le(&linedefs, o + 2) as u16 as usize;
            let a = l.vertexes[v1];
            let b = l.vertexes[v2];
            let dx = b.x.wrapping_sub(a.x);
            let dy = b.y.wrapping_sub(a.y);
            let slopetype = if dx == 0 {
                Slope::Vertical
            } else if dy == 0 {
                Slope::Horizontal
            } else if fdiv(dy, dx) > 0 {
                Slope::Positive
            } else {
                Slope::Negative
            };
            let s0 = i16le(&linedefs, o + 10) as i32;
            let s1 = i16le(&linedefs, o + 12) as i32;
            if s0 < 0 || s0 as usize >= l.sides.len() {
                panic!("FATAL: line {} without front sector", i);
            }
            let frontsector = l.sides[s0 as usize].sector;
            let backsector = if s1 >= 0 && (s1 as usize) < l.sides.len() { Some(l.sides[s1 as usize].sector) } else { None };
            l.lines.push(Line {
                v1,
                v2,
                dx,
                dy,
                flags: i16le(&linedefs, o + 4) as i32,
                special: i16le(&linedefs, o + 6) as i32,
                tag: i16le(&linedefs, o + 8) as i32,
                sidenum: [s0, s1],
                bbox: [a.y.max(b.y), a.y.min(b.y), a.x.min(b.x), a.x.max(b.x)],
                slopetype,
                frontsector,
                backsector,
                validcount: 0,
            });
        }
        // subsectors
        for i in 0..ssectors.len() / 4 {
            l.subsectors.push(Subsector {
                numlines: i16le(&ssectors, i * 4) as u16 as usize,
                firstline: i16le(&ssectors, i * 4 + 2) as u16 as usize,
                sector: 0,
            });
        }
        // nodes
        for i in 0..nodes.len() / 28 {
            let o = i * 28;
            let mut n = Node {
                x: (i16le(&nodes, o) as i32) << 16,
                y: (i16le(&nodes, o + 2) as i32) << 16,
                dx: (i16le(&nodes, o + 4) as i32) << 16,
                dy: (i16le(&nodes, o + 6) as i32) << 16,
                ..Default::default()
            };
            for j in 0..2 {
                for k in 0..4 {
                    n.bbox[j][k] = (i16le(&nodes, o + 8 + j * 8 + k * 2) as i32) << 16;
                }
                n.children[j] = u16le(&nodes, o + 24 + j * 2);
            }
            l.nodes.push(n);
        }
        // segs
        for i in 0..segs.len() / 12 {
            let o = i * 12;
            let linedef = i16le(&segs, o + 6) as u16 as usize;
            let side = i16le(&segs, o + 8) as usize & 1;
            let ld = &l.lines[linedef];
            let sn = ld.sidenum[side];
            if sn < 0 {
                panic!("FATAL: seg {} uses a missing side", i);
            }
            let frontsector = l.sides[sn as usize].sector;
            let backsector = if ld.flags & ML_TWOSIDED != 0 {
                let other = ld.sidenum[side ^ 1];
                if other < 0 {
                    Some(FAKE_SECTOR)
                } else {
                    Some(l.sides[other as usize].sector)
                }
            } else {
                None
            };
            l.segs.push(Seg {
                v1: i16le(&segs, o) as u16 as usize,
                v2: i16le(&segs, o + 2) as u16 as usize,
                angle: ((i16le(&segs, o + 4) as u16 as u32) << 16),
                linedef,
                side,
                offset: (i16le(&segs, o + 10) as i32) << 16,
                sidedef: sn as usize,
                frontsector,
                backsector,
            });
        }
        l.fake_sector = Sector { floorheight: 1675863, ceilingheight: 7341812, ..Default::default() };
        // group lines
        for i in 0..l.subsectors.len() {
            let fl = l.subsectors[i].firstline;
            l.subsectors[i].sector = l.sides[l.segs[fl].sidedef].sector;
        }
        let nsec = l.sectors.len();
        let mut lists: Vec<Vec<usize>> = vec![Vec::new(); nsec];
        for (li, line) in l.lines.iter().enumerate() {
            lists[line.frontsector].push(li);
            if let Some(b) = line.backsector {
                if b != line.frontsector {
                    lists[b].push(li);
                }
            }
        }
        let mut total = 0usize;
        for s in 0..nsec {
            l.sectors[s].lines_start = l.sector_lines.len();
            l.sectors[s].linecount = lists[s].len();
            total += lists[s].len();
            let mut bbox = [i32::MIN, i32::MAX, i32::MAX, i32::MIN];
            for &li in &lists[s] {
                for v in [l.lines[li].v1, l.lines[li].v2] {
                    let (x, y) = (l.vertexes[v].x, l.vertexes[v].y);
                    if x < bbox[BOXLEFT] {
                        bbox[BOXLEFT] = x;
                    } else if x > bbox[BOXRIGHT] {
                        bbox[BOXRIGHT] = x;
                    }
                    if y < bbox[BOXBOTTOM] {
                        bbox[BOXBOTTOM] = y;
                    } else if y > bbox[BOXTOP] {
                        bbox[BOXTOP] = y;
                    }
                }
            }
            l.sector_lines.extend_from_slice(&lists[s]);
            let sec = &mut l.sectors[s];
            if lists[s].is_empty() {
                sec.soundorg_x = 0;
                sec.soundorg_y = 0;
            } else {
                sec.soundorg_x = bbox[BOXRIGHT].wrapping_add(bbox[BOXLEFT]) / 2;
                sec.soundorg_y = bbox[BOXTOP].wrapping_add(bbox[BOXBOTTOM]) / 2;
            }
            let maxr = 32 * FRACUNIT;
            let mut b = (bbox[BOXTOP].wrapping_sub(l.bmaporgy).wrapping_add(maxr)) >> 23;
            b = if b >= l.bmapheight { l.bmapheight - 1 } else { b };
            sec.blockbox[BOXTOP] = b;
            b = (bbox[BOXBOTTOM].wrapping_sub(l.bmaporgy).wrapping_sub(maxr)) >> 23;
            b = if b < 0 { 0 } else { b };
            sec.blockbox[BOXBOTTOM] = b;
            b = (bbox[BOXRIGHT].wrapping_sub(l.bmaporgx).wrapping_add(maxr)) >> 23;
            b = if b >= l.bmapwidth { l.bmapwidth - 1 } else { b };
            sec.blockbox[BOXRIGHT] = b;
            b = (bbox[BOXLEFT].wrapping_sub(l.bmaporgx).wrapping_sub(maxr)) >> 23;
            b = if b < 0 { 0 } else { b };
            sec.blockbox[BOXLEFT] = b;
        }
        // reject
        let need = (nsec * nsec + 7) / 8;
        let mut rej = reject;
        if rej.len() < need {
            let mut pad = Vec::new();
            pad.extend_from_slice(&((4 * total as i32 + 24) as u32).to_le_bytes());
            pad.extend_from_slice(&[0, 0, 0, 0]);
            pad.extend_from_slice(&[50, 0, 0, 0]);
            pad.extend_from_slice(&[0x11, 0x4A, 0x1D, 0]);
            let mut k = 0;
            while rej.len() < need {
                rej.push(if k < 16 { pad[k] } else { 0 });
                k += 1;
            }
        }
        l.reject = rej;
        // things
        for i in 0..things.len() / 10 {
            let o = i * 10;
            l.things.push(MapThing {
                x: i16le(&things, o),
                y: i16le(&things, o + 2),
                angle: i16le(&things, o + 4),
                type_: i16le(&things, o + 6),
                options: i16le(&things, o + 8),
            });
        }
        l.sky_flatnum = self.skyflatnum;
    }

    /// Chapter 04 §5
    fn spawn_map_things(&mut self) {
        self.lvl.deathmatchstarts.clear();
        self.lvl.bodyque.clear();
        self.lvl.bodyqueslot = 0;
        let things = self.lvl.things.clone();
        for mt in things {
            if self.edition != Edition::Commercial && matches!(mt.type_, 64..=69 | 71 | 84 | 88 | 89) {
                break;
            }
            self.p_spawn_map_thing(mt);
        }
        if self.deathmatch == 0 {
            for i in 0..4 {
                if self.playeringame[i] && !self.level_has_start(i) {
                    // a player in the game without a start is a fatal error
                    self.fatal(&format!("P_SpawnMapThing: player {} start missing", i + 1));
                }
            }
        }
    }

    fn level_has_start(&self, i: usize) -> bool {
        self.lvl.things.iter().any(|t| t.type_ as i32 == i as i32 + 1)
    }
}
