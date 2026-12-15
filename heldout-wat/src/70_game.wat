;; ===================================================================
;; Game flow: version detection, new game, level changes, G_Ticker, demos (d_main, g_game)
;; ===================================================================
(global $gamemode (mut i32) (i32.const @indetermined)) (global $gamemission (mut i32) (i32.const -1)) (global $gameversion (mut i32) (i32.const @exe_doom_1_9))
(global $gamestate (mut i32) (i32.const -1)) (global $gameaction (mut i32) (i32.const 0)) (global $wipegamestate (mut i32) (i32.const @GS_DEMOSCREEN))
(global $gameskill (mut i32) (i32.const 0)) (global $gameepisode (mut i32) (i32.const 0)) (global $gamemap (mut i32) (i32.const 0))
(global $gametic (mut i32) (i32.const 0)) (global $levelstarttic (mut i32) (i32.const 0))
(global $netgame (mut i32) (i32.const 0)) (global $netdemo (mut i32) (i32.const 0)) (global $usergame (mut i32) (i32.const 0)) (global $viewactive (mut i32) (i32.const 0))
(global $deathmatch (export "opt_deathmatch") (mut i32) (i32.const 0)) (global $nomonsters (export "opt_nomonsters") (mut i32) (i32.const 0))
(global $fastparm (export "opt_fast") (mut i32) (i32.const 0)) (global $respawnparm (export "opt_respawn") (mut i32) (i32.const 0))
(global $optversion (export "opt_gameversion") (mut i32) (i32.const -1)) (global $optnodeh (export "opt_nodeh") (mut i32) (i32.const 0))
(global $nodraw (export "opt_nodraw") (mut i32) (i32.const 0))
(global $consoleplayer (mut i32) (i32.const 0)) (global $displayplayer (mut i32) (i32.const 0))
(global $demoplayback (mut i32) (i32.const 0)) (global $singledemo (mut i32) (i32.const 0)) (global $demoname (mut i64) (i64.const 0))
(global $demop (mut i32) (i32.const 0)) (global $demoend (mut i32) (i32.const 0)) (global $quit (mut i32) (i32.const 0))
(global $secretexit (mut i32) (i32.const 0)) (global $advancedemo (mut i32) (i32.const 0)) (global $demosequence (mut i32) (i32.const -1))
(global $pagetic (mut i32) (i32.const 0)) (global $pagename (mut i64) (i64.const 0))
(global $dskill (mut i32) (i32.const 0)) (global $depisode (mut i32) (i32.const 0)) (global $dmap (mut i32) (i32.const 0))
;; wbstartstruct
(global $wbepsd (mut i32) (i32.const 0)) (global $wbdidsecret (mut i32) (i32.const 0)) (global $wblast (mut i32) (i32.const 0)) (global $wbnext (mut i32) (i32.const 0))
(global $wbmaxkills (mut i32) (i32.const 0)) (global $wbmaxitems (mut i32) (i32.const 0)) (global $wbmaxsecret (mut i32) (i32.const 0)) (global $wbpartime (mut i32) (i32.const 0))

;; default par times in seconds: pars[episode-1][map], cpars[map-1]
(data (i32.const @pars) "\00\00\00\00\1e\00\00\00\4b\00\00\00\78\00\00\00\5a\00\00\00\a5\00\00\00\b4\00\00\00\b4\00\00\00\1e\00\00\00\a5\00\00\00"
 "\00\00\00\00\5a\00\00\00\5a\00\00\00\5a\00\00\00\78\00\00\00\5a\00\00\00\68\01\00\00\f0\00\00\00\1e\00\00\00\aa\00\00\00"
 "\00\00\00\00\5a\00\00\00\2d\00\00\00\5a\00\00\00\96\00\00\00\5a\00\00\00\5a\00\00\00\a5\00\00\00\1e\00\00\00\87\00\00\00")
(data (i32.const @cpars) "\1e\00\00\00\5a\00\00\00\78\00\00\00\78\00\00\00\5a\00\00\00\96\00\00\00\78\00\00\00\78\00\00\00\0e\01\00\00\5a\00\00\00"
 "\d2\00\00\00\96\00\00\00\96\00\00\00\96\00\00\00\d2\00\00\00\96\00\00\00\a4\01\00\00\96\00\00\00\d2\00\00\00\96\00\00\00"
 "\f0\00\00\00\96\00\00\00\b4\00\00\00\96\00\00\00\96\00\00\00\2c\01\00\00\4a\01\00\00\a4\01\00\00\2c\01\00\00\b4\00\00\00\78\00\00\00\1e\00\00\00")

(func $ingame (param $i i32) (result i32) (i32.load offset=@playeringame (i32.shl (local.get $i) (i32.const 2))))
(func $str (param $i i32) (result i32) (i32.load offset=4 (i32.add (i32.const @strtab) (i32.shl (local.get $i) (i32.const 3)))))

;; ------------------------------------------------- version detection (ch16)
(func $isname (param $p i32) (param $a i64) (param $b i64) (result i32)
  (if (i64.ne (call $name8 (local.get $p) (i32.const 1)) (local.get $a)) (then (return (i32.const 0))))
  (i64.eq (call $name8 (i32.add (local.get $p) (i32.const 8)) (i32.const 1)) (local.get $b)))
;; missions: 0 doom, 1 doom2, 2 tnt, 3 plutonia, 4 chex, 5 hacx
(func $D_IdentifyVersion (param $name i32) (local $m i32) (local $i i32) (local $v i32)
  (local.set $m (i32.const -1))
  (if (i32.or (i32.or (call $isname (local.get $name) (i64.const @'DOOM2.WA') (i64.const @'D')) (call $isname (local.get $name) (i64.const @'DOOM2F.W') (i64.const @'AD')))
      (i32.or (call $isname (local.get $name) (i64.const @'FREEDOOM') (i64.const @'2.WAD')) (call $isname (local.get $name) (i64.const @'FREEDM.W') (i64.const @'AD')))) (then (local.set $m (i32.const 1))))
  (if (i32.or (i32.or (call $isname (local.get $name) (i64.const @'DOOM.WAD') (i64.const 0)) (call $isname (local.get $name) (i64.const @'DOOM1.WA') (i64.const @'D')))
      (call $isname (local.get $name) (i64.const @'FREEDOOM') (i64.const @'1.WAD'))) (then (local.set $m (i32.const 0))))
  (if (call $isname (local.get $name) (i64.const @'TNT.WAD') (i64.const 0)) (then (local.set $m (i32.const 2))))
  (if (call $isname (local.get $name) (i64.const @'PLUTONIA') (i64.const @'.WAD')) (then (local.set $m (i32.const 3))))
  (if (call $isname (local.get $name) (i64.const @'CHEX.WAD') (i64.const 0)) (then (local.set $m (i32.const 4))))
  (if (call $isname (local.get $name) (i64.const @'HACX.WAD') (i64.const 0)) (then (local.set $m (i32.const 5))))
  (if (i32.lt_s (local.get $m) (i32.const 0)) (then
    (block $e (loop $l (br_if $e (i32.ge_s (local.get $i) (global.get $numlumps)))
      (if (i64.eq (call $W_Name (local.get $i)) (i64.const @'MAP01')) (then (local.set $m (i32.const 1)) (br $e)))
      (if (i64.eq (call $W_Name (local.get $i)) (i64.const @'E1M1')) (then (local.set $m (i32.const 0)) (br $e)))
      (local.set $i (i32.add (local.get $i) (i32.const 1))) (br $l)))))
  (if (i32.lt_s (local.get $m) (i32.const 0)) (then (call $I_Error (i64.const @'BADIWAD') (i32.const 0))))
  (global.set $gamemode (i32.const @commercial))
  (if (i32.or (i32.eqz (local.get $m)) (i32.eq (local.get $m) (i32.const 4))) (then
    (global.set $gamemode (i32.const @shareware))
    (if (i32.gt_s (call $W_CheckNum (i64.const @'E3M1')) (i32.const 0)) (then (global.set $gamemode (i32.const @registered))))
    (if (i32.gt_s (call $W_CheckNum (i64.const @'E4M1')) (i32.const 0)) (then (global.set $gamemode (i32.const @retail))))))
  (global.set $gamemission (local.get $m))
  (block $set
    (if (i32.ge_s (global.get $optversion) (i32.const 0)) (then (global.set $gameversion (global.get $optversion)) (br $set)))
    (if (i32.eq (local.get $m) (i32.const 4)) (then (global.set $gameversion (i32.const @exe_chex)) (br $set)))
    (if (i32.eq (local.get $m) (i32.const 5)) (then (global.set $gameversion (i32.const @exe_hacx)) (br $set)))
    (if (i32.eq (global.get $gamemode) (i32.const @retail)) (then (global.set $gameversion (i32.const @exe_ultimate)) (br $set)))
    (if (i32.ge_s (local.get $m) (i32.const 2)) (then (global.set $gameversion (i32.const @exe_final)) (br $set)))
    (global.set $gameversion (i32.const @exe_doom_1_9))
    (local.set $i (i32.const 1))
    (loop $l
      (local.set $v (call $W_CheckNum (i64.add (i64.const @'DEMO0') (i64.shl (i64.extend_i32_u (local.get $i)) (i64.const 32)))))
      (if (i32.gt_s (local.get $v) (i32.const 0)) (then
        (local.set $v (i32.load8_u (call $W_Lump (local.get $v))))
        (if (i32.le_u (local.get $v) (i32.const 4)) (then (global.set $gameversion (i32.const @exe_doom_1_2)) (br $set)))
        (if (i32.lt_u (i32.sub (local.get $v) (i32.const 106)) (i32.const 4)) (then
          (global.set $gameversion (i32.add (i32.const @exe_doom_1_666) (i32.sub (local.get $v) (i32.const 106)))) (br $set)))))
      (br_if $l (i32.le_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (i32.const 3)))))
  (if (i32.and (i32.eqz (global.get $gameversion)) (i32.eq (global.get $deathmatch) (i32.const 2))) (then (global.set $deathmatch (i32.const 1))))
  (if (i32.and (i32.lt_s (global.get $gameversion) (i32.const @exe_ultimate)) (i32.eq (global.get $gamemode) (i32.const @retail))) (then (global.set $gamemode (i32.const @registered))))
  (if (i32.and (i32.lt_s (global.get $gameversion) (i32.const @exe_final)) (i32.lt_u (i32.sub (local.get $m) (i32.const 2)) (i32.const 2))) (then (global.set $gamemission (i32.const 1)))))

(func $G_VanillaVersionCode (result i32)
  (if (i32.lt_u (i32.sub (global.get $gameversion) (i32.const @exe_doom_1_666)) (i32.const 3)) (then (return (i32.add (i32.const 106) (i32.sub (global.get $gameversion) (i32.const @exe_doom_1_666))))))
  (i32.const 109))

;; start-up after the host has added all files; $name = NUL-terminated base name of the IWAD
(func (export "init") (param $name i32)
  (call $D_IdentifyVersion (local.get $name))
  (if (i32.eqz (global.get $optnodeh)) (then (call $D_LoadDeh)))
  (call $R_Init) (call $P_InitSwitchList) (call $P_InitPicAnims)
  (call $S_Init) (call $HU_Init) (call $ST_Init) (call $M_Init)
  (call $setingame (i32.const 0) (i32.const 1))
  (global.set $levelmark (global.get $brk)))
(func $setingame (param $i i32) (param $v i32) (i32.store offset=@playeringame (i32.shl (local.get $i) (i32.const 2)) (local.get $v)))

;; ------------------------------------------------- new game / level load
(func $skytex (param $c i32) (result i32) (call $R_TextureNum (i64.add (i64.const @'SKY0') (i64.shl (i64.extend_i32_u (local.get $c)) (i64.const 24)))))
(func $fastmonsters (param $fast i32) (local $i i32) (local $s i32)
  (local.set $i (i32.const @S_SARG_RUN1))
  (loop $l
    (local.set $s (call $state (local.get $i)))
    (i32.store offset=@st.tics (local.get $s) (if (result i32) (local.get $fast) (then (i32.shr_s (i32.load offset=@st.tics (local.get $s)) (i32.const 1))) (else (i32.shl (i32.load offset=@st.tics (local.get $s)) (i32.const 1)))))
    (br_if $l (i32.le_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (i32.const @S_SARG_PAIN2))))
  (i32.store (i32.const @bruisershotspeed) (select (i32.const 0x140000) (i32.const 0xF0000) (local.get $fast)))
  (i32.store (i32.const @headshotspeed) (select (i32.const 0x140000) (i32.const 0xA0000) (local.get $fast)))
  (i32.store (i32.const @troopshotspeed) (select (i32.const 0x140000) (i32.const 0xA0000) (local.get $fast))))

(func $G_InitNew (param $skill i32) (param $ep i32) (param $map i32) (local $i i32)
  (global.set $pausedflag (i32.const 0))
  (local.set $skill (select (i32.const 4) (local.get $skill) (i32.gt_s (local.get $skill) (i32.const 4))))
  (if (i32.ge_s (global.get $gameversion) (i32.const @exe_ultimate))
    (then (if (i32.eqz (local.get $ep)) (then (local.set $ep (i32.const 4)))))
    (else (local.set $ep (call $max (i32.const 1) (call $min (i32.const 3) (local.get $ep))))))
  (if (i32.eq (global.get $gamemode) (i32.const @shareware)) (then (local.set $ep (i32.const 1))))
  (local.set $map (call $max (i32.const 1) (local.get $map)))
  (if (i32.ne (global.get $gamemode) (i32.const @commercial)) (then (local.set $map (call $min (i32.const 9) (local.get $map)))))
  (global.set $rndindex (i32.const 0)) (global.set $prndindex (i32.const 0))
  (global.set $respawnmonsters (i32.or (i32.eq (local.get $skill) (i32.const 4)) (i32.ne (global.get $respawnparm) (i32.const 0))))
  (if (i32.or (i32.ne (global.get $fastparm) (i32.const 0)) (i32.and (i32.eq (local.get $skill) (i32.const 4)) (i32.ne (global.get $gameskill) (i32.const 4))))
    (then (call $fastmonsters (i32.const 1)))
    (else (if (i32.and (i32.ne (local.get $skill) (i32.const 4)) (i32.eq (global.get $gameskill) (i32.const 4))) (then (call $fastmonsters (i32.const 0))))))
  (loop $l (i32.store offset=@pl.playerstate (call $player (local.get $i)) (i32.const @PST_REBORN))
    (br_if $l (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (i32.const 4))))
  (global.set $usergame (i32.const 1)) (global.set $demoplayback (i32.const 0)) (global.set $automapactive (i32.const 0)) (global.set $viewactive (i32.const 1))
  (global.set $gameepisode (local.get $ep)) (global.set $gamemap (local.get $map)) (global.set $gameskill (local.get $skill))
  (if (i32.eq (global.get $gamemode) (i32.const @commercial))
    (then (global.set $skytexture (call $skytex (i32.add (i32.const 1) (i32.add (i32.ge_s (local.get $map) (i32.const 12)) (i32.ge_s (local.get $map) (i32.const 21)))))))
    (else (global.set $skytexture (call $skytex (call $max (i32.const 1) (call $min (i32.const 4) (local.get $ep)))))))
  (call $G_DoLoadLevel))

(func $G_DoLoadLevel (local $i i32) (local $p i32)
  (global.set $levelstarttic (global.get $gametic))
  (if (i32.eq (global.get $wipegamestate) (i32.const @GS_LEVEL)) (then (global.set $wipegamestate (i32.const -1))))
  (global.set $gamestate (i32.const @GS_LEVEL))
  (loop $l
    (local.set $p (call $player (local.get $i)))
    (if (i32.and (i32.ne (call $ingame (local.get $i)) (i32.const 0)) (i32.eq (i32.load offset=@pl.playerstate (local.get $p)) (i32.const @PST_DEAD))) (then (i32.store offset=@pl.playerstate (local.get $p) (i32.const @PST_REBORN))))
    (memory.fill (i32.add (local.get $p) (i32.const @pl.frags)) (i32.const 0) (i32.const 16))
    (br_if $l (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (i32.const 4))))
  (call $P_SetupLevel (global.get $gameepisode) (global.get $gamemap))
  (global.set $displayplayer (global.get $consoleplayer))
  (global.set $gameaction (i32.const 0))
  (call $G_ClearInput)
  (global.set $pausedflag (i32.const 0)))

(func $G_ResetSolo
  (global.set $netdemo (i32.const 0)) (global.set $netgame (i32.const 0)) (global.set $deathmatch (i32.const 0))
  (call $setingame (i32.const 1) (i32.const 0)) (call $setingame (i32.const 2) (i32.const 0)) (call $setingame (i32.const 3) (i32.const 0))
  (global.set $respawnparm (i32.const 0)) (global.set $fastparm (i32.const 0)) (global.set $nomonsters (i32.const 0)) (global.set $consoleplayer (i32.const 0))
  (global.set $demoplayback (i32.const 0)))
(func $G_DeferedInitNew (param $s i32) (param $e i32) (param $m i32)
  (global.set $dskill (local.get $s)) (global.set $depisode (local.get $e)) (global.set $dmap (local.get $m)) (global.set $gameaction (i32.const @ga_newgame)))
(func $G_DoNewGame
  (call $G_ResetSolo) (call $setingame (i32.const 0) (i32.const 1))
  (call $G_InitNew (global.get $dskill) (global.get $depisode) (global.get $dmap))
  (global.set $gameaction (i32.const 0)))

;; ------------------------------------------------- players
(func $G_PlayerReborn (param $p i32) (local $i i32)
  ;; keep frags and the three counters across the wipe
  (memory.copy (i32.const @scratch) (i32.add (local.get $p) (i32.const @pl.frags)) (i32.const 16))
  (memory.copy (i32.const @scratch.b) (i32.add (local.get $p) (i32.const @pl.killcount)) (i32.const 12))
  (memory.fill (local.get $p) (i32.const 0) (i32.const @pl.SIZE))
  (memory.copy (i32.add (local.get $p) (i32.const @pl.frags)) (i32.const @scratch) (i32.const 16))
  (memory.copy (i32.add (local.get $p) (i32.const @pl.killcount)) (i32.const @scratch.b) (i32.const 12))
  (i32.store offset=@pl.usedown (local.get $p) (i32.const 1)) (i32.store offset=@pl.attackdown (local.get $p) (i32.const 1))
  (i32.store offset=@pl.health (local.get $p) (i32.const 100))
  (i32.store offset=@pl.readyweapon (local.get $p) (i32.const @wp_pistol)) (i32.store offset=@pl.pendingweapon (local.get $p) (i32.const @wp_pistol))
  (i64.store offset=@pl.weaponowned align=4 (local.get $p) (i64.const 0x100000001))
  (i32.store offset=@pl.ammo (local.get $p) (i32.const 50))
  (memory.copy (i32.add (local.get $p) (i32.const @pl.maxammo)) (i32.const @maxammo) (i32.const 16)))

(func $G_PlayerFinishLevel (param $p i32)
  (memory.fill (i32.add (local.get $p) (i32.const @pl.powers)) (i32.const 0) (i32.const 24)) (memory.fill (i32.add (local.get $p) (i32.const @pl.cards)) (i32.const 0) (i32.const 24))
  (call $clrflag (i32.load offset=@pl.mo (local.get $p)) (i32.const @MF_SHADOW))
  (i32.store offset=@pl.extralight (local.get $p) (i32.const 0)) (i32.store offset=@pl.fixedcolormap (local.get $p) (i32.const 0))
  (i32.store offset=@pl.damagecount (local.get $p) (i32.const 0)) (i32.store offset=@pl.bonuscount (local.get $p) (i32.const 0)))

;; $mt: five-word map thing (x y angle type options)
(func $G_CheckSpot (param $n i32) (param $mt i32) (result i32) (local $x i32) (local $y i32) (local $m i32) (local $i i32) (local $an i32) (local $a i32)
  (local.set $x (i32.shl (i32.load (local.get $mt)) (i32.const 16))) (local.set $y (i32.shl (i32.load offset=4 (local.get $mt)) (i32.const 16)))
  (local.set $m (i32.load offset=@pl.mo (call $player (local.get $n))))
  (if (i32.eqz (local.get $m)) (then
    (block $e (loop $l (br_if $e (i32.ge_s (local.get $i) (local.get $n)))
      (local.set $m (i32.load offset=@pl.mo (call $player (local.get $i))))
      (if (local.get $m) (then (if (i32.and (i32.eq (i32.load offset=@mo.x (local.get $m)) (local.get $x)) (i32.eq (i32.load offset=@mo.y (local.get $m)) (local.get $y))) (then (return (i32.const 0))))))
      (local.set $i (i32.add (local.get $i) (i32.const 1))) (br $l)))
    (return (i32.const 1))))
  (if (i32.eqz (call $P_CheckPosition (local.get $m) (local.get $x) (local.get $y))) (then (return (i32.const 0))))
  (local.set $a (i32.add (i32.const @bodyque) (i32.shl (i32.and (global.get $bodyqueslot) (i32.const 31)) (i32.const 2))))
  (if (i32.ge_s (global.get $bodyqueslot) (i32.const 32)) (then (call $P_RemoveMobj (i32.load (local.get $a)))))
  (i32.store (local.get $a) (local.get $m)) (global.set $bodyqueslot (i32.add (global.get $bodyqueslot) (i32.const 1)))
  (local.set $an (i32.shr_u (call $DegAngle (i32.load offset=8 (local.get $mt))) (i32.const 19)))
  (local.set $m (call $P_SpawnMobj (i32.add (local.get $x) (i32.mul (i32.const 20) (call $cos (local.get $an)))) (i32.add (local.get $y) (i32.mul (i32.const 20) (call $sin (local.get $an))))
    (i32.load offset=@sec.floorheight (i32.load offset=@ss.sector (call $R_PointInSubsector (local.get $x) (local.get $y)))) (i32.const @MT_TFOG)))
  (if (i32.ne (i32.load offset=@pl.viewz (call $player (global.get $consoleplayer))) (i32.const 1)) (then (call $S_StartSound (local.get $m) (i32.const @sfx_telept))))
  (i32.const 1))

(func $pstart (param $i i32) (result i32) (i32.add (i32.const @playerstarts) (i32.mul (local.get $i) (i32.const 20))))
(func $G_DeathMatchSpawnPlayer (param $n i32) (local $j i32) (local $mt i32)
  (if (i32.lt_s (global.get $numdmstarts) (i32.const 4)) (then (call $I_Error (i64.const @'DMSTARTS') (global.get $numdmstarts))))
  (loop $l
    (local.set $mt (i32.add (i32.const @dmstarts) (i32.mul (i32.rem_s (call $P_Random) (global.get $numdmstarts)) (i32.const 20))))
    (if (call $G_CheckSpot (local.get $n) (local.get $mt)) (then (i32.store offset=12 (local.get $mt) (i32.add (local.get $n) (i32.const 1))) (call $P_SpawnPlayer (local.get $mt)) (return)))
    (br_if $l (i32.lt_u (local.tee $j (i32.add (local.get $j) (i32.const 1))) (i32.const 20))))
  (call $P_SpawnPlayer (call $pstart (local.get $n))))

(func $G_DoReborn (param $n i32) (local $i i32)
  (if (i32.eqz (global.get $netgame)) (then (global.set $gameaction (i32.const @ga_loadlevel)) (return)))
  (i32.store offset=@mo.player (i32.load offset=@pl.mo (call $player (local.get $n))) (i32.const 0))
  (if (global.get $deathmatch) (then (call $G_DeathMatchSpawnPlayer (local.get $n)) (return)))
  (if (call $G_CheckSpot (local.get $n) (call $pstart (local.get $n))) (then (call $P_SpawnPlayer (call $pstart (local.get $n))) (return)))
  (loop $l
    (if (call $G_CheckSpot (local.get $n) (call $pstart (local.get $i))) (then
      (i32.store offset=12 (call $pstart (local.get $i)) (i32.add (local.get $n) (i32.const 1)))
      (call $P_SpawnPlayer (call $pstart (local.get $i)))
      (i32.store offset=12 (call $pstart (local.get $i)) (i32.add (local.get $i) (i32.const 1)))
      (return)))
    (br_if $l (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (i32.const 4))))
  (call $P_SpawnPlayer (call $pstart (local.get $n))))

;; ------------------------------------------------- level completion
(func $G_ExitLevel (global.set $secretexit (i32.const 0)) (global.set $gameaction (i32.const @ga_completed)))
(func $G_SecretExitLevel
  (global.set $secretexit (i32.or (i32.ne (global.get $gamemode) (i32.const @commercial)) (i32.ge_s (call $W_CheckNum (i64.const @'MAP31')) (i32.const 0))))
  (global.set $gameaction (i32.const @ga_completed)))

(func $G_DoCompleted (local $i i32) (local $com i32) (local $m i32)
  (global.set $gameaction (i32.const 0))
  (loop $l (if (call $ingame (local.get $i)) (then (call $G_PlayerFinishLevel (call $player (local.get $i)))))
    (br_if $l (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (i32.const 4))))
  (if (global.get $automapactive) (then (call $AM_Stop)))
  (local.set $com (i32.eq (global.get $gamemode) (i32.const @commercial))) (local.set $m (global.get $gamemap))
  (if (i32.eqz (local.get $com)) (then
    (if (i32.or (i32.eq (local.get $m) (i32.const 8)) (i32.and (i32.eq (global.get $gameversion) (i32.const @exe_chex)) (i32.eq (local.get $m) (i32.const 5)))) (then (global.set $gameaction (i32.const @ga_victory)) (return)))
    (if (i32.eq (local.get $m) (i32.const 9)) (then
      (local.set $i (i32.const 0))
      (loop $l (i32.store offset=@pl.didsecret (call $player (local.get $i)) (i32.const 1))
        (br_if $l (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (i32.const 4))))))))
  (global.set $wbdidsecret (i32.load offset=@pl.didsecret (call $player (global.get $consoleplayer))))
  (global.set $wbepsd (i32.sub (global.get $gameepisode) (i32.const 1))) (global.set $wblast (i32.sub (local.get $m) (i32.const 1)))
  (if (local.get $com)
    (then
      (if (global.get $secretexit)
        (then
          (if (i32.eq (local.get $m) (i32.const 15)) (then (global.set $wbnext (i32.const 30))))
          (if (i32.eq (local.get $m) (i32.const 31)) (then (global.set $wbnext (i32.const 31)))))
        (else (global.set $wbnext (select (i32.const 15) (local.get $m) (i32.ge_s (local.get $m) (i32.const 31))))))
      (global.set $wbpartime (i32.mul (i32.const 35) (i32.load offset=@cpars (i32.shl (i32.sub (local.get $m) (i32.const 1)) (i32.const 2))))))
    (else
      (global.set $wbnext (local.get $m))
      (if (i32.eq (local.get $m) (i32.const 9)) (then
        (global.set $wbnext (i32.const 3))
        (if (i32.eq (global.get $gameepisode) (i32.const 2)) (then (global.set $wbnext (i32.const 5))))
        (if (i32.eq (global.get $gameepisode) (i32.const 3)) (then (global.set $wbnext (i32.const 6))))
        (if (i32.eq (global.get $gameepisode) (i32.const 4)) (then (global.set $wbnext (i32.const 2))))))
      (if (global.get $secretexit) (then (global.set $wbnext (i32.const 8))))
      (global.set $wbpartime (i32.const 0))
      (if (i32.le_u (global.get $gameepisode) (i32.const 3)) (then
        (global.set $wbpartime (i32.mul (i32.const 35) (i32.load offset=@pars (i32.shl (i32.add (i32.mul (i32.sub (global.get $gameepisode) (i32.const 1)) (i32.const 10)) (local.get $m)) (i32.const 2)))))))))
  (global.set $wbmaxkills (call $max (i32.const 1) (global.get $totalkills))) (global.set $wbmaxitems (call $max (i32.const 1) (global.get $totalitems))) (global.set $wbmaxsecret (call $max (i32.const 1) (global.get $totalsecret)))
  (global.set $gamestate (i32.const @GS_INTERMISSION)) (global.set $viewactive (i32.const 0)) (global.set $automapactive (i32.const 0))
  (call $WI_Start))

(func $G_WorldDone (local $m i32)
  (global.set $gameaction (i32.const @ga_worlddone))
  (if (global.get $secretexit) (then (i32.store offset=@pl.didsecret (call $player (global.get $consoleplayer)) (i32.const 1))))
  (if (i32.ne (global.get $gamemode) (i32.const @commercial)) (then (return)))
  (local.set $m (global.get $gamemap))
  (if (i32.or (i32.and (i32.or (i32.eq (local.get $m) (i32.const 15)) (i32.eq (local.get $m) (i32.const 31))) (global.get $secretexit))
      (i32.or (i32.or (i32.eq (local.get $m) (i32.const 6)) (i32.eq (local.get $m) (i32.const 11))) (i32.or (i32.eq (local.get $m) (i32.const 20)) (i32.eq (local.get $m) (i32.const 30)))))
    (then (call $F_StartFinale))))
(func $G_DoWorldDone
  (global.set $gamestate (i32.const @GS_LEVEL)) (global.set $gamemap (i32.add (global.get $wbnext) (i32.const 1)))
  (call $G_DoLoadLevel) (global.set $gameaction (i32.const 0)) (global.set $viewactive (i32.const 1)))

;; ------------------------------------------------- demos
(func (export "playdemo") (param $name i32)
  (global.set $singledemo (i32.const 1)) (global.set $demoname (call $name8 (local.get $name) (i32.const 1))) (global.set $gameaction (i32.const @ga_playdemo)))
(func $G_DeferedPlayDemo (param $n i64) (global.set $demoname (local.get $n)) (global.set $gameaction (i32.const @ga_playdemo)))
(func $demobyte (result i32) (local $v i32)
  (if (i32.ge_u (global.get $demop) (global.get $demoend)) (then (return (i32.const 0))))
  (local.set $v (i32.load8_u (global.get $demop))) (global.set $demop (i32.add (global.get $demop) (i32.const 1))) (local.get $v))

(func $G_DoPlayDemo (local $l i32) (local $v i32) (local $sk i32) (local $ep i32) (local $map i32) (local $old i32) (local $i i32)
  (global.set $gameaction (i32.const 0))
  (local.set $l (call $W_GetNum (global.get $demoname)))
  (global.set $demop (call $W_Lump (local.get $l))) (global.set $demoend (i32.add (global.get $demop) (call $W_Len (local.get $l))))
  (local.set $v (call $demobyte))
  (local.set $old (i32.and (i32.le_u (local.get $v) (i32.const 4)) (i32.eqz (global.get $gameversion))))
  (if (local.get $old) (then (global.set $demop (i32.sub (global.get $demop) (i32.const 1))))
    (else (if (i32.ne (local.get $v) (call $G_VanillaVersionCode)) (then (call $I_Error (i64.const @'DEMOVERS') (local.get $v))))))
  (local.set $sk (call $demobyte)) (local.set $ep (call $demobyte)) (local.set $map (call $demobyte))
  (global.set $deathmatch (i32.const 0)) (global.set $respawnparm (i32.const 0)) (global.set $fastparm (i32.const 0)) (global.set $nomonsters (i32.const 0)) (global.set $consoleplayer (i32.const 0))
  (if (i32.eqz (local.get $old)) (then
    (global.set $deathmatch (call $demobyte)) (global.set $respawnparm (call $demobyte)) (global.set $fastparm (call $demobyte)) (global.set $nomonsters (call $demobyte)) (global.set $consoleplayer (call $demobyte))))
  (loop $k (call $setingame (local.get $i) (call $demobyte)) (br_if $k (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (i32.const 4))))
  (if (call $ingame (i32.const 1)) (then (global.set $netgame (i32.const 1)) (global.set $netdemo (i32.const 1))))
  (call $G_InitNew (local.get $sk) (local.get $ep) (local.get $map))
  (global.set $usergame (i32.const 0)) (global.set $demoplayback (i32.const 1)))

(func $G_CheckDemoStatus
  (if (i32.eqz (global.get $demoplayback)) (then (return)))
  (if (global.get $singledemo) (then (global.set $quit (i32.const 1)) (return)))
  (call $G_ResetSolo)
  (global.set $advancedemo (i32.const 1)))

(func $G_ReadDemoTiccmd (param $p i32)
  (if (i32.or (i32.ge_u (global.get $demop) (global.get $demoend)) (i32.eq (i32.load8_u (global.get $demop)) (i32.const 0x80))) (then (call $G_CheckDemoStatus) (return)))
  (i32.store offset=@pl.fwd (local.get $p) (i32.extend8_s (call $demobyte))) (i32.store offset=@pl.side (local.get $p) (i32.extend8_s (call $demobyte)))
  (i32.store offset=@pl.turn (local.get $p) (i32.extend16_s (i32.shl (call $demobyte) (i32.const 8)))) (i32.store offset=@pl.buttons (local.get $p) (call $demobyte)))

;; ------------------------------------------------- the tic
(func $copystr (param $d i32) (param $s i32) (result i32) (local $c i32) ;; returns address of the final NUL
  (loop $l
    (local.set $c (i32.load8_u (local.get $s))) (i32.store8 (local.get $d) (local.get $c))
    (if (local.get $c) (then (local.set $d (i32.add (local.get $d) (i32.const 1))) (local.set $s (i32.add (local.get $s) (i32.const 1))) (br $l))))
  (local.get $d))
(data (i32.const @turbomsg.suffix) "is turbo!\00")

(func $G_Ticker (local $i i32) (local $p i32) (local $b i32)
  (loop $l
    (if (i32.and (i32.ne (call $ingame (local.get $i)) (i32.const 0)) (i32.eq (i32.load offset=@pl.playerstate (call $player (local.get $i))) (i32.const @PST_REBORN))) (then (call $G_DoReborn (local.get $i))))
    (br_if $l (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (i32.const 4))))
  (block $e (loop $l
    (br_if $e (i32.eqz (local.tee $b (global.get $gameaction))))
    (if (i32.eq (local.get $b) (i32.const @ga_loadlevel)) (then (call $G_DoLoadLevel) (br $l)))
    (if (i32.eq (local.get $b) (i32.const @ga_newgame)) (then (call $G_DoNewGame) (br $l)))
    (if (i32.eq (local.get $b) (i32.const @ga_playdemo)) (then (call $G_DoPlayDemo) (br $l)))
    (if (i32.eq (local.get $b) (i32.const @ga_completed)) (then (call $G_DoCompleted) (br $l)))
    (if (i32.eq (local.get $b) (i32.const @ga_victory)) (then (call $F_StartFinale) (br $l)))
    (if (i32.eq (local.get $b) (i32.const @ga_worlddone)) (then (call $G_DoWorldDone) (br $l)))
    (if (i32.eq (local.get $b) (i32.const @ga_savegame)) (then (call $setmsg (call $player (global.get $consoleplayer)) (i32.const @STR_GGSAVED)))) ;; savegames are not written
    (global.set $gameaction (i32.const 0)) (br $l)))
  (local.set $i (i32.const 0))
  (loop $l
    (if (call $ingame (local.get $i)) (then
      (local.set $p (call $player (local.get $i)))
      (if (global.get $demoplayback)
        (then (call $G_ReadDemoTiccmd (local.get $p)) (if (global.get $quit) (then (return))))
        (else (if (i32.eq (local.get $i) (global.get $consoleplayer)) (then
          (i32.store offset=@pl.fwd (local.get $p) (i32.load offset=@lcmd.fwd (i32.const @livecmd))) (i32.store offset=@pl.side (local.get $p) (i32.load offset=@lcmd.side (i32.const @livecmd)))
          (i32.store offset=@pl.turn (local.get $p) (i32.load offset=@lcmd.turn (i32.const @livecmd))) (i32.store offset=@pl.buttons (local.get $p) (i32.load offset=@lcmd.buttons (i32.const @livecmd)))))))
      (if (i32.and (i32.and (i32.gt_s (i32.load offset=@pl.fwd (local.get $p)) (i32.const 50)) (i32.eqz (i32.and (global.get $gametic) (i32.const 31)))) (i32.eq (i32.and (i32.shr_u (global.get $gametic) (i32.const 5)) (i32.const 3)) (local.get $i))) (then
        (drop (call $copystr (call $copystr (i32.const @turbomsg) (call $str (i32.add (i32.const @STR_HUSTR_PLRGREEN) (local.get $i)))) (i32.const @turbomsg.suffix)))
        (i32.store offset=@pl.message (call $player (global.get $consoleplayer)) (i32.const @turbomsg))))))
    (br_if $l (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (i32.const 4))))
  (local.set $i (i32.const 0))
  (loop $l
    (if (call $ingame (local.get $i)) (then
      (local.set $b (i32.load offset=@pl.buttons (call $player (local.get $i))))
      (if (i32.and (local.get $b) (i32.const 128)) (then
        (if (i32.eq (i32.and (local.get $b) (i32.const 3)) (i32.const 1)) (then (global.set $pausedflag (i32.xor (global.get $pausedflag) (i32.const 1)))))
        (if (i32.eq (i32.and (local.get $b) (i32.const 3)) (i32.const 2)) (then (global.set $gameaction (i32.const @ga_savegame))))))))
    (br_if $l (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (i32.const 4))))
  (if (i32.eq (global.get $gamestate) (i32.const @GS_LEVEL)) (then (call $P_Ticker) (call $ST_Ticker) (call $AM_Ticker) (call $HU_Ticker) (return)))
  (if (i32.eq (global.get $gamestate) (i32.const @GS_INTERMISSION)) (then (call $WI_Ticker) (return)))
  (if (i32.eq (global.get $gamestate) (i32.const @GS_FINALE)) (then (call $F_Ticker) (return)))
  (if (i32.eq (global.get $gamestate) (i32.const @GS_DEMOSCREEN)) (then
    (global.set $pagetic (i32.sub (global.get $pagetic) (i32.const 1)))
    (if (i32.lt_s (global.get $pagetic) (i32.const 0)) (then (global.set $advancedemo (i32.const 1)))))))

;; run one tic. Returns 1 when the program should end (demo finished)
(func (export "tic") (result i32)
  (call $G_BuildTiccmd)
  (if (global.get $advancedemo) (then (call $D_DoAdvanceDemo)))
  (call $M_Ticker)
  (call $G_Ticker)
  (if (global.get $quit) (then (return (i32.const 1))))
  (global.set $hashtic (global.get $gametic))
  (global.set $gametic (i32.add (global.get $gametic) (i32.const 1)))
  (i32.const 0))

;; ------------------------------------------------- title loop
(func (export "starttitle") (call $D_StartTitle))
(func $D_StartTitle (global.set $gameaction (i32.const 0)) (global.set $demosequence (i32.const -1)) (global.set $advancedemo (i32.const 1)))
(func (export "newgame") (param $s i32) (param $e i32) (param $m i32) (call $G_DeferedInitNew (local.get $s) (local.get $e) (local.get $m)))
(func $page (param $n i64) (param $t i32) (global.set $pagename (local.get $n)) (global.set $pagetic (local.get $t)) (global.set $gamestate (i32.const @GS_DEMOSCREEN)))
(func $D_DoAdvanceDemo (local $s i32) (local $com i32)
  (i32.store offset=@pl.playerstate (call $player (global.get $consoleplayer)) (i32.const @PST_LIVE))
  (global.set $advancedemo (i32.const 0)) (global.set $usergame (i32.const 0)) (global.set $pausedflag (i32.const 0)) (global.set $gameaction (i32.const 0))
  (global.set $demosequence (i32.rem_s (i32.add (global.get $demosequence) (i32.const 1))
    (select (i32.const 7) (i32.const 6) (i32.or (i32.eq (global.get $gameversion) (i32.const @exe_ultimate)) (i32.eq (global.get $gameversion) (i32.const @exe_final))))))
  (local.set $s (global.get $demosequence)) (local.set $com (i32.eq (global.get $gamemode) (i32.const @commercial)))
  (if (i32.eqz (local.get $s)) (then (call $page (i64.const @'TITLEPIC') (select (i32.const 385) (i32.const 170) (local.get $com))) (call $S_ChangeMusic (select (i32.const @mus_dm2ttl) (i32.const @mus_intro) (local.get $com)) (i32.const 0)) (return)))
  (if (i32.eq (local.get $s) (i32.const 2)) (then (call $page (i64.const @'CREDIT') (i32.const 200)) (return)))
  (if (i32.eq (local.get $s) (i32.const 4)) (then
    (if (local.get $com)
      (then (call $page (i64.const @'TITLEPIC') (i32.const 385)) (call $S_ChangeMusic (i32.const @mus_dm2ttl) (i32.const 0)))
      (else (call $page (select (i64.const @'CREDIT') (i64.const @'HELP2') (i32.ge_s (global.get $gameversion) (i32.const @exe_ultimate))) (i32.const 200))))
    (return)))
  ;; 1 3 5 6 -> DEMO1..4
  (call $G_DeferedPlayDemo (i64.add (i64.const @'DEMO0') (i64.shl (i64.extend_i32_u (select (i32.const 4) (i32.shr_u (i32.add (local.get $s) (i32.const 1)) (i32.const 1)) (i32.eq (local.get $s) (i32.const 6)))) (i64.const 32)))))

;; ------------------------------------------------- DEHACKED lump (ch15)
(global $dp (mut i32) (i32.const 0)) (global $dend (mut i32) (i32.const 0)) ;; current line [dp,dend)
(func $space (param $c i32) (result i32) (i32.le_u (local.get $c) (i32.const 32)))
(func $trim
  (block $e (loop $l (br_if $e (i32.ge_u (global.get $dp) (global.get $dend))) (br_if $e (i32.eqz (call $space (i32.load8_u (global.get $dp))))) (global.set $dp (i32.add (global.get $dp) (i32.const 1))) (br $l)))
  (block $e (loop $l (br_if $e (i32.ge_u (global.get $dp) (global.get $dend))) (br_if $e (i32.eqz (call $space (i32.load8_u (i32.sub (global.get $dend) (i32.const 1)))))) (global.set $dend (i32.sub (global.get $dend) (i32.const 1))) (br $l))))
;; case-insensitive match of NUL-terminated lower-case word at dp; consumes it
(func $word (param $w i32) (result i32) (local $p i32) (local $c i32) (local $d i32)
  (local.set $p (global.get $dp))
  (loop $l
    (local.set $c (i32.load8_u (local.get $w)))
    (if (i32.eqz (local.get $c)) (then (global.set $dp (local.get $p)) (return (i32.const 1))))
    (if (i32.ge_u (local.get $p) (global.get $dend)) (then (return (i32.const 0))))
    (local.set $d (i32.load8_u (local.get $p)))
    (if (i32.lt_u (i32.sub (local.get $d) (i32.const 65)) (i32.const 26)) (then (local.set $d (i32.add (local.get $d) (i32.const 32)))))
    (if (i32.ne (local.get $d) (local.get $c)) (then (return (i32.const 0))))
    (local.set $p (i32.add (local.get $p) (i32.const 1))) (local.set $w (i32.add (local.get $w) (i32.const 1))) (br $l))
  (unreachable))
;; parse an integer after blanks and '='; -1 at the end of the line / comment
(func $number (result i32) (local $v i32) (local $neg i32) (local $c i32) (local $any i32)
  (block $e (loop $l (br_if $e (i32.ge_u (global.get $dp) (global.get $dend))) (local.set $c (i32.load8_u (global.get $dp)))
    (br_if $e (i32.eqz (i32.or (call $space (local.get $c)) (i32.eq (local.get $c) (i32.const 61))))) (global.set $dp (i32.add (global.get $dp) (i32.const 1))) (br $l)))
  (if (i32.eq (local.get $c) (i32.const 45)) (then (local.set $neg (i32.const 1)) (global.set $dp (i32.add (global.get $dp) (i32.const 1)))))
  (block $e (loop $l (br_if $e (i32.ge_u (global.get $dp) (global.get $dend))) (local.set $c (i32.sub (i32.load8_u (global.get $dp)) (i32.const 48)))
    (br_if $e (i32.gt_u (local.get $c) (i32.const 9)))
    (local.set $v (i32.add (i32.mul (local.get $v) (i32.const 10)) (local.get $c))) (local.set $any (i32.const 1)) (global.set $dp (i32.add (global.get $dp) (i32.const 1))) (br $l)))
  (if (i32.eqz (local.get $any)) (then (return (i32.const -1))))
  (select (i32.sub (i32.const 0) (local.get $v)) (local.get $v) (local.get $neg)))
(data (i32.const @dehwords) "frame \00" "sprite subnumber\00" "sprite number\00" "duration\00" "next frame\00" "unknown 1\00" "unknown 2\00" "[strings]\00" "[pars]\00" "par \00")

(func $dehframe (param $s i32) ;; one "Key = value" line of a Frame block
  (if (call $word (i32.const @dw.subnumber)) (then (i32.store offset=@st.frame (local.get $s) (call $number)) (return)))
  (if (call $word (i32.const @dw.sprite)) (then (i32.store offset=@st.sprite (local.get $s) (call $number)) (return)))
  (if (call $word (i32.const @dw.duration)) (then (i32.store offset=@st.tics (local.get $s) (call $number)) (return)))
  (if (call $word (i32.const @dw.next)) (then (i32.store offset=@st.next (local.get $s) (call $number)) (return)))
  (if (call $word (i32.const @dw.unk1)) (then (i32.store offset=@st.misc1 (local.get $s) (call $number)) (return)))
  (if (call $word (i32.const @dw.unk2)) (then (i32.store offset=@st.misc2 (local.get $s) (call $number)))))

(func $dehpar (local $a i32) (local $b i32) (local $c i32)
  (local.set $a (call $number)) (local.set $b (call $number)) (local.set $c (call $number))
  (if (i32.ge_s (local.get $c) (i32.const 0))
    (then (if (i32.and (i32.lt_u (i32.sub (local.get $a) (i32.const 1)) (i32.const 3)) (i32.lt_u (local.get $b) (i32.const 10))) (then
      (i32.store offset=@pars (i32.shl (i32.add (i32.mul (i32.sub (local.get $a) (i32.const 1)) (i32.const 10)) (local.get $b)) (i32.const 2)) (local.get $c)))))
    (else (if (i32.lt_u (i32.sub (local.get $a) (i32.const 1)) (i32.const 32)) (then (i32.store offset=@cpars (i32.shl (i32.sub (local.get $a) (i32.const 1)) (i32.const 2)) (local.get $b)))))))

;; index of the string whose name is [dp,e), or -1
(func $findstr (param $e i32) (result i32) (local $i i32) (local $n i32) (local $p i32)
  (loop $l
    (local.set $n (i32.load offset=@strtab (i32.shl (local.get $i) (i32.const 3)))) (local.set $p (global.get $dp))
    (block $no (loop $c
      (if (i32.eq (local.get $p) (local.get $e)) (then (br_if $no (i32.load8_u (local.get $n))) (return (local.get $i))))
      (br_if $no (i32.ne (i32.load8_u (local.get $p)) (i32.load8_u (local.get $n))))
      (local.set $p (i32.add (local.get $p) (i32.const 1))) (local.set $n (i32.add (local.get $n) (i32.const 1))) (br $c)))
    (br_if $l (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (i32.const @NUMSTRS))))
  (i32.const -1))

(func $D_LoadDeh (local $p i32) (local $end i32) (local $mode i32) (local $st i32) (local $eq i32) (local $cont i32) (local $out i32) (local $c i32) (local $q i32) (local $id i32)
  (local.set $p (call $W_CheckNum (i64.const @'DEHACKED')))
  (if (i32.lt_s (local.get $p) (i32.const 0)) (then (return)))
  (local.set $end (call $W_Len (local.get $p))) (local.set $p (call $W_Lump (local.get $p))) (local.set $end (i32.add (local.get $end) (local.get $p)))
  ;; replaced strings are written to a block at least as large as the lump
  (local.set $out (call $alloc (i32.add (i32.sub (local.get $end) (local.get $p)) (i32.const 64))))
  (block $done (loop $line
    (br_if $done (i32.ge_u (local.get $p) (local.get $end)))
    (global.set $dp (local.get $p))
    (block $e (loop $l (br_if $e (i32.ge_u (local.get $p) (local.get $end))) (br_if $e (i32.eq (i32.load8_u (local.get $p)) (i32.const 10))) (local.set $p (i32.add (local.get $p) (i32.const 1))) (br $l)))
    (global.set $dend (local.get $p)) (local.set $p (i32.add (local.get $p) (i32.const 1)))
    (call $trim)
    (if (local.get $cont)
      (then)
      (else
        (br_if $line (i32.ge_u (global.get $dp) (global.get $dend)))
        (br_if $line (i32.eq (i32.load8_u (global.get $dp)) (i32.const 35)))
        (if (i32.and (i32.eq (local.get $mode) (i32.const 2)) (call $word (i32.const @dw.par))) (then (call $dehpar) (br $line)))
        ;; find '='
        (local.set $eq (global.get $dp))
        (block $e (loop $l (br_if $e (i32.ge_u (local.get $eq) (global.get $dend))) (br_if $e (i32.eq (i32.load8_u (local.get $eq)) (i32.const 61))) (local.set $eq (i32.add (local.get $eq) (i32.const 1))) (br $l)))
        (if (i32.ge_u (local.get $eq) (global.get $dend)) (then ;; a header
          (local.set $mode (i32.const 0))
          (if (call $word (i32.const @dw.frame)) (then
            (local.set $c (call $number))
            (if (i32.lt_u (local.get $c) (i32.const 967)) (then (local.set $st (call $state (local.get $c))) (local.set $mode (i32.const 1))))))
          (if (call $word (i32.const @dw.pars)) (then (local.set $mode (i32.const 2))))
          (if (call $word (i32.const @dw.strings)) (then (local.set $mode (i32.const 3))))
          (br $line)))
        (if (i32.eq (local.get $mode) (i32.const 1)) (then (call $dehframe (local.get $st))))
        (br_if $line (i32.ne (local.get $mode) (i32.const 3)))
        (local.set $q (local.get $eq))
        (loop $l (if (i32.gt_u (local.get $q) (global.get $dp)) (then (if (call $space (i32.load8_u (i32.sub (local.get $q) (i32.const 1)))) (then (local.set $q (i32.sub (local.get $q) (i32.const 1))) (br $l))))))
        (local.set $id (call $findstr (local.get $q)))
        (global.set $dp (i32.add (local.get $eq) (i32.const 1))) (call $trim)
        (if (i32.ge_s (local.get $id) (i32.const 0)) (then (i32.store offset=@strtab (i32.add (i32.shl (local.get $id) (i32.const 3)) (i32.const 4)) (local.get $out))))))
    ;; append value text [dp,dend), handling \n and a trailing backslash
    (local.set $cont (i32.const 0))
    (block $e (loop $l
      (br_if $e (i32.ge_u (global.get $dp) (global.get $dend)))
      (local.set $c (i32.load8_u (global.get $dp))) (global.set $dp (i32.add (global.get $dp) (i32.const 1)))
      (if (i32.eq (local.get $c) (i32.const 92)) (then
        (if (i32.ge_u (global.get $dp) (global.get $dend)) (then (local.set $cont (i32.const 1)) (br $e)))
        (if (i32.eq (i32.load8_u (global.get $dp)) (i32.const 110)) (then (local.set $c (i32.const 10)) (global.set $dp (i32.add (global.get $dp) (i32.const 1)))))))
      (i32.store8 (local.get $out) (local.get $c)) (local.set $out (i32.add (local.get $out) (i32.const 1)))
      (br $l)))
    (if (i32.eqz (local.get $cont)) (then (i32.store8 (local.get $out) (i32.const 0)) (local.set $out (i32.add (local.get $out) (i32.const 1)))))
    (br $line))))
(func (export "commercial") (result i32) (i32.eq (global.get $gamemode) (i32.const @commercial)))
