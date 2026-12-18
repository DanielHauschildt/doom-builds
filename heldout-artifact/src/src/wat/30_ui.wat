;; ===== 30_ui: title, menus, help, level card, messages, automap, intermission, finale =====
(data (i32.const 0xB000) "CINDERDEEP\00")
(data (i32.const 0xB010) "THE LAST LAMPLIGHTER\00")
(data (i32.const 0xB030) "PRESS ENTER\00")
(data (i32.const 0xB040) "AN ORIGINAL GAME IN HAND-WRITTEN WEBASSEMBLY\00")
(data (i32.const 0xB070) "NEW GAME\00RESUME\00OPTIONS\00HELP\00QUIT TO TITLE\00")
(data (i32.const 0xB0A0) "KINDLING  (GENTLE)\00BLAZE     (NORMAL)\00INFERNO   (HARSH)\00")
(data (i32.const 0xB0E0) "SOUND VOLUME\00MUSIC VOLUME\00BACK\00")
(data (i32.const 0xB100) "CHOOSE YOUR FLAME\00OPTIONS\00PAUSED\00DEMO - PRESS ANY KEY\00")
(data (i32.const 0xB140) "BRAZIER RELIT\00KILLS\00EMBERS\00SECRETS\00TIME\00PRESS ENTER\00")
(data (i32.const 0xB180)
  "MOVE      ARROWS OR W A S D\n"
  "STRAFE    Q E  OR  , .\n"
  "FIRE      CTRL  SPACE  OR CLICK\n"
  "USE       F  OR  ENTER\n"
  "RUN       HOLD SHIFT\n"
  "WEAPONS   1 2 3 4   [ ]  WHEEL\n"
  "MAP       TAB     PAUSE  P\n"
  "MENU      ESC\n\n"
  "USE DOORS, GATES AND THE BRAZIER\n"
  "SHRINE AT THE END OF EACH LEVEL.\n"
  "GATES NEED THEIR EMBER KEY.\00")
(data (i32.const 0xB400)
  "THE FOURTH BRAZIER ROARS TO LIFE.\n\n"
  "ITS LIGHT RUNS DOWN THE OLD SHAFTS\n"
  "AND THE DEEP FALLS SILENT. THE HEAT-\n"
  "SPIRITS SINK BACK INTO THE STONE.\n\n"
  "THE MOUNTAIN SLEEPS AGAIN, AND THE\n"
  "LAST LAMPLIGHTER CLIMBS TOWARD THE\n"
  "DAWN WITH AN EMPTY LANTERN AND A\n"
  "FULL HEART.\n\n"
  "THANK YOU FOR PLAYING CINDERDEEP.\00")
(data (i32.const 0xB600) "HELP\00LEVEL \00")

(global $menu_on (mut i32) (i32.const 0))
(global $menu_page (mut i32) (i32.const 0))   ;; 0 main, 1 skill, 2 options, 3 help
(global $menu_sel (mut i32) (i32.const 0))
(global $vol_sfx (mut i32) (i32.const 12))
(global $vol_mus (mut i32) (i32.const 9))
(global $ui_tic (mut i32) (i32.const 0))
(global $show_map (mut i32) (i32.const 0))
(global $inter_tic (mut i32) (i32.const 0))

;; dark vignette background with drifting embers (title, intermission, finale)
(func $ui_backdrop (param $seed i32)
  (local $y i32) (local $i i32) (local $x i32) (local $yy i32) (local $s i32)
  (local.set $y (i32.const 0))
  (loop $l
    (call $fill_rect (i32.const 0) (local.get $y) (i32.const 320) (i32.const 1)
      (call $C (select (i32.const 15) (i32.const 11) (i32.lt_s (local.get $y) (i32.const 150)))
        (if (result i32) (i32.lt_s (local.get $y) (i32.const 150))
          (then (i32.div_u (local.get $y) (i32.const 40)))
          (else (i32.div_u (i32.sub (local.get $y) (i32.const 150)) (i32.const 14))))))
    (local.set $y (i32.add (local.get $y) (i32.const 1)))
    (br_if $l (i32.lt_s (local.get $y) (i32.const 200))))
  ;; embers: deterministic paths
  (local.set $i (i32.const 0))
  (loop $e
    (local.set $s (call $hash3 (local.get $i) (i32.const 7) (local.get $seed)))
    (local.set $x (i32.rem_u (i32.add (i32.mul (local.get $s) (i32.const 13)) (i32.mul (local.get $i) (i32.const 37))) (i32.const 320)))
    (local.set $yy (i32.sub (i32.const 199) (i32.rem_u (i32.add (i32.mul (global.get $ui_tic) (i32.add (i32.const 1) (i32.and (local.get $s) (i32.const 1)))) (i32.mul (local.get $s) (i32.const 3))) (i32.const 220))))
    (local.set $x (i32.add (local.get $x) (i32.trunc_f64_s (f64.mul (f64.const 6) (call $sin (f64.mul (f64.convert_i32_s (i32.add (global.get $ui_tic) (local.get $s))) (f64.const 0.05)))))))
    (call $pset (local.get $x) (local.get $yy) (call $C (i32.const 11) (i32.add (i32.const 9) (i32.and (local.get $s) (i32.const 6)))))
    (if (i32.and (local.get $s) (i32.const 8)) (then (call $pset (local.get $x) (i32.add (local.get $yy) (i32.const 1)) (call $C (i32.const 3) (i32.const 8)))))
    (local.set $i (i32.add (local.get $i) (i32.const 1)))
    (br_if $e (i32.lt_s (local.get $i) (i32.const 90)))))

(func $ui_title
  (local $col i32)
  (call $ui_backdrop (i32.const 3))
  ;; big title with a glowing outline
  (drop (call $draw_text (i32.const 0xB000) (i32.const 11) (i32.const 49) (call $C (i32.const 11) (i32.const 3)) (i32.const 5)))
  (drop (call $draw_text (i32.const 0xB000) (i32.const 9) (i32.const 47) (call $C (i32.const 11) (i32.const 8)) (i32.const 5)))
  (drop (call $draw_text (i32.const 0xB000) (i32.const 8) (i32.const 45) (call $C (i32.const 4) (i32.const 14)) (i32.const 5)))
  (call $draw_text_center (i32.const 0xB010) (i32.const 92) (call $C (i32.const 14) (i32.const 12)) (i32.const 2))
  (if (i32.lt_u (i32.and (global.get $ui_tic) (i32.const 31)) (i32.const 20)) (then
    (call $draw_text_center (i32.const 0xB030) (i32.const 140) (call $C (i32.const 4) (i32.const 15)) (i32.const 1))))
  (call $draw_text_center (i32.const 0xB040) (i32.const 186) (call $C (i32.const 1) (i32.const 9)) (i32.const 1)))

;; ---- menus ----
(func $menu_count (result i32)
  (if (i32.eqz (global.get $menu_page)) (then (return (i32.const 5))))
  (if (i32.eq (global.get $menu_page) (i32.const 1)) (then (return (i32.const 3))))
  (if (i32.eq (global.get $menu_page) (i32.const 2)) (then (return (i32.const 3))))
  (i32.const 1))
(func $main_item_ptr (param $i i32) (result i32)
  (if (i32.eqz (local.get $i)) (then (return (i32.const 0xB070))))
  (if (i32.eq (local.get $i) (i32.const 1)) (then (return (i32.const 0xB079))))
  (if (i32.eq (local.get $i) (i32.const 2)) (then (return (i32.const 0xB080))))
  (if (i32.eq (local.get $i) (i32.const 3)) (then (return (i32.const 0xB088))))
  (i32.const 0xB08D))
(func $menu_open
  (global.set $menu_on (i32.const 1)) (global.set $menu_page (i32.const 0))
  (global.set $menu_sel (select (i32.const 1) (i32.const 0) (i32.eq (global.get $gamestate) (i32.const 2))))
  (call $snd (i32.const 20)))
(func $menu_item_enabled (param $i i32) (result i32)
  (if (i32.eqz (global.get $menu_page)) (then
    (if (i32.or (i32.eq (local.get $i) (i32.const 1)) (i32.eq (local.get $i) (i32.const 4)))
      (then (return (i32.eq (global.get $gamestate) (i32.const 2)))))))
  (i32.const 1))
;; returns 1 if the key was used
(func $menu_key (param $k i32) (result i32)
  (local $n i32) (local $d i32)
  (local.set $n (call $menu_count))
  (if (i32.or (i32.eq (local.get $k) (i32.const 29)) (i32.eq (local.get $k) (i32.const 1))) (then
    (loop $u
      (global.set $menu_sel (i32.rem_u (i32.add (global.get $menu_sel) (i32.sub (local.get $n) (i32.const 1))) (local.get $n)))
      (br_if $u (i32.eqz (call $menu_item_enabled (global.get $menu_sel)))))
    (call $snd (i32.const 20)) (return (i32.const 1))))
  (if (i32.or (i32.eq (local.get $k) (i32.const 30)) (i32.eq (local.get $k) (i32.const 2))) (then
    (loop $dn
      (global.set $menu_sel (i32.rem_u (i32.add (global.get $menu_sel) (i32.const 1)) (local.get $n)))
      (br_if $dn (i32.eqz (call $menu_item_enabled (global.get $menu_sel)))))
    (call $snd (i32.const 20)) (return (i32.const 1))))
  (if (i32.eq (local.get $k) (i32.const 10)) (then
    (if (global.get $menu_page)
      (then (global.set $menu_page (i32.const 0)) (global.set $menu_sel (i32.const 0)))
      (else (global.set $menu_on (i32.const 0))))
    (call $snd (i32.const 20)) (return (i32.const 1))))
  ;; options: left/right change volume
  (if (i32.eq (global.get $menu_page) (i32.const 2)) (then
    (local.set $d (i32.const 0))
    (if (i32.eq (local.get $k) (i32.const 3)) (then (local.set $d (i32.const -1))))
    (if (i32.eq (local.get $k) (i32.const 4)) (then (local.set $d (i32.const 1))))
    (if (i32.eq (local.get $k) (i32.const 11)) (then (local.set $d (i32.const 1))))
    (if (i32.and (i32.ne (local.get $d) (i32.const 0)) (i32.lt_s (global.get $menu_sel) (i32.const 2))) (then
      (if (i32.eqz (global.get $menu_sel))
        (then (global.set $vol_sfx (i32.rem_u (i32.add (i32.add (global.get $vol_sfx) (local.get $d)) (i32.const 16)) (i32.const 16))))
        (else (global.set $vol_mus (i32.rem_u (i32.add (i32.add (global.get $vol_mus) (local.get $d)) (i32.const 16)) (i32.const 16)))))
      (call $S_SetVolumes (global.get $vol_sfx) (global.get $vol_mus))
      (call $settings_save)
      (call $snd (i32.const 21)) (return (i32.const 1))))))
  (if (i32.eq (local.get $k) (i32.const 11)) (then
    (call $snd (i32.const 21))
    (if (i32.eqz (global.get $menu_page)) (then
      (if (i32.eqz (global.get $menu_sel)) (then (global.set $menu_page (i32.const 1)) (global.set $menu_sel (i32.const 1)) (return (i32.const 1))))
      (if (i32.eq (global.get $menu_sel) (i32.const 1)) (then (global.set $menu_on (i32.const 0)) (return (i32.const 1))))
      (if (i32.eq (global.get $menu_sel) (i32.const 2)) (then (global.set $menu_page (i32.const 2)) (global.set $menu_sel (i32.const 0)) (return (i32.const 1))))
      (if (i32.eq (global.get $menu_sel) (i32.const 3)) (then (global.set $menu_page (i32.const 3)) (global.set $menu_sel (i32.const 0)) (return (i32.const 1))))
      (global.set $menu_on (i32.const 0)) (call $go_title) (return (i32.const 1))))
    (if (i32.eq (global.get $menu_page) (i32.const 1)) (then
      (global.set $menu_on (i32.const 0))
      (call $start_game (global.get $menu_sel)) (return (i32.const 1))))
    (global.set $menu_page (i32.const 0)) (global.set $menu_sel (i32.const 0))
    (return (i32.const 1))))
  (i32.const 1))
(func $menu_draw
  (local $i i32) (local $n i32) (local $y i32) (local $col i32) (local $p i32) (local $title i32) (local $x i32)
  (call $shade_rect (i32.const 40) (i32.const 30) (i32.const 240) (i32.const 140) (i32.const 22))
  (call $fill_rect (i32.const 40) (i32.const 30) (i32.const 240) (i32.const 1) (call $C (i32.const 3) (i32.const 10)))
  (call $fill_rect (i32.const 40) (i32.const 169) (i32.const 240) (i32.const 1) (call $C (i32.const 3) (i32.const 10)))
  (if (i32.eq (global.get $menu_page) (i32.const 3)) (then
    (call $draw_text_center (i32.const 0xB600) (i32.const 36) (call $C (i32.const 4) (i32.const 14)) (i32.const 2))
    (drop (call $draw_text (i32.const 0xB180) (i32.const 52) (i32.const 58) (call $C (i32.const 14) (i32.const 12)) (i32.const 1)))
    (return)))
  (local.set $title (i32.const 0xB000))
  (if (i32.eq (global.get $menu_page) (i32.const 1)) (then (local.set $title (i32.const 0xB100))))
  (if (i32.eq (global.get $menu_page) (i32.const 2)) (then (local.set $title (i32.const 0xB112))))
  (call $draw_text_center (local.get $title) (i32.const 40) (call $C (i32.const 4) (i32.const 14)) (i32.const 2))
  (local.set $n (call $menu_count))
  (loop $l
    (local.set $y (i32.add (i32.const 72) (i32.mul (local.get $i) (i32.const 18))))
    (local.set $p (call $main_item_ptr (local.get $i)))
    (if (i32.eq (global.get $menu_page) (i32.const 1)) (then
      (local.set $p (i32.add (i32.const 0xB0A0) (i32.mul (local.get $i) (i32.const 19))))))
    (if (i32.eq (global.get $menu_page) (i32.const 2)) (then
      (local.set $p (i32.const 0xB0EE))
      (if (i32.eqz (local.get $i)) (then (local.set $p (i32.const 0xB0E0))))
      (if (i32.eq (local.get $i) (i32.const 1)) (then (local.set $p (i32.const 0xB0ED))))
      (if (i32.eq (local.get $i) (i32.const 2)) (then (local.set $p (i32.const 0xB0FA))))))
    (local.set $col (call $C (i32.const 14) (i32.const 9)))
    (if (i32.eqz (call $menu_item_enabled (local.get $i))) (then (local.set $col (call $C (i32.const 1) (i32.const 5)))))
    (if (i32.eq (local.get $i) (global.get $menu_sel)) (then
      (local.set $col (call $C (i32.const 4) (i32.const 15)))
      (call $draw_sprite_2d (i32.const 63) (i32.const 58) (i32.sub (local.get $y) (i32.const 12)) (f64.const 0.3) (i32.const 0))))
    (local.set $x (call $draw_text_sh (local.get $p) (i32.const 82) (local.get $y) (local.get $col) (i32.const 1)))
    (if (i32.and (i32.eq (global.get $menu_page) (i32.const 2)) (i32.lt_s (local.get $i) (i32.const 2))) (then
      (call $fill_rect (i32.const 180) (i32.add (local.get $y) (i32.const 2)) (i32.const 64) (i32.const 3) (call $C (i32.const 1) (i32.const 3)))
      (call $fill_rect (i32.const 180) (i32.add (local.get $y) (i32.const 2))
        (i32.shl (select (global.get $vol_sfx) (global.get $vol_mus) (i32.eqz (local.get $i))) (i32.const 2)) (i32.const 3) (call $C (i32.const 3) (i32.const 13)))))
    (local.set $i (i32.add (local.get $i) (i32.const 1)))
    (br_if $l (i32.lt_s (local.get $i) (local.get $n)))))

;; ---- in-game overlays ----
(func $ui_messages
  (local $h i32)
  (if (i32.and (i32.ne (global.get $msg_timer) (i32.const 0)) (i32.ne (global.get $msg_ptr) (i32.const 0))) (then
    (drop (call $draw_text_sh (global.get $msg_ptr) (i32.const 4) (i32.const 4) (call $C (i32.const 4) (i32.const 14)) (i32.const 1)))))
  ;; level card
  (if (i32.lt_s (global.get $level_tics) (i32.const 140)) (then
    (local.set $h (call $lvl_hdr (global.get $level)))
    (call $draw_text_center (i32.load offset=12 (local.get $h)) (i32.const 40) (call $C (i32.const 4) (i32.const 15)) (i32.const 2))
    (call $draw_text_center (i32.load offset=40 (local.get $h)) (i32.const 64) (call $C (i32.const 14) (i32.const 12)) (i32.const 1)))))
;; automap: 5 px per cell centered on the player, drawn over the view
(func $ui_automap
  (local $x i32) (local $y i32) (local $c i32) (local $k i32) (local $sx i32) (local $sy i32) (local $col i32) (local $ox i32) (local $oy i32)
  (local $i i32) (local $ax f64) (local $ay f64)
  (call $shade_rect (i32.const 0) (i32.const 0) (i32.const 320) (i32.const 168) (i32.const 26))
  (local.set $ox (i32.sub (i32.const 160) (i32.trunc_f64_s (f64.mul (global.get $px) (f64.const 5)))))
  (local.set $oy (i32.sub (i32.const 84) (i32.trunc_f64_s (f64.mul (global.get $py) (f64.const 5)))))
  (local.set $y (i32.const 0))
  (loop $ly
    (local.set $x (i32.const 0))
    (loop $lx
      (local.set $c (call $cell (local.get $x) (local.get $y)))
      (if (i32.and (i32.load8_u offset=5 (local.get $c)) (i32.const 4)) (then
        (local.set $k (i32.load8_u offset=1 (local.get $c)))
        (local.set $col (i32.const 0))
        (if (i32.eq (local.get $k) (i32.const 1)) (then (local.set $col (call $C (i32.const 1) (i32.const 9)))))
        (if (i32.eq (local.get $k) (i32.const 2)) (then (local.set $col (call $C (i32.const 10) (i32.const 12)))))
        (if (i32.eq (local.get $k) (i32.const 3)) (then (local.set $col (call $C (i32.const 2) (i32.const 12)))))
        (if (i32.eq (local.get $k) (i32.const 4)) (then (local.set $col (call $C (i32.const 7) (i32.const 12)))))
        (if (i32.eq (local.get $k) (i32.const 5)) (then (local.set $col (call $C (i32.const 13) (i32.const 13)))))
        (if (i32.eq (local.get $k) (i32.const 6)) (then (local.set $col (call $C (i32.const 4) (i32.const 15)))))
        (if (i32.eq (local.get $k) (i32.const 7)) (then (local.set $col (call $C (i32.const 1) (i32.const 9)))))
        (if (i32.and (i32.eqz (local.get $k)) (i32.and (i32.load8_u offset=5 (local.get $c)) (i32.const 1))) (then (local.set $col (call $C (i32.const 11) (i32.const 6)))))
        (if (i32.and (i32.eqz (local.get $k)) (i32.ne (i32.and (i32.load8_u offset=5 (local.get $c)) (i32.const 2)) (i32.const 0))) (then (local.set $col (call $C (i32.const 6) (i32.const 4)))))
        (if (local.get $col) (then
          (call $fill_rect (i32.add (local.get $ox) (i32.mul (local.get $x) (i32.const 5))) (i32.add (local.get $oy) (i32.mul (local.get $y) (i32.const 5)))
            (i32.const 5) (i32.const 5) (local.get $col))))))
      (local.set $x (i32.add (local.get $x) (i32.const 1)))
      (br_if $lx (i32.lt_s (local.get $x) (global.get $mw))))
    (local.set $y (i32.add (local.get $y) (i32.const 1)))
    (br_if $ly (i32.lt_s (local.get $y) (global.get $mh))))
  ;; player arrow
  (local.set $i (i32.const 0))
  (loop $a
    (local.set $ax (f64.mul (f64.convert_i32_s (local.get $i)) (f64.const 0.5)))
    (call $pset (i32.add (i32.const 160) (i32.trunc_f64_s (f64.mul (call $cos (global.get $pa)) (local.get $ax))))
                (i32.add (i32.const 84) (i32.trunc_f64_s (f64.mul (call $sin (global.get $pa)) (local.get $ax)))) (call $C (i32.const 4) (i32.const 15)))
    (local.set $i (i32.add (local.get $i) (i32.const 1)))
    (br_if $a (i32.lt_s (local.get $i) (i32.const 14))))
  (call $fill_rect (i32.const 158) (i32.const 82) (i32.const 5) (i32.const 5) (call $C (i32.const 4) (i32.const 15))))

;; ---- intermission ----
(func $ui_line (param $label i32) (param $a i32) (param $b i32) (param $y i32) (param $shown i32)
  (local $x i32)
  (drop (call $draw_text_sh (local.get $label) (i32.const 70) (local.get $y) (call $C (i32.const 14) (i32.const 11)) (i32.const 2)))
  (if (local.get $shown) (then
    (local.set $x (call $draw_num (local.get $a) (i32.const 190) (local.get $y) (call $C (i32.const 4) (i32.const 15)) (i32.const 2)))
    (call $draw_char (i32.const 47) (i32.add (local.get $x) (i32.const 2)) (local.get $y) (call $C (i32.const 1) (i32.const 10)) (i32.const 2))
    (drop (call $draw_num (local.get $b) (i32.add (local.get $x) (i32.const 16)) (local.get $y) (call $C (i32.const 4) (i32.const 15)) (i32.const 2))))))
(func $ui_intermission
  (local $s i32) (local $x i32)
  (call $ui_backdrop (i32.const 9))
  (call $draw_text_center (i32.load offset=12 (call $lvl_hdr (global.get $level))) (i32.const 24) (call $C (i32.const 14) (i32.const 12)) (i32.const 2))
  (call $draw_text_center (i32.const 0xB140) (i32.const 46) (call $C (i32.const 4) (i32.const 15)) (i32.const 3))
  (call $ui_line (i32.const 0xB14E) (global.get $p_kills) (global.get $tot_kills) (i32.const 84) (i32.gt_s (global.get $inter_tic) (i32.const 20)))
  (call $ui_line (i32.const 0xB154) (global.get $p_items) (global.get $tot_items) (i32.const 106) (i32.gt_s (global.get $inter_tic) (i32.const 40)))
  (call $ui_line (i32.const 0xB15B) (global.get $p_secrets) (global.get $tot_secrets) (i32.const 128) (i32.gt_s (global.get $inter_tic) (i32.const 60)))
  (if (i32.gt_s (global.get $inter_tic) (i32.const 80)) (then
    (drop (call $draw_text_sh (i32.const 0xB163) (i32.const 70) (i32.const 150) (call $C (i32.const 14) (i32.const 11)) (i32.const 2)))
    (local.set $s (i32.div_u (global.get $level_tics) (i32.const 35)))
    (local.set $x (call $draw_num (i32.div_u (local.get $s) (i32.const 60)) (i32.const 190) (i32.const 150) (call $C (i32.const 4) (i32.const 15)) (i32.const 2)))
    (call $draw_char (i32.const 58) (local.get $x) (i32.const 150) (call $C (i32.const 4) (i32.const 15)) (i32.const 2))
    (if (i32.lt_u (i32.rem_u (local.get $s) (i32.const 60)) (i32.const 10)) (then
      (local.set $x (call $draw_num (i32.const 0) (i32.add (local.get $x) (i32.const 12)) (i32.const 150) (call $C (i32.const 4) (i32.const 15)) (i32.const 2))))
      (else (local.set $x (i32.add (local.get $x) (i32.const 12)))))
    (drop (call $draw_num (i32.rem_u (local.get $s) (i32.const 60)) (local.get $x) (i32.const 150) (call $C (i32.const 4) (i32.const 15)) (i32.const 2)))))
  (if (i32.and (i32.gt_s (global.get $inter_tic) (i32.const 90)) (i32.lt_u (i32.and (global.get $ui_tic) (i32.const 31)) (i32.const 20))) (then
    (call $draw_text_center (i32.const 0xB168) (i32.const 182) (call $C (i32.const 4) (i32.const 14)) (i32.const 1)))))
(func $ui_finale
  (local $n i32) (local $i i32)
  (call $ui_backdrop (i32.const 21))
  ;; typewriter: show the first n characters
  (local.set $n (i32.div_u (global.get $inter_tic) (i32.const 2)))
  (memory.copy (i32.const 0xFC00) (i32.const 0xB400) (i32.const 0x200))
  (if (i32.lt_u (local.get $n) (call $strlen (i32.const 0xFC00))) (then (i32.store8 (i32.add (i32.const 0xFC00) (local.get $n)) (i32.const 0))))
  (drop (call $draw_text_sh (i32.const 0xFC00) (i32.const 50) (i32.const 30) (call $C (i32.const 14) (i32.const 13)) (i32.const 1)))
  (call $draw_sprite_2d (i32.const 63) (i32.const 128) (i32.const 120) (f64.const 1) (i32.const 0)))
