;; ===================================================================
;; Menus (m_menu). Savegames are not implemented: load/save items only play the "oof" sound.
;; menuhdr: bytes {items, previous, x:u16, y, lastOn, -, -}; menuitems: 8 x {name:8, hotkey, status, -, -} per menu
;; ===================================================================
(data (i32.const @menuhdr) "\06\ff\61\00\40\00\00\00\04\00\30\00\3f\00\00\00\05\01\30\00\3f\02\00\00\08\00\3c\00\25\00\00\00\04\03\50\00\40\00\00\00\01\00\18\01\b9\00\00\00\01\05\4a\01\af\00\00\00")
(data (i32.const @menuitems) "\4d\5f\4e\47\41\4d\45\00\6e\01\00\00\4d\5f\4f\50\54\49\4f\4e\6f\01\00\00\4d\5f\4c\4f\41\44\47\00\6c\01\00\00\4d\5f\53\41\56\45\47\00\73\01\00\00\4d\5f\52\44\54\48\49\53\72\01\00\00\4d\5f\51\55\49\54\47\00\71\01\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\4d\5f\45\50\49\31\00\00\6b\01\00\00\4d\5f\45\50\49\32\00\00\74\01\00\00\4d\5f\45\50\49\33\00\00\69\01\00\00\4d\5f\45\50\49\34\00\00\74\01\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\4d\5f\4a\4b\49\4c\4c\00\69\01\00\00\4d\5f\52\4f\55\47\48\00\68\01\00\00\4d\5f\48\55\52\54\00\00\68\01\00\00\4d\5f\55\4c\54\52\41\00\75\01\00\00\4d\5f\4e\4d\41\52\45\00\6e\01\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\4d\5f\45\4e\44\47\41\4d\65\01\00\00\4d\5f\4d\45\53\53\47\00\6d\01\00\00\4d\5f\44\45\54\41\49\4c\67\01\00\00\4d\5f\53\43\52\4e\53\5a\73\02\00\00\00\00\00\00\00\00\00\00\00\ff\00\00\4d\5f\4d\53\45\4e\53\00\6d\02\00\00\00\00\00\00\00\00\00\00\00\ff\00\00\4d\5f\53\56\4f\4c\00\00\73\01\00\00\4d\5f\53\46\58\56\4f\4c\73\02\00\00\00\00\00\00\00\00\00\00\00\ff\00\00\4d\5f\4d\55\53\56\4f\4c\6d\02\00\00\00\00\00\00\00\00\00\00\00\ff\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\01\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\01\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00")
(global $menuactive (mut i32) (i32.const 0)) (global $curmenu (mut i32) (i32.const 0)) (global $itemon (mut i32) (i32.const 0)) (global $skull (mut i32) (i32.const 0)) (global $skullcnt (mut i32) (i32.const 10))
(global $epi (mut i32) (i32.const 0)) (global $msg (mut i32) (i32.const 0)) (global $msgroutine (mut i32) (i32.const 0)) (global $msginput (mut i32) (i32.const 0)) (global $msgmenu (mut i32) (i32.const 0))

(func $mh (param $m i32) (result i32) (i32.add (i32.const @menuhdr) (i32.shl (local.get $m) (i32.const 3))))
(func $mi (param $m i32) (param $i i32) (result i32) (i32.add (i32.const @menuitems) (i32.add (i32.mul (local.get $m) (i32.const 96)) (i32.mul (local.get $i) (i32.const 12)))))
(func $mcount (result i32) (i32.load8_u (call $mh (global.get $curmenu))))
(func $setmenu (param $m i32) (global.set $curmenu (local.get $m)) (global.set $itemon (i32.load8_u offset=5 (call $mh (local.get $m)))))
(func $saveon (i32.store8 offset=5 (call $mh (global.get $curmenu)) (global.get $itemon)))

(func $M_Init
  (if (call $iscom) (then
    (i64.store (call $mi (i32.const @MN_MAIN) (i32.const 4)) (i64.load (call $mi (i32.const @MN_MAIN) (i32.const 5)))) (i32.store offset=8 (call $mi (i32.const @MN_MAIN) (i32.const 4)) (i32.load offset=8 (call $mi (i32.const @MN_MAIN) (i32.const 5))))
    (i32.store8 (call $mh (i32.const @MN_MAIN)) (i32.const 5)) (i32.store8 offset=4 (call $mh (i32.const @MN_MAIN)) (i32.const 72))
    (i32.store8 offset=1 (call $mh (i32.const @MN_NEW)) (i32.const @MN_MAIN)) (i32.store16 offset=2 (call $mh (i32.const @MN_READ1)) (i32.const 330)) (i32.store8 offset=4 (call $mh (i32.const @MN_READ1)) (i32.const 165))))
  (if (i32.ne (global.get $gamemode) (i32.const @retail)) (then (i32.store8 (call $mh (i32.const @MN_EPI)) (i32.const 3)))))

(func $M_Ticker (global.set $skullcnt (i32.sub (global.get $skullcnt) (i32.const 1)))
  (if (i32.le_s (global.get $skullcnt) (i32.const 0)) (then (global.set $skull (i32.xor (global.get $skull) (i32.const 1))) (global.set $skullcnt (i32.const 8)))))
(func $M_StartControlPanel (if (global.get $menuactive) (then (return))) (global.set $menuactive (i32.const 1)) (call $setmenu (i32.const @MN_MAIN)) (memory.fill (i32.const @gamekeys) (i32.const 0) (i32.const 256)))
(func $M_StartMessage (param $s i32) (param $routine i32) (param $input i32)
  (global.set $msgmenu (global.get $menuactive)) (global.set $msg (local.get $s)) (global.set $msgroutine (local.get $routine)) (global.set $msginput (local.get $input)) (global.set $menuactive (i32.const 1)))

(func $M_SizeDisplay (param $c i32)
  (local.set $c (i32.add (global.get $screenblocks) (select (i32.const 1) (i32.const -1) (local.get $c))))
  (if (i32.lt_u (i32.sub (local.get $c) (i32.const 3)) (i32.const 9)) (then (global.set $screenblocks (local.get $c)) (global.set $setsizeneeded (i32.const 1)))))
(func $step (param $v i32) (param $c i32) (param $max i32) (result i32)
  (call $max (i32.const 0) (call $min (local.get $max) (i32.add (local.get $v) (select (i32.const 1) (i32.const -1) (local.get $c))))))
(func $M_ChangeDetail (global.set $detaillevel (i32.xor (global.get $detaillevel) (i32.const 1))) (global.set $setsizeneeded (i32.const 1))
  (call $cmsg (select (i32.const @STR_DETAILLO) (i32.const @STR_DETAILHI) (global.get $detaillevel))))
(func $M_ChangeMessages (global.set $showmessages (i32.xor (global.get $showmessages) (i32.const 1)))
  (call $cmsg (select (i32.const @STR_MSGON) (i32.const @STR_MSGOFF) (global.get $showmessages))) (global.set $message_force (i32.const 1)))
(func $M_EndGame (if (i32.eqz (global.get $usergame)) (then (call $uisound (i32.const @sfx_oof)) (return)))
  (call $M_StartMessage (call $str (i32.const @STR_ENDGAME)) (i32.const @MR_ENDGAME) (i32.const 1)))
(func $M_Quit (local $p i32)
  (local.set $p (call $copystr (i32.const @msgbuf) (call $str (i32.const @STR_QUITMSG)))) (i32.store16 (local.get $p) (i32.const 0x0a0a))
  (drop (call $copystr (i32.add (local.get $p) (i32.const 2)) (call $str (i32.const @STR_DOSY)))) (call $M_StartMessage (i32.const @msgbuf) (i32.const @MR_QUIT) (i32.const 1)))
(func $startskill (param $s i32) (call $G_DeferedInitNew (local.get $s) (i32.add (global.get $epi) (i32.const 1)) (i32.const 1)) (global.set $menuactive (i32.const 0)))

;; c: item index for normal items, 0/1 for sliders
(func $mroutine (param $item i32) (param $c i32) (local $m i32)
  (local.set $m (global.get $curmenu))
  (if (i32.eq (local.get $m) (i32.const @MN_MAIN)) (then
    (if (i32.and (i32.eq (local.get $item) (i32.const 4)) (call $iscom)) (then (local.set $item (i32.const 5))))
    (if (i32.eqz (local.get $item)) (then (call $setmenu (select (i32.const @MN_NEW) (i32.const @MN_EPI) (call $iscom))) (return)))
    (if (i32.eq (local.get $item) (i32.const 1)) (then (call $setmenu (i32.const @MN_OPT)) (return)))
    (if (i32.eq (local.get $item) (i32.const 4)) (then (call $setmenu (i32.const @MN_READ1)) (return)))
    (if (i32.eq (local.get $item) (i32.const 5)) (then (call $M_Quit) (return)))
    (call $uisound (i32.const @sfx_oof)) (return)))
  (if (i32.eq (local.get $m) (i32.const @MN_EPI)) (then
    (if (i32.and (i32.eq (global.get $gamemode) (i32.const @shareware)) (i32.ne (local.get $c) (i32.const 0))) (then (call $M_StartMessage (call $str (i32.const @STR_SWSTRING)) (i32.const 0) (i32.const 0)) (call $setmenu (i32.const @MN_READ1)) (return)))
    (global.set $epi (local.get $c)) (call $setmenu (i32.const @MN_NEW)) (return)))
  (if (i32.eq (local.get $m) (i32.const @MN_NEW)) (then
    (if (i32.eq (local.get $c) (i32.const 4)) (then (call $M_StartMessage (call $str (i32.const @STR_NIGHTMARE)) (i32.const @MR_NIGHTMARE) (i32.const 1)) (return)))
    (call $startskill (local.get $c)) (return)))
  (if (i32.eq (local.get $m) (i32.const @MN_OPT)) (then
    (if (i32.eqz (local.get $item)) (then (call $M_EndGame)))
    (if (i32.eq (local.get $item) (i32.const 1)) (then (call $M_ChangeMessages)))
    (if (i32.eq (local.get $item) (i32.const 2)) (then (call $M_ChangeDetail)))
    (if (i32.eq (local.get $item) (i32.const 3)) (then (call $M_SizeDisplay (local.get $c))))
    (if (i32.eq (local.get $item) (i32.const 5)) (then (global.set $mousesens (call $step (global.get $mousesens) (local.get $c) (i32.const 9)))))
    (if (i32.eq (local.get $item) (i32.const 7)) (then (call $setmenu (i32.const @MN_SOUND)))) (return)))
  (if (i32.eq (local.get $m) (i32.const @MN_SOUND)) (then
    (if (local.get $item) (then (global.set $musicvolume (call $step (global.get $musicvolume) (local.get $c) (i32.const 15))))
      (else (global.set $sfxvolume (call $step (global.get $sfxvolume) (local.get $c) (i32.const 15))))) (return)))
  (call $setmenu (select (i32.const @MN_READ2) (i32.const @MN_MAIN) (i32.and (i32.eq (local.get $m) (i32.const @MN_READ1)) (i32.eqz (call $iscom))))))

(func $panel (param $m i32) (call $M_StartControlPanel) (global.set $curmenu (local.get $m)) (global.set $itemon (i32.const 0)))
;; keydown; returns 1 if eaten
(func $M_Responder (param $k i32) (result i32) (local $r i32) (local $it i32) (local $st i32) (local $i i32) (local $n i32)
  (if (global.get $msg) (then
    (if (i32.and (global.get $msginput) (i32.eqz (i32.or (i32.or (i32.eq (local.get $k) (i32.const 32)) (i32.eq (local.get $k) (i32.const 27))) (i32.or (i32.eq (local.get $k) (i32.const 110)) (i32.eq (local.get $k) (i32.const 121)))))) (then (return (i32.const 0))))
    (global.set $menuactive (global.get $msgmenu)) (global.set $msg (i32.const 0)) (local.set $r (global.get $msgroutine))
    (if (i32.eq (local.get $k) (i32.const 121)) (then
      (if (i32.eq (local.get $r) (i32.const @MR_NIGHTMARE)) (then (call $startskill (i32.const 4))))
      (if (i32.or (i32.eq (local.get $r) (i32.const @MR_ENDGAME)) (i32.eq (local.get $r) (i32.const @MR_QUIT))) (then (call $saveon) (call $D_StartTitle)))))
    (global.set $menuactive (i32.const 0)) (call $uisound (i32.const @sfx_swtchx)) (return (i32.const 1))))
  (if (i32.eqz (global.get $menuactive)) (then
    (if (i32.or (i32.eq (local.get $k) (i32.const 45)) (i32.eq (local.get $k) (i32.const 61))) (then
      (if (global.get $automapactive) (then (return (i32.const 0))))
      (call $M_SizeDisplay (i32.eq (local.get $k) (i32.const 61))) (call $uisound (i32.const @sfx_stnmov)) (return (i32.const 1))))
    (if (i32.eq (local.get $k) (i32.const 215)) (then                                       ;; F11
      (global.set $usegamma (i32.rem_u (i32.add (global.get $usegamma) (i32.const 1)) (i32.const 5))) (global.set $curpal (i32.const 0))
      (call $cmsg (i32.add (i32.const @STR_GAMMALVL0) (global.get $usegamma))) (return (i32.const 1))))
    (if (i32.eq (local.get $k) (i32.const 27)) (then (call $M_StartControlPanel) (call $uisound (i32.const @sfx_swtchn)) (return (i32.const 1))))
    (local.set $i (i32.sub (local.get $k) (i32.const 186)))                                 ;; F1 = 1 .. F10 = 10
    (if (i32.gt_u (i32.sub (local.get $i) (i32.const 1)) (i32.const 9)) (then (return (i32.const 0))))
    (call $uisound (i32.const @sfx_swtchn))
    (if (i32.eq (local.get $i) (i32.const 1)) (then (call $panel (select (i32.const @MN_READ2) (i32.const @MN_READ1) (i32.eq (global.get $gamemode) (i32.const @retail))))))
    (if (i32.eq (local.get $i) (i32.const 4)) (then (call $panel (i32.const @MN_SOUND))))
    (if (i32.eq (local.get $i) (i32.const 5)) (then (call $M_ChangeDetail)))
    (if (i32.eq (local.get $i) (i32.const 7)) (then (call $M_EndGame)))
    (if (i32.eq (local.get $i) (i32.const 8)) (then (call $M_ChangeMessages)))
    (if (i32.eq (local.get $i) (i32.const 10)) (then (call $M_Quit)))
    (return (i32.const 1))))
  (local.set $n (call $mcount)) (local.set $it (call $mi (global.get $curmenu) (global.get $itemon))) (local.set $st (i32.load8_u offset=9 (local.get $it)))
  (if (i32.or (i32.eq (local.get $k) (i32.const @KEY_DOWN)) (i32.eq (local.get $k) (i32.const @KEY_UP))) (then
    (loop $l
      (global.set $itemon (i32.rem_u (i32.add (global.get $itemon) (select (i32.const 1) (i32.sub (local.get $n) (i32.const 1)) (i32.eq (local.get $k) (i32.const @KEY_DOWN)))) (local.get $n)))
      (call $uisound (i32.const @sfx_pstop))
      (br_if $l (i32.eq (i32.load8_u offset=9 (call $mi (global.get $curmenu) (global.get $itemon))) (i32.const 255)))) (return (i32.const 1))))
  (if (i32.or (i32.eq (local.get $k) (i32.const @KEY_LEFT)) (i32.eq (local.get $k) (i32.const @KEY_RIGHT))) (then
    (if (i32.eq (local.get $st) (i32.const 2)) (then (call $uisound (i32.const @sfx_stnmov)) (call $mroutine (global.get $itemon) (i32.eq (local.get $k) (i32.const @KEY_RIGHT))))) (return (i32.const 1))))
  (if (i32.eq (local.get $k) (i32.const 13)) (then
    (call $saveon)
    (if (i32.eq (local.get $st) (i32.const 2)) (then (call $mroutine (global.get $itemon) (i32.const 1)) (call $uisound (i32.const @sfx_stnmov)))
      (else (call $mroutine (global.get $itemon) (global.get $itemon)) (call $uisound (i32.const @sfx_pistol)))) (return (i32.const 1))))
  (if (i32.eq (local.get $k) (i32.const 27)) (then (call $saveon) (global.set $menuactive (i32.const 0)) (call $uisound (i32.const @sfx_swtchx)) (return (i32.const 1))))
  (if (i32.eq (local.get $k) (i32.const 127)) (then (call $saveon)
    (local.set $i (i32.load8_u offset=1 (call $mh (global.get $curmenu)))) (if (i32.ne (local.get $i) (i32.const 255)) (then (call $setmenu (local.get $i)) (call $uisound (i32.const @sfx_swtchn)))) (return (i32.const 1))))
  (local.set $i (i32.const 1))
  (loop $l
    (local.set $r (i32.rem_u (i32.add (global.get $itemon) (local.get $i)) (local.get $n)))
    (if (i32.eq (i32.load8_u offset=8 (call $mi (global.get $curmenu) (local.get $r))) (local.get $k)) (then (global.set $itemon (local.get $r)) (call $uisound (i32.const @sfx_pstop)) (return (i32.const 1))))
    (br_if $l (i32.le_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (local.get $n))))
  (i32.const 0))

(func $thermo (param $x i32) (param $y i32) (param $w i32) (param $dot i32) (local $k i32)
  (call $lumppatch (local.get $x) (local.get $y) (i64.const @'M_THERML')) (local.set $x (i32.add (local.get $x) (i32.const 8)))
  (loop $l (call $lumppatch (i32.add (local.get $x) (i32.shl (local.get $k) (i32.const 3))) (local.get $y) (i64.const @'M_THERMM')) (br_if $l (i32.lt_s (local.tee $k (i32.add (local.get $k) (i32.const 1))) (local.get $w))))
  (call $lumppatch (i32.add (local.get $x) (i32.shl (local.get $w) (i32.const 3))) (local.get $y) (i64.const @'M_THERMR')) (call $lumppatch (i32.add (local.get $x) (i32.shl (local.get $dot) (i32.const 3))) (local.get $y) (i64.const @'M_THERMO')))

(func $M_Drawer (local $s i32) (local $y i32) (local $m i32) (local $i i32) (local $x i32) (local $h i32) (local $n i64)
  (global.set $inhelpscreens (i32.const 0))
  (if (global.get $msg) (then
    (local.set $s (global.get $msg)) (local.set $h (call $fontheight)) (local.set $i (i32.const 1))
    (loop $l (if (i32.load8_u (local.get $s)) (then (local.set $i (i32.add (local.get $i) (i32.eq (i32.load8_u (local.get $s)) (i32.const 10)))) (local.set $s (i32.add (local.get $s) (i32.const 1))) (br $l))))
    (local.set $y (i32.sub (i32.const 100) (i32.div_s (i32.mul (local.get $h) (local.get $i)) (i32.const 2)))) (local.set $s (global.get $msg))
    (loop $l
      (call $writetext (i32.sub (i32.const 160) (i32.div_s (call $M_StringWidth (local.get $s) (i32.const 1)) (i32.const 2))) (local.get $y) (local.get $s) (i32.const 80) (i32.const 0))
      (local.set $y (i32.add (local.get $y) (local.get $h)))
      (loop $k (if (i32.and (i32.ne (i32.load8_u (local.get $s)) (i32.const 0)) (i32.ne (i32.load8_u (local.get $s)) (i32.const 10))) (then (local.set $s (i32.add (local.get $s) (i32.const 1))) (br $k))))
      (if (i32.load8_u (local.get $s)) (then (local.set $s (i32.add (local.get $s) (i32.const 1))) (br $l))))
    (return)))
  (if (i32.eqz (global.get $menuactive)) (then (return)))
  (local.set $m (global.get $curmenu))
  (if (i32.eq (local.get $m) (i32.const @MN_MAIN)) (then (call $lumppatch (i32.const 94) (i32.const 2) (i64.const @'M_DOOM'))))
  (if (i32.eq (local.get $m) (i32.const @MN_EPI)) (then (call $lumppatch (i32.const 54) (i32.const 38) (i64.const @'M_EPISOD'))))
  (if (i32.eq (local.get $m) (i32.const @MN_NEW)) (then (call $lumppatch (i32.const 96) (i32.const 14) (i64.const @'M_NEWG')) (call $lumppatch (i32.const 54) (i32.const 38) (i64.const @'M_SKILL'))))
  (if (i32.eq (local.get $m) (i32.const @MN_OPT)) (then
    (call $lumppatch (i32.const 108) (i32.const 15) (i64.const @'M_OPTTTL')) (call $lumppatch (i32.const 235) (i32.const 69) (select (i64.const @'M_GDLOW') (i64.const @'M_GDHIGH') (global.get $detaillevel)))
    (call $lumppatch (i32.const 180) (i32.const 53) (select (i64.const @'M_MSGON') (i64.const @'M_MSGOFF') (global.get $showmessages)))
    (call $thermo (i32.const 60) (i32.const 133) (i32.const 10) (global.get $mousesens)) (call $thermo (i32.const 60) (i32.const 101) (i32.const 9) (i32.sub (global.get $screenblocks) (i32.const 3)))))
  (if (i32.eq (local.get $m) (i32.const @MN_SOUND)) (then
    (call $lumppatch (i32.const 60) (i32.const 38) (i64.const @'M_SVOL')) (call $thermo (i32.const 80) (i32.const 80) (i32.const 16) (global.get $sfxvolume)) (call $thermo (i32.const 80) (i32.const 112) (i32.const 16) (global.get $musicvolume))))
  (if (i32.eq (local.get $m) (i32.const @MN_READ1)) (then (global.set $inhelpscreens (i32.const 1)) (call $lumppatch (i32.const 0) (i32.const 0) (select (i64.const @'HELP') (i64.const @'HELP1') (call $iscom)))))
  (if (i32.eq (local.get $m) (i32.const @MN_READ2)) (then (global.set $inhelpscreens (i32.const 1)) (call $lumppatch (i32.const 0) (i32.const 0) (select (i64.const @'CREDIT') (i64.const @'HELP2') (i32.ge_s (global.get $gamemode) (i32.const @commercial))))))
  (local.set $x (i32.load16_u offset=2 (call $mh (local.get $m)))) (local.set $y (i32.load8_u offset=4 (call $mh (local.get $m))))
  (loop $l
    (local.set $n (i64.load (call $mi (local.get $m) (local.get $i))))
    (if (i32.eqz (i64.eqz (local.get $n))) (then (call $lumppatch (local.get $x) (i32.add (local.get $y) (i32.shl (local.get $i) (i32.const 4))) (local.get $n))))
    (br_if $l (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (call $mcount))))
  (call $lumppatch (i32.sub (local.get $x) (i32.const 32)) (i32.add (i32.sub (local.get $y) (i32.const 5)) (i32.shl (global.get $itemon) (i32.const 4))) (select (i64.const @'M_SKULL2') (i64.const @'M_SKULL1') (global.get $skull))))
