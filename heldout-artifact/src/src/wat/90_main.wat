;; ===== 90_main: entry points, input, game states, demo recording and playback =====
(global $gamestate (mut i32) (i32.const 0))   ;; 0 title, 2 playing, 3 intermission, 4 finale, 5 attract demo
(global $paused (mut i32) (i32.const 0))
(global $HELD i32 (i32.const 0x172800))       ;; 64 bytes: held keys
(global $EVQ i32 (i32.const 0x172900))        ;; key-down events this frame
(global $nev (mut i32) (i32.const 0))
(global $pend_weapon (mut i32) (i32.const 0))
(global $mouse_acc (mut i32) (i32.const 0))
(global $DEMOBUF i32 (i32.const 0x180000))    ;; recorded commands, 4 bytes per tic
(global $demo_len (mut i32) (i32.const 0))
(global $demo_pos (mut i32) (i32.const 0))
(global $title_tic (mut i32) (i32.const 0))
(global $ATTRACT i32 (i32.const 0xC000))      ;; built-in attract recording: u32 tic count then 4 bytes per tic

(func (export "init")
  (call $core_init) (call $ART_Init) (call $AUD_Init) (call $G_Init)
  (call $settings_load)
  (call $S_SetVolumes (global.get $vol_sfx) (global.get $vol_mus))
  (call $go_title))
(func $settings_save
  (i32.store8 (i32.const 0xFB00) (global.get $vol_sfx)) (i32.store8 (i32.const 0xFB01) (global.get $vol_mus))
  (call $js_store_write (i32.const 0) (i32.const 0xFB00) (i32.const 2)))
(func $settings_load
  (if (i32.eq (call $js_store_read (i32.const 0) (i32.const 0xFB00) (i32.const 2)) (i32.const 2)) (then
    (global.set $vol_sfx (i32.and (i32.load8_u (i32.const 0xFB00)) (i32.const 15)))
    (global.set $vol_mus (i32.and (i32.load8_u (i32.const 0xFB01)) (i32.const 15))))))
(func $go_title
  (global.set $gamestate (i32.const 0)) (global.set $title_tic (i32.const 0)) (global.set $paused (i32.const 0))
  (call $S_Music (i32.const 0)))
(func $start_game (param $skill i32)
  (global.set $gamestate (i32.const 2)) (global.set $paused (i32.const 0)) (global.set $show_map (i32.const 0))
  (global.set $demo_len (i32.const 0))
  (call $G_NewGame (local.get $skill)))
(func $start_attract
  (global.set $gamestate (i32.const 5)) (global.set $demo_pos (i32.const 0)) (global.set $show_map (i32.const 0))
  (call $G_NewGame (i32.const 1)))

(func (export "key_event") (param $down i32) (param $code i32)
  (if (i32.ge_u (local.get $code) (i32.const 64)) (then (return)))
  (i32.store8 (i32.add (global.get $HELD) (local.get $code)) (local.get $down))
  (if (i32.and (local.get $down) (i32.lt_u (global.get $nev) (i32.const 32))) (then
    (i32.store8 (i32.add (global.get $EVQ) (global.get $nev)) (local.get $code))
    (global.set $nev (i32.add (global.get $nev) (i32.const 1))))))
(func (export "mouse_move") (param $dx i32)
  (global.set $mouse_acc (i32.add (global.get $mouse_acc) (local.get $dx))))
(func $held (param $c i32) (result i32) (i32.load8_u (i32.add (global.get $HELD) (local.get $c))))

;; key-down events: menus and toggles
(func $handle_events
  (local $i i32) (local $k i32)
  (block $d (loop $l
    (br_if $d (i32.ge_u (local.get $i) (global.get $nev)))
    (local.set $k (i32.load8_u (i32.add (global.get $EVQ) (local.get $i))))
    (local.set $i (i32.add (local.get $i) (i32.const 1)))
    (if (global.get $menu_on) (then (drop (call $menu_key (local.get $k))) (br $l)))
    ;; title and attract: any key opens the menu (enter/escape) or returns to the title
    (if (i32.eq (global.get $gamestate) (i32.const 5)) (then (call $go_title) (br $l)))
    (if (i32.eqz (global.get $gamestate)) (then
      (if (i32.or (i32.eq (local.get $k) (i32.const 11)) (i32.or (i32.eq (local.get $k) (i32.const 10)) (i32.or (i32.eq (local.get $k) (i32.const 7)) (i32.eq (local.get $k) (i32.const 8)))))
        (then (call $menu_open)))
      (br $l)))
    (if (i32.eq (global.get $gamestate) (i32.const 3)) (then
      (if (i32.and (i32.gt_s (global.get $inter_tic) (i32.const 30))
            (i32.or (i32.eq (local.get $k) (i32.const 11)) (i32.or (i32.eq (local.get $k) (i32.const 8)) (i32.eq (local.get $k) (i32.const 7)))))
        (then
          (if (i32.lt_s (global.get $inter_tic) (i32.const 90)) (then (global.set $inter_tic (i32.const 90)) (br $l)))
          (if (i32.ge_s (global.get $level) (i32.const 4))
            (then (global.set $gamestate (i32.const 4)) (global.set $inter_tic (i32.const 0)) (call $S_Music (i32.const 3)))
            (else (global.set $gamestate (i32.const 2)) (call $level_start (i32.add (global.get $level) (i32.const 1)))))))
      (if (i32.eq (local.get $k) (i32.const 10)) (then (call $menu_open)))
      (br $l)))
    (if (i32.eq (global.get $gamestate) (i32.const 4)) (then
      (if (i32.and (i32.gt_s (global.get $inter_tic) (i32.const 120)) (i32.or (i32.eq (local.get $k) (i32.const 11)) (i32.eq (local.get $k) (i32.const 10))))
        (then (call $go_title)))
      (br $l)))
    ;; playing
    (if (i32.eq (local.get $k) (i32.const 10)) (then (call $menu_open) (br $l)))
    (if (i32.eq (local.get $k) (i32.const 12)) (then (global.set $show_map (i32.xor (global.get $show_map) (i32.const 1))) (br $l)))
    (if (i32.eq (local.get $k) (i32.const 13)) (then (global.set $paused (i32.xor (global.get $paused) (i32.const 1))) (br $l)))
    (if (i32.and (i32.ge_u (local.get $k) (i32.const 21)) (i32.le_u (local.get $k) (i32.const 26)))
      (then (global.set $pend_weapon (i32.sub (local.get $k) (i32.const 20)))))
    (br $l)))
  (global.set $nev (i32.const 0)))

;; build this tic's command from the held keys
(func $build_cmd
  (local $b i32) (local $t i32)
  (if (i32.or (call $held (i32.const 1)) (i32.const 0)) (then (local.set $b (i32.or (local.get $b) (global.get $B_FWD)))))
  (if (call $held (i32.const 2)) (then (local.set $b (i32.or (local.get $b) (global.get $B_BACK)))))
  (if (call $held (i32.const 3)) (then (local.set $b (i32.or (local.get $b) (global.get $B_LEFT)))))
  (if (call $held (i32.const 4)) (then (local.set $b (i32.or (local.get $b) (global.get $B_RIGHT)))))
  (if (call $held (i32.const 5)) (then (local.set $b (i32.or (local.get $b) (global.get $B_SLEFT)))))
  (if (call $held (i32.const 6)) (then (local.set $b (i32.or (local.get $b) (global.get $B_SRIGHT)))))
  (if (call $held (i32.const 7)) (then (local.set $b (i32.or (local.get $b) (global.get $B_FIRE)))))
  (if (i32.or (call $held (i32.const 8)) (call $held (i32.const 11))) (then (local.set $b (i32.or (local.get $b) (global.get $B_USE)))))
  (if (call $held (i32.const 9)) (then (local.set $b (i32.or (local.get $b) (global.get $B_RUN)))))
  (global.set $cmd_buttons (local.get $b))
  (global.set $cmd_weapon (global.get $pend_weapon)) (global.set $pend_weapon (i32.const 0))
  (local.set $t (call $clampi (global.get $mouse_acc) (i32.const -127) (i32.const 127)))
  (global.set $mouse_acc (i32.sub (global.get $mouse_acc) (local.get $t)))
  (global.set $cmd_turn (local.get $t)))
(func $record_cmd
  (local $p i32)
  (if (i32.ge_u (global.get $demo_len) (i32.const 16000)) (then (return)))
  (local.set $p (i32.add (global.get $DEMOBUF) (i32.shl (global.get $demo_len) (i32.const 2))))
  (i32.store16 (local.get $p) (global.get $cmd_buttons))
  (i32.store8 offset=2 (local.get $p) (global.get $cmd_weapon))
  (i32.store8 offset=3 (local.get $p) (global.get $cmd_turn))
  (global.set $demo_len (i32.add (global.get $demo_len) (i32.const 1))))
;; returns 0 at the end of the recording
(func $play_cmd (result i32)
  (local $p i32)
  (if (i32.ge_u (global.get $demo_pos) (i32.load (global.get $ATTRACT))) (then (return (i32.const 0))))
  (local.set $p (i32.add (i32.add (global.get $ATTRACT) (i32.const 4)) (i32.shl (global.get $demo_pos) (i32.const 2))))
  (global.set $cmd_buttons (i32.load16_u (local.get $p)))
  (global.set $cmd_weapon (i32.load8_u offset=2 (local.get $p)))
  (global.set $cmd_turn (i32.load8_s offset=3 (local.get $p)))
  (global.set $demo_pos (i32.add (global.get $demo_pos) (i32.const 1)))
  (i32.const 1))

(func (export "tic")
  (call $handle_events)
  (global.set $ui_tic (i32.add (global.get $ui_tic) (i32.const 1)))
  (if (i32.eqz (global.get $gamestate)) (then
    (global.set $title_tic (i32.add (global.get $title_tic) (i32.const 1)))
    (if (i32.and (i32.eqz (global.get $menu_on)) (i32.gt_s (global.get $title_tic) (i32.const 630)))
      (then (if (i32.load (global.get $ATTRACT)) (then (call $start_attract)) (else (global.set $title_tic (i32.const 0))))))
    (return)))
  (if (i32.eq (global.get $gamestate) (i32.const 5)) (then
    (if (i32.eqz (call $play_cmd)) (then (call $go_title) (return)))
    (call $G_Ticker)
    (if (i32.or (global.get $p_dead) (i32.eq (global.get $level_state) (i32.const 2))) (then
      (if (i32.gt_s (global.get $p_deadtimer) (i32.const 60)) (then (call $go_title)))))
    (return)))
  (if (i32.or (i32.eq (global.get $gamestate) (i32.const 3)) (i32.eq (global.get $gamestate) (i32.const 4))) (then
    (global.set $inter_tic (i32.add (global.get $inter_tic) (i32.const 1)))
    (return)))
  ;; playing
  (if (i32.or (global.get $menu_on) (global.get $paused)) (then (global.set $mouse_acc (i32.const 0)) (return)))
  (call $build_cmd)
  (call $record_cmd)
  (call $G_Ticker)
  (if (i32.eq (global.get $level_state) (i32.const 2)) (then
    (global.set $gamestate (i32.const 3)) (global.set $inter_tic (i32.const 0)) (call $S_Music (i32.const 3)))))

(func (export "render") (result i32)
  (if (i32.or (i32.eq (global.get $gamestate) (i32.const 2)) (i32.eq (global.get $gamestate) (i32.const 5)))
    (then
      (call $R_RenderView)
      (if (global.get $show_map) (then (call $ui_automap)))
      (call $ui_messages)
      (if (global.get $paused) (then (call $draw_text_center (i32.const 0xB11A) (i32.const 70) (call $C (i32.const 4) (i32.const 15)) (i32.const 3))))
      (if (i32.eq (global.get $gamestate) (i32.const 5)) (then
        (if (i32.lt_u (i32.and (global.get $ui_tic) (i32.const 63)) (i32.const 44)) (then
          (call $draw_text_center (i32.const 0xB121) (i32.const 150) (call $C (i32.const 14) (i32.const 13)) (i32.const 1)))))))
    (else
      (if (i32.eqz (global.get $gamestate)) (then (call $ui_title)))
      (if (i32.eq (global.get $gamestate) (i32.const 3)) (then (call $ui_intermission)))
      (if (i32.eq (global.get $gamestate) (i32.const 4)) (then (call $ui_finale)))))
  (if (global.get $menu_on) (then (call $menu_draw)))
  (call $R_Finish))

;; development helpers for the test runner
(func (export "dbg_start") (param $level i32) (param $skill i32)
  (call $start_game (local.get $skill))
  (if (i32.gt_s (local.get $level) (i32.const 1)) (then (call $level_start (local.get $level)))))
(func (export "dbg_px") (result f64) (global.get $px))
(func (export "dbg_py") (result f64) (global.get $py))
(func (export "dbg_pa") (result f64) (global.get $pa))
(func (export "dbg_state") (result i32) (global.get $gamestate))
(func (export "dbg_health") (result i32) (global.get $p_health))
(func (export "dbg_level") (result i32) (i32.add (i32.mul (global.get $level) (i32.const 100)) (global.get $level_state)))
(func (export "dbg_kills") (result i32) (global.get $p_kills))
(func (export "demo_buffer") (result i32) (global.get $DEMOBUF))
(func (export "demo_length") (result i32) (global.get $demo_len))
(func (export "dbg_tp") (param $x f64) (param $y f64) (param $a f64) (param $keys i32)
  (global.set $px (local.get $x)) (global.set $py (local.get $y)) (global.set $pa (local.get $a)) (global.set $p_keys (local.get $keys)))
(func (export "dbg_los") (param $x f64) (param $y f64) (result i32) (call $los (global.get $px) (global.get $py) (local.get $x) (local.get $y)))
(func (export "dbg_keys") (result i32) (global.get $p_keys))
(func (export "dbg_dead") (result i32) (i32.add (i32.mul (global.get $p_dead) (i32.const 1000)) (global.get $p_deadtimer)))
