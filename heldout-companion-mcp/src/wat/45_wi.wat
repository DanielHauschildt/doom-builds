;; Intermission (spec 10 §5)

(global $wi_wbs (mut i32) (i32.const @WMINFO))
(global $wi_epsd (mut i32) (i32.const 0))
(global $wi_state (mut i32) (i32.const 0))           ;; 0 statistics, 1 map, 2 end
(global $wi_accel (mut i32) (i32.const 0))
(global $wi_cnt (mut i32) (i32.const 0))
(global $wi_bcnt (mut i32) (i32.const 0))
(global $wi_sp (mut i32) (i32.const 0))              ;; step of the counting
(global $wi_pause (mut i32) (i32.const 0))
(global $wi_cnt_time (mut i32) (i32.const 0))
(global $wi_cnt_par (mut i32) (i32.const 0))
(global $wi_dofrags (mut i32) (i32.const 0))
(global $wi_pointeron (mut i32) (i32.const 0))
(global $wi_me (mut i32) (i32.const 0))

(; str WI_WIMAP "WIMAP" ;)
(; str WI_INTERPIC "INTERPIC" ;)
(; str WI_WILV "WILV" ;)
(; str WI_CWILV "CWILV" ;)
(; str WI_WIF "WIF" ;)
(; str WI_WIENTER "WIENTER" ;)
(; str WI_WINUM "WINUM" ;)
(; str WI_WIMINUS "WIMINUS" ;)
(; str WI_WIPCNT "WIPCNT" ;)
(; str WI_WICOLON "WICOLON" ;)
(; str WI_WISUCKS "WISUCKS" ;)
(; str WI_WIOSTK "WIOSTK" ;)
(; str WI_WIOSTI "WIOSTI" ;)
(; str WI_WIOBJ "WIOBJ" ;)
(; str WI_WISCRT2 "WISCRT2" ;)
(; str WI_WIOSTS "WIOSTS" ;)
(; str WI_WIFRGS "WIFRGS" ;)
(; str WI_WITIME "WITIME" ;)
(; str WI_WIPAR "WIPAR" ;)
(; str WI_WIMSTT "WIMSTT" ;)
(; str WI_WIKILRS "WIKILRS" ;)
(; str WI_WIVCTMS "WIVCTMS" ;)
(; str WI_STPB "STPB" ;)
(; str WI_STFST01 "STFST01" ;)
(; str WI_STFDEAD0 "STFDEAD0" ;)
(; str WI_WISPLAT "WISPLAT" ;)
(; str WI_WIURH0 "WIURH0" ;)
(; str WI_WIURH1 "WIURH1" ;)
(; str WI_WIA "WIA" ;)
(; str WI_BADMAP "WI_drawLF: bad map number" ;)
(; str WI_MAP33 "MAP33" ;)

;; spec 10 §5.7: places of the maps and the animations
(func $wi_inittables
  (i32.store (i32.const 144640) (i32.const 185)) (i32.store (i32.const 144644) (i32.const 164))
  (i32.store (i32.const 144648) (i32.const 148)) (i32.store (i32.const 144652) (i32.const 143))
  (i32.store (i32.const 144656) (i32.const 69)) (i32.store (i32.const 144660) (i32.const 122))
  (i32.store (i32.const 144664) (i32.const 209)) (i32.store (i32.const 144668) (i32.const 102))
  (i32.store (i32.const 144672) (i32.const 116)) (i32.store (i32.const 144676) (i32.const 89))
  (i32.store (i32.const 144680) (i32.const 166)) (i32.store (i32.const 144684) (i32.const 55))
  (i32.store (i32.const 144688) (i32.const 71)) (i32.store (i32.const 144692) (i32.const 56))
  (i32.store (i32.const 144696) (i32.const 135)) (i32.store (i32.const 144700) (i32.const 29))
  (i32.store (i32.const 144704) (i32.const 71)) (i32.store (i32.const 144708) (i32.const 24))
  (i32.store (i32.const 144712) (i32.const 254)) (i32.store (i32.const 144716) (i32.const 25))
  (i32.store (i32.const 144720) (i32.const 97)) (i32.store (i32.const 144724) (i32.const 50))
  (i32.store (i32.const 144728) (i32.const 188)) (i32.store (i32.const 144732) (i32.const 64))
  (i32.store (i32.const 144736) (i32.const 128)) (i32.store (i32.const 144740) (i32.const 78))
  (i32.store (i32.const 144744) (i32.const 214)) (i32.store (i32.const 144748) (i32.const 92))
  (i32.store (i32.const 144752) (i32.const 133)) (i32.store (i32.const 144756) (i32.const 130))
  (i32.store (i32.const 144760) (i32.const 208)) (i32.store (i32.const 144764) (i32.const 136))
  (i32.store (i32.const 144768) (i32.const 148)) (i32.store (i32.const 144772) (i32.const 140))
  (i32.store (i32.const 144776) (i32.const 235)) (i32.store (i32.const 144780) (i32.const 158))
  (i32.store (i32.const 144784) (i32.const 156)) (i32.store (i32.const 144788) (i32.const 168))
  (i32.store (i32.const 144792) (i32.const 48)) (i32.store (i32.const 144796) (i32.const 154))
  (i32.store (i32.const 144800) (i32.const 174)) (i32.store (i32.const 144804) (i32.const 95))
  (i32.store (i32.const 144808) (i32.const 265)) (i32.store (i32.const 144812) (i32.const 75))
  (i32.store (i32.const 144816) (i32.const 130)) (i32.store (i32.const 144820) (i32.const 48))
  (i32.store (i32.const 144824) (i32.const 279)) (i32.store (i32.const 144828) (i32.const 23))
  (i32.store (i32.const 144832) (i32.const 198)) (i32.store (i32.const 144836) (i32.const 48))
  (i32.store (i32.const 144840) (i32.const 140)) (i32.store (i32.const 144844) (i32.const 25))
  (i32.store (i32.const 144848) (i32.const 281)) (i32.store (i32.const 144852) (i32.const 136))
  (i32.store (i32.const 145152) (i32.const 0)) (i32.store (i32.const 145156) (i32.const 11)) (i32.store (i32.const 145160) (i32.const 3)) (i32.store (i32.const 145164) (i32.const 224)) (i32.store (i32.const 145168) (i32.const 104)) (i32.store (i32.const 145172) (i32.const 0))
  (i32.store (i32.const 145176) (i32.const 0)) (i32.store (i32.const 145180) (i32.const 11)) (i32.store (i32.const 145184) (i32.const 3)) (i32.store (i32.const 145188) (i32.const 184)) (i32.store (i32.const 145192) (i32.const 160)) (i32.store (i32.const 145196) (i32.const 0))
  (i32.store (i32.const 145200) (i32.const 0)) (i32.store (i32.const 145204) (i32.const 11)) (i32.store (i32.const 145208) (i32.const 3)) (i32.store (i32.const 145212) (i32.const 112)) (i32.store (i32.const 145216) (i32.const 136)) (i32.store (i32.const 145220) (i32.const 0))
  (i32.store (i32.const 145224) (i32.const 0)) (i32.store (i32.const 145228) (i32.const 11)) (i32.store (i32.const 145232) (i32.const 3)) (i32.store (i32.const 145236) (i32.const 72)) (i32.store (i32.const 145240) (i32.const 112)) (i32.store (i32.const 145244) (i32.const 0))
  (i32.store (i32.const 145248) (i32.const 0)) (i32.store (i32.const 145252) (i32.const 11)) (i32.store (i32.const 145256) (i32.const 3)) (i32.store (i32.const 145260) (i32.const 88)) (i32.store (i32.const 145264) (i32.const 96)) (i32.store (i32.const 145268) (i32.const 0))
  (i32.store (i32.const 145272) (i32.const 0)) (i32.store (i32.const 145276) (i32.const 11)) (i32.store (i32.const 145280) (i32.const 3)) (i32.store (i32.const 145284) (i32.const 64)) (i32.store (i32.const 145288) (i32.const 48)) (i32.store (i32.const 145292) (i32.const 0))
  (i32.store (i32.const 145296) (i32.const 0)) (i32.store (i32.const 145300) (i32.const 11)) (i32.store (i32.const 145304) (i32.const 3)) (i32.store (i32.const 145308) (i32.const 192)) (i32.store (i32.const 145312) (i32.const 40)) (i32.store (i32.const 145316) (i32.const 0))
  (i32.store (i32.const 145320) (i32.const 0)) (i32.store (i32.const 145324) (i32.const 11)) (i32.store (i32.const 145328) (i32.const 3)) (i32.store (i32.const 145332) (i32.const 136)) (i32.store (i32.const 145336) (i32.const 16)) (i32.store (i32.const 145340) (i32.const 0))
  (i32.store (i32.const 145344) (i32.const 0)) (i32.store (i32.const 145348) (i32.const 11)) (i32.store (i32.const 145352) (i32.const 3)) (i32.store (i32.const 145356) (i32.const 80)) (i32.store (i32.const 145360) (i32.const 16)) (i32.store (i32.const 145364) (i32.const 0))
  (i32.store (i32.const 145368) (i32.const 0)) (i32.store (i32.const 145372) (i32.const 11)) (i32.store (i32.const 145376) (i32.const 3)) (i32.store (i32.const 145380) (i32.const 64)) (i32.store (i32.const 145384) (i32.const 24)) (i32.store (i32.const 145388) (i32.const 0))
  (i32.store (i32.const 145392) (i32.const 2)) (i32.store (i32.const 145396) (i32.const 11)) (i32.store (i32.const 145400) (i32.const 1)) (i32.store (i32.const 145404) (i32.const 128)) (i32.store (i32.const 145408) (i32.const 136)) (i32.store (i32.const 145412) (i32.const 1))
  (i32.store (i32.const 145416) (i32.const 2)) (i32.store (i32.const 145420) (i32.const 11)) (i32.store (i32.const 145424) (i32.const 1)) (i32.store (i32.const 145428) (i32.const 128)) (i32.store (i32.const 145432) (i32.const 136)) (i32.store (i32.const 145436) (i32.const 2))
  (i32.store (i32.const 145440) (i32.const 2)) (i32.store (i32.const 145444) (i32.const 11)) (i32.store (i32.const 145448) (i32.const 1)) (i32.store (i32.const 145452) (i32.const 128)) (i32.store (i32.const 145456) (i32.const 136)) (i32.store (i32.const 145460) (i32.const 3))
  (i32.store (i32.const 145464) (i32.const 2)) (i32.store (i32.const 145468) (i32.const 11)) (i32.store (i32.const 145472) (i32.const 1)) (i32.store (i32.const 145476) (i32.const 128)) (i32.store (i32.const 145480) (i32.const 136)) (i32.store (i32.const 145484) (i32.const 4))
  (i32.store (i32.const 145488) (i32.const 2)) (i32.store (i32.const 145492) (i32.const 11)) (i32.store (i32.const 145496) (i32.const 1)) (i32.store (i32.const 145500) (i32.const 128)) (i32.store (i32.const 145504) (i32.const 136)) (i32.store (i32.const 145508) (i32.const 5))
  (i32.store (i32.const 145512) (i32.const 2)) (i32.store (i32.const 145516) (i32.const 11)) (i32.store (i32.const 145520) (i32.const 1)) (i32.store (i32.const 145524) (i32.const 128)) (i32.store (i32.const 145528) (i32.const 136)) (i32.store (i32.const 145532) (i32.const 6))
  (i32.store (i32.const 145536) (i32.const 2)) (i32.store (i32.const 145540) (i32.const 11)) (i32.store (i32.const 145544) (i32.const 1)) (i32.store (i32.const 145548) (i32.const 128)) (i32.store (i32.const 145552) (i32.const 136)) (i32.store (i32.const 145556) (i32.const 7))
  (i32.store (i32.const 145560) (i32.const 2)) (i32.store (i32.const 145564) (i32.const 11)) (i32.store (i32.const 145568) (i32.const 3)) (i32.store (i32.const 145572) (i32.const 192)) (i32.store (i32.const 145576) (i32.const 144)) (i32.store (i32.const 145580) (i32.const 8))
  (i32.store (i32.const 145584) (i32.const 2)) (i32.store (i32.const 145588) (i32.const 11)) (i32.store (i32.const 145592) (i32.const 1)) (i32.store (i32.const 145596) (i32.const 128)) (i32.store (i32.const 145600) (i32.const 136)) (i32.store (i32.const 145604) (i32.const 8))
  (i32.store (i32.const 145632) (i32.const 0)) (i32.store (i32.const 145636) (i32.const 11)) (i32.store (i32.const 145640) (i32.const 3)) (i32.store (i32.const 145644) (i32.const 104)) (i32.store (i32.const 145648) (i32.const 168)) (i32.store (i32.const 145652) (i32.const 0))
  (i32.store (i32.const 145656) (i32.const 0)) (i32.store (i32.const 145660) (i32.const 11)) (i32.store (i32.const 145664) (i32.const 3)) (i32.store (i32.const 145668) (i32.const 40)) (i32.store (i32.const 145672) (i32.const 136)) (i32.store (i32.const 145676) (i32.const 0))
  (i32.store (i32.const 145680) (i32.const 0)) (i32.store (i32.const 145684) (i32.const 11)) (i32.store (i32.const 145688) (i32.const 3)) (i32.store (i32.const 145692) (i32.const 160)) (i32.store (i32.const 145696) (i32.const 96)) (i32.store (i32.const 145700) (i32.const 0))
  (i32.store (i32.const 145704) (i32.const 0)) (i32.store (i32.const 145708) (i32.const 11)) (i32.store (i32.const 145712) (i32.const 3)) (i32.store (i32.const 145716) (i32.const 104)) (i32.store (i32.const 145720) (i32.const 80)) (i32.store (i32.const 145724) (i32.const 0))
  (i32.store (i32.const 145728) (i32.const 0)) (i32.store (i32.const 145732) (i32.const 11)) (i32.store (i32.const 145736) (i32.const 3)) (i32.store (i32.const 145740) (i32.const 120)) (i32.store (i32.const 145744) (i32.const 32)) (i32.store (i32.const 145748) (i32.const 0))
  (i32.store (i32.const 145752) (i32.const 0)) (i32.store (i32.const 145756) (i32.const 8)) (i32.store (i32.const 145760) (i32.const 3)) (i32.store (i32.const 145764) (i32.const 40)) (i32.store (i32.const 145768) (i32.const 0)) (i32.store (i32.const 145772) (i32.const 0)))

;; glue
(func $wi_plyr (param $i i32) (result i32)
  (i32.add (i32.add (global.get $wi_wbs) (i32.const @WB_PLYR)) (i32.mul (local.get $i) (i32.const @WBP_SIZE))))
;; glue
(func $wi_wb (param $off i32) (result i32) (i32.load (i32.add (global.get $wi_wbs) (local.get $off))))
;; glue
(func $wi_arr (param $base i32) (param $i i32) (result i32) (i32.add (local.get $base) (i32.shl (local.get $i) (i32.const 2))))
;; glue
(func $wi_anim (param $i i32) (result i32) (i32.add (i32.const @WI_ANIMS) (i32.shl (local.get $i) (i32.const 6))))
;; glue
(func $wi_numanims (result i32)
  (if (result i32) (i32.eqz (global.get $wi_epsd)) (then (i32.const 10))
    (else (if (result i32) (i32.eq (global.get $wi_epsd) (i32.const 1)) (then (i32.const 9)) (else (i32.const 6))))))
;; glue
(func $wi_hasanims (result i32)
  (i32.and (i32.eqz (global.get $commercial)) (i32.lt_s (global.get $wi_epsd) (i32.const 3))))

;; spec 10 §5.4: goals
(func $wi_pct (param $v i32) (param $total i32) (result i32)
  (i32.div_s (i32.mul (local.get $v) (i32.const 100)) (call $wi_wb (local.get $total))))
;; glue
(func $wi_gkills (param $i i32) (result i32) (call $wi_pct (i32.load offset=@WBP_KILLS (call $wi_plyr (local.get $i))) (i32.const @WB_MAXKILLS)))
;; glue
(func $wi_gitems (param $i i32) (result i32) (call $wi_pct (i32.load offset=@WBP_ITEMS (call $wi_plyr (local.get $i))) (i32.const @WB_MAXITEMS)))
;; glue
(func $wi_gsecret (param $i i32) (result i32) (call $wi_pct (i32.load offset=@WBP_SECRET (call $wi_plyr (local.get $i))) (i32.const @WB_MAXSECRET)))
;; spec 10 §5.5: frags of a player
(func $wi_fragsum (param $p i32) (result i32)
  (local $i i32) (local $f i32) (local $a i32)
  (local.set $a (i32.add (call $wi_plyr (local.get $p)) (i32.const @WBP_FRAGS)))
  (loop $l
    (if (i32.and (call $playeringame (local.get $i)) (i32.ne (local.get $i) (local.get $p)))
      (then (local.set $f (i32.add (local.get $f) (i32.load (call $wi_arr (local.get $a) (local.get $i)))))))
    (local.set $i (i32.add (local.get $i) (i32.const 1)))
    (br_if $l (i32.lt_s (local.get $i) (i32.const 4))))
  (i32.sub (local.get $f) (i32.load (call $wi_arr (local.get $a) (local.get $p)))))

;; spec 10 §5.7: animations set up, all invisible
(func $wi_initanims
  (local $i i32) (local $a i32)
  (if (i32.eqz (call $wi_hasanims)) (then (return)))
  (block $b (loop $l
    (br_if $b (i32.ge_s (local.get $i) (call $wi_numanims)))
    (local.set $a (call $wi_anim (local.get $i)))
    (i32.store offset=28 (local.get $a) (i32.const -1))
    (if (i32.eqz (i32.load (local.get $a)))
      (then (i32.store offset=24 (local.get $a) (i32.add (i32.add (global.get $wi_bcnt) (i32.const 1))
              (i32.rem_u (call $M_Random) (i32.load offset=4 (local.get $a))))))
      (else (i32.store offset=24 (local.get $a) (i32.add (global.get $wi_bcnt) (i32.const 1)))))
    (local.set $i (i32.add (local.get $i) (i32.const 1)))
    (br $l))))
;; spec 10 §5.7: animations each tic
(func $wi_updateanims
  (local $i i32) (local $a i32)
  (if (i32.eqz (call $wi_hasanims)) (then (return)))
  (block $b (loop $l
    (br_if $b (i32.ge_s (local.get $i) (call $wi_numanims)))
    (local.set $a (call $wi_anim (local.get $i)))
    (if (i32.eq (global.get $wi_bcnt) (i32.load offset=24 (local.get $a)))
      (then
        (if (i32.eqz (i32.load (local.get $a)))
          (then
            (i32.store offset=28 (local.get $a) (i32.add (i32.load offset=28 (local.get $a)) (i32.const 1)))
            (if (i32.ge_s (i32.load offset=28 (local.get $a)) (i32.load offset=8 (local.get $a))) (then (i32.store offset=28 (local.get $a) (i32.const 0))))
            (i32.store offset=24 (local.get $a) (i32.add (global.get $wi_bcnt) (i32.load offset=4 (local.get $a)))))
          (else
            (if (i32.and (i32.eqz (i32.and (i32.eqz (global.get $wi_state)) (i32.eq (local.get $i) (i32.const 7))))
                         (i32.eq (call $wi_wb (i32.const @WB_NEXT)) (i32.load offset=20 (local.get $a))))
              (then
                (i32.store offset=28 (local.get $a) (i32.add (i32.load offset=28 (local.get $a)) (i32.const 1)))
                (if (i32.eq (i32.load offset=28 (local.get $a)) (i32.load offset=8 (local.get $a)))
                  (then (i32.store offset=28 (local.get $a) (i32.sub (i32.load offset=28 (local.get $a)) (i32.const 1)))))
                (i32.store offset=24 (local.get $a) (i32.add (global.get $wi_bcnt) (i32.load offset=4 (local.get $a))))))))))
    (local.set $i (i32.add (local.get $i) (i32.const 1)))
    (br $l))))
;; spec 10 §5.7
(func $wi_drawanims
  (local $i i32) (local $a i32)
  (if (i32.eqz (call $wi_hasanims)) (then (return)))
  (block $b (loop $l
    (br_if $b (i32.ge_s (local.get $i) (call $wi_numanims)))
    (local.set $a (call $wi_anim (local.get $i)))
    (if (i32.ge_s (i32.load offset=28 (local.get $a)) (i32.const 0))
      (then (call $V_DrawPatch (i32.load offset=12 (local.get $a)) (i32.load offset=16 (local.get $a)) (i32.const 0)
              (i32.load offset=32 (i32.add (local.get $a) (i32.shl (i32.load offset=28 (local.get $a)) (i32.const 2)))))))
    (local.set $i (i32.add (local.get $i) (i32.const 1)))
    (br $l))))

;; spec 10 §5.3: background and animations
(func $wi_background
  (call $V_DrawNamed (i32.const 0) (i32.const 0)
    (if (result i32) (i32.or (global.get $commercial) (i32.gt_s (global.get $wi_epsd) (i32.const 2)))
      (then (i32.const @STR_WI_INTERPIC))
      (else (call $mkname (i32.const @STR_WI_WIMAP) (global.get $wi_epsd) (i32.const 1) (i32.const 0)))))
  (call $wi_drawanims))

;; spec 10 §5.3: graphic of a map's name (counted from 0)
(func $wi_lname (param $m i32) (result i32)
  (if (result i32) (global.get $commercial)
    (then (call $pname (call $mkname (i32.const @STR_WI_CWILV) (local.get $m) (i32.const 2) (i32.const 0))))
    (else (call $pname (call $mkname (i32.const @STR_WI_WILV) (i32.add (i32.mul (global.get $wi_epsd) (i32.const 10)) (local.get $m)) (i32.const 2) (i32.const 0))))))
;; glue
(func $wi_center (param $y i32) (param $p i32)
  (call $V_DrawPatch (i32.div_s (i32.sub (i32.const 320) (call $pw (local.get $p))) (i32.const 2)) (local.get $y) (i32.const 0) (local.get $p)))
;; spec 10 §5.3: "finished"
(func $wi_drawLF
  (local $last i32) (local $p i32) (local $y i32)
  (local.set $last (call $wi_wb (i32.const @WB_LAST)))
  (local.set $y (i32.const 2))
  (if (i32.or (i32.eqz (global.get $commercial)) (i32.lt_s (local.get $last) (i32.const 32)))
    (then
      (local.set $p (call $wi_lname (local.get $last)))
      (call $wi_center (local.get $y) (local.get $p))
      (local.set $y (i32.add (local.get $y) (i32.div_s (i32.mul (i32.const 5) (call $ph (local.get $p))) (i32.const 4))))
      (call $wi_center (local.get $y) (call $pname (i32.const @STR_WI_WIF)))
      (return)))
  (if (i32.eq (local.get $last) (i32.const 32))
    (then (call $wi_center (local.get $y) (call $pname (i32.const @STR_WI_WIF))) (return)))
  (call $I_Error (i32.const @STR_WI_BADMAP)))
;; spec 10 §5.3: "entering"
(func $wi_drawEL
  (local $p i32) (local $y i32)
  (local.set $y (i32.const 2))
  (call $wi_center (local.get $y) (call $pname (i32.const @STR_WI_WIENTER)))
  (local.set $p (call $wi_lname (call $wi_wb (i32.const @WB_NEXT))))
  (local.set $y (i32.add (local.get $y) (i32.div_s (i32.mul (i32.const 5) (call $ph (local.get $p))) (i32.const 4))))
  (call $wi_center (local.get $y) (local.get $p)))

;; spec 10 §5.3: numbers; result the left edge
(func $wi_drawnum (param $x i32) (param $y i32) (param $n i32) (param $digits i32) (result i32)
  (local $w i32) (local $t i32) (local $neg i32) (local $m i32)
  (local.set $w (call $pw (i32.load (i32.const @WI_NUMS))))
  (if (i32.lt_s (local.get $digits) (i32.const 0))
    (then
      (if (i32.eqz (local.get $n)) (then (local.set $digits (i32.const 1)))
        (else
          (local.set $digits (i32.const 0))
          (local.set $t (local.get $n))
          (block $b (loop $l
            (br_if $b (i32.eqz (local.get $t)))
            (local.set $t (i32.div_s (local.get $t) (i32.const 10)))
            (local.set $digits (i32.add (local.get $digits) (i32.const 1)))
            (br $l)))))))
  (local.set $neg (i32.lt_s (local.get $n) (i32.const 0)))
  (if (local.get $neg) (then (local.set $n (i32.sub (i32.const 0) (local.get $n)))))
  (if (i32.eq (local.get $n) (i32.const 1994)) (then (return (i32.const 0))))
  (block $b (loop $l
    (br_if $b (i32.le_s (local.get $digits) (i32.const 0)))
    (local.set $digits (i32.sub (local.get $digits) (i32.const 1)))
    (local.set $x (i32.sub (local.get $x) (local.get $w)))
    (call $V_DrawPatch (local.get $x) (local.get $y) (i32.const 0) (i32.load (call $wi_arr (i32.const @WI_NUMS) (i32.rem_u (local.get $n) (i32.const 10)))))
    (local.set $n (i32.div_u (local.get $n) (i32.const 10)))
    (br $l)))
  (if (local.get $neg)
    (then
      (local.set $x (i32.sub (local.get $x) (i32.const 8)))
      (local.set $m (call $ptry (i32.const @STR_WI_WIMINUS)))
      (if (local.get $m) (then (call $V_DrawPatch (local.get $x) (local.get $y) (i32.const 0) (local.get $m))))))
  (local.get $x))
;; spec 10 §5.3: percent
(func $wi_drawpercent (param $x i32) (param $y i32) (param $p i32)
  (if (i32.lt_s (local.get $p) (i32.const 0)) (then (return)))
  (call $V_DrawNamed (local.get $x) (local.get $y) (i32.const @STR_WI_WIPCNT))
  (drop (call $wi_drawnum (local.get $x) (local.get $y) (local.get $p) (i32.const -1))))
;; spec 10 §5.3: time
(func $wi_drawtime (param $x i32) (param $y i32) (param $t i32)
  (local $div i32) (local $colon i32) (local $s i32)
  (if (i32.lt_s (local.get $t) (i32.const 0)) (then (return)))
  (if (i32.le_s (local.get $t) (i32.const 3599))
    (then
      (local.set $colon (call $pname (i32.const @STR_WI_WICOLON)))
      (local.set $div (i32.const 1))
      (loop $l
        (local.set $x (i32.sub (call $wi_drawnum (local.get $x) (local.get $y) (i32.rem_s (i32.div_s (local.get $t) (local.get $div)) (i32.const 60)) (i32.const 2))
                               (call $pw (local.get $colon))))
        (local.set $div (i32.mul (local.get $div) (i32.const 60)))
        (if (i32.or (i32.eq (local.get $div) (i32.const 60)) (i32.ne (i32.div_s (local.get $t) (local.get $div)) (i32.const 0)))
          (then (call $V_DrawPatch (local.get $x) (local.get $y) (i32.const 0) (local.get $colon))))
        (br_if $l (i32.ne (i32.div_s (local.get $t) (local.get $div)) (i32.const 0)))))
    (else
      (local.set $s (call $pname (i32.const @STR_WI_WISUCKS)))
      (call $V_DrawPatch (i32.sub (local.get $x) (call $pw (local.get $s))) (local.get $y) (i32.const 0) (local.get $s)))))

;; ---------------------------------------------------------------- phases
;; spec 10 §5.1: end phase
(func $wi_initnostate
  (global.set $wi_state (i32.const 2))
  (global.set $wi_accel (i32.const 0))
  (global.set $wi_cnt (i32.const 10)))
;; spec 10 §5.1: map phase
(func $wi_initshownextloc
  (global.set $wi_state (i32.const 1))
  (global.set $wi_accel (i32.const 0))
  (global.set $wi_cnt (i32.const 140))
  (call $wi_initanims))
;; spec 10 §5.1
(func $wi_nextphase
  (if (global.get $commercial) (then (call $wi_initnostate)) (else (call $wi_initshownextloc))))

;; spec 10 §5.4: single player
(func $wi_initstats
  (global.set $wi_state (i32.const 0))
  (global.set $wi_accel (i32.const 0))
  (global.set $wi_sp (i32.const 1))
  (i32.store (i32.const @WI_CNT_KILLS) (i32.const -1))
  (i32.store (i32.const @WI_CNT_ITEMS) (i32.const -1))
  (i32.store (i32.const @WI_CNT_SECRET) (i32.const -1))
  (global.set $wi_cnt_time (i32.const -1))
  (global.set $wi_cnt_par (i32.const -1))
  (global.set $wi_pause (i32.const 35))
  (call $wi_initanims))
;; spec 10 §5.4
(func $wi_pistol
  (if (i32.eqz (i32.and (global.get $wi_bcnt) (i32.const 3))) (then (call $S_StartSound (i32.const 0) (i32.const @SFX_PISTOL)))))
;; glue
(func $wi_stime (result i32) (i32.div_s (i32.load offset=@WBP_TIME (call $wi_plyr (global.get $wi_me))) (i32.const 35)))
;; glue
(func $wi_ptime (result i32) (i32.div_s (call $wi_wb (i32.const @WB_PARTIME)) (i32.const 35)))
;; glue: one percentage step of the single player count
(func $wi_spstep (param $addr i32) (param $goal i32)
  (i32.store (local.get $addr) (i32.add (i32.load (local.get $addr)) (i32.const 2)))
  (call $wi_pistol)
  (if (i32.ge_s (i32.load (local.get $addr)) (local.get $goal))
    (then (i32.store (local.get $addr) (local.get $goal))
          (call $S_StartSound (i32.const 0) (i32.const @SFX_BAREXP))
          (global.set $wi_sp (i32.add (global.get $wi_sp) (i32.const 1))))))
;; spec 10 §5.4
(func $wi_updatestats
  (local $me i32)
  (local.set $me (global.get $wi_me))
  (call $wi_updateanims)
  (if (i32.and (global.get $wi_accel) (i32.ne (global.get $wi_sp) (i32.const 10)))
    (then
      (global.set $wi_accel (i32.const 0))
      (i32.store (i32.const @WI_CNT_KILLS) (call $wi_gkills (local.get $me)))
      (i32.store (i32.const @WI_CNT_ITEMS) (call $wi_gitems (local.get $me)))
      (i32.store (i32.const @WI_CNT_SECRET) (call $wi_gsecret (local.get $me)))
      (global.set $wi_cnt_time (call $wi_stime))
      (if (i32.lt_s (global.get $wi_epsd) (i32.const 3)) (then (global.set $wi_cnt_par (call $wi_ptime))))
      (call $S_StartSound (i32.const 0) (i32.const @SFX_BAREXP))
      (global.set $wi_sp (i32.const 10))))
  (if (i32.eq (global.get $wi_sp) (i32.const 2)) (then (call $wi_spstep (i32.const @WI_CNT_KILLS) (call $wi_gkills (local.get $me))) (return)))
  (if (i32.eq (global.get $wi_sp) (i32.const 4)) (then (call $wi_spstep (i32.const @WI_CNT_ITEMS) (call $wi_gitems (local.get $me))) (return)))
  (if (i32.eq (global.get $wi_sp) (i32.const 6)) (then (call $wi_spstep (i32.const @WI_CNT_SECRET) (call $wi_gsecret (local.get $me))) (return)))
  (if (i32.eq (global.get $wi_sp) (i32.const 8))
    (then
      (call $wi_pistol)
      (global.set $wi_cnt_time (i32.add (global.get $wi_cnt_time) (i32.const 3)))
      (if (i32.ge_s (global.get $wi_cnt_time) (call $wi_stime)) (then (global.set $wi_cnt_time (call $wi_stime))))
      (global.set $wi_cnt_par (i32.add (global.get $wi_cnt_par) (i32.const 3)))
      (if (i32.ge_s (global.get $wi_cnt_par) (call $wi_ptime))
        (then
          (global.set $wi_cnt_par (call $wi_ptime))
          (if (i32.ge_s (global.get $wi_cnt_time) (call $wi_stime))
            (then (call $S_StartSound (i32.const 0) (i32.const @SFX_BAREXP)) (global.set $wi_sp (i32.add (global.get $wi_sp) (i32.const 1)))))))
      (return)))
  (if (i32.eq (global.get $wi_sp) (i32.const 10))
    (then (if (global.get $wi_accel) (then (call $S_StartSound (i32.const 0) (i32.const @SFX_SGCOCK)) (call $wi_nextphase))) (return)))
  (if (i32.and (global.get $wi_sp) (i32.const 1))
    (then
      (global.set $wi_pause (i32.sub (global.get $wi_pause) (i32.const 1)))
      (if (i32.eqz (global.get $wi_pause))
        (then (global.set $wi_sp (i32.add (global.get $wi_sp) (i32.const 1))) (global.set $wi_pause (i32.const 35)))))))
;; spec 10 §5.4
(func $wi_drawstats
  (local $lh i32)
  (local.set $lh (i32.div_s (i32.mul (i32.const 3) (call $ph (i32.load (i32.const @WI_NUMS)))) (i32.const 2)))
  (call $wi_background)
  (call $wi_drawLF)
  (call $V_DrawNamed (i32.const 50) (i32.const 50) (i32.const @STR_WI_WIOSTK))
  (call $wi_drawpercent (i32.const 270) (i32.const 50) (i32.load (i32.const @WI_CNT_KILLS)))
  (call $V_DrawNamed (i32.const 50) (i32.add (i32.const 50) (local.get $lh)) (i32.const @STR_WI_WIOSTI))
  (call $wi_drawpercent (i32.const 270) (i32.add (i32.const 50) (local.get $lh)) (i32.load (i32.const @WI_CNT_ITEMS)))
  (call $V_DrawNamed (i32.const 50) (i32.add (i32.const 50) (i32.shl (local.get $lh) (i32.const 1))) (i32.const @STR_WI_WISCRT2))
  (call $wi_drawpercent (i32.const 270) (i32.add (i32.const 50) (i32.shl (local.get $lh) (i32.const 1))) (i32.load (i32.const @WI_CNT_SECRET)))
  (call $V_DrawNamed (i32.const 16) (i32.const 168) (i32.const @STR_WI_WITIME))
  (call $wi_drawtime (i32.const 144) (i32.const 168) (global.get $wi_cnt_time))
  (if (i32.lt_s (global.get $wi_epsd) (i32.const 3))
    (then
      (call $V_DrawNamed (i32.const 176) (i32.const 168) (i32.const @STR_WI_WIPAR))
      (call $wi_drawtime (i32.const 304) (i32.const 168) (global.get $wi_cnt_par)))))

;; spec 10 §5.5: cooperative
(func $wi_initnetgame
  (local $i i32)
  (global.set $wi_state (i32.const 0))
  (global.set $wi_accel (i32.const 0))
  (global.set $wi_sp (i32.const 1))
  (global.set $wi_pause (i32.const 35))
  (loop $l
    (if (call $playeringame (local.get $i))
      (then
        (i32.store (call $wi_arr (i32.const @WI_CNT_KILLS) (local.get $i)) (i32.const 0))
        (i32.store (call $wi_arr (i32.const @WI_CNT_ITEMS) (local.get $i)) (i32.const 0))
        (i32.store (call $wi_arr (i32.const @WI_CNT_SECRET) (local.get $i)) (i32.const 0))
        (i32.store (call $wi_arr (i32.const @WI_CNT_FRAGS) (local.get $i)) (i32.const 0))
        (global.set $wi_dofrags (i32.add (global.get $wi_dofrags) (call $wi_fragsum (local.get $i))))))
    (local.set $i (i32.add (local.get $i) (i32.const 1)))
    (br_if $l (i32.lt_s (local.get $i) (i32.const 4))))
  (global.set $wi_dofrags (i32.ne (global.get $wi_dofrags) (i32.const 0)))
  (call $wi_initanims))
;; glue: goal of a counter (0 kills, 1 items, 2 secrets, 3 frags)
(func $wi_ngoal (param $k i32) (param $i i32) (result i32)
  (if (i32.eqz (local.get $k)) (then (return (call $wi_gkills (local.get $i)))))
  (if (i32.eq (local.get $k) (i32.const 1)) (then (return (call $wi_gitems (local.get $i)))))
  (if (i32.eq (local.get $k) (i32.const 2)) (then (return (call $wi_gsecret (local.get $i)))))
  (call $wi_fragsum (local.get $i)))
;; glue: one step of a cooperative counter; result 1 if any player still counts
(func $wi_ngstep (param $k i32) (param $step i32) (result i32)
  (local $i i32) (local $a i32) (local $g i32) (local $still i32)
  (loop $l
    (if (call $playeringame (local.get $i))
      (then
        (local.set $a (call $wi_arr (i32.add (i32.const @WI_CNT_KILLS) (i32.shl (local.get $k) (i32.const 4))) (local.get $i)))
        (i32.store (local.get $a) (i32.add (i32.load (local.get $a)) (local.get $step)))
        (local.set $g (call $wi_ngoal (local.get $k) (local.get $i)))
        (if (i32.ge_s (i32.load (local.get $a)) (local.get $g))
          (then (i32.store (local.get $a) (local.get $g)))
          (else (local.set $still (i32.const 1))))))
    (local.set $i (i32.add (local.get $i) (i32.const 1)))
    (br_if $l (i32.lt_s (local.get $i) (i32.const 4))))
  (local.get $still))
;; spec 10 §5.5
(func $wi_updatenetgame
  (local $i i32) (local $k i32)
  (call $wi_updateanims)
  (if (i32.and (global.get $wi_accel) (i32.ne (global.get $wi_sp) (i32.const 10)))
    (then
      (global.set $wi_accel (i32.const 0))
      (loop $l
        (if (call $playeringame (local.get $i))
          (then
            (local.set $k (i32.const 0))
            (loop $m
              (if (i32.or (i32.lt_s (local.get $k) (i32.const 3)) (global.get $wi_dofrags))
                (then (i32.store (call $wi_arr (i32.add (i32.const @WI_CNT_KILLS) (i32.shl (local.get $k) (i32.const 4))) (local.get $i))
                        (call $wi_ngoal (local.get $k) (local.get $i)))))
              (local.set $k (i32.add (local.get $k) (i32.const 1)))
              (br_if $m (i32.lt_s (local.get $k) (i32.const 4))))))
        (local.set $i (i32.add (local.get $i) (i32.const 1)))
        (br_if $l (i32.lt_s (local.get $i) (i32.const 4))))
      (call $S_StartSound (i32.const 0) (i32.const @SFX_BAREXP))
      (global.set $wi_sp (i32.const 10))))
  (if (i32.or (i32.or (i32.eq (global.get $wi_sp) (i32.const 2)) (i32.eq (global.get $wi_sp) (i32.const 4))) (i32.eq (global.get $wi_sp) (i32.const 6)))
    (then
      (call $wi_pistol)
      (if (i32.eqz (call $wi_ngstep (i32.div_u (i32.sub (global.get $wi_sp) (i32.const 2)) (i32.const 2)) (i32.const 2)))
        (then
          (call $S_StartSound (i32.const 0) (i32.const @SFX_BAREXP))
          (global.set $wi_sp (i32.add (global.get $wi_sp)
            (if (result i32) (i32.and (i32.eq (global.get $wi_sp) (i32.const 6)) (i32.eqz (global.get $wi_dofrags))) (then (i32.const 3)) (else (i32.const 1)))))))
      (return)))
  (if (i32.eq (global.get $wi_sp) (i32.const 8))
    (then
      (call $wi_pistol)
      (if (i32.eqz (call $wi_ngstep (i32.const 3) (i32.const 1)))
        (then (call $S_StartSound (i32.const 0) (i32.const @SFX_PLDETH)) (global.set $wi_sp (i32.add (global.get $wi_sp) (i32.const 1)))))
      (return)))
  (if (i32.eq (global.get $wi_sp) (i32.const 10))
    (then (if (global.get $wi_accel) (then (call $S_StartSound (i32.const 0) (i32.const @SFX_SGCOCK)) (call $wi_nextphase))) (return)))
  (if (i32.and (global.get $wi_sp) (i32.const 1))
    (then
      (global.set $wi_pause (i32.sub (global.get $wi_pause) (i32.const 1)))
      (if (i32.eqz (global.get $wi_pause))
        (then (global.set $wi_sp (i32.add (global.get $wi_sp) (i32.const 1))) (global.set $wi_pause (i32.const 35)))))))
;; spec 10 §5.5
(func $wi_drawnetgame
  (local $star i32) (local $L i32) (local $pw i32) (local $y i32) (local $i i32) (local $p i32) (local $k i32) (local $items i32)
  (local.set $star (call $pname (i32.const @STR_WI_STFST01)))
  (local.set $L (i32.add (i32.add (i32.const 32) (i32.div_s (call $pw (local.get $star)) (i32.const 2)))
                         (if (result i32) (global.get $wi_dofrags) (then (i32.const 0)) (else (i32.const 32)))))
  (local.set $pw (call $pw (call $pname (i32.const @STR_WI_WIPCNT))))
  (call $wi_background)
  (call $wi_drawLF)
  (local.set $p (call $pname (i32.const @STR_WI_WIOSTK)))
  (call $V_DrawPatch (i32.sub (i32.add (local.get $L) (i32.const 64)) (call $pw (local.get $p))) (i32.const 50) (i32.const 0) (local.get $p))
  (local.set $y (i32.add (i32.const 50) (call $ph (local.get $p))))
  (local.set $items (call $ptry (i32.const @STR_WI_WIOBJ)))
  (if (i32.eqz (local.get $items)) (then (local.set $items (call $pname (i32.const @STR_WI_WIOSTI)))))
  (call $V_DrawPatch (i32.sub (i32.add (local.get $L) (i32.const 128)) (call $pw (local.get $items))) (i32.const 50) (i32.const 0) (local.get $items))
  (local.set $p (call $pname (i32.const @STR_WI_WIOSTS)))
  (call $V_DrawPatch (i32.sub (i32.add (local.get $L) (i32.const 192)) (call $pw (local.get $p))) (i32.const 50) (i32.const 0) (local.get $p))
  (if (global.get $wi_dofrags)
    (then
      (local.set $p (call $pname (i32.const @STR_WI_WIFRGS)))
      (call $V_DrawPatch (i32.sub (i32.add (local.get $L) (i32.const 256)) (call $pw (local.get $p))) (i32.const 50) (i32.const 0) (local.get $p))))
  (loop $l
    (if (call $playeringame (local.get $i))
      (then
        (local.set $p (call $pname (call $mkname (i32.const @STR_WI_STPB) (local.get $i) (i32.const 1) (i32.const 0))))
        (call $V_DrawPatch (i32.sub (local.get $L) (call $pw (local.get $p))) (local.get $y) (i32.const 0) (local.get $p))
        (if (i32.eq (local.get $i) (global.get $wi_me))
          (then (call $V_DrawPatch (i32.sub (local.get $L) (call $pw (local.get $p))) (local.get $y) (i32.const 0) (local.get $star))))
        (local.set $k (i32.const 0))
        (loop $m
          (call $wi_drawpercent (i32.sub (i32.add (local.get $L) (i32.mul (i32.add (local.get $k) (i32.const 1)) (i32.const 64))) (local.get $pw))
            (i32.add (local.get $y) (i32.const 10))
            (i32.load (call $wi_arr (i32.add (i32.const @WI_CNT_KILLS) (i32.shl (local.get $k) (i32.const 4))) (local.get $i))))
          (local.set $k (i32.add (local.get $k) (i32.const 1)))
          (br_if $m (i32.lt_s (local.get $k) (i32.const 3))))
        (if (global.get $wi_dofrags)
          (then (drop (call $wi_drawnum (i32.add (local.get $L) (i32.const 256)) (i32.add (local.get $y) (i32.const 10))
                  (i32.load (call $wi_arr (i32.const @WI_CNT_FRAGS) (local.get $i))) (i32.const -1)))))
        (local.set $y (i32.add (local.get $y) (i32.const 33)))))
    (local.set $i (i32.add (local.get $i) (i32.const 1)))
    (br_if $l (i32.lt_s (local.get $i) (i32.const 4)))))

;; spec 10 §5.6: deathmatch
(func $wi_dmfrag (param $i i32) (param $j i32) (result i32)
  (i32.add (i32.const @WI_DM_FRAGS) (i32.shl (i32.add (i32.shl (local.get $i) (i32.const 2)) (local.get $j)) (i32.const 2))))
;; glue
(func $wi_pfrag (param $i i32) (param $j i32) (result i32)
  (i32.load (call $wi_arr (i32.add (call $wi_plyr (local.get $i)) (i32.const @WBP_FRAGS)) (local.get $j))))
;; glue
(func $wi_clamp99 (param $v i32) (result i32)
  (if (i32.gt_s (local.get $v) (i32.const 99)) (then (return (i32.const 99))))
  (if (i32.lt_s (local.get $v) (i32.const -99)) (then (return (i32.const -99))))
  (local.get $v))
;; spec 10 §5.6
(func $wi_initdm
  (local $i i32) (local $j i32)
  (global.set $wi_state (i32.const 0))
  (global.set $wi_accel (i32.const 0))
  (global.set $wi_sp (i32.const 1))
  (global.set $wi_pause (i32.const 35))
  (loop $l
    (if (call $playeringame (local.get $i))
      (then
        (local.set $j (i32.const 0))
        (loop $m
          (if (call $playeringame (local.get $j)) (then (i32.store (call $wi_dmfrag (local.get $i) (local.get $j)) (i32.const 0))))
          (local.set $j (i32.add (local.get $j) (i32.const 1)))
          (br_if $m (i32.lt_s (local.get $j) (i32.const 4))))
        (i32.store (call $wi_arr (i32.const @WI_DM_TOTALS) (local.get $i)) (i32.const 0))))
    (local.set $i (i32.add (local.get $i) (i32.const 1)))
    (br_if $l (i32.lt_s (local.get $i) (i32.const 4))))
  (call $wi_initanims))
;; spec 10 §5.6
(func $wi_updatedm
  (local $i i32) (local $j i32) (local $still i32) (local $a i32)
  (call $wi_updateanims)
  (if (i32.and (global.get $wi_accel) (i32.ne (global.get $wi_sp) (i32.const 4)))
    (then
      (global.set $wi_accel (i32.const 0))
      (loop $l
        (if (call $playeringame (local.get $i))
          (then
            (local.set $j (i32.const 0))
            (loop $m
              (if (call $playeringame (local.get $j))
                (then (i32.store (call $wi_dmfrag (local.get $i) (local.get $j)) (call $wi_pfrag (local.get $i) (local.get $j)))))
              (local.set $j (i32.add (local.get $j) (i32.const 1)))
              (br_if $m (i32.lt_s (local.get $j) (i32.const 4))))
            (i32.store (call $wi_arr (i32.const @WI_DM_TOTALS) (local.get $i)) (call $wi_fragsum (local.get $i)))))
        (local.set $i (i32.add (local.get $i) (i32.const 1)))
        (br_if $l (i32.lt_s (local.get $i) (i32.const 4))))
      (call $S_StartSound (i32.const 0) (i32.const @SFX_BAREXP))
      (global.set $wi_sp (i32.const 4))))
  (if (i32.eq (global.get $wi_sp) (i32.const 2))
    (then
      (call $wi_pistol)
      (local.set $i (i32.const 0))
      (loop $l
        (if (call $playeringame (local.get $i))
          (then
            (local.set $j (i32.const 0))
            (loop $m
              (local.set $a (call $wi_dmfrag (local.get $i) (local.get $j)))
              (if (i32.and (call $playeringame (local.get $j)) (i32.ne (i32.load (local.get $a)) (call $wi_pfrag (local.get $i) (local.get $j))))
                (then
                  (i32.store (local.get $a) (i32.add (i32.load (local.get $a))
                    (if (result i32) (i32.lt_s (call $wi_pfrag (local.get $i) (local.get $j)) (i32.const 0)) (then (i32.const -1)) (else (i32.const 1)))))
                  (i32.store (local.get $a) (call $wi_clamp99 (i32.load (local.get $a))))
                  (local.set $still (i32.const 1))))
              (local.set $j (i32.add (local.get $j) (i32.const 1)))
              (br_if $m (i32.lt_s (local.get $j) (i32.const 4))))
            (i32.store (call $wi_arr (i32.const @WI_DM_TOTALS) (local.get $i)) (call $wi_clamp99 (call $wi_fragsum (local.get $i))))))
        (local.set $i (i32.add (local.get $i) (i32.const 1)))
        (br_if $l (i32.lt_s (local.get $i) (i32.const 4))))
      (if (i32.eqz (local.get $still))
        (then (call $S_StartSound (i32.const 0) (i32.const @SFX_BAREXP)) (global.set $wi_sp (i32.add (global.get $wi_sp) (i32.const 1)))))
      (return)))
  (if (i32.eq (global.get $wi_sp) (i32.const 4))
    (then (if (global.get $wi_accel) (then (call $S_StartSound (i32.const 0) (i32.const @SFX_SLOP)) (call $wi_nextphase))) (return)))
  (if (i32.and (global.get $wi_sp) (i32.const 1))
    (then
      (global.set $wi_pause (i32.sub (global.get $wi_pause) (i32.const 1)))
      (if (i32.eqz (global.get $wi_pause))
        (then (global.set $wi_sp (i32.add (global.get $wi_sp) (i32.const 1))) (global.set $wi_pause (i32.const 35)))))))
;; spec 10 §5.6
(func $wi_drawdm
  (local $p i32) (local $x i32) (local $y i32) (local $i i32) (local $j i32) (local $w i32)
  (call $wi_background)
  (call $wi_drawLF)
  (local.set $p (call $pname (i32.const @STR_WI_WIMSTT)))
  (call $V_DrawPatch (i32.sub (i32.const 269) (i32.div_s (call $pw (local.get $p)) (i32.const 2))) (i32.const 45) (i32.const 0) (local.get $p))
  (call $V_DrawNamed (i32.const 10) (i32.const 100) (i32.const @STR_WI_WIKILRS))
  (call $V_DrawNamed (i32.const 5) (i32.const 50) (i32.const @STR_WI_WIVCTMS))
  (local.set $x (i32.const 82))
  (local.set $y (i32.const 68))
  (loop $l
    (if (call $playeringame (local.get $i))
      (then
        (local.set $p (call $pname (call $mkname (i32.const @STR_WI_STPB) (local.get $i) (i32.const 1) (i32.const 0))))
        (call $V_DrawPatch (i32.sub (local.get $x) (i32.div_s (call $pw (local.get $p)) (i32.const 2))) (i32.const 35) (i32.const 0) (local.get $p))
        (call $V_DrawPatch (i32.sub (i32.const 42) (i32.div_s (call $pw (local.get $p)) (i32.const 2))) (local.get $y) (i32.const 0) (local.get $p))
        (if (i32.eq (local.get $i) (global.get $wi_me))
          (then
            (call $V_DrawPatch (i32.sub (local.get $x) (i32.div_s (call $pw (local.get $p)) (i32.const 2))) (i32.const 35) (i32.const 0) (call $pname (i32.const @STR_WI_STFDEAD0)))
            (call $V_DrawPatch (i32.sub (i32.const 42) (i32.div_s (call $pw (local.get $p)) (i32.const 2))) (local.get $y) (i32.const 0) (call $pname (i32.const @STR_WI_STFST01)))))))
    (local.set $x (i32.add (local.get $x) (i32.const 40)))
    (local.set $y (i32.add (local.get $y) (i32.const 33)))
    (local.set $i (i32.add (local.get $i) (i32.const 1)))
    (br_if $l (i32.lt_s (local.get $i) (i32.const 4))))
  (local.set $y (i32.const 78))
  (local.set $w (call $pw (i32.load (i32.const @WI_NUMS))))
  (local.set $i (i32.const 0))
  (loop $l
    (local.set $x (i32.const 82))
    (if (call $playeringame (local.get $i))
      (then
        (local.set $j (i32.const 0))
        (loop $m
          (if (call $playeringame (local.get $j))
            (then (drop (call $wi_drawnum (i32.add (local.get $x) (local.get $w)) (local.get $y) (i32.load (call $wi_dmfrag (local.get $i) (local.get $j))) (i32.const 2)))))
          (local.set $x (i32.add (local.get $x) (i32.const 40)))
          (local.set $j (i32.add (local.get $j) (i32.const 1)))
          (br_if $m (i32.lt_s (local.get $j) (i32.const 4))))
        (drop (call $wi_drawnum (i32.add (i32.const 269) (local.get $w)) (local.get $y) (i32.load (call $wi_arr (i32.const @WI_DM_TOTALS) (local.get $i))) (i32.const 2)))))
    (local.set $y (i32.add (local.get $y) (i32.const 33)))
    (local.set $i (i32.add (local.get $i) (i32.const 1)))
    (br_if $l (i32.lt_s (local.get $i) (i32.const 4)))))

;; spec 10 §5.7: a graphic on the place of a map, if it fits
(func $wi_onnode (param $n i32) (param $p0 i32) (param $p1 i32)
  (local $x i32) (local $y i32) (local $p i32) (local $k i32) (local $l i32) (local $t i32)
  (local.set $x (i32.load (i32.add (i32.const @WI_LNODES) (i32.shl (i32.add (i32.mul (global.get $wi_epsd) (i32.const 9)) (local.get $n)) (i32.const 3)))))
  (local.set $y (i32.load offset=4 (i32.add (i32.const @WI_LNODES) (i32.shl (i32.add (i32.mul (global.get $wi_epsd) (i32.const 9)) (local.get $n)) (i32.const 3)))))
  (block $b (loop $lp
    (local.set $p (if (result i32) (local.get $k) (then (local.get $p1)) (else (local.get $p0))))
    (br_if $b (i32.eqz (local.get $p)))
    (local.set $l (i32.sub (local.get $x) (call $plo (local.get $p))))
    (local.set $t (i32.sub (local.get $y) (call $pto (local.get $p))))
    (if (i32.and (i32.and (i32.ge_s (local.get $l) (i32.const 0)) (i32.lt_s (i32.add (local.get $l) (call $pw (local.get $p))) (i32.const 320)))
                 (i32.and (i32.ge_s (local.get $t) (i32.const 0)) (i32.lt_s (i32.add (local.get $t) (call $ph (local.get $p))) (i32.const 200))))
      (then (call $V_DrawPatch (local.get $x) (local.get $y) (i32.const 0) (local.get $p)) (return)))
    (local.set $k (i32.add (local.get $k) (i32.const 1)))
    (br_if $lp (i32.lt_s (local.get $k) (i32.const 2))))))

;; spec 10 §5.7: map and end phase
(func $wi_drawshownextloc
  (local $last i32) (local $i i32) (local $splat i32)
  (call $wi_background)
  (if (i32.eqz (global.get $commercial))
    (then
      (if (i32.gt_s (global.get $wi_epsd) (i32.const 2)) (then (call $wi_drawEL) (return)))
      (local.set $last (if (result i32) (i32.eq (call $wi_wb (i32.const @WB_LAST)) (i32.const 8))
        (then (i32.sub (call $wi_wb (i32.const @WB_NEXT)) (i32.const 1))) (else (call $wi_wb (i32.const @WB_LAST)))))
      (local.set $splat (call $pname (i32.const @STR_WI_WISPLAT)))
      (block $b (loop $l
        (br_if $b (i32.gt_s (local.get $i) (local.get $last)))
        (call $wi_onnode (local.get $i) (local.get $splat) (i32.const 0))
        (local.set $i (i32.add (local.get $i) (i32.const 1)))
        (br $l)))
      (if (call $wi_wb (i32.const @WB_DIDSECRET)) (then (call $wi_onnode (i32.const 8) (local.get $splat) (i32.const 0))))
      (if (global.get $wi_pointeron)
        (then (call $wi_onnode (call $wi_wb (i32.const @WB_NEXT)) (call $pname (i32.const @STR_WI_WIURH0)) (call $pname (i32.const @STR_WI_WIURH1)))))))
  (if (i32.or (i32.eqz (global.get $commercial)) (i32.ne (call $wi_wb (i32.const @WB_NEXT)) (i32.const 30)))
    (then (call $wi_drawEL))))

;; spec 10 §5.2: each tic
(func $WI_Ticker
  (local $i i32) (local $p i32) (local $b i32)
  (global.set $wi_bcnt (i32.add (global.get $wi_bcnt) (i32.const 1)))
  (if (i32.eq (global.get $wi_bcnt) (i32.const 1))
    (then (call $S_ChangeMusic (if (result i32) (global.get $commercial) (then (i32.const @MUS_DM2INT)) (else (i32.const @MUS_INTER))) (i32.const 1))))
  (loop $l
    (if (call $playeringame (local.get $i))
      (then
        (local.set $p (call $player (local.get $i)))
        (local.set $b (i32.load8_u offset=@PL_CMD_BTN (local.get $p)))
        (if (i32.and (local.get $b) (i32.const 1))
          (then (if (i32.eqz (i32.load offset=@PL_ATTACKDOWN (local.get $p))) (then (global.set $wi_accel (i32.const 1))))
                (i32.store offset=@PL_ATTACKDOWN (local.get $p) (i32.const 1)))
          (else (i32.store offset=@PL_ATTACKDOWN (local.get $p) (i32.const 0))))
        (if (i32.and (local.get $b) (i32.const 2))
          (then (if (i32.eqz (i32.load offset=@PL_USEDOWN (local.get $p))) (then (global.set $wi_accel (i32.const 1))))
                (i32.store offset=@PL_USEDOWN (local.get $p) (i32.const 1)))
          (else (i32.store offset=@PL_USEDOWN (local.get $p) (i32.const 0))))))
    (local.set $i (i32.add (local.get $i) (i32.const 1)))
    (br_if $l (i32.lt_s (local.get $i) (i32.const 4))))
  (if (i32.eqz (global.get $wi_state))
    (then
      (if (global.get $deathmatch) (then (call $wi_updatedm))
        (else (if (global.get $netgame) (then (call $wi_updatenetgame)) (else (call $wi_updatestats)))))
      (return)))
  (call $wi_updateanims)
  (if (i32.eq (global.get $wi_state) (i32.const 1))
    (then
      (global.set $wi_cnt (i32.sub (global.get $wi_cnt) (i32.const 1)))
      (if (i32.or (i32.eqz (global.get $wi_cnt)) (global.get $wi_accel))
        (then (call $wi_initnostate))
        (else (global.set $wi_pointeron (i32.lt_s (i32.and (global.get $wi_cnt) (i32.const 31)) (i32.const 20)))))
      (return)))
  (global.set $wi_cnt (i32.sub (global.get $wi_cnt) (i32.const 1)))
  (if (i32.eqz (global.get $wi_cnt)) (then (call $G_WorldDone))))

;; spec 10 §5.3: each picture
(func $WI_Drawer
  (if (i32.eqz (global.get $wi_state))
    (then
      (if (global.get $deathmatch) (then (call $wi_drawdm))
        (else (if (global.get $netgame) (then (call $wi_drawnetgame)) (else (call $wi_drawstats)))))
      (return)))
  (if (i32.eq (global.get $wi_state) (i32.const 2)) (then (global.set $wi_pointeron (i32.const 1))))
  (call $wi_drawshownextloc))

;; spec 10 §5: the intermission begins
(func $WI_Start (param $wbs i32)
  (local $i i32) (local $j i32) (local $a i32) (local $n i32)
  (global.set $wi_wbs (local.get $wbs))
  (global.set $wi_accel (i32.const 0))
  (global.set $wi_cnt (i32.const 0))
  (global.set $wi_bcnt (i32.const 0))
  (global.set $wi_me (i32.load offset=@WB_PNUM (local.get $wbs)))
  (if (i32.eqz (i32.load offset=@WB_MAXKILLS (local.get $wbs))) (then (i32.store offset=@WB_MAXKILLS (local.get $wbs) (i32.const 1))))
  (if (i32.eqz (i32.load offset=@WB_MAXITEMS (local.get $wbs))) (then (i32.store offset=@WB_MAXITEMS (local.get $wbs) (i32.const 1))))
  (if (i32.eqz (i32.load offset=@WB_MAXSECRET (local.get $wbs))) (then (i32.store offset=@WB_MAXSECRET (local.get $wbs) (i32.const 1))))
  (global.set $wi_epsd (i32.load offset=@WB_EPSD (local.get $wbs)))
  ;; spec 16 §16.6: before Ultimate Doom an episode above 3 counts as 3 less
  (if (i32.and (i32.lt_s (global.get $gameversion) (i32.const @VER_ULTIMATE)) (i32.gt_s (global.get $wi_epsd) (i32.const 2)))
    (then (global.set $wi_epsd (i32.sub (global.get $wi_epsd) (i32.const 3)))))
  (call $wi_inittables)
  (loop $l
    (i32.store (call $wi_arr (i32.const @WI_NUMS) (local.get $i)) (call $pname (call $mkname (i32.const @STR_WI_WINUM) (local.get $i) (i32.const 1) (i32.const 0))))
    (local.set $i (i32.add (local.get $i) (i32.const 1)))
    (br_if $l (i32.lt_s (local.get $i) (i32.const 10))))
  (if (call $wi_hasanims)
    (then
      (local.set $n (call $wi_numanims))
      (local.set $i (i32.const 0))
      (loop $l
        (local.set $a (call $wi_anim (local.get $i)))
        (call $memcpy (local.get $a) (i32.add (i32.const @WI_ANIMINFO) (i32.mul (i32.add (i32.mul (global.get $wi_epsd) (i32.const 10)) (local.get $i)) (i32.const 24))) (i32.const 24))
        (local.set $j (i32.const 0))
        (block $b (loop $m
          (br_if $b (i32.ge_s (local.get $j) (i32.load offset=8 (local.get $a))))
          (i32.store offset=32 (i32.add (local.get $a) (i32.shl (local.get $j) (i32.const 2)))
            (if (result i32) (i32.and (i32.eq (global.get $wi_epsd) (i32.const 1)) (i32.eq (local.get $i) (i32.const 8)))
              (then (i32.load offset=32 (i32.add (call $wi_anim (i32.const 4)) (i32.shl (local.get $j) (i32.const 2)))))
              (else (call $pname (call $mkname (i32.const @STR_WI_WIA)
                      (i32.add (i32.add (i32.mul (global.get $wi_epsd) (i32.const 10000)) (i32.mul (local.get $i) (i32.const 100))) (local.get $j))
                      (i32.const 5) (i32.const 0))))))
          (local.set $j (i32.add (local.get $j) (i32.const 1)))
          (br $m)))
        (local.set $i (i32.add (local.get $i) (i32.const 1)))
        (br_if $l (i32.lt_s (local.get $i) (local.get $n))))))
  (if (global.get $deathmatch) (then (call $wi_initdm))
    (else (if (global.get $netgame) (then (call $wi_initnetgame)) (else (call $wi_initstats))))))
