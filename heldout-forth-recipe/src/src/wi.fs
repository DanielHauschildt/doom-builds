\ wi.fs -- intermission (spec 10 §5)

0 constant StatCount 1 constant ShowNextLoc 2 constant NoState
variable wi-state variable accelerate variable bcnt variable cnt variable cnt-pause
variable sp-state variable ng-state variable dm-state
variable snl-pointeron false snl-pointeron !
variable dofrags 0 dofrags !
create cnt-kills 4 cells allot create cnt-items 4 cells allot create cnt-secret 4 cells allot
create cnt-frags 4 cells allot
variable cnt-time variable cnt-par
create dm-frags 16 cells allot create dm-totals 4 cells allot
: me ( -- n ) wm.pnum @ ;
: wp ( i -- addr ) wm.p ;   \ in kills items secret time
: wkills ( i -- n ) wp cell+ @ ; : witems ( i -- n ) wp 2 cells + @ ; : wsecret ( i -- n ) wp 3 cells + @ ;
: wtime ( i -- n ) wp 4 cells + @ ;
: maxk totalkills @ 1 max ; : maxi totalitems @ 1 max ; : maxs totalsecret @ 1 max ;
: pfrag ( i j -- n ) swap player# p.frag @ ;
: WI_fragSum { i -- n }
  0 4 0 do i ingame? i j <> and if j i pfrag + then loop i i pfrag - ;
: snd0 ( sfx -- ) 0 swap S_StartSound ;
: pistol-tick bcnt @ 3 and 0= if sfx_pistol snd0 then ;

\ ---------- animations ----------
\ per animation: x y nanims period type(0 always,2 level) data1 ctr nexttic
8 constant AN-CELLS
create anims 3 10 * AN-CELLS * cells allot
create numanims 10 , 9 , 6 ,
: anim# ( e i -- a ) swap 10 * + AN-CELLS * cells anims + ;
: an! ( x y n period type data1 e i -- ) anim# >r r@ 5 cells + ! r@ 4 cells + ! r@ 3 cells + ! r@ 2 cells + ! r@ cell+ ! r> ! ;
create e1locs 224 , 104 , 184 , 160 , 112 , 136 , 72 , 112 , 88 , 96 , 64 , 48 , 192 , 40 , 136 , 16 , 80 , 16 , 64 , 24 ,
create e3locs 104 , 168 , 40 , 136 , 160 , 96 , 104 , 80 , 120 , 32 , 40 , 0 ,
: setup-anim-table
  10 0 do e1locs i 2* cells + @ e1locs i 2* 1+ cells + @ 3 11 0 0 0 i an! loop
  7 0 do 128 136 1 11 2 i 1+ 1 i an! loop
  192 144 3 11 2 8 1 7 an!
  128 136 1 11 2 8 1 8 an!
  6 0 do e3locs i 2* cells + @ e3locs i 2* 1+ cells + @ 3 i 5 = if 8 else 11 then 0 0 2 i an! loop ;
setup-anim-table
create anim-pics 3 10 * 3 * cells allot
: anim-pic ( e i k -- addr ) rot 30 * rot 3 * + + cells anim-pics + ;
: wi-epsd ( -- e ) wm.epsd @ ;
: anims? ( -- f ) commercial? 0= wi-epsd 3 < and ;
: WI_initAnimatedBack
  anims? 0= if exit then
  wi-epsd cells numanims + @ 0 ?do
    wi-epsd i anim# { a }
    -1 a 6 cells + !
    a 4 cells + @ 0= if bcnt @ 1+ M_Random a 3 cells + @ mod + a 7 cells + !
    else bcnt @ 1+ a 7 cells + ! then
  loop ;
: WI_updateAnimatedBack
  anims? 0= if exit then
  wi-epsd cells numanims + @ 0 ?do
    wi-epsd i anim# { a }
    bcnt @ a 7 cells + @ = if
      a 4 cells + @ 0= if
        a 6 cells + @ 1+ dup a 2 cells + @ >= if drop 0 then a 6 cells + !
        bcnt @ a 3 cells + @ + a 7 cells + !
      else
        wi-state @ StatCount = i 7 = and 0= wm.next @ a 5 cells + @ = and if
          a 6 cells + @ 1+ dup a 2 cells + @ = if 1- then a 6 cells + !
          bcnt @ a 3 cells + @ + a 7 cells + !
        then
      then
    then
  loop ;

\ ---------- state changes ----------
: WI_initNoState NoState wi-state ! 0 accelerate ! 10 cnt ! ;
: WI_initShowNextLoc ShowNextLoc wi-state ! 0 accelerate ! 140 cnt ! WI_initAnimatedBack ;
: next-phase commercial? if WI_initNoState else WI_initShowNextLoc then ;
: WI_initStats
  StatCount wi-state ! 0 accelerate ! 1 sp-state !
  -1 cnt-kills ! -1 cnt-items ! -1 cnt-secret ! -1 cnt-time ! -1 cnt-par ! 35 cnt-pause !
  WI_initAnimatedBack ;
: WI_initNetgameStats
  StatCount wi-state ! 0 accelerate ! 1 ng-state ! 35 cnt-pause !
  4 0 do i ingame? if 0 cnt-kills i cells + ! 0 cnt-items i cells + ! 0 cnt-secret i cells + !
      0 cnt-frags i cells + ! i WI_fragSum dofrags +! then loop
  dofrags @ 0<> 1 and dofrags !
  WI_initAnimatedBack ;
: WI_initDeathmatchStats
  StatCount wi-state ! 0 accelerate ! 1 dm-state ! 35 cnt-pause !
  dm-frags 16 cells erase dm-totals 4 cells erase
  WI_initAnimatedBack ;
: (WI_Start)
  0 accelerate ! 0 cnt ! 0 bcnt !
  deathmatch @ if WI_initDeathmatchStats else netgame @ if WI_initNetgameStats else WI_initStats then then ;
' (WI_Start) is WI_Start

: goal ( v max -- g ) swap 100 * swap / ;
: WI_updateStats
  WI_updateAnimatedBack
  accelerate @ sp-state @ 10 <> and if
    0 accelerate !
    me wkills maxk goal cnt-kills ! me witems maxi goal cnt-items ! me wsecret maxs goal cnt-secret !
    me wtime 35 / cnt-time ! wm.partime @ 35 / cnt-par !
    sfx_barexp snd0 10 sp-state ! then
  sp-state @ case
    2 of cnt-kills @ 2 + cnt-kills ! pistol-tick
      cnt-kills @ me wkills maxk goal >= if me wkills maxk goal cnt-kills ! sfx_barexp snd0 sp-state 1+! then endof
    4 of cnt-items @ 2 + cnt-items ! pistol-tick
      cnt-items @ me witems maxi goal >= if me witems maxi goal cnt-items ! sfx_barexp snd0 sp-state 1+! then endof
    6 of cnt-secret @ 2 + cnt-secret ! pistol-tick
      cnt-secret @ me wsecret maxs goal >= if me wsecret maxs goal cnt-secret ! sfx_barexp snd0 sp-state 1+! then endof
    8 of pistol-tick
      cnt-time @ 3 + me wtime 35 / min cnt-time !
      cnt-par @ 3 + cnt-par !
      cnt-par @ wm.partime @ 35 / >= if wm.partime @ 35 / cnt-par !
        cnt-time @ me wtime 35 / >= if sfx_barexp snd0 sp-state 1+! then then endof
    10 of accelerate @ if sfx_sgcock snd0 next-phase then endof
    dup 1 and if cnt-pause 1-! cnt-pause @ 0= if sp-state 1+! 35 cnt-pause ! then then
  endcase ;
: ng-step { arr getter maxv -- still }
  false 4 0 do i ingame? if
      arr i cells + dup @ 2 + over !
      @ i getter execute maxv goal >= if i getter execute maxv goal arr i cells + ! else drop true then
    then loop ;
: WI_updateNetgameStats
  WI_updateAnimatedBack
  accelerate @ ng-state @ 10 <> and if
    0 accelerate !
    4 0 do i ingame? if
        i wkills maxk goal cnt-kills i cells + ! i witems maxi goal cnt-items i cells + !
        i wsecret maxs goal cnt-secret i cells + !
        dofrags @ if i WI_fragSum cnt-frags i cells + ! then then loop
    sfx_barexp snd0 10 ng-state ! then
  ng-state @ case
    2 of pistol-tick cnt-kills ['] wkills maxk ng-step 0= if sfx_barexp snd0 ng-state 1+! then endof
    4 of pistol-tick cnt-items ['] witems maxi ng-step 0= if sfx_barexp snd0 ng-state 1+! then endof
    6 of pistol-tick cnt-secret ['] wsecret maxs ng-step 0= if sfx_barexp snd0
        ng-state @ 1+ dofrags @ 0= 2 and + ng-state ! then endof
    8 of pistol-tick
      false 4 0 do i ingame? if
          cnt-frags i cells + dup @ 1+ over !
          @ i WI_fragSum >= if i WI_fragSum cnt-frags i cells + ! else drop true then then loop
      0= if sfx_pldeth snd0 ng-state 1+! then endof
    10 of accelerate @ if sfx_sgcock snd0 next-phase then endof
    dup 1 and if cnt-pause 1-! cnt-pause @ 0= if ng-state 1+! 35 cnt-pause ! then then
  endcase ;
: dmf ( i j -- addr ) swap 4 * + cells dm-frags + ;
: WI_updateDeathmatchStats
  WI_updateAnimatedBack
  accelerate @ dm-state @ 4 <> and if
    0 accelerate !
    4 0 do i ingame? if
        4 0 do i ingame? if j i pfrag j i dmf ! then loop
        i WI_fragSum dm-totals i cells + ! then loop
    sfx_barexp snd0 4 dm-state ! then
  dm-state @ case
    2 of pistol-tick
      false 4 0 do i ingame? if
          4 0 do i ingame? if
              j i dmf @ j i pfrag <> if
                j i pfrag 0< if -1 else 1 then j i dmf +!
                j i dmf @ -99 max 99 min j i dmf ! drop true then then loop
          i WI_fragSum -99 max 99 min dm-totals i cells + !
        then loop
      0= if sfx_barexp snd0 dm-state 1+! then endof
    4 of accelerate @ if sfx_slop snd0 next-phase then endof
    dup 1 and if cnt-pause 1-! cnt-pause @ 0= if dm-state 1+! 35 cnt-pause ! then then
  endcase ;
: WI_updateShowNextLoc
  WI_updateAnimatedBack
  cnt 1-! cnt @ 0= accelerate @ or if WI_initNoState else cnt @ 31 and 20 < snl-pointeron ! then ;
: WI_updateNoState
  WI_updateAnimatedBack
  cnt 1-! cnt @ 0= if G_WorldDone then ;
: WI_checkForAccelerate
  4 0 do i ingame? if i player# { p }
      p p.buttons @ BT_ATTACK and if p p.attackdown @ 0= if 1 accelerate ! then true p p.attackdown !
      else false p p.attackdown ! then
      p p.buttons @ BT_USE and if p p.usedown @ 0= if 1 accelerate ! then true p p.usedown !
      else false p p.usedown ! then
    then loop ;
: (WI_Ticker)
  bcnt 1+!
  bcnt @ 1 = if commercial? if mus_dm2int else mus_inter then 1 S_ChangeMusic then
  WI_checkForAccelerate
  wi-state @ case
    StatCount of deathmatch @ if WI_updateDeathmatchStats else netgame @ if WI_updateNetgameStats
        else WI_updateStats then then endof
    ShowNextLoc of WI_updateShowNextLoc endof
    NoState of WI_updateNoState endof
  endcase ;
' (WI_Ticker) is WI_Ticker

\ ---------- drawing ----------
: digs ( n k -- a u ) >r 0 <# r> 0 ?do # loop #> ;
create nbuf 64 allot
: pnd ( a u n digits -- patch ) digs 2swap nbuf place nbuf +place nbuf count patch-named ;
: winum ( d -- patch ) s" WINUM" rot 1 pnd ;
: lname ( map0 -- patch )
  commercial? if s" CWILV" rot 2 pnd else s" WILV" nbuf place wi-epsd 1 digs nbuf +place 1 digs nbuf +place nbuf count patch-named then ;
: centered ( y patch -- ) >r 320 r@ pw@ - 2/ swap r> V_DrawPatch ;
: WI_slamBackground
  commercial? wi-epsd 2 > or if s" INTERPIC" patch-named else s" WIMAP" wi-epsd 1 pnd then
  0 0 rot V_DrawPatch ;
: WI_drawAnimatedBack
  anims? 0= if exit then
  wi-epsd cells numanims + @ 0 ?do
    wi-epsd i anim# { a }
    a 6 cells + @ dup 0>= if { k }
      wi-epsd 1 = i 8 = and if s" WIA10400" nbuf place else
        s" WIA" nbuf place wi-epsd 1 digs nbuf +place i 2 digs nbuf +place k 2 digs nbuf +place then
      nbuf count patch-named a @ a cell+ @ rot V_DrawPatch
    else drop then
  loop ;
: WI_drawLF
  commercial? wm.last @ 32 = and if 2 s" WIF" patch-named centered exit then
  2 wm.last @ lname centered
  2 wm.last @ lname 2 + pw@ 5 * 4 / + s" WIF" patch-named centered ;
: WI_drawEL
  commercial? wm.next @ 30 = and if exit then
  2 s" WIENTER" patch-named centered
  2 wm.next @ lname 2 + pw@ 5 * 4 / + wm.next @ lname centered ;
: WI_drawNum { x y n digits -- x' }
  0 winum pw@ { fw }
  digits 0< if n 0= if 1 to digits else 0 to digits n begin ?dup while 10 / digits 1+ to digits repeat then then
  n 0< { neg } neg if n negate to n then
  n 1994 = if 0 exit then
  begin digits 0> while x fw - to x x y n 10 mod winum V_DrawPatch n 10 / to n digits 1- to digits repeat
  neg if x 8 - to x s" WIMINUS" W_CheckNumForName dup 0>= if patch@ x y rot V_DrawPatch else drop then then
  x ;
: WI_drawPercent { x y p -- }
  p 0< if exit then
  x y s" WIPCNT" V_DrawPatchName x y p -1 WI_drawNum drop ;
: WI_drawTime { x y t -- }
  t 0< if exit then
  s" WICOLON" patch-named { colon }
  t 3599 <= if
    1 { dv }
    begin
      x y t dv / 60 mod 2 WI_drawNum colon pw@ - to x
      dv 60 * to dv
      dv 60 = t dv / or if x y colon V_DrawPatch then
    t dv / 0= until
  else s" WISUCKS" patch-named dup pw@ x swap - y rot V_DrawPatch then ;
: WI_drawStats
  0 winum 2 + pw@ 3 * 2/ { lh }
  WI_slamBackground WI_drawAnimatedBack WI_drawLF
  50 50 s" WIOSTK" V_DrawPatchName 270 50 cnt-kills @ WI_drawPercent
  50 50 lh + s" WIOSTI" V_DrawPatchName 270 50 lh + cnt-items @ WI_drawPercent
  50 50 lh 2* + s" WISCRT2" V_DrawPatchName 270 50 lh 2* + cnt-secret @ WI_drawPercent
  16 168 s" WITIME" V_DrawPatchName 144 168 cnt-time @ WI_drawTime
  wi-epsd 3 < if 176 168 s" WIPAR" V_DrawPatchName 304 168 cnt-par @ WI_drawTime then ;
: ends-at ( x y patch -- ) >r swap r@ pw@ - swap r> V_DrawPatch ;
: WI_drawNetgameStats
  s" STFST01" patch-named { star }
  32 star pw@ 2/ + dofrags @ 0= 32 and + { L }
  s" WIPCNT" patch-named pw@ { pw }
  WI_slamBackground WI_drawAnimatedBack WI_drawLF
  L 64 + 50 s" WIOSTK" patch-named ends-at
  L 128 + 50 s" WIOBJ" W_CheckNumForName 0>= if s" WIOBJ" else s" WIOSTI" then patch-named ends-at
  L 192 + 50 s" WIOSTS" patch-named ends-at
  dofrags @ if L 256 + 50 s" WIFRGS" patch-named ends-at then
  50 s" WIOSTK" patch-named 2 + pw@ + { y }
  4 0 do i ingame? if
      s" STPB" i 1 pnd { pb }
      L pb pw@ - y pb V_DrawPatch
      i me = if L pb pw@ - y star V_DrawPatch then
      L 64 + pw - y 10 + cnt-kills i cells + @ WI_drawPercent
      L 128 + pw - y 10 + cnt-items i cells + @ WI_drawPercent
      L 192 + pw - y 10 + cnt-secret i cells + @ WI_drawPercent
      dofrags @ if L 256 + y 10 + cnt-frags i cells + @ -1 WI_drawNum drop then
      y 33 + to y
    then loop ;
: WI_drawDeathmatchStats
  WI_slamBackground WI_drawAnimatedBack WI_drawLF
  s" WIMSTT" patch-named dup pw@ 2/ 269 swap - 45 rot V_DrawPatch
  10 100 s" WIKILRS" V_DrawPatchName 5 50 s" WIVCTMS" V_DrawPatchName
  0 winum pw@ { fw }
  4 0 do i ingame? if
      s" STPB" i 1 pnd { pb }
      82 40 i * + pb pw@ 2/ - 35 pb V_DrawPatch
      42 pb pw@ 2/ - 68 33 i * + pb V_DrawPatch
      i me = if 82 40 i * + pb pw@ 2/ - 35 s" STFDEAD0" V_DrawPatchName
        42 pb pw@ 2/ - 68 33 i * + s" STFST01" V_DrawPatchName then
    then loop
  4 0 do i ingame? if
      4 0 do i ingame? if 82 40 i * + fw + 68 33 j * + 10 + j i dmf @ 2 WI_drawNum drop then loop
      269 fw + 68 33 i * + 10 + dm-totals i cells + @ 2 WI_drawNum drop
    then loop ;
create lnodes
 185 , 164 , 148 , 143 , 69 , 122 , 209 , 102 , 116 , 89 , 166 , 55 , 71 , 56 , 135 , 29 , 71 , 24 ,
 254 , 25 , 97 , 50 , 188 , 64 , 128 , 78 , 214 , 92 , 133 , 130 , 208 , 136 , 148 , 140 , 235 , 158 ,
 156 , 168 , 48 , 154 , 174 , 95 , 265 , 75 , 130 , 48 , 279 , 23 , 198 , 48 , 140 , 25 , 281 , 136 ,
: fits? { x y p -- f }
  x p 4 + pw@ - { l } y p 6 + pw@ - { t }
  l 0>= t 0>= and l p pw@ + 320 < and t p 2 + pw@ + 200 < and ;
: on-lnode { n p1 p2 -- }
  wi-epsd 18 * n 2* + cells lnodes + dup @ swap cell+ @ { x y }
  x y p1 fits? if x y p1 V_DrawPatch exit then
  p2 if x y p2 fits? if x y p2 V_DrawPatch then then ;
: WI_drawShowNextLoc
  WI_slamBackground WI_drawAnimatedBack
  commercial? 0= if
    wi-epsd 2 > if WI_drawEL exit then
    s" WISPLAT" patch-named { splat }
    wm.last @ 8 = if wm.next @ 1- else wm.last @ then 1+ 0 ?do i splat 0 on-lnode loop
    wm.didsecret @ if 8 splat 0 on-lnode then
    snl-pointeron @ if wm.next @ s" WIURH0" patch-named s" WIURH1" patch-named on-lnode then
  then
  WI_drawEL ;
: (WI_Drawer)
  wi-state @ case
    StatCount of deathmatch @ if WI_drawDeathmatchStats else netgame @ if WI_drawNetgameStats
        else WI_drawStats then then endof
    ShowNextLoc of WI_drawShowNextLoc endof
    NoState of true snl-pointeron ! WI_drawShowNextLoc endof
  endcase ;
' (WI_Drawer) is WI_Drawer
