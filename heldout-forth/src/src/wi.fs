\ wi.fs - intermission (chapter 10.5)
10 cell-array winum 4 cell-array stpb
0 value wi-ready 0 value wistate 0 value accelerate 0 value wicnt 0 value bcnt 0 value sp_state 0 value cnt_pause
0 value snl_on 0 value dofrags 0 value wiepsd 0 value wi-maxk 0 value wi-maxi 0 value wi-maxs
0 constant ws-stat 1 constant ws-next 2 constant ws-none
4 cell-array ckills 4 cell-array citems 4 cell-array csecret 4 cell-array cfrags 0 value ctime 0 value cpar
4 4 * cell-array dmfrags
: wi-sfx ( sfx -- ) 0 swap S_StartSound ;
\ background animations: type(0 always,1 level) period frames x y data1
: anim, , , , , , , ;  \ data1 y x frames period type
create anims0  0 104 224 3 11 0 anim, 0 160 184 3 11 0 anim, 0 136 112 3 11 0 anim, 0 112 72 3 11 0 anim, 0 96 88 3 11 0 anim,
  0 48 64 3 11 0 anim, 0 40 192 3 11 0 anim, 0 16 136 3 11 0 anim, 0 16 80 3 11 0 anim, 0 24 64 3 11 0 anim,
create anims1  1 136 128 1 11 1 anim, 2 136 128 1 11 1 anim, 3 136 128 1 11 1 anim, 4 136 128 1 11 1 anim, 5 136 128 1 11 1 anim,
  6 136 128 1 11 1 anim, 7 136 128 1 11 1 anim, 8 144 192 3 11 1 anim, 8 136 128 1 11 1 anim,
create anims2  0 168 104 3 11 0 anim, 0 136 40 3 11 0 anim, 0 96 160 3 11 0 anim, 0 80 104 3 11 0 anim, 0 32 120 3 11 0 anim, 0 0 40 3 8 0 anim,
: anim-table ( -- table n ) wiepsd case 0 of anims0 10 endof 1 of anims1 9 endof 2 of anims2 6 endof 0 0 rot endcase ;
10 cell-array actr 10 cell-array anext
: anims? ( -- f ) gamemode commercial <> wiepsd 3 < and ;
: anim> ( i -- rec ) anim-table drop swap 6 cells * + ;
: initAnims anims? if anim-table nip 0 ?do i anim> { a } -1 actr i th !
    bcnt 1+ a @ 0= if M_Random a cell+ @ mod + then anext i th ! loop then ;
: updateAnims anims? if anim-table nip 0 ?do i anim> { a } bcnt anext i th @ = if
    a @ 0= if actr i th @ 1+ a 2 th @ mod actr i th ! bcnt a 1 th @ + anext i th !
    else wistate ws-stat = i 7 = and 0= wm.next a 5 th @ = and if
      actr i th @ 1+ a 2 th @ 1- min actr i th ! bcnt a 1 th @ + anext i th ! then then then loop then ;
: drawAnims anims? if anim-table nip 0 ?do actr i th @ 0>= if i anim> { a }
    s" WIA" l$ wiepsd l+n i wiepsd 1 = over 8 = and if drop 4 then dup 10 / l+n 10 mod l+n 0 l+n actr i th @ l+n
    a 3 th @ a 4 th @ 0 lpatch DrawPatch then loop then ;
: wi-load
  wi-ready 0= if true to wi-ready
    10 0 do s" WINUM" l$ i l+n lpatch winum i th ! loop 4 0 do s" STPB" l$ i l+n lpatch stpb i th ! loop then
  gamemode commercial = wiepsd 3 >= or if s" INTERPIC" patch-named else s" WIMAP" l$ wiepsd l+n lpatch then
  0 0 1 3 roll DrawPatch ;
: slam 1 screen 0 screen SCREENSIZE move drawAnims ;
: lnamep ( map -- patch ) gamemode commercial = if s" CWILV" l$ dup 10 / l+n 10 mod l+n else s" WILV" l$ wiepsd l+n l+n then lpatch ;
: centered ( y patch -- ) { y p } 320 p pt.width - 2/ y 0 p DrawPatch ;
: drawLF wm.last lnamep { p } 2 p centered 2 p pt.height 5 * 4 / + s" WIF" patch-named centered ;
: drawEL 2 s" WIENTER" patch-named centered wm.next lnamep { p } 2 p pt.height 5 * 4 / + p centered ;
: wiDigits { x y n digits -- x' }
  winum @ pt.width { fw }
  n 1994 = if 0 exit then
  n 0< { neg } n abs to n
  digits 0< if 1 n begin 10 / dup while swap 1+ swap repeat drop to digits then
  digits 0 ?do x fw - to x x y 0 winum n 10 mod th @ DrawPatch n 10 / to n loop
  neg if x 8 - to x x y 0 s" WIMINUS" patch-named DrawPatch then x ;
: wiPercent { x y p -- } p 0>= if x y 0 s" WIPCNT" patch-named DrawPatch x y p -1 wiDigits drop then ;
: wiTime { x y t -- }
  t 0< if exit then
  t 3599 <= if 1 { div } begin
      x y t div / 60 mod 2 wiDigits s" WICOLON" patch-named pt.width - to x div 60 * to div
      div 60 = t div / 0<> or if x y 0 s" WICOLON" patch-named DrawPatch then
      t div / 0= until
  else s" WISUCKS" patch-named { p } x p pt.width - y 0 p DrawPatch then ;
: fragSum { p -- n } 0 4 0 do i in-game? i p <> and if p player> pl.frags i th @ + then loop p player> pl.frags p th @ - ;
: pk ( i -- n ) player> pl.killcount @ 100 * wi-maxk c/ ;
: pi% ( i -- n ) player> pl.itemcount @ 100 * wi-maxi c/ ;
: ps% ( i -- n ) player> pl.secretcount @ 100 * wi-maxs c/ ;
: time-goal ( -- n ) wm.stime 35 / ; : par-goal ( -- n ) wm.partime 35 / ;
: initNoState ws-none to wistate 0 to accelerate 10 to wicnt ;
: initShowNextLoc ws-next to wistate 0 to accelerate 140 to wicnt initAnims ;
: stats-done gamemode commercial = if initNoState else initShowNextLoc then ;
: all4 ( xt -- ) { xt } 4 0 do i in-game? if i xt execute then loop ;
: set-all ( xt array -- ) { xt a } 4 0 do i in-game? if i xt execute a i th ! then loop ;
: count-up { xt a step -- done? } \ advance the counters of all players
  true 4 0 do i in-game? if i xt execute { lim } a i th dup @ step + lim min dup rot ! lim < if drop false then then loop ;
: tick-pistol bcnt 3 and 0= if sfx_pistol wi-sfx then ;
: odd-pause -1 +to cnt_pause cnt_pause 0= if 1 +to sp_state 35 to cnt_pause then ;
: updateStats
  consoleplayer { me }
  accelerate sp_state 10 <> and if 0 to accelerate
    me pk ckills ! me pi% citems ! me ps% csecret ! time-goal to ctime par-goal to cpar sfx_barexp wi-sfx 10 to sp_state then
  sp_state case
    2 of 2 ckills +! tick-pistol ckills @ me pk >= if me pk ckills ! sfx_barexp wi-sfx 1 +to sp_state then endof
    4 of 2 citems +! tick-pistol citems @ me pi% >= if me pi% citems ! sfx_barexp wi-sfx 1 +to sp_state then endof
    6 of 2 csecret +! tick-pistol csecret @ me ps% >= if me ps% csecret ! sfx_barexp wi-sfx 1 +to sp_state then endof
    8 of tick-pistol ctime 3 + time-goal min to ctime cpar 3 + to cpar
      cpar par-goal >= if par-goal to cpar ctime time-goal >= if sfx_barexp wi-sfx 1 +to sp_state then then endof
    10 of accelerate if sfx_sgcock wi-sfx stats-done then endof
    dup 1 and if odd-pause then endcase ;
: updateNet
  accelerate sp_state 10 <> and if 0 to accelerate
    ['] pk ckills set-all ['] pi% citems set-all ['] ps% csecret set-all dofrags if ['] fragSum cfrags set-all then
    sfx_barexp wi-sfx 10 to sp_state then
  sp_state case
    2 of tick-pistol ['] pk ckills 2 count-up if sfx_barexp wi-sfx 1 +to sp_state then endof
    4 of tick-pistol ['] pi% citems 2 count-up if sfx_barexp wi-sfx 1 +to sp_state then endof
    6 of tick-pistol ['] ps% csecret 2 count-up if sfx_barexp wi-sfx dofrags if 1 else 3 then +to sp_state then endof
    8 of tick-pistol ['] fragSum cfrags 1 count-up if sfx_pldeth wi-sfx 1 +to sp_state then endof
    10 of accelerate if sfx_sgcock wi-sfx stats-done then endof
    dup 1 and if odd-pause then endcase ;
: frag@ ( i j -- n ) swap player> pl.frags swap th @ ;
: updateDM
  accelerate sp_state 4 <> and if 0 to accelerate
    4 0 do 4 0 do j i frag@ dmfrags j 4 * i + th ! loop loop ['] fragSum cfrags set-all sfx_barexp wi-sfx 4 to sp_state then
  sp_state case
    2 of tick-pistol true 4 0 do 4 0 do j in-game? i in-game? and if
        dmfrags j 4 * i + th { c } c @ j i frag@ <> if
          drop false c @ j i frag@ 0< if 1- else 1+ then -99 max 99 min c ! then then loop
        i in-game? if i fragSum -99 max 99 min cfrags i th ! then loop
      if sfx_barexp wi-sfx 1 +to sp_state then endof
    4 of accelerate if sfx_slop wi-sfx stats-done then endof
    dup 1 and if odd-pause then endcase ;
: (WI_Start)
  wm.epsd to wiepsd gamemode retail <> wiepsd 2 > and if -3 +to wiepsd then
  0 to accelerate 0 to wicnt 0 to bcnt
  totalkills 1 max to wi-maxk totalitems 1 max to wi-maxi totalsecret 1 max to wi-maxs
  ws-stat to wistate 1 to sp_state 35 to cnt_pause
  deathmatch if dmfrags 16 cells erase cfrags 4 cells erase
  else netgame if ckills 4 cells erase citems 4 cells erase csecret 4 cells erase cfrags 4 cells erase
    dofrags 4 0 do i in-game? if i fragSum + then loop 0<> 1 and to dofrags
  else -1 ckills ! -1 citems ! -1 csecret ! -1 to ctime -1 to cpar then then
  initAnims playpal if wi-load then ;
' (WI_Start) is WI_Start
: checkAccelerate 4 0 do i in-game? if i player> { p }
    p pl.buttons @ BT_ATTACK and if p pl.attackdown @ 0= if 1 to accelerate then 1 else 0 then p pl.attackdown !
    p pl.buttons @ BT_USE and if p pl.usedown @ 0= if 1 to accelerate then 1 else 0 then p pl.usedown ! then loop ;
: (WI_Ticker)
  1 +to bcnt checkAccelerate
  updateAnims
  wistate case
    ws-stat of deathmatch if updateDM else netgame if updateNet else updateStats then then endof
    ws-next of -1 +to wicnt wicnt 0= accelerate or if initNoState else wicnt 31 and 20 < to snl_on then endof
    ws-none of -1 +to wicnt wicnt 0= if G_WorldDone then endof endcase ;
' (WI_Ticker) is WI_Ticker
create lnodes 185 , 164 , 148 , 143 , 69 , 122 , 209 , 102 , 116 , 89 , 166 , 55 , 71 , 56 , 135 , 29 , 71 , 24 ,
  254 , 25 , 97 , 50 , 188 , 64 , 128 , 78 , 214 , 92 , 133 , 130 , 208 , 136 , 148 , 140 , 235 , 158 ,
  156 , 168 , 48 , 154 , 174 , 95 , 265 , 75 , 130 , 48 , 279 , 23 , 198 , 48 , 140 , 25 , 281 , 136 ,
: try-node { n p -- f }
  lnodes wiepsd 9 * n + 2* th dup @ swap cell+ @ { x y }
  x p pt.left - y p pt.top - { l t } l 0>= l p pt.width + 320 < and t 0>= and t p pt.height + 200 < and dup if x y 0 p DrawPatch then ;
: splat ( n -- ) s" WISPLAT" patch-named try-node drop ;
: drawNext
  slam
  gamemode commercial <> if
    wiepsd 2 > if drawEL exit then
    wm.last 8 = if wm.next 1- else wm.last then 1+ 0 ?do i splat loop
    wm.didsecret if 8 splat then
    snl_on if wm.next s" WIURH0" patch-named try-node 0= if wm.next s" WIURH1" patch-named try-node drop then then then
  gamemode commercial <> wm.next 30 <> or if drawEL then ;
: drawStats
  slam drawLF winum @ pt.height 3 * 2/ { lh }
  50 50 0 s" WIOSTK" patch-named DrawPatch 270 50 ckills @ wiPercent
  50 50 lh + 0 s" WIOSTI" patch-named DrawPatch 270 50 lh + citems @ wiPercent
  50 50 lh 2* + 0 s" WISCRT2" patch-named DrawPatch 270 50 lh 2* + csecret @ wiPercent
  16 168 0 s" WITIME" patch-named DrawPatch 144 168 ctime wiTime
  wm.epsd 3 < if 176 168 0 s" WIPAR" patch-named DrawPatch 304 168 cpar wiTime then ;
: head { x a u -- } a u patch-named { p } x p pt.width - 50 0 p DrawPatch ;
: drawNet
  slam drawLF s" STFST01" patch-named { star } star pt.width 2/ 32 + dofrags 0= if 32 + then { sx }
  sx 64 + s" WIOSTK" head sx 128 + s" WIOSTI" head sx 192 + s" WIOSTS" head dofrags if sx 256 + s" WIFRGS" head then
  50 s" WIOSTK" patch-named pt.height + s" WIPCNT" patch-named pt.width { y pw }
  4 0 do i in-game? if stpb i th @ { p }
    sx p pt.width - y 0 p DrawPatch i consoleplayer = if sx p pt.width - y 0 star DrawPatch then
    sx 64 + pw - y 10 + ckills i th @ wiPercent sx 128 + pw - y 10 + citems i th @ wiPercent
    sx 192 + pw - y 10 + csecret i th @ wiPercent
    dofrags if sx 256 + y 10 + cfrags i th @ -1 wiDigits drop then y 33 + to y then loop ;
: drawDM
  slam drawLF winum @ pt.width { w }
  s" WIMSTT" patch-named { m } 269 m pt.width 2/ - 45 0 m DrawPatch
  10 100 0 s" WIKILRS" patch-named DrawPatch 5 50 0 s" WIVCTMS" patch-named DrawPatch
  4 0 do i in-game? if stpb i th @ { p } p pt.width 2/ { hw } 82 40 i * + hw - 68 33 i * + { x y }
    x 35 0 p DrawPatch 42 hw - y 0 p DrawPatch
    i consoleplayer = if x 35 0 s" STFDEAD0" patch-named DrawPatch 42 hw - y 0 s" STFST01" patch-named DrawPatch then
    4 0 do i in-game? if 82 40 i * + w + 78 33 j * + dmfrags j 4 * i + th @ 2 wiDigits drop then loop
    269 w + 78 33 i * + cfrags i th @ 2 wiDigits drop then loop ;
: (WI_Drawer) wistate case
    ws-stat of deathmatch if drawDM else netgame if drawNet else drawStats then then endof
    ws-next of drawNext endof
    ws-none of true to snl_on drawNext endof endcase ;
' (WI_Drawer) is WI_Drawer
