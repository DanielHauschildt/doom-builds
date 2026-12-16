;; ===================================================================
;; Input events, ticcmd building, cheats (g_game, st_stuff, m_cheat)
;; ===================================================================
(global $turnheld (mut i32) (i32.const 0)) (global $mousex (mut i32) (i32.const 0)) (global $mousey (mut i32) (i32.const 0)) (global $mousebuttons (mut i32) (i32.const 0))
(global $sendpause (mut i32) (i32.const 0)) (global $mousesens (mut i32) (i32.const 5))
(global $dctime (mut i32) (i32.const 0)) (global $dcstate (mut i32) (i32.const 0)) (global $dclicks (mut i32) (i32.const 0))

(func $G_ClearInput (memory.fill (i32.const @gamekeys) (i32.const 0) (i32.const 256))
  (global.set $mousex (i32.const 0)) (global.set $mousey (i32.const 0)) (global.set $mousebuttons (i32.const 0)) (global.set $sendpause (i32.const 0)))
(func $held (param $k i32) (result i32) (i32.load8_u offset=@gamekeys (local.get $k)))
(func $axis (param $plus i32) (param $minus i32) (param $v i32) (result i32)
  (i32.mul (local.get $v) (i32.sub (call $held (local.get $plus)) (call $held (local.get $minus)))))

(func $G_BuildTiccmd (local $strafe i32) (local $speed i32) (local $fwd i32) (local $side i32) (local $turn i32) (local $b i32) (local $i i32)
  (local.set $strafe (i32.or (call $held (i32.const 184)) (i32.and (i32.shr_u (global.get $mousebuttons) (i32.const 1)) (i32.const 1))))
  (local.set $speed (call $held (i32.const 182)))
  (global.set $turnheld (select (i32.add (global.get $turnheld) (i32.const 1)) (i32.const 0) (i32.or (call $held (i32.const @KEY_RIGHT)) (call $held (i32.const @KEY_LEFT)))))
  (if (local.get $strafe) (then (local.set $side (call $axis (i32.const @KEY_RIGHT) (i32.const @KEY_LEFT) (select (i32.const 40) (i32.const 24) (local.get $speed)))))
  (else (local.set $turn (call $axis (i32.const @KEY_LEFT) (i32.const @KEY_RIGHT)
    (select (i32.const 320) (select (i32.const 1280) (i32.const 640) (local.get $speed)) (i32.lt_s (global.get $turnheld) (i32.const 6)))))))
  (local.set $fwd (call $axis (i32.const @KEY_UP) (i32.const @KEY_DOWN) (select (i32.const 50) (i32.const 25) (local.get $speed))))
  (local.set $side (i32.add (local.get $side) (call $axis (i32.const 46) (i32.const 44) (select (i32.const 40) (i32.const 24) (local.get $speed)))))
  (local.set $b (i32.or (call $held (i32.const 157)) (i32.and (global.get $mousebuttons) (i32.const 1))))
  (if (call $held (i32.const 32)) (then (local.set $b (i32.or (local.get $b) (i32.const 2))) (global.set $dclicks (i32.const 0))))
  (block $e (loop $l
    (if (call $held (i32.add (local.get $i) (i32.const 49))) (then (local.set $b (i32.or (local.get $b) (i32.or (i32.const 4) (i32.shl (local.get $i) (i32.const 3))))) (br $e)))
    (br_if $l (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (i32.const 8)))))
  ;; third mouse button: forward, double click = use
  (local.set $i (i32.and (i32.shr_u (global.get $mousebuttons) (i32.const 2)) (i32.const 1)))
  (if (local.get $i) (then (local.set $fwd (i32.add (local.get $fwd) (select (i32.const 50) (i32.const 25) (local.get $speed))))))
  (if (i32.and (i32.ne (local.get $i) (global.get $dcstate)) (i32.gt_s (global.get $dctime) (i32.const 1))) (then
    (global.set $dcstate (local.get $i)) (global.set $dclicks (i32.add (global.get $dclicks) (local.get $i)))
    (if (i32.eq (global.get $dclicks) (i32.const 2)) (then (local.set $b (i32.or (local.get $b) (i32.const 2))) (global.set $dclicks (i32.const 0))) (else (global.set $dctime (i32.const 0)))))
  (else (global.set $dctime (i32.add (global.get $dctime) (i32.const 1)))
    (if (i32.gt_s (global.get $dctime) (i32.const 20)) (then (global.set $dclicks (i32.const 0)) (global.set $dcstate (i32.const 0))))))
  (local.set $fwd (i32.add (local.get $fwd) (global.get $mousey)))
  (if (local.get $strafe) (then (local.set $side (i32.add (local.get $side) (i32.shl (global.get $mousex) (i32.const 1)))))
    (else (local.set $turn (i32.sub (local.get $turn) (i32.shl (global.get $mousex) (i32.const 3))))))
  (global.set $mousex (i32.const 0)) (global.set $mousey (i32.const 0))
  (if (global.get $sendpause) (then (global.set $sendpause (i32.const 0)) (local.set $b (i32.const 129))))
  (i32.store offset=@lcmd.fwd (i32.const @livecmd) (call $clamp (local.get $fwd) (i32.const 50))) (i32.store offset=@lcmd.side (i32.const @livecmd) (call $clamp (local.get $side) (i32.const 50)))
  (i32.store offset=@lcmd.turn (i32.const @livecmd) (i32.extend16_s (local.get $turn))) (i32.store offset=@lcmd.buttons (i32.const @livecmd) (local.get $b)))

;; event entry points for the host: key codes of chapter 01 section 1.3
(func (export "key") (param $down i32) (param $k i32)
  (if (local.get $down) (then (if (call $M_Responder (local.get $k)) (then (return)))))
  (call $G_Key (local.get $down) (local.get $k)))
(func (export "mouse") (param $buttons i32) (param $dx i32) (param $dy i32)
  (if (global.get $menuactive) (then (return)))
  (global.set $mousebuttons (local.get $buttons))
  (global.set $mousex (i32.add (global.get $mousex) (i32.div_s (i32.mul (local.get $dx) (i32.add (global.get $mousesens) (i32.const 5))) (i32.const 10))))
  (global.set $mousey (i32.add (global.get $mousey) (i32.div_s (i32.mul (local.get $dy) (i32.add (global.get $mousesens) (i32.const 5))) (i32.const 10)))))

(func $G_Key (param $down i32) (param $k i32)
  (if (i32.and (i32.eqz (global.get $gameaction)) (i32.and (i32.eqz (global.get $singledemo)) (i32.or (global.get $demoplayback) (i32.eq (global.get $gamestate) (i32.const @GS_DEMOSCREEN))))) (then
    (if (local.get $down) (then (call $M_StartControlPanel))) (return)))
  (if (i32.eq (global.get $gamestate) (i32.const @GS_LEVEL)) (then
    (if (local.get $down) (then
      (if (i32.eq (local.get $k) (i32.const 13)) (then (global.set $message_on (i32.const 1)) (global.set $message_counter (i32.const 140)) (return)))
      (if (i32.eqz (global.get $netgame)) (then (call $ST_Cheats (local.get $k))))))
    (if (call $AM_Responder (local.get $down) (local.get $k)) (then (return)))))
  (if (i32.and (i32.eq (global.get $gamestate) (i32.const @GS_FINALE)) (local.get $down)) (then (if (call $F_CastResponder) (then (return)))))
  (if (i32.and (local.get $down) (i32.eq (local.get $k) (i32.const 255))) (then (global.set $sendpause (i32.const 1)) (return)))
  (if (i32.lt_u (local.get $k) (i32.const 256)) (then (i32.store8 offset=@gamekeys (local.get $k) (local.get $down)))))

;; ---------------------------------------------------------------- cheats: text, then byte 11 = number of parameters
(data (i32.const @cheatseq)
  "iddqd\00\00\00\00\00\00\00" "idfa\00\00\00\00\00\00\00\00" "idkfa\00\00\00\00\00\00\00" "idmus\00\00\00\00\00\00\02" "idspispopd\00\00" "idclip\00\00\00\00\00\00"
  "idbeholdv\00\00\00" "idbeholds\00\00\00" "idbeholdi\00\00\00" "idbeholdr\00\00\00" "idbeholda\00\00\00" "idbeholdl\00\00\00"
  "idbehold\00\00\00\00" "idchoppers\00\00" "idclev\00\00\00\00\00\02" "iddt\00\00\00\00\00\00\00\00")
(func $cheat (param $i i32) (param $k i32) (result i32) (local $s i32) (local $c i32) (local $cp i32) (local $len i32)
  (local.set $s (i32.add (i32.const @cheatseq) (i32.mul (local.get $i) (i32.const 12)))) (local.set $cp (i32.add (i32.const @cheatcur) (i32.shl (local.get $i) (i32.const 2))))
  (loop $l (br_if $l (i32.load8_u (i32.add (local.get $s) (local.tee $len (i32.add (local.get $len) (i32.const 1)))))))
  (local.set $c (i32.load (local.get $cp)))
  (if (i32.ge_u (local.get $c) (local.get $len))
    (then (i32.store offset=@cheatparam (i32.shl (i32.sub (local.get $c) (local.get $len)) (i32.const 2)) (local.get $k)) (local.set $c (i32.add (local.get $c) (i32.const 1))))
    (else (local.set $c (select (i32.add (local.get $c) (i32.const 1)) (i32.const 0) (i32.eq (local.get $k) (i32.load8_u (i32.add (local.get $s) (local.get $c))))))))
  (local.set $k (i32.eq (local.get $c) (i32.add (local.get $len) (i32.load8_u offset=11 (local.get $s)))))
  (i32.store (local.get $cp) (select (i32.const 0) (local.get $c) (local.get $k)))
  (local.get $k))
(func $cheatnum (param $base i32) (param $mul i32) (result i32)
  (i32.add (i32.mul (i32.sub (i32.load offset=@cheatparam (i32.const 0)) (local.get $base)) (local.get $mul)) (i32.sub (i32.load offset=@cheatparam (i32.const 4)) (local.get $base))))
(func $giveall (param $p i32) (local $i i32)
  (i32.store offset=@pl.armorpoints (local.get $p) (i32.const 200)) (i32.store offset=@pl.armortype (local.get $p) (i32.const 2))
  (loop $l (i32.store offset=@pl.weaponowned (i32.add (local.get $p) (local.get $i)) (i32.const 1)) (br_if $l (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 4))) (i32.const 36))))
  (memory.copy (i32.add (local.get $p) (i32.const @pl.ammo)) (i32.add (local.get $p) (i32.const @pl.maxammo)) (i32.const 16)))

(func $ST_Cheats (param $k i32) (local $p i32) (local $m i32) (local $i i32) (local $n i32) (local $o i32)
  (local.set $p (call $cplayer)) (local.set $m (i32.load offset=@pl.mo (local.get $p)))
  (block $chain
    (if (call $cheat (i32.const 0) (local.get $k)) (then
      (i32.store offset=@pl.cheats (local.get $p) (i32.xor (i32.load offset=@pl.cheats (local.get $p)) (i32.const 2)))
      (if (i32.and (i32.load offset=@pl.cheats (local.get $p)) (i32.const 2))
        (then (i32.store offset=@mo.health (local.get $m) (i32.const 100)) (i32.store offset=@pl.health (local.get $p) (i32.const 100)) (call $setmsg (local.get $p) (i32.const @STR_STSTR_DQDON)))
        (else (call $setmsg (local.get $p) (i32.const @STR_STSTR_DQDOFF)))) (br $chain)))
    (if (call $cheat (i32.const 1) (local.get $k)) (then (call $giveall (local.get $p)) (call $setmsg (local.get $p) (i32.const @STR_STSTR_FAADDED)) (br $chain)))
    (if (call $cheat (i32.const 2) (local.get $k)) (then (call $giveall (local.get $p))
      (loop $l (i32.store offset=@pl.cards (i32.add (local.get $p) (local.get $i)) (i32.const 1)) (br_if $l (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 4))) (i32.const 24))))
      (call $setmsg (local.get $p) (i32.const @STR_STSTR_KFAADDED)) (br $chain)))
    (if (call $cheat (i32.const 3) (local.get $k)) (then
      (local.set $n (if (result i32) (call $iscom) (then (call $cheatnum (i32.const 48) (i32.const 10))) (else (call $cheatnum (i32.const 49) (i32.const 9)))))
      (if (i32.gt_u (local.get $n) (select (i32.const 35) (i32.const 31) (call $iscom))) (then (call $setmsg (local.get $p) (i32.const @STR_STSTR_NOMUS)))
        (else (call $setmsg (local.get $p) (i32.const @STR_STSTR_MUS))
          (call $S_ChangeMusic (i32.add (local.get $n) (select (i32.sub (i32.const @mus_runnin) (i32.const 1)) (i32.const @mus_e1m1) (call $iscom))) (i32.const 1)))) (br $chain)))
    (if (if (result i32) (call $cheat (i32.const 4) (local.get $k)) (then (i32.const 1)) (else (call $cheat (i32.const 5) (local.get $k)))) (then
      (i32.store offset=@pl.cheats (local.get $p) (i32.xor (i32.load offset=@pl.cheats (local.get $p)) (i32.const 1)))
      (call $setmsg (local.get $p) (select (i32.const @STR_STSTR_NCON) (i32.const @STR_STSTR_NCOFF) (i32.and (i32.load offset=@pl.cheats (local.get $p)) (i32.const 1)))))))
  (local.set $i (i32.const 0))
  (loop $l
    (if (call $cheat (i32.add (local.get $i) (i32.const 6)) (local.get $k)) (then
      (local.set $o (i32.add (i32.add (local.get $p) (i32.const @pl.powers)) (i32.shl (local.get $i) (i32.const 2))))
      (if (i32.eqz (i32.load (local.get $o))) (then (drop (call $P_GivePower (local.get $p) (local.get $i))))
        (else (i32.store (local.get $o) (i32.ne (local.get $i) (i32.const @pw_strength)))))
      (call $setmsg (local.get $p) (i32.const @STR_STSTR_BEHOLDX))))
    (br_if $l (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (i32.const 6))))
  (block $chain
    (if (call $cheat (i32.const 12) (local.get $k)) (then (call $setmsg (local.get $p) (i32.const @STR_STSTR_BEHOLD)) (br $chain)))
    (if (call $cheat (i32.const 13) (local.get $k)) (then
      (i32.store offset=@pl.chainsaw (local.get $p) (i32.const 1)) (i32.store offset=@pl.powers (local.get $p) (i32.const 1)) (call $setmsg (local.get $p) (i32.const @STR_STSTR_CHOPPERS)) (br $chain))))
  (if (call $cheat (i32.const 14) (local.get $k)) (then
    (local.set $i (i32.sub (i32.load offset=@cheatparam (i32.const 0)) (i32.const 48))) (local.set $n (i32.sub (i32.load offset=@cheatparam (i32.const 4)) (i32.const 48)))
    (if (call $iscom) (then (local.set $n (i32.add (i32.mul (local.get $i) (i32.const 10)) (local.get $n))) (local.set $i (i32.const 1))))
    (if (i32.or (i32.lt_s (local.get $i) (i32.const 1)) (i32.lt_s (local.get $n) (i32.const 1))) (then (return)))
    (if (i32.gt_s (local.get $n) (select (i32.const 32) (i32.const 9) (call $iscom))) (then (return)))
    (if (i32.gt_s (local.get $i) (select (i32.const 4) (select (i32.const 1) (i32.const 3) (i32.eqz (global.get $gamemode))) (i32.eq (global.get $gamemode) (i32.const @retail)))) (then (return)))
    (call $setmsg (local.get $p) (i32.const @STR_STSTR_CLEV)) (call $G_DeferedInitNew (global.get $gameskill) (local.get $i) (local.get $n)))))
