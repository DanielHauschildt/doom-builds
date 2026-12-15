\ st.fs - status bar (chapter 10.1)
0 value plyr
10 cell-array tallnum 10 cell-array shortnum 6 cell-array keypat 12 cell-array armspat 42 cell-array faces
0 value tallpercent 0 value sttminus 0 value armsbg 0 value faceback 0 value sbar
create lname 16 allot 0 value lnamelen
: l$ ( a u -- ) dup to lnamelen lname swap move ;
: l+c ( c -- ) lname lnamelen + c! 1 +to lnamelen ;
: l+n ( n -- ) 48 + l+c ;
: lpatch ( -- patch ) lname lnamelen patch-named ;
: st-load
  10 0 do s" STTNUM" l$ i l+n lpatch tallnum i th ! s" STYSNUM" l$ i l+n lpatch shortnum i th ! loop
  s" STTPRCNT" patch-named to tallpercent s" STTMINUS" patch-named to sttminus
  6 0 do s" STKEYS" l$ i l+n lpatch keypat i th ! loop
  s" STARMS" patch-named to armsbg
  6 0 do s" STGNUM" l$ i 2 + l+n lpatch armspat i 2* th ! shortnum i 2 + th @ armspat i 2* 1+ th ! loop
  s" STFB" l$ consoleplayer l+n lpatch to faceback
  s" STBAR" patch-named to sbar
  5 0 do
    3 0 do s" STFST" l$ j l+n i l+n lpatch faces j 8 * i + th ! loop
    s" STFTR" l$ i l+n 0 l+n lpatch faces i 8 * 3 + th !
    s" STFTL" l$ i l+n 0 l+n lpatch faces i 8 * 4 + th !
    s" STFOUCH" l$ i l+n lpatch faces i 8 * 5 + th !
    s" STFEVL" l$ i l+n lpatch faces i 8 * 6 + th !
    s" STFKILL" l$ i l+n lpatch faces i 8 * 7 + th ! loop
  s" STFGOD0" patch-named faces 40 th ! s" STFDEAD0" patch-named faces 41 th ! ;

0 value st_firsttime 0 value st_statusbaron 0 value st_faceindex 0 value st_facecount -1 value st_palette
-1 value st_oldhealth 0 value st_randomnumber 0 value st_priority -1 value lastattackdown
0 value st_fragscount 1994 value st_ready
9 cell-array oldweaponsowned 3 cell-array keyboxes
\ multi-icon widgets remember the icon drawn last: 6 arms, face, 3 keys; plus the STARMS flag
10 cell-array oldinum 0 value armsold
: st-start
  0 SetPalette
  true to st_firsttime consoleplr to plyr true to st_statusbaron 0 to st_faceindex -1 to st_palette -1 to st_oldhealth
  plyr pl.weaponowned oldweaponsowned 9 cells move
  3 0 do -1 keyboxes i th ! loop 10 0 do -1 oldinum i th ! loop 0 to armsold ;

0 value lastcalc -1 value pain-oldhealth
: calcPainOffset
  plyr pl.health @ 100 min dup pain-oldhealth <> if
    dup 100 swap - 5 * 101 c/ 8 * to lastcalc dup to pain-oldhealth then drop lastcalc ;
: attack-face
  7 to st_priority 35 to st_facecount
  plyr pl.health @ st_oldhealth - 20 > if calcPainOffset 5 + to st_faceindex exit then
  plyr pl.mo @ { m } plyr pl.attacker @ { at }
  m mo.x @ m mo.y @ at mo.x @ at mo.y @ PointToAngle2 { bad }
  bad m mo.angle @ > if bad m mo.angle @ -a dup ANG180 > else m mo.angle @ bad -a dup ANG180 <= then { diff turn }
  calcPainOffset diff ANG45 < if 7 else turn if 3 else 4 then then + to st_faceindex ;
: updateFace
  st_priority 10 < if plyr pl.health @ 0= if 9 to st_priority 41 to st_faceindex 1 to st_facecount then then
  st_priority 9 < if plyr pl.bonuscount @ if
    false 9 0 do oldweaponsowned i th @ plyr pl.weaponowned i th @ <> if
      drop true plyr pl.weaponowned i th @ oldweaponsowned i th ! then loop
    if 8 to st_priority 70 to st_facecount calcPainOffset 6 + to st_faceindex then then then
  st_priority 8 < if
    plyr pl.damagecount @ 0<> plyr pl.attacker @ 0<> and plyr pl.attacker @ plyr pl.mo @ <> and if attack-face then then
  st_priority 7 < if plyr pl.damagecount @ if
    plyr pl.health @ st_oldhealth - 20 > if 7 to st_priority calcPainOffset 5 + else 6 to st_priority calcPainOffset 7 + then
    to st_faceindex 35 to st_facecount then then
  st_priority 6 < if
    plyr pl.attackdown @ if
      lastattackdown -1 = if 70 to lastattackdown else
        lastattackdown 1- dup to lastattackdown 0= if
          5 to st_priority calcPainOffset 7 + to st_faceindex 1 to st_facecount 1 to lastattackdown then then
    else -1 to lastattackdown then then
  st_priority 5 < if
    plyr pl.cheats @ CF_GODMODE and plyr pl.powers pw_invulnerability th @ or if
      4 to st_priority 40 to st_faceindex 1 to st_facecount then then
  st_facecount 0= if calcPainOffset st_randomnumber 3 mod + to st_faceindex 17 to st_facecount 0 to st_priority then
  -1 +to st_facecount ;
: update-ready plyr pl.readyweapon @ weapon> wi.ammo @ dup am_noammo = if drop 1994 else plyr pl.ammo swap th @ then to st_ready ;
: update-frags 0 4 0 do plyr pl.frags i th @ i consoleplayer <> if + else - then loop to st_fragscount ;
: (ST_Ticker)
  M_Random to st_randomnumber
  plyr 0= if exit then
  update-ready
  3 0 do plyr pl.cards i th @ if i else -1 then plyr pl.cards i 3 + th @ if drop i 3 + then keyboxes i th ! loop
  updateFace update-frags
  plyr pl.health @ to st_oldhealth ;
' (ST_Ticker) is ST_Ticker

168 constant ST_Y
: st-erase { x y w h -- } x y ST_Y - 4 w h x y 0 CopyRect ;
: drawNum { x y num font width -- }
  font @ dup pt.width swap pt.height { w h }
  num 0< { neg }
  neg if width 2 = num -9 < and if -9 to num then width 3 = num -99 < and if -99 to num then num negate to num then
  x width w * - y width w * h st-erase
  num 1994 = if exit then
  num 0= if x w - y 0 font @ DrawPatch then
  begin num 0<> width 0> and while
    width 1- to width x w - to x x y 0 font num 10 mod th @ DrawPatch num 10 / to num repeat
  neg if x 8 - y 0 sttminus DrawPatch then ;
: drawPercent { x y num refresh -- } refresh if x y 0 tallpercent DrawPatch then x y num tallnum 3 drawNum ;
: multIcon { x y inum pats slot refresh -- }
  oldinum slot th { old }
  old @ inum <> refresh or inum -1 <> and if
    old @ -1 <> if pats old @ th @ { p } x p pt.left - y p pt.top - p pt.width p pt.height st-erase then
    x y 0 pats inum th @ DrawPatch inum old ! then ;
create ammorow 173 , 179 , 191 , 185 ,
: drawWidgets { refresh -- }
  st_statusbaron 0= if exit then
  44 171 st_ready tallnum 3 drawNum
  4 0 do
    288 ammorow i th @ plyr pl.ammo i th @ shortnum 3 drawNum
    314 ammorow i th @ plyr pl.maxammo i th @ shortnum 3 drawNum loop
  90 171 plyr pl.health @ refresh drawPercent
  221 171 plyr pl.armorpoints @ refresh drawPercent
  deathmatch 0= { coop }
  armsold coop <> refresh or if
    coop if 104 168 0 armsbg DrawPatch else 104 168 armsbg pt.width armsbg pt.height st-erase then coop to armsold then
  coop if 6 0 do 111 i 3 mod 12 * + 172 i 3 / 10 * + plyr pl.weaponowned i 1+ th @ armspat i 2* th i refresh multIcon loop then
  143 168 st_faceindex faces 6 refresh multIcon
  3 0 do 239 171 i 10 * + keyboxes i th @ keypat 7 i + refresh multIcon loop
  coop 0= if 138 171 st_fragscount tallnum 2 drawNum then ;
: doPalette
  plyr pl.damagecount @ plyr pl.powers pw_strength th @ ?dup if 6 rshift 12 swap - max then { cnt }
  plyr pl.powers pw_ironfeet th @ { suit }
  cnt if cnt 7 + 3 rshift 7 min 1+ else
    plyr pl.bonuscount @ ?dup if 7 + 3 rshift 3 min 9 + else
      suit 128 > suit 8 and or if 13 else 0 then then then
  dup st_palette <> if dup to st_palette SetPalette else drop then ;
: ST_Drawer { fullscreen refresh -- }
  fullscreen 0= automapactive or to st_statusbaron
  st_firsttime refresh or to st_firsttime
  doPalette
  st_firsttime if
    false to st_firsttime
    st_statusbaron if
      0 0 4 sbar DrawPatch netgame if 143 0 4 faceback DrawPatch then
      0 0 4 320 32 0 ST_Y 0 CopyRect then
    true drawWidgets
  else false drawWidgets then ;
