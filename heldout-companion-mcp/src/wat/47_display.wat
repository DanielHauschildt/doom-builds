;; Order of drawing, view border, pause, title page, start of the screen melt (spec 10 §0.4, §0.5, §7)

(global $wipegamestate (export "wipegamestate") (mut i32) (i32.const @GS_DEMOSCREEN))
(global $dd_oldgamestate (mut i32) (i32.const -1))
(global $dd_fullscreen (mut i32) (i32.const 0))
(global $dd_viewactivestate (mut i32) (i32.const 0))
(global $dd_menuactivestate (mut i32) (i32.const 0))
(global $dd_inhelpstate (mut i32) (i32.const 0))
(global $dd_borderdrawcount (mut i32) (i32.const 0))

;; spec 10 §7: the next picture begins with a melt (end picture, cast; level starts use $force_wipe)
(func $D_ForceWipe (global.set $wipegamestate (i32.const -1)))

;; spec 10 §0.4 step 4: title page
(func $D_PageDrawer
  (if (i32.ge_s (global.get $pagename) (i32.const 0))
    (then (call $V_DrawPatch (i32.const 0) (i32.const 0) (i32.const 0) (call $W_LumpPtr (global.get $pagename))))))

;; spec 10 §0.4: one picture into screen 0; result 1 if it begins a screen melt (then the old picture is shown
;; and $D_WipeStep makes the steps)
(func $D_Display (result i32)
  (local $wipe i32) (local $redrawsbar i32) (local $level i32) (local $y i32)
  (if (global.get $nodrawers) (then (return (i32.const 0))))
  ;; 1.
  (if (global.get $setsizeneeded)
    (then (call $R_ExecuteSetViewSize) (global.set $dd_oldgamestate (i32.const -1)) (global.set $dd_borderdrawcount (i32.const 3))))
  ;; 2.
  (if (global.get $force_wipe) (then (global.set $force_wipe (i32.const 0)) (global.set $wipegamestate (i32.const -1))))
  (local.set $wipe (i32.ne (global.get $gamestate) (global.get $wipegamestate)))
  (if (local.get $wipe) (then (call $wipe_StartScreen)))
  (local.set $level (i32.and (i32.eq (global.get $gamestate) (i32.const @GS_LEVEL)) (i32.ne (global.get $gametic) (i32.const 0))))
  ;; 3.
  (if (local.get $level) (then (call $HU_Erase)))
  ;; 4.
  (if (local.get $level)
    (then
      (if (global.get $automapactive) (then (call $AM_Drawer)))
      (if (i32.or (local.get $wipe) (i32.and (i32.ne (global.get $viewheight) (i32.const 200)) (global.get $dd_fullscreen)))
        (then (local.set $redrawsbar (i32.const 1))))
      (if (i32.and (global.get $dd_inhelpstate) (i32.eqz (global.get $inhelpscreens))) (then (local.set $redrawsbar (i32.const 1))))
      (call $ST_Drawer (i32.eq (global.get $viewheight) (i32.const 200)) (local.get $redrawsbar))
      (global.set $dd_fullscreen (i32.eq (global.get $viewheight) (i32.const 200)))))
  (if (i32.eq (global.get $gamestate) (i32.const @GS_INTERMISSION)) (then (call $WI_Drawer)))
  (if (i32.eq (global.get $gamestate) (i32.const @GS_FINALE)) (then (call $F_Drawer)))
  (if (i32.eq (global.get $gamestate) (i32.const @GS_DEMOSCREEN)) (then (call $D_PageDrawer)))
  (if (i32.and (local.get $level) (i32.eqz (global.get $automapactive)))
    (then (call $R_RenderPlayerView (call $player (global.get $displayplayer)))))
  (if (local.get $level) (then (call $HU_Drawer)))
  ;; 5.
  (if (i32.and (i32.ne (global.get $gamestate) (global.get $dd_oldgamestate)) (i32.ne (global.get $gamestate) (i32.const @GS_LEVEL)))
    (then (call $V_SetPalette (i32.const 0)) (call $ST_ForgetPalette)))
  ;; 6. (spec 10 §0.5)
  (if (i32.and (i32.eq (global.get $gamestate) (i32.const @GS_LEVEL)) (i32.ne (global.get $dd_oldgamestate) (i32.const @GS_LEVEL)))
    (then (global.set $dd_viewactivestate (i32.const 0)) (call $R_FillBackScreen)))
  (if (i32.and (i32.and (i32.eq (global.get $gamestate) (i32.const @GS_LEVEL)) (i32.eqz (global.get $automapactive)))
               (i32.ne (global.get $scaledviewwidth) (i32.const 320)))
    (then
      (if (i32.or (i32.or (global.get $menuactive) (global.get $dd_menuactivestate)) (i32.eqz (global.get $dd_viewactivestate)))
        (then (global.set $dd_borderdrawcount (i32.const 3))))
      (if (global.get $dd_borderdrawcount)
        (then (call $R_DrawViewBorder) (global.set $dd_borderdrawcount (i32.sub (global.get $dd_borderdrawcount) (i32.const 1)))))))
  (call $C_DrawOverlay)
  (global.set $dd_menuactivestate (global.get $menuactive))
  (global.set $dd_viewactivestate (global.get $viewactive))
  (global.set $dd_inhelpstate (global.get $inhelpscreens))
  (global.set $dd_oldgamestate (global.get $gamestate))
  (global.set $wipegamestate (global.get $gamestate))
  ;; 7.
  (if (global.get $paused)
    (then
      (local.set $y (if (result i32) (global.get $automapactive) (then (i32.const 4)) (else (i32.add (global.get $viewwindowy) (i32.const 4)))))
      (call $V_DrawNamed (i32.add (global.get $viewwindowx) (i32.div_s (i32.sub (global.get $scaledviewwidth) (i32.const 68)) (i32.const 2)))
        (local.get $y) (i32.const @STR_MN_PAUSE))))
  ;; 8.
  (call $M_Drawer)
  (if (i32.eqz (local.get $wipe)) (then (return (i32.const 0))))
  (call $wipe_EndScreen)
  (i32.const 1))

;; spec 10 §7: steps of the melt for the tics that passed, then the menu on top; result 1 when the melt is over
(func $D_WipeStep (param $tics i32) (result i32)
  (local $done i32)
  (if (i32.lt_s (local.get $tics) (i32.const 1)) (then (local.set $tics (i32.const 1))))
  (local.set $done (call $wipe_ScreenWipe (local.get $tics)))
  (call $M_Drawer)
  (local.get $done))
