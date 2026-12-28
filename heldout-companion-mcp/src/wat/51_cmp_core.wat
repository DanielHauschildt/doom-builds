;; Companion: orders, world speed, takeover, permission and moves (VARIANT-companion §2, §5)
;;
;; Order input (written by the page at ORDERBUF, i32 words):
;;   +0 tool: 1 look, 2 guide, 3 moves, 4 goal, 5 speed, 6 stop
;;   look:  +4 picture
;;   guide: +4 off, +8 target kind (0 none, 1 number, 2.. words), +12 target number, +16 outline attackers,
;;          +20 count of outlined, +24..+55 their numbers, +64 hint text (bytes, 0-terminated, up to 255)
;;   moves: +4 count, +8 speed afterwards in millionths (-1: none), +16 moves of 16 bytes:
;;          tics, controls (1 fwd 2 back 4 strafe left 8 strafe right 16 turn left 32 turn right 64 run 128 fire 256 use 512 turn by),
;;          turn by in thousandths of a degree, weapon (0 none)
;;   goal:  +4 goal (1 go 2 clear 3 health 4 armor 5 ammo 6 weapon 7 finish 8 hold), +8 target kind, +12 target number,
;;          +16 tics, +20 speed afterwards in millionths (-1: none)
;;   speed: +4 speed in millionths
;; Answers: text at ANSWER_NOW (immediate) or ANSWER_RUN (running order), see the exports below.

(global $permission (export "permission") (mut i32) (i32.const 1))
(global $takeover (export "takeover") (mut i32) (i32.const 0))
(global $after_still (export "after_still") (mut i32) (i32.const 0))        ;; standstill after a takeover (§5.4)
(global $wspeed (mut i32) (i32.const 1000000))       ;; world speed in millionths
(global $tk_tics (mut i32) (i32.const 0))            ;; tics of this takeover
(global $idle_tics (mut i32) (i32.const 0))          ;; tics between orders with the world running
;; the running order
(global $run_kind (mut i32) (i32.const 0))           ;; 0 none, 3 moves, 4 goal
(global $run_total (mut i32) (i32.const 0))
(global $run_made (mut i32) (i32.const 0))
(global $run_ran (mut i32) (i32.const 0))
(global $run_after (mut i32) (i32.const -1))
(global $run_end (mut i32) (i32.const 0))            ;; reason once ended
(global $run_done (mut i32) (i32.const 0))           ;; answer ready
(global $run_ending (mut i32) (i32.const 0))         ;; the order ends after the tic of the command just made
(global $run_turned (mut i32) (i32.const 0))         ;; angle units the body really turned
(global $run_lastangle (mut i32) (i32.const 0))
(global $unpause_cmd (mut i32) (i32.const 0))        ;; one pause command first (§5.1 step 2)
(global $unpause_made (mut i32) (i32.const 0))
(global $mv_i (mut i32) (i32.const 0))               ;; current move
(global $mv_k (mut i32) (i32.const 0))               ;; tics done of it
(global $mv_turnheld (mut i32) (i32.const 0))
(global $mv_prev_ctl (mut i32) (i32.const 0))
;; the last order, for the report
(global $last_kind (mut i32) (i32.const 0))
(global $last_ran (mut i32) (i32.const 0))
(global $last_end (mut i32) (i32.const 0))
(global $last_turned (mut i32) (i32.const 0))
(global $last_goal (mut i32) (i32.const 0))
;; player input filters
(global $cmp_keys i32 (i32.const 0x6A0000))          ;; 256 bytes: which keys are down
(global $mb_block (mut i32) (i32.const 0))           ;; mouse buttons that count as up until released
(global $jb_block (mut i32) (i32.const 0))
(global $mb_prev (mut i32) (i32.const 0))
(global $jb_prev (mut i32) (i32.const 0))
(global $moves i32 (i32.const 0x6A0100))             ;; copy of the running moves, 12 × 16
(global $goal (mut i32) (i32.const 0))
(global $redraw (mut i32) (i32.const 0))
(global $line_prev (mut i32) (i32.const 0))          ;; text of the line in the last picture (§5.5)

;; end reasons (also used by the report)
;; 1 all tics have run / time is up, 2 goal reached, 3 no route, 4 target gone, 5 no progress, 6 died, 7 level completed,
;; 8 level started, 9 takeover limit, 10 player took over, 11 stopped, 12 game ended

;; ---------------------------------------------------------------- the clock (VARIANT-companion §2)
;; VARIANT-companion §2, §5.3, §6.1: world speed in thousandths for the time keeping
(func $C_WorldRate (result i32)
  (if (global.get $run_kind) (then (return (i32.const 1000))))
  (if (global.get $after_still) (then (return (i32.const 0))))
  (if (global.get $takeover) (then (return (i32.div_u (global.get $wspeed) (i32.const 1000)))))
  (i32.const 1000))
;; VARIANT-companion §2: while an order runs, all due tics are caught up, never more than it has left
(func $C_CatchupLeft (result i32)
  (if (i32.eqz (global.get $run_kind)) (then (return (i32.const 0))))
  (if (global.get $run_ending) (then (return (i32.const 0))))
  (i32.add (i32.sub (global.get $run_total) (global.get $run_made)) (global.get $unpause_cmd)))
;; VARIANT-companion §2 "Held world": only without a takeover and the standstill after one
(func $C_HoldAllowed (result i32)
  (i32.eqz (i32.or (global.get $takeover) (global.get $after_still))))
;; glue: something of the guide or the line changed while the world stands still
(func $C_RedrawWanted (result i32)
  (local $r i32)
  (local.set $r (global.get $redraw))
  (global.set $redraw (i32.const 0))
  (if (call $line_changed (call $C_LineText)) (then (local.set $r (i32.const 1))))
  (local.get $r))

;; VARIANT-companion §1: may the companion play now
(func $cmp_active (result i32)
  (i32.and (i32.eqz (global.get $netgame))
    (i32.and (i32.eqz (global.get $demoplayback)) (i32.ne (global.get $gamestate) (i32.const @GS_DEMOSCREEN)))))

;; ---------------------------------------------------------------- takeover (§5.1, §5.4, §5.6)
;; VARIANT-companion §5.1: the steps before the first command of an order to play
(func $takeover_begin
  ;; commands that still wait are dropped
  (global.set $maketic (i32.div_u (global.get $gametic) (global.get $ticdup)))
  (if (i32.eqz (global.get $takeover))
    (then
      (global.set $takeover (i32.const 1))
      (global.set $tk_tics (i32.const 0))
      (call $G_ClearInput)))
  (global.set $after_still (i32.const 0))
  (global.set $held (i32.const 0))
  (global.set $idle_tics (i32.const 0))
  (call $M_CloseSilently)
  (if (global.get $paused) (then (global.set $unpause_cmd (i32.const 1)) (global.set $unpause_made (i32.const 0)))))

;; VARIANT-companion §5.3: the running order ends with a reason
(func $order_end (param $why i32)
  (if (i32.eqz (global.get $run_kind)) (then (return)))
  (global.set $last_kind (global.get $run_kind))
  (global.set $last_ran (global.get $run_ran))
  (global.set $last_end (local.get $why))
  (global.set $last_turned (global.get $run_turned))
  (global.set $last_goal (global.get $goal))
  (global.set $run_kind (i32.const 0))
  (global.set $run_ending (i32.const 0))
  (global.set $unpause_cmd (i32.const 0))
  ;; commands made for the order that haven't run are dropped
  (global.set $maketic (i32.div_u (global.get $gametic) (global.get $ticdup)))
  (block $s
    (if (i32.eq (local.get $why) (i32.const 10)) (then (global.set $wspeed (i32.const 1000000)) (br $s)))
    (if (i32.or (i32.eq (local.get $why) (i32.const 11)) (i32.eq (local.get $why) (i32.const 9)))
      (then (call $takeover_stop) (br $s)))
    (if (i32.eq (local.get $why) (i32.const 12)) (then (br $s)))
    (global.set $wspeed (if (result i32) (i32.ge_s (global.get $run_after) (i32.const 0)) (then (global.get $run_after)) (else (i32.const 0))))
    (if (i32.ge_s (global.get $wspeed) (i32.const 1000000))
      (then (global.set $wspeed (i32.const 1000000)))))
  (call $C_AutoOrderEnded)
  (call $write_answer (i32.const @ANSWER_RUN) (i32.const 1))
  (global.set $run_done (i32.const 1))
  (global.set $redraw (i32.const 1)))

;; VARIANT-companion §5.4: the takeover ends by its limit or a stop; the world stands still
(func $takeover_stop
  (global.set $takeover (i32.const 0))
  (global.set $after_still (i32.const 1))
  (global.set $wspeed (i32.const 1000000))
  (global.set $redraw (i32.const 1)))

;; VARIANT-companion §5.6: the player takes over
(func $player_takes_over
  (if (global.get $run_kind) (then (call $order_end_player)))
  (global.set $takeover (i32.const 0))
  (global.set $wspeed (i32.const 1000000))
  (global.set $permission (i32.const 0))
  (global.set $redraw (i32.const 1)))
;; glue
(func $order_end_player (call $order_end (i32.const 10)))

;; VARIANT-companion §5.4, §5.6: the player's reports during a takeover and the standstill after one
(func $C_Responder (param $ev i32) (result i32)
  (local $type i32) (local $d1 i32) (local $new i32) (local $was i32)
  (local.set $type (i32.load (local.get $ev)))
  (local.set $d1 (i32.load offset=4 (local.get $ev)))
  (if (i32.eq (local.get $type) (i32.const @EV_KEYDOWN))
    (then
      (local.set $was (i32.load8_u (i32.add (global.get $cmp_keys) (i32.and (local.get $d1) (i32.const 255)))))
      (i32.store8 (i32.add (global.get $cmp_keys) (i32.and (local.get $d1) (i32.const 255))) (i32.const 1))
      (if (i32.eqz (local.get $was))
        (then
          (if (global.get $takeover) (then (call $player_takes_over) (return (i32.const 0))))
          (if (global.get $after_still) (then (global.set $after_still (i32.const 0)) (global.set $redraw (i32.const 1)) (return (i32.const 0))))))
      (return (i32.const 0))))
  (if (i32.eq (local.get $type) (i32.const @EV_KEYUP))
    (then (i32.store8 (i32.add (global.get $cmp_keys) (i32.and (local.get $d1) (i32.const 255))) (i32.const 0)) (return (i32.const 0))))
  (if (i32.eq (local.get $type) (i32.const @EV_MOUSE))
    (then
      (local.set $new (i32.and (local.get $d1) (i32.xor (global.get $mb_prev) (i32.const -1))))
      (global.set $mb_prev (local.get $d1))
      (if (local.get $new)
        (then
          (if (i32.or (global.get $takeover) (global.get $after_still))
            (then
              (if (global.get $takeover) (then (call $player_takes_over)) (else (global.set $after_still (i32.const 0)) (global.set $redraw (i32.const 1))))
              (global.set $mb_block (i32.or (global.get $mb_block) (local.get $new)))))))
      ;; a blocked button counts as up until it has been let go
      (global.set $mb_block (i32.and (global.get $mb_block) (local.get $d1)))
      (i32.store offset=4 (local.get $ev) (i32.and (local.get $d1) (i32.xor (global.get $mb_block) (i32.const -1))))
      (return (i32.const 0))))
  (if (i32.eq (local.get $type) (i32.const @EV_JOYSTICK))
    (then
      (local.set $new (i32.and (local.get $d1) (i32.xor (global.get $jb_prev) (i32.const -1))))
      (global.set $jb_prev (local.get $d1))
      (if (local.get $new)
        (then
          (if (i32.or (global.get $takeover) (global.get $after_still))
            (then
              (if (global.get $takeover) (then (call $player_takes_over)) (else (global.set $after_still (i32.const 0)) (global.set $redraw (i32.const 1))))
              (global.set $jb_block (i32.or (global.get $jb_block) (local.get $new)))))))
      (global.set $jb_block (i32.and (global.get $jb_block) (local.get $d1)))
      (i32.store offset=4 (local.get $ev) (i32.and (local.get $d1) (i32.xor (global.get $jb_block) (i32.const -1))))
      (return (i32.const 0))))
  (i32.const 0))

;; VARIANT-companion §5.6: during a melt the takeover ends at once (the page sends the key while the melt runs)
(func (export "melt_key") (param $type i32) (param $d1 i32)
  (if (i32.and (global.get $takeover) (i32.or (i32.eq (local.get $type) (i32.const @EV_KEYDOWN)) (i32.eq (local.get $type) (i32.const @EV_MOUSE))))
    (then (if (i32.or (i32.eq (local.get $type) (i32.const @EV_KEYDOWN)) (i32.ne (local.get $d1) (i32.const 0)))
      (then (call $player_takes_over))))))

;; ---------------------------------------------------------------- commands (§5.2, §5.4, §6)
;; VARIANT-companion §5.1, §5.2, §5.4: the companion's command, if it plays. Result 1 if it made the command
(func $C_MakeCommand (param $cmd i32) (result i32)
  (local $p i32)
  (if (i32.eqz (global.get $takeover)) (then (return (i32.const 0))))
  (global.set $mousex (i32.const 0)) (global.set $mousey (i32.const 0))
  (global.set $weapon_step (i32.const 0))
  (global.set $sendpause (i32.const 0)) (global.set $sendsave (i32.const 0))
  ;; one command with only the pause button ends a pause; its tic isn't counted
  (if (i32.and (global.get $unpause_cmd) (i32.eqz (global.get $unpause_made)))
    (then
      (i32.store8 offset=7 (local.get $cmd) (i32.const 129))
      (global.set $unpause_made (i32.const 1))
      (return (i32.const 1))))
  (if (i32.eqz (global.get $run_kind))
    (then
      (if (global.get $after_still) (then (return (i32.const 1))))
      ;; between orders: hold the place and defend, or empty commands
      (call $C_AutoCommand (local.get $cmd) (i32.const 8))
      (return (i32.const 1))))
  (global.set $run_made (i32.add (global.get $run_made) (i32.const 1)))
  ;; a level is about to start or end: nothing is held, and the order ends after this tic
  (if (call $level_change_due)
    (then (global.set $run_ending (i32.const 1)) (return (i32.const 1))))
  (if (i32.eq (global.get $run_kind) (i32.const 3)) (then (call $move_command (local.get $cmd))))
  (if (i32.eq (global.get $run_kind) (i32.const 4)) (then (call $C_AutoCommand (local.get $cmd) (global.get $goal))))
  (i32.const 1))

;; VARIANT-companion §5.3: will the next tic start a level, or the intermission or finale
(func $level_change_due (result i32)
  (local $a i32)
  (local.set $a (global.get $gameaction))
  (if (i32.or (i32.or (i32.eq (local.get $a) (i32.const @GA_COMPLETED)) (i32.eq (local.get $a) (i32.const @GA_VICTORY)))
              (i32.or (i32.eq (local.get $a) (i32.const @GA_WORLDDONE)) (i32.eq (local.get $a) (i32.const @GA_LOADLEVEL))))
    (then (return (i32.const 1))))
  (if (i32.and (i32.eq (global.get $gamestate) (i32.const @GS_LEVEL))
               (i32.eq (i32.load offset=@PL_STATE (call $player (global.get $consoleplayer))) (i32.const @PST_REBORN)))
    (then (return (i32.const 1))))
  (i32.const 0))

;; VARIANT-companion §5.2: the command of one tic of a move, made as from keys
(func $move_command (param $cmd i32)
  (local $m i32) (local $ctl i32) (local $n i32) (local $k i32) (local $fwd i32) (local $side i32) (local $turn i32)
  (local $run i32) (local $btn i32) (local $total i32) (local $tv i32) (local $deg i32) (local $lim i32)
  (local.set $m (i32.add (global.get $moves) (i32.shl (global.get $mv_i) (i32.const 4))))
  (local.set $n (i32.load (local.get $m)))
  (local.set $ctl (i32.load offset=4 (local.get $m)))
  (local.set $k (global.get $mv_k))
  (local.set $run (i32.ne (i32.and (local.get $ctl) (i32.const 64)) (i32.const 0)))
  (if (i32.and (local.get $ctl) (i32.const 1)) (then (local.set $fwd (i32.add (local.get $fwd) (if (result i32) (local.get $run) (then (i32.const 50)) (else (i32.const 25)))))))
  (if (i32.and (local.get $ctl) (i32.const 2)) (then (local.set $fwd (i32.sub (local.get $fwd) (if (result i32) (local.get $run) (then (i32.const 50)) (else (i32.const 25)))))))
  (if (i32.and (local.get $ctl) (i32.const 8)) (then (local.set $side (i32.add (local.get $side) (if (result i32) (local.get $run) (then (i32.const 40)) (else (i32.const 24)))))))
  (if (i32.and (local.get $ctl) (i32.const 4)) (then (local.set $side (i32.sub (local.get $side) (if (result i32) (local.get $run) (then (i32.const 40)) (else (i32.const 24)))))))
  (if (i32.and (local.get $ctl) (i32.const 512))
    (then
      ;; turn by: the whole turn, limited to 20° per tic, spread evenly
      (local.set $deg (i32.load offset=8 (local.get $m)))
      (local.set $lim (i32.mul (local.get $n) (i32.const 20000)))
      (if (i32.gt_s (local.get $deg) (local.get $lim)) (then (local.set $deg (local.get $lim))))
      (if (i32.lt_s (local.get $deg) (i32.sub (i32.const 0) (local.get $lim))) (then (local.set $deg (i32.sub (i32.const 0) (local.get $lim)))))
      (local.set $total (call $deg_to_units (local.get $deg)))
      (local.set $turn (i32.sub
        (i32.wrap_i64 (i64.div_s (i64.mul (i64.extend_i32_s (local.get $total)) (i64.extend_i32_s (i32.add (local.get $k) (i32.const 1)))) (i64.extend_i32_s (local.get $n))))
        (i32.wrap_i64 (i64.div_s (i64.mul (i64.extend_i32_s (local.get $total)) (i64.extend_i32_s (local.get $k))) (i64.extend_i32_s (local.get $n)))))))
    (else
      (if (i32.and (local.get $ctl) (i32.const 48))
        (then
          (global.set $mv_turnheld (i32.add (global.get $mv_turnheld) (global.get $ticdup)))
          (local.set $tv (if (result i32) (i32.lt_s (global.get $mv_turnheld) (i32.const 6)) (then (i32.const 320))
            (else (if (result i32) (local.get $run) (then (i32.const 1280)) (else (i32.const 640))))))
          (if (i32.and (local.get $ctl) (i32.const 32)) (then (local.set $turn (i32.sub (local.get $turn) (local.get $tv)))))
          (if (i32.and (local.get $ctl) (i32.const 16)) (then (local.set $turn (i32.add (local.get $turn) (local.get $tv))))))
        (else (global.set $mv_turnheld (i32.const 0))))))
  (if (i32.and (local.get $ctl) (i32.const 128)) (then (local.set $btn (i32.or (local.get $btn) (i32.const 1)))))
  (if (i32.and (local.get $ctl) (i32.const 256)) (then (local.set $btn (i32.or (local.get $btn) (i32.const 2)))))
  (if (i32.and (i32.eqz (local.get $k)) (i32.ne (i32.load offset=12 (local.get $m)) (i32.const 0)))
    (then (local.set $btn (i32.or (local.get $btn) (i32.or (i32.const 4) (i32.shl (i32.sub (i32.load offset=12 (local.get $m)) (i32.const 1)) (i32.const 3)))))))
  (i32.store8 (local.get $cmd) (local.get $fwd))
  (i32.store8 offset=1 (local.get $cmd) (local.get $side))
  (i32.store16 offset=2 (local.get $cmd) (local.get $turn))
  (i32.store8 offset=7 (local.get $cmd) (local.get $btn))
  ;; next tic
  (global.set $mv_k (i32.add (local.get $k) (i32.const 1)))
  (if (i32.ge_s (global.get $mv_k) (local.get $n))
    (then (global.set $mv_k (i32.const 0)) (global.set $mv_i (i32.add (global.get $mv_i) (i32.const 1))))))

;; VARIANT-companion §5.2: degrees (thousandths) to angle units, rounded to the nearest, halves away from zero
(func $deg_to_units (param $md i32) (result i32)
  (local $num i64) (local $q i64)
  (local.set $num (i64.mul (i64.extend_i32_s (local.get $md)) (i64.const 65536)))
  ;; units = md * 65536 / 360000
  (if (i64.ge_s (local.get $num) (i64.const 0))
    (then (local.set $q (i64.div_s (i64.add (local.get $num) (i64.const 180000)) (i64.const 360000))))
    (else (local.set $q (i64.sub (i64.const 0) (i64.div_s (i64.add (i64.sub (i64.const 0) (local.get $num)) (i64.const 180000)) (i64.const 360000))))))
  (i32.wrap_i64 (local.get $q)))

;; VARIANT-companion §5.3, §5.4: after every tic that ran
(func $C_AfterTic (result i32)
  (local $p i32) (local $mo i32) (local $a i32)
  (local.set $p (call $player (global.get $consoleplayer)))
  (local.set $mo (i32.load offset=@PL_MO (local.get $p)))
  (if (global.get $unpause_cmd)
    (then (if (global.get $unpause_made) (then (global.set $unpause_cmd (i32.const 0)) (return (i32.const 0))))))
  (call $C_GuideTic)
  (if (i32.eqz (global.get $takeover)) (then (return (i32.const 0))))
  (global.set $tk_tics (i32.add (global.get $tk_tics) (i32.const 1)))
  (if (global.get $run_kind)
    (then
      (global.set $run_ran (i32.add (global.get $run_ran) (i32.const 1)))
      (if (local.get $mo)
        (then
          (local.set $a (i32.load offset=@MO_ANGLE (local.get $mo)))
          (global.set $run_turned (i32.add (global.get $run_turned) (i32.shr_s (i32.sub (local.get $a) (global.get $run_lastangle)) (i32.const 16))))
          (global.set $run_lastangle (local.get $a))))
      (block $e
        (if (global.get $run_ending)
          (then (call $order_end (if (result i32) (i32.eq (global.get $gamestate) (i32.const @GS_LEVEL)) (then (i32.const 8)) (else (i32.const 7)))) (br $e)))
        (if (i32.and (i32.eq (global.get $gamestate) (i32.const @GS_LEVEL)) (i32.eq (i32.load offset=@PL_STATE (local.get $p)) (i32.const @PST_DEAD)))
          (then (if (i32.eqz (global.get $was_dead)) (then (call $order_end (i32.const 6)) (br $e)))))
        (if (i32.eq (global.get $run_kind) (i32.const 4))
          (then (local.set $a (call $C_AutoCheckEnd)) (if (local.get $a) (then (call $order_end (local.get $a)) (br $e)))))
        (if (i32.ge_s (global.get $run_ran) (global.get $run_total)) (then (call $order_end (i32.const 1)) (br $e)))
        (if (i32.ge_s (global.get $tk_tics) (i32.const 10500)) (then (call $order_end (i32.const 9)) (br $e))))
      (return (i32.eqz (global.get $run_kind)))))
  ;; between two orders, while the world runs
  (if (global.get $after_still) (then (return (i32.const 1))))
  (global.set $idle_tics (i32.add (global.get $idle_tics) (i32.const 1)))
  (if (i32.or (i32.ge_s (global.get $idle_tics) (i32.const 1050)) (i32.ge_s (global.get $tk_tics) (i32.const 10500)))
    (then (call $takeover_stop) (return (i32.const 1))))
  (i32.const 0))
(global $was_dead (mut i32) (i32.const 0))

;; ---------------------------------------------------------------- orders
;; glue: the page hands over an order at ORDERBUF. Result 0: answered at once (ANSWER_NOW), 1: it runs (ANSWER_RUN later)
(func $order_begin (export "order_begin") (result i32)
  (local $tool i32) (local $o i32) (local $n i32) (local $i i32) (local $total i32) (local $t i32)
  (local.set $o (i32.const @ORDERBUF))
  (local.set $tool (i32.load (local.get $o)))
  (if (i32.eq (local.get $tool) (i32.const 1)) (then (call $answer_report) (return (i32.const 0))))
  (if (i32.eq (local.get $tool) (i32.const 6)) (then (call $order_stop) (return (i32.const 0))))
  (if (i32.eqz (call $cmp_active)) (then (call $answer_refuse (i32.const @STR_RF_INACTIVE)) (return (i32.const 0))))
  (if (i32.eq (local.get $tool) (i32.const 2)) (then (call $C_GuideOrder (local.get $o)) (return (i32.const 0))))
  ;; orders to play
  (if (i32.eqz (global.get $permission)) (then (call $answer_refuse (i32.const @STR_RF_PERMISSION)) (return (i32.const 0))))
  (if (global.get $run_kind) (then (call $answer_refuse (i32.const @STR_RF_BUSY)) (return (i32.const 0))))
  (if (i32.eq (local.get $tool) (i32.const 5))
    (then
      (local.set $t (i32.load offset=4 (local.get $o)))
      (if (i32.lt_s (local.get $t) (i32.const 0)) (then (local.set $t (i32.const 0))))
      (if (i32.gt_s (local.get $t) (i32.const 1000000)) (then (local.set $t (i32.const 1000000))))
      (if (i32.and (i32.ge_s (local.get $t) (i32.const 1000000)) (i32.eqz (global.get $takeover)))
        (then (call $answer_refuse (i32.const @STR_RF_SPEED1)) (return (i32.const 0))))
      (if (i32.lt_s (local.get $t) (i32.const 1000000)) (then (call $takeover_begin)))
      (global.set $after_still (i32.const 0))
      (global.set $wspeed (local.get $t))
      (global.set $idle_tics (i32.const 0))
      (global.set $redraw (i32.const 1))
      (call $answer_report)
      (return (i32.const 0))))
  (if (i32.eq (local.get $tool) (i32.const 3))
    (then
      (local.set $n (i32.load offset=4 (local.get $o)))
      (if (i32.or (i32.lt_s (local.get $n) (i32.const 1)) (i32.gt_s (local.get $n) (i32.const 12)))
        (then (call $answer_refuse (i32.const @STR_RF_MOVES)) (return (i32.const 0))))
      (local.set $i (i32.const 0))
      (block $b (loop $l
        (br_if $b (i32.ge_s (local.get $i) (local.get $n)))
        (local.set $t (i32.load offset=16 (i32.add (local.get $o) (i32.shl (local.get $i) (i32.const 4)))))
        (if (i32.or (i32.lt_s (local.get $t) (i32.const 1)) (i32.gt_s (local.get $t) (i32.const 175)))
          (then (call $answer_refuse (i32.const @STR_RF_MOVES)) (return (i32.const 0))))
        (local.set $total (i32.add (local.get $total) (local.get $t)))
        (local.set $i (i32.add (local.get $i) (i32.const 1)))
        (br $l)))
      (if (i32.gt_s (local.get $total) (i32.const 350)) (then (call $answer_refuse (i32.const @STR_RF_TOOLONG)) (return (i32.const 0))))
      (call $memcpy (global.get $moves) (i32.add (local.get $o) (i32.const 16)) (i32.shl (local.get $n) (i32.const 4)))
      (global.set $mv_i (i32.const 0)) (global.set $mv_k (i32.const 0)) (global.set $mv_turnheld (i32.const 0))
      (call $run_start (i32.const 3) (local.get $total) (i32.load offset=8 (local.get $o)))
      (return (i32.const 1))))
  (if (i32.eq (local.get $tool) (i32.const 4))
    (then
      (if (i32.ne (global.get $gamestate) (i32.const @GS_LEVEL)) (then (call $answer_refuse (i32.const @STR_RF_NOLEVEL)) (return (i32.const 0))))
      (if (i32.ne (i32.load offset=@PL_STATE (call $player (global.get $consoleplayer))) (i32.const @PST_LIVE))
        (then (call $answer_refuse (i32.const @STR_RF_DEAD)) (return (i32.const 0))))
      (local.set $t (i32.load offset=16 (local.get $o)))
      (if (i32.or (i32.lt_s (local.get $t) (i32.const 35)) (i32.gt_s (local.get $t) (i32.const 700)))
        (then (call $answer_refuse (i32.const @STR_RF_GOALTICS)) (return (i32.const 0))))
      (global.set $goal (i32.load offset=4 (local.get $o)))
      (if (i32.eqz (call $C_AutoBegin (local.get $o))) (then (return (i32.const 0))))
      (call $run_start (i32.const 4) (local.get $t) (i32.load offset=20 (local.get $o)))
      (return (i32.const 1))))
  (call $answer_refuse (i32.const @STR_RF_UNKNOWN))
  (i32.const 0))
(; str RF_INACTIVE "The companion can only look right now: no game of the player's own is running (title screen, recording or network game)." ;)
(; str RF_PERMISSION "The player has taken over. Ask the player first; they can agree with the button Let Claude play or Play for me." ;)
(; str RF_BUSY "An order is still running. Wait for its answer, or call doom_stop." ;)
(; str RF_SPEED1 "Speed 1 without a takeover changes nothing: the player is playing." ;)
(; str RF_MOVES "Give 1 to 12 moves, each of 1 to 175 tics." ;)
(; str RF_TOOLONG "The moves add up to more than 350 tics. Send fewer or shorter moves." ;)
(; str RF_NOLEVEL "No level is shown. Use doom_move with use pressed to get through the intermission." ;)
(; str RF_DEAD "The player is dead. Use doom_move with use pressed to start the level again." ;)
(; str RF_GOALTICS "A goal needs 35 to 700 tics." ;)
(; str RF_UNKNOWN "Unknown order." ;)

;; VARIANT-companion §5.1: an order to play begins
(func $run_start (param $kind i32) (param $total i32) (param $after i32)
  (local $mo i32)
  (call $takeover_begin)
  (global.set $run_kind (local.get $kind))
  (global.set $run_total (local.get $total))
  (global.set $run_made (i32.const 0))
  (global.set $run_ran (i32.const 0))
  (global.set $run_after (local.get $after))
  (global.set $run_ending (i32.const 0))
  (global.set $run_done (i32.const 0))
  (global.set $run_turned (i32.const 0))
  (global.set $was_dead (i32.eq (i32.load offset=@PL_STATE (call $player (global.get $consoleplayer))) (i32.const @PST_DEAD)))
  (local.set $mo (i32.load offset=@PL_MO (call $player (global.get $consoleplayer))))
  (if (local.get $mo) (then (global.set $run_lastangle (i32.load offset=@MO_ANGLE (local.get $mo)))))
  (global.set $wspeed (i32.const 1000000))
  (global.set $redraw (i32.const 1)))

;; VARIANT-companion §5.3, BUILD doom_stop: end the running order and the takeover
(func $order_stop
  (if (i32.and (i32.eqz (global.get $takeover)) (i32.eqz (global.get $run_kind)))
    (then (global.set $report_note (i32.const @STR_ST_NOTHING)) (call $answer_report) (global.set $report_note (i32.const 0)) (return)))
  (if (global.get $run_kind) (then (call $order_end (i32.const 11))) (else (call $takeover_stop)))
  (call $answer_report))
(; str ST_NOTHING "Nothing to stop: the player is playing and no order runs." ;)

;; glue: status of the running order's answer
(func (export "order_done") (result i32)
  (if (result i32) (global.get $run_done) (then (global.set $run_done (i32.const 0)) (i32.const 1)) (else (i32.const 0))))
;; glue
(func (export "order_running") (result i32) (global.get $run_kind))
;; glue: the page ends a running order because the game ended (quit or fatal error)
(func (export "order_abort") (call $order_end (i32.const 12)))

;; ---------------------------------------------------------------- answers
(global $ans_len_now (export "answer_now_len") (mut i32) (i32.const 0))
(global $ans_err_now (export "answer_now_err") (mut i32) (i32.const 0))
(global $ans_len_run (export "answer_run_len") (mut i32) (i32.const 0))
;; glue
(func (export "answer_now_ptr") (result i32) (i32.const @ANSWER_NOW))
;; glue
(func (export "answer_run_ptr") (result i32) (i32.const @ANSWER_RUN))
;; glue: the report as the answer
(func $answer_report (call $write_answer (i32.const @ANSWER_NOW) (i32.const 0)))
(func $write_answer (param $dst i32) (param $run i32)
  (local $n i32)
  (local.set $n (call $C_WriteReport (local.get $dst)))
  (if (local.get $run) (then (global.set $ans_len_run (local.get $n)))
    (else (global.set $ans_len_now (local.get $n)) (global.set $ans_err_now (i32.const 0)))))
;; glue: a refusal as a plain sentence
(func $answer_refuse (param $s i32) (call $answer_text (local.get $s) (i32.const 1)))
(func $answer_text (param $s i32) (param $err i32)
  (call $strcpy (i32.const @ANSWER_NOW) (local.get $s))
  (global.set $ans_len_now (call $strlen (local.get $s)))
  (global.set $ans_err_now (local.get $err)))

;; ---------------------------------------------------------------- game events (§7)
;; VARIANT-companion §2, §7: the player starts a new game or loads one
(func $C_GameStarted (call $cmp_reset_game))
(func $C_GameLoaded (call $cmp_reset_game))
(func $cmp_reset_game
  (if (i32.and (global.get $demoplayback) (i32.eqz (global.get $run_kind))) (then (return)))
  (call $order_end (i32.const 12))
  (global.set $takeover (i32.const 0))
  (global.set $after_still (i32.const 0))
  (global.set $permission (i32.const 1))
  (global.set $wspeed (i32.const 1000000))
  (call $C_ResetNumbers)
  (call $C_GuideOff (i32.const 0))
  (global.set $redraw (i32.const 1)))

;; VARIANT-companion §5.5: the line on the screen; result: a text pointer or 0
(func $C_LineText (result i32)
  (if (global.get $after_still) (then (return (i32.const @STR_LN_YOURTURN))))
  (if (i32.eqz (global.get $takeover)) (then (return (i32.const 0))))
  (if (i32.eqz (call $C_WorldRate)) (then (return (i32.const @STR_LN_THINKING))))
  (if (i32.lt_s (call $C_WorldRate) (i32.const 1000))
    (then
      (call $strcpy (i32.const 0x6A0300) (i32.const @STR_LN_WORLDAT))
      (call $str_append_int (i32.const 0x6A0300) (i32.div_u (i32.add (global.get $wspeed) (i32.const 5000)) (i32.const 10000)))
      (call $strcat (i32.const 0x6A0300) (i32.const @STR_LN_WORLDAT2))
      (return (i32.const 0x6A0300))))
  (i32.const @STR_LN_PLAYING))
(; str LN_YOURTURN "YOUR TURN. PRESS ANY KEY." ;)
(; str LN_THINKING "CLAUDE IS THINKING. PRESS ANY KEY." ;)
(; str LN_PLAYING "CLAUDE IS PLAYING. PRESS ANY KEY." ;)
(; str LN_WORLDAT "WORLD AT " ;)
(; str LN_WORLDAT2 "%. PRESS ANY KEY." ;)

;; glue: buttons outside the picture
(func (export "agree") (global.set $permission (i32.const 1)) (global.set $redraw (i32.const 1)))
(func (export "guide_on") (result i32) (call $C_GuideIsOn))
(func (export "hide_guide") (call $C_GuideOff (i32.const 5)) (global.set $redraw (i32.const 1)))
(func (export "order_buf") (result i32) (i32.const @ORDERBUF)) ;; glue
(func (export "level_visible") (result i32) (global.get $level_pic_ok)) ;; glue
