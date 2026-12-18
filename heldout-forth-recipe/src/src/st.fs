\ st.fs -- status bar, face, palette (spec 10 §1)
defer ST_Drawer ( fullscreen refresh -- )

create stbg 64000 allot  stbg 64000 erase      \ the empty bar, rows 168..199
: V_CopyRect { x y w h src -- }   \ from src buffer to screen, same place
  h 0 ?do src y i + 320 * + x + screen y i + 320 * + x + w move loop ;
: bg-restore ( x y w h -- ) stbg V_CopyRect ;

: pn ( a u n -- patch ) 0 <# #s #> s+ patch-named ;
: pn2 ( a u n -- patch ) 0 <# # # #> s+ patch-named ;
create tallnum 10 cells allot create shortnum 10 cells allot create yellownum 10 cells allot
create keys 6 cells allot create arms 12 cells allot create faces 42 cells allot
variable tallpercent variable sbar variable armsbg variable sttminus variable faceback
: ST_loadGraphics
  10 0 do s" STTNUM" i pn tallnum i cells + ! s" STYSNUM" i pn shortnum i cells + ! loop
  s" STTPRCNT" patch-named tallpercent !
  6 0 do s" STKEYS" i pn keys i cells + ! loop
  s" STARMS" patch-named armsbg !
  6 0 do s" STGNUM" i 2 + pn arms i 2* cells + ! s" STYSNUM" i 2 + pn arms i 2* 1+ cells + ! loop
  s" STTMINUS" W_CheckNumForName dup 0< if drop 0 else patch@ then sttminus !
  s" STFB" consoleplayer @ pn faceback !
  s" STBAR" W_CheckNumForName dup 0>= if patch@ sbar ! else drop 0 sbar ! then
  0 { f }
  5 0 do
    3 0 do s" STFST" j 10 * i + pn2 faces f cells + ! f 1+ to f loop
    s" STFTR" i 10 * pn2 faces f cells + ! f 1+ to f
    s" STFTL" i 10 * pn2 faces f cells + ! f 1+ to f
    s" STFOUCH" i pn faces f cells + ! f 1+ to f
    s" STFEVL" i pn faces f cells + ! f 1+ to f
    s" STFKILL" i pn faces f cells + ! f 1+ to f
  loop
  s" STFGOD0" patch-named faces 40 cells + ! s" STFDEAD0" patch-named faces 41 cells + ! ;

\ ---------- face state ----------
variable st-faceindex 0 st-faceindex !  variable st-facecount 0 st-facecount !
variable st-priority 0 st-priority !    variable st-lastattackdown -1 st-lastattackdown !
variable st-oldhealth -1 st-oldhealth ! variable st-randomnumber
create oldweaponsowned NUMWEAPONS cells allot
variable pain-oldhealth -1 pain-oldhealth ! variable pain-lastcalc 0 pain-lastcalc !
create keyboxes 3 cells allot
variable st-fragscount variable st-firsttime true st-firsttime !
variable curpalette-set -1 curpalette-set !
variable st-statusbaron variable st-notdeathmatch variable st-armson variable st-fragson
: plyr ( -- p ) consoleplayer @ player# ;
: owned? ( w p -- 0|1 ) p.weapon @ 0<> 1 and ;
: ST_calcPainOffset ( -- n )
  plyr p.health @ 100 min { h }
  h pain-oldhealth @ <> if 100 h - 5 * 101 / 8 * pain-lastcalc ! h pain-oldhealth ! then
  pain-lastcalc @ ;
: face! ( index count prio -- ) st-priority ! st-facecount ! st-faceindex ! ;
: ST_updateFaceWidget
  plyr { p }
  st-priority @ 10 < if p p.health @ 0= if 41 1 9 face! then then
  st-priority @ 9 < if p p.bonuscount @ if
      false { grin }
      NUMWEAPONS 0 do i p owned? oldweaponsowned i cells + @ <> if
          true to grin i p owned? oldweaponsowned i cells + ! then loop
      grin if ST_calcPainOffset 6 + 70 8 face! then
    then then
  st-priority @ 8 < if
    p p.damagecount @ p p.attacker @ 0<> and p p.attacker @ p p.mo @ <> and if
      p p.health @ st-oldhealth @ - 20 > if ST_calcPainOffset 5 + 35 7 face!
      else
        p p.mo @ m.x @ p p.mo @ m.y @ p p.attacker @ m.x @ p p.attacker @ m.y @ R_PointToAngle2 { bad }
        p p.mo @ m.angle @ { ma }
        0 0 { diff turnA }
        bad ma u> if bad ma - u32 to diff diff ANG180 u> to turnA
        else ma bad - u32 to diff diff ANG180 u<= to turnA then
        ST_calcPainOffset
        diff ANG45 u< if 7 + else turnA if 3 + else 4 + then then 35 7 face!
      then
    then then
  st-priority @ 7 < if p p.damagecount @ if
      p p.health @ st-oldhealth @ - 20 > if ST_calcPainOffset 5 + 35 7 face!
      else ST_calcPainOffset 7 + 35 6 face! then
    then then
  st-priority @ 6 < if
    p p.attackdown @ if
      st-lastattackdown @ -1 = if 70 st-lastattackdown !
      else st-lastattackdown @ 1- dup st-lastattackdown ! 0= if
          ST_calcPainOffset 7 + 1 5 face! 1 st-lastattackdown ! then then
    else -1 st-lastattackdown ! then
  then
  st-priority @ 5 < if
    p p.cheats @ CF_GODMODE and pw_invulnerability p p.power @ or if 40 1 4 face! then then
  st-facecount @ 0= if ST_calcPainOffset st-randomnumber @ 3 mod + 17 0 face! then
  st-facecount 1-! ;
: ST_updateWidgets
  plyr { p }
  3 0 do
    i p p.card @ if i else -1 then keyboxes i cells + !
    i 3 + p p.card @ if i 3 + keyboxes i cells + ! then
  loop
  ST_updateFaceWidget
  deathmatch @ 0= st-notdeathmatch !
  0 4 0 do i consoleplayer @ <> if i p p.frag @ + else i p p.frag @ - then loop st-fragscount ! ;
: (ST_Ticker)
  M_Random st-randomnumber !
  ST_updateWidgets
  plyr p.health @ st-oldhealth ! ;
' (ST_Ticker) is ST_Ticker

\ ---------- widgets ----------
create old-arms 6 cells allot
create old-keys 3 cells allot
variable old-face  variable old-armsbg
: (ST_Start)
  true st-firsttime !
  -1 curpalette-set ! 0 curpalette !
  0 st-faceindex ! -1 st-oldhealth !
  NUMWEAPONS 0 do i plyr owned? oldweaponsowned i cells + ! loop
  3 0 do -1 keyboxes i cells + ! -1 old-keys i cells + ! loop
  6 0 do -1 old-arms i cells + ! loop
  -1 old-face ! -1 old-armsbg ! ;
: patch-field ( x y patch -- x' y' w h )
  >r r@ 6 + pw@ - swap r@ 4 + pw@ - swap r@ pw@ r> 2 + pw@ ;
: drawnum { x y n digits pats -- }
  pats @ pw@ { w } pats @ 2 + pw@ { h }
  n 0< { neg }
  neg if digits 2 = n -9 < and if -9 to n then digits 3 = n -99 < and if -99 to n then n negate to n then
  x digits w * - y w digits * h bg-restore
  n 1994 = if exit then
  n 0= if x w - y pats @ V_DrawPatch then
  begin n 0<> digits 0> and while
    x w - to x x y pats n 10 mod cells + @ V_DrawPatch n 10 / to n digits 1- to digits
  repeat
  neg sttminus @ 0<> and if x 8 - y sttminus @ V_DrawPatch then ;
: multicon { x y new oldaddr pats refresh -- }
  new oldaddr @ <> refresh or new -1 <> and if
    oldaddr @ -1 <> if x y pats oldaddr @ cells + @ patch-field bg-restore then
    x y pats new cells + @ V_DrawPatch new oldaddr !
  then ;
: ammo-order ( i -- ammo ) dup 2 = if drop 3 else dup 3 = if drop 2 then then ;
: ST_drawWidgets { refresh -- }
  plyr { p }
  st-statusbaron @ deathmatch @ 0= and st-armson !
  deathmatch @ 0<> st-statusbaron @ and st-fragson !
  st-statusbaron @ if
    p p.readyweapon @ wi wi.ammo @ dup am_noammo = if drop 1994 else p p.ammo# @ then
    44 171 rot 3 tallnum drawnum
    4 0 do
      288 173 i 6 * + i ammo-order p p.ammo# @ 3 shortnum drawnum
      314 173 i 6 * + i ammo-order p p.maxammo# @ 3 shortnum drawnum
    loop
    refresh if 90 171 tallpercent @ V_DrawPatch then
    90 171 p p.health @ 3 tallnum drawnum
    refresh if 221 171 tallpercent @ V_DrawPatch then
    221 171 p p.armorpoints @ 3 tallnum drawnum
    st-notdeathmatch @ 0<> 1 and { nd }
    nd old-armsbg @ <> refresh or if
      nd if 104 168 armsbg @ V_DrawPatch else 104 168 armsbg @ patch-field bg-restore then
      nd old-armsbg ! then
  then
  st-armson @ if
    6 0 do 111 i 3 mod 12 * + 172 i 3 / 10 * + i 1+ p owned? old-arms i cells + arms i 2* cells + refresh multicon loop
  then
  st-statusbaron @ if
    143 168 st-faceindex @ old-face faces refresh multicon
    3 0 do 239 171 i 10 * + keyboxes i cells + @ old-keys i cells + keys refresh multicon loop
  then
  st-fragson @ if 138 171 st-fragscount @ 2 tallnum drawnum then ;

\ arms numbers use pairs: [stgnum, stysnum]; multicon index = owned (0/1)
: ST_refreshBackground
  st-statusbaron @ if
    stbg to vbuf
    sbar @ if 0 168 sbar @ V_DrawPatch else 0 168 s" STMBARL" V_DrawPatchName 104 168 s" STMBARR" V_DrawPatchName then
    netgame @ if 143 168 faceback @ V_DrawPatch then
    screen to vbuf
    0 168 320 32 bg-restore
  then ;
: ST_doPaletteStuff
  plyr { p }
  p p.damagecount @ { cnt }
  pw_strength p p.power @ ?dup if 6 rshift 12 swap - cnt max to cnt then
  cnt if cnt 7 + 3 rshift 7 min 1+
  else p p.bonuscount @ ?dup if 7 + 3 rshift 3 min 9 +
    else pw_ironfeet p p.power @ dup 128 > swap 8 and or if 13 else 0 then then then
  { pal }
  pal curpalette-set @ <> if pal curpalette-set ! pal curpalette ! then ;
: (ST_Drawer) ( fullscreen refresh -- )
  swap 0= automapactive @ or st-statusbaron !
  st-firsttime @ or st-firsttime !
  ST_doPaletteStuff
  st-firsttime @ if false st-firsttime ! ST_refreshBackground true ST_drawWidgets
  else false ST_drawWidgets then ;
' (ST_Drawer) is ST_Drawer
: ST_Init ST_loadGraphics ;
' (ST_Start) is ST_Start
