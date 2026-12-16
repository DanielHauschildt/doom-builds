\ pspec.fs - sector and line specials (chapter 08)
\ ---- utilities ----
: getNextSector { li sec -- other|0 }
  li li.flags @ ML_TWOSIDED and 0= if 0 exit then
  li li.frontsector @ sec = if li li.backsector @ else li li.frontsector @ then ;
: each-neighbour ( sec xt: i*x other -- j*x ) { sec xt -- }
  sec sec.linecount @ 0 ?do
    sec sec.lines @ i th @ sec getNextSector ?dup if xt execute then loop ;
: (minfloor) sec.floorheight @ min ;  : (maxfloor) sec.floorheight @ max ;
: (minceil) sec.ceilingheight @ min ; : (maxceil) sec.ceilingheight @ max ;
: (minlight) sec.lightlevel @ min ;
: LFS { sec -- h } sec sec.floorheight @ sec ['] (minfloor) each-neighbour ;
: HFS { sec -- h } -500 FRACUNIT * sec ['] (maxfloor) each-neighbour ;
: LCS { sec -- h } MAXINT sec ['] (minceil) each-neighbour ;
: HCS { sec -- h } 0 sec ['] (maxceil) each-neighbour ;
: MinLight ( sec max -- l ) swap ['] (minlight) each-neighbour ;
: NHF { sec cur -- h }
  cur 0 MAXINT { height h mn }
  sec sec.linecount @ 0 ?do
    sec sec.lines @ i th @ sec getNextSector ?dup if sec.floorheight @ { fh }
      fh height > if
        h 21 = if fh to height else h 22 = if s" Sector with more than 22 adjoining sectors" fatal then then
        h 1+ to h fh mn min to mn then then loop
  h 0= if gameversion exe_doom_1_5 < if 0 else cur then else mn then ;
: FindSectorFromLineTag { li start -- secnum|-1 }
  li li.tag @ { tag }
  numsectors start 1+ ?do i sector> sec.tag @ tag = if i unloop exit then loop -1 ;

\ ---- plane mover ----
: (restore) { sec h crush field -- } h field ! sec crush ChangeSector drop ;
: MovePlane { sec speed dest crush ceil? dir -- result }
  ceil? if sec sec.ceilingheight else sec sec.floorheight then { f }
  f @ { last }
  dir -1 = if last speed -w dest < else last speed +w dest > then if
    dest f ! sec crush ChangeSector if sec last crush f (restore) then pastdest exit then
  last speed dir * +w f !
  sec crush ChangeSector if
    ceil? dir 1 = and if ok exit then                  \ raising ceiling never reports a crush
    crush 1 = if ceil? 0= dir -1 = and 0= if crushed exit then then
    sec last crush f (restore) crushed exit then
  ok ;

: newthinker { size kind xt -- t } size zalloc { t } kind t t.kind ! xt t t.func ! t AddThinker t ;
: sec-sound ( sec sfx -- ) swap sec.soundorg swap S_StartSound ;
: leveltick? leveltime 7 and 0= ;

\ ---- doors (kind 1); fields in hash order ----
t-size fld vd.type fld vd.sector fld vd.topheight fld vd.speed fld vd.direction fld vd.topwait fld vd.topcountdown constant vd-size
0 constant dr-normal 1 constant dr-close30 2 constant dr-close 3 constant dr-open
4 constant dr-raiseIn5 5 constant dr-blazeRaise 6 constant dr-blazeOpen 7 constant dr-blazeClose
2 FRACUNIT * constant VDOORSPEED
: T_VerticalDoor { d -- }
  d vd.sector @ d vd.type @ { sec ty }
  d vd.direction @ case
    0 of d vd.topcountdown 1-! d vd.topcountdown @ 0= if
        ty dr-blazeRaise = if -1 d vd.direction ! sec sfx_bdcls sec-sound then
        ty dr-normal = if -1 d vd.direction ! sec sfx_dorcls sec-sound then
        ty dr-close30 = if 1 d vd.direction ! sec sfx_doropn sec-sound then then endof
    2 of d vd.topcountdown 1-! d vd.topcountdown @ 0= if
        ty dr-raiseIn5 = if 1 d vd.direction ! dr-normal d vd.type ! sec sfx_doropn sec-sound then then endof
    -1 of sec d vd.speed @ sec sec.floorheight @ 0 1 -1 MovePlane { res }
      res pastdest = if
        ty dr-blazeRaise = ty dr-blazeClose = or if 0 sec sec.specialdata ! d RemoveThinker sec sfx_bdcls sec-sound then
        ty dr-normal = ty dr-close = or if 0 sec sec.specialdata ! d RemoveThinker then
        ty dr-close30 = if 0 d vd.direction ! 35 30 * d vd.topcountdown ! then
      else res crushed = if
        ty dr-blazeClose = ty dr-close = or 0= if 1 d vd.direction ! sec sfx_doropn sec-sound then then then endof
    1 of sec d vd.speed @ d vd.topheight @ 0 1 1 MovePlane pastdest = if
        ty dr-blazeRaise = ty dr-normal = or if 0 d vd.direction ! d vd.topwait @ d vd.topcountdown ! then
        ty dr-close30 = ty dr-blazeOpen = or ty dr-open = or if 0 sec sec.specialdata ! d RemoveThinker then then endof
  endcase ;
: new-door { sec type -- d }
  vd-size 1 ['] T_VerticalDoor newthinker { d }
  d sec sec.specialdata ! sec d vd.sector ! type d vd.type ! VDOORSPEED d vd.speed ! d ;
: door-top ( sec -- h ) LCS 4 FRACUNIT * -w ;
: (EV_DoDoor) { li type -- f }
  -1 0 { sn rtn }
  begin li sn FindSectorFromLineTag dup to sn 0>= while
    sn sector> { sec }
    sec sec.specialdata @ 0= if
      1 to rtn sec type new-door { d } 150 d vd.topwait !
      type case
        dr-blazeClose of sec door-top d vd.topheight ! -1 d vd.direction ! VDOORSPEED 4 * d vd.speed ! sec sfx_bdcls sec-sound endof
        dr-close of sec door-top d vd.topheight ! -1 d vd.direction ! sec sfx_dorcls sec-sound endof
        dr-close30 of sec sec.ceilingheight @ d vd.topheight ! -1 d vd.direction ! sec sfx_dorcls sec-sound endof
        1 d vd.direction ! sec door-top d vd.topheight !
        dup dr-blazeRaise = over dr-blazeOpen = or if
          VDOORSPEED 4 * d vd.speed !
          d vd.topheight @ sec sec.ceilingheight @ <> if sec sfx_bdopn sec-sound then
        else d vd.topheight @ sec sec.ceilingheight @ <> if sec sfx_doropn sec-sound then then
      endcase then
  repeat rtn ;
' (EV_DoDoor) is EV_DoDoor
: has-key? { pl card -- f } pl pl.cards card th @ pl pl.cards card 3 + th @ or 0<> ;
: nokey ( pl addr u -- ) rot player-msg 0 sfx_oof S_StartSound ;
: EV_DoLockedDoor { li type th -- f }
  th mo.player @ { p } p 0= if 0 exit then
  li li.special @ case
    99 of p it_bluecard has-key? 0= if p s" PD_BLUEO" nokey 0 exit then endof
    133 of p it_bluecard has-key? 0= if p s" PD_BLUEO" nokey 0 exit then endof
    134 of p it_redcard has-key? 0= if p s" PD_REDO" nokey 0 exit then endof
    135 of p it_redcard has-key? 0= if p s" PD_REDO" nokey 0 exit then endof
    136 of p it_yellowcard has-key? 0= if p s" PD_YELLOWO" nokey 0 exit then endof
    137 of p it_yellowcard has-key? 0= if p s" PD_YELLOWO" nokey 0 exit then endof
  endcase li type EV_DoDoor ;
defer door-dir-field ( thinker -- addr )  \ DOS field aliasing (quirk 14)
: EV_VerticalDoor { li th -- }
  th mo.player @ { pl } li li.special @ { sp }
  sp 26 = sp 32 = or if pl 0= if exit then pl it_bluecard has-key? 0= if pl s" PD_BLUEK" nokey exit then then
  sp 27 = sp 34 = or if pl 0= if exit then pl it_yellowcard has-key? 0= if pl s" PD_YELLOWK" nokey exit then then
  sp 28 = sp 33 = or if pl 0= if exit then pl it_redcard has-key? 0= if pl s" PD_REDK" nokey exit then then
  li li.sidenum1 @ -1 = if s" EV_VerticalDoor: one-sided line" fatal then
  li li.side1 @ sd.sector @ { sec }
  sec sec.specialdata @ if
    sp 1 = sp 26 = or sp 27 = or sp 28 = or sp 117 = or if
      sec sec.specialdata @ door-dir-field { df }
      df @ -1 = if 1 df ! else pl 0= if exit then -1 df ! then exit then then
  sec sp 117 = sp 118 = or if sfx_bdopn else sfx_doropn then sec-sound
  sec dr-normal new-door { d }
  1 d vd.direction ! 150 d vd.topwait !
  sp 31 >= sp 34 <= and if dr-open d vd.type ! 0 li li.special ! then
  sp 117 = if dr-blazeRaise d vd.type ! VDOORSPEED 4 * d vd.speed ! then
  sp 118 = if dr-blazeOpen d vd.type ! 0 li li.special ! VDOORSPEED 4 * d vd.speed ! then
  sec door-top d vd.topheight ! ;
: SpawnDoorCloseIn30 { sec -- }
  sec dr-normal new-door { d } 0 sec sec.special ! 0 d vd.direction ! 30 35 * d vd.topcountdown ! ;
: SpawnDoorRaiseIn5Mins { sec -- }
  sec dr-raiseIn5 new-door { d } 0 sec sec.special ! 2 d vd.direction !
  sec door-top d vd.topheight ! 150 d vd.topwait ! 5 60 * 35 * d vd.topcountdown ! ;

\ ---- floors (kind 2) ----
t-size fld fm.type fld fm.crush fld fm.sector fld fm.direction fld fm.newspecial fld fm.texture fld fm.dest fld fm.speed constant fm-size
0 constant fl-lowerFloor 2 constant fl-turboLower 3 constant fl-raiseFloor
4 constant fl-raiseFloorToNearest 6 constant fl-lowerAndChange 7 constant fl-raiseFloor24
8 constant fl-raiseFloor24AndChange 9 constant fl-raiseFloorCrush 10 constant fl-raiseFloorTurbo
11 constant fl-donutRaise 12 constant fl-raiseFloor512
: T_MoveFloor { f -- }
  f fm.sector @ { sec }
  sec f fm.speed @ f fm.dest @ f fm.crush @ 0 f fm.direction @ MovePlane { res }
  leveltick? if sec sfx_stnmov sec-sound then
  res pastdest = if
    0 sec sec.specialdata !
    f fm.direction @ 1 = f fm.type @ fl-donutRaise = and
    f fm.direction @ -1 = f fm.type @ fl-lowerAndChange = and or if
      f fm.newspecial @ sec sec.special ! f fm.texture @ sec sec.floorpic ! then
    f RemoveThinker V12? 0= if sec sfx_pstop sec-sound then then ;
: new-floor { sec type dir speed -- f }
  fm-size 2 ['] T_MoveFloor newthinker { f }
  f sec sec.specialdata ! sec f fm.sector ! type f fm.type ! dir f fm.direction ! speed f fm.speed ! f ;
: shortest-lower { sec -- size }
  MAXINT { mn }
  sec sec.linecount @ 0 ?do sec sec.lines @ i th @ { li }
    li li.flags @ ML_TWOSIDED and if
      li li.side0 @ sd.bottomtexture @ dup 0>= if textureheight mn min to mn else drop then
      li li.side1 @ ?dup if sd.bottomtexture @ dup 0>= if textureheight mn min to mn else drop then then
    then loop mn ;
: floor-lowerAndChange { f orig -- }
  orig { sec } 0 { k }
  orig sec.floorpic @ f fm.texture !
  begin k sec sec.linecount @ < while
    orig sec.lines @ k cells + dup linebuffer totallines cells + >= if drop exit then
    @ { li }
    li li.flags @ ML_TWOSIDED and if
      li li.side0 @ sd.sector @ orig = if li li.side1 @ else li li.side0 @ then sd.sector @ to sec
      gameversion exe_doom_1_5 < sec sec.floorheight @ f fm.dest @ = or if
        sec sec.floorpic @ f fm.texture ! sec sec.special @ f fm.newspecial ! exit then then
    k 1+ to k repeat ;
: (EV_DoFloor) { li type -- r }
  -1 0 { sn rtn }
  begin li sn FindSectorFromLineTag dup to sn 0>= while
    sn sector> { sec }
    sec sec.specialdata @ 0= if
      1 to rtn sec sec.floorheight @ { fh }
      sec type 1 FRACUNIT new-floor { f }
      type case
        fl-lowerFloor of -1 f fm.direction ! sec HFS endof
        fl-lowerFloorToLowest of -1 f fm.direction ! sec LFS endof
        fl-turboLower of -1 f fm.direction ! 4 FRACUNIT * f fm.speed !
          sec HFS dup fh <> V12? or if 8 FRACUNIT * +w then endof
        fl-raiseFloor of sec LCS sec sec.ceilingheight @ min endof
        fl-raiseFloorCrush of 1 f fm.crush ! sec LCS sec sec.ceilingheight @ min 8 FRACUNIT * -w endof
        fl-raiseFloorTurbo of 4 FRACUNIT * f fm.speed ! sec fh NHF endof
        fl-raiseFloorToNearest of sec fh NHF endof
        fl-raiseFloor24 of fh 24 FRACUNIT * +w endof
        fl-raiseFloor512 of fh 512 FRACUNIT * +w endof
        fl-raiseFloor24AndChange of fh 24 FRACUNIT * +w
          li li.frontsector @ dup sec.floorpic @ sec sec.floorpic ! sec.special @ sec sec.special ! endof
        fl-raiseToTexture of fh sec shortest-lower +w endof
        fl-lowerAndChange of -1 f fm.direction ! sec LFS dup f fm.dest ! f sec floor-lowerAndChange endof
        drop 0 0
      endcase f fm.dest ! then
  repeat rtn ;
' (EV_DoFloor) is EV_DoFloor
: EV_BuildStairs { li turbo -- r }
  turbo if 4 FRACUNIT * 16 FRACUNIT * else FRACUNIT 4 / 8 FRACUNIT * then { speed size }
  -1 0 { sn rtn }
  begin li sn FindSectorFromLineTag dup to sn 0>= while
    sn sector> { sec }
    sec sec.specialdata @ 0= if
      1 to rtn
      sec sec.floorheight @ size +w { height } sec sec.floorpic @ { pic }
      sec fl-lowerFloor 1 speed new-floor { f } 10 f fm.crush ! height f fm.dest !
      begin
        false { again? }
        sec { cur }
        cur sec.linecount @ 0 ?do
          cur sec.lines @ i th @ { l }
          l li.flags @ ML_TWOSIDED and if l li.frontsector @ cur = if
            l li.backsector @ { ts }
            ts sec.floorpic @ pic = if
              height size +w to height
              ts sec.specialdata @ 0= if
                ts to sec ts sec.idx @ to sn
                sec fl-lowerFloor 1 speed new-floor to f 10 f fm.crush ! height f fm.dest !
                true to again? leave then then then then loop
      again? 0= until then
  repeat rtn ;
: EV_DoDonut { li -- r }
  -1 0 { sn rtn }
  begin li sn FindSectorFromLineTag dup to sn 0>= while
    sn sector> { s1 }
    s1 sec.specialdata @ 0= if
      1 to rtn
      s1 sec.lines @ @ s1 getNextSector { s2 }
      s2 if s2 sec.linecount @ 0 ?do
        s2 sec.lines @ i th @ li.backsector @ { s3 }
        s3 s1 <> if
          s3 if
            s2 fl-donutRaise 1 FRACUNIT 2/ new-floor { a }
            s3 sec.floorpic @ a fm.texture ! s3 sec.floorheight @ a fm.dest !
            s1 fl-lowerFloor -1 FRACUNIT 2/ new-floor { b } s3 sec.floorheight @ b fm.dest ! then
          leave then loop then then
  repeat rtn ;

\ ---- ceilings (kind 3) ----
t-size fld cl.type fld cl.sector fld cl.bottomheight fld cl.topheight fld cl.speed fld cl.crush fld cl.direction fld cl.tag fld cl.olddirection constant cl-size
0 constant cl-lowerToFloor 1 constant cl-raiseToHighest 2 constant cl-lowerAndCrush
3 constant cl-crushAndRaise 4 constant cl-fastCrushAndRaise 5 constant cl-silentCrushAndRaise
30 cell-array activeceilings  30 cell-array activeplats
: AddActiveCeiling { c -- } 30 0 do activeceilings i th @ 0= if c activeceilings i th ! unloop exit then loop ;
: RemoveActiveCeiling { c -- }
  30 0 do activeceilings i th @ c = if
    0 c cl.sector @ sec.specialdata ! c RemoveThinker 0 activeceilings i th ! unloop exit then loop ;
: T_MoveCeiling { c -- }
  c cl.sector @ c cl.type @ { sec ty }
  c cl.direction @ case
    1 of sec c cl.speed @ c cl.topheight @ 0 1 1 MovePlane { res }
      leveltick? ty cl-silentCrushAndRaise <> and if sec sfx_stnmov sec-sound then
      res pastdest = if
        ty cl-raiseToHighest = if c RemoveActiveCeiling then
        ty cl-silentCrushAndRaise = if sec sfx_pstop sec-sound then
        ty cl-crushAndRaise >= if -1 c cl.direction ! then then endof
    -1 of sec c cl.speed @ c cl.bottomheight @ c cl.crush @ 1 -1 MovePlane { res }
      leveltick? ty cl-silentCrushAndRaise <> and if sec sfx_stnmov sec-sound then
      res pastdest = if
        ty cl-silentCrushAndRaise = if sec sfx_pstop sec-sound then
        ty cl-silentCrushAndRaise = ty cl-crushAndRaise = or if FRACUNIT c cl.speed ! then
        ty cl-crushAndRaise >= if 1 c cl.direction ! then
        ty cl-lowerAndCrush = ty cl-lowerToFloor = or if c RemoveActiveCeiling then
      else res crushed = if
        ty cl-silentCrushAndRaise = ty cl-crushAndRaise = or ty cl-lowerAndCrush = or if FRACUNIT 8 / c cl.speed ! then
      then then endof
  endcase ;
: ActivateInStasisCeiling { li -- }
  30 0 do activeceilings i th @ ?dup if { c }
    c cl.tag @ li li.tag @ = c cl.direction @ 0= and if
      c cl.olddirection @ c cl.direction ! ['] T_MoveCeiling c t.func ! then then loop ;
: EV_DoCeiling { li type -- r }
  -1 0 { sn rtn }
  type cl-crushAndRaise >= if li ActivateInStasisCeiling then
  begin li sn FindSectorFromLineTag dup to sn 0>= while
    sn sector> { sec }
    sec sec.specialdata @ 0= if
      1 to rtn
      cl-size 3 ['] T_MoveCeiling newthinker { c }
      c sec sec.specialdata ! sec c cl.sector ! -1 c cl.direction ! FRACUNIT c cl.speed !
      type cl-crushAndRaise >= if 1 c cl.crush ! sec sec.ceilingheight @ c cl.topheight ! then
      type cl-fastCrushAndRaise = if 2 FRACUNIT * c cl.speed ! then
      type cl-raiseToHighest = if sec HCS c cl.topheight ! 1 c cl.direction !
      else sec sec.floorheight @ type cl-lowerToFloor <> if 8 FRACUNIT * +w then c cl.bottomheight ! then
      sec sec.tag @ c cl.tag ! type c cl.type ! c AddActiveCeiling then
  repeat rtn ;
: EV_CeilingCrushStop { li -- r }
  0 30 0 do activeceilings i th @ ?dup if { c }
    c cl.tag @ li li.tag @ = c cl.direction @ 0<> and if
      c cl.direction @ c cl.olddirection ! 0 c t.func ! 0 c cl.direction ! drop 1 then then loop ;

\ ---- platforms (kind 4) ----
t-size fld pt.sector fld pt.speed fld pt.low fld pt.high fld pt.wait fld pt.count fld pt.status fld pt.oldstatus fld pt.crush fld pt.tag fld pt.type constant pt-size
0 constant pt-perpetualRaise 1 constant pt-downWaitUpStay 2 constant pt-raiseAndChange
3 constant pt-raiseToNearestAndChange 4 constant pt-blazeDWUS
0 constant pt-up 1 constant pt-down 2 constant pt-waiting 3 constant pt-stasis
: AddActivePlat { p -- }
  30 0 do activeplats i th @ 0= if p activeplats i th ! unloop exit then loop s" P_AddActivePlat: no more plats!" fatal ;
: RemoveActivePlat { p -- }
  30 0 do activeplats i th @ p = if
    0 p pt.sector @ sec.specialdata ! p RemoveThinker 0 activeplats i th ! unloop exit then loop
  s" P_RemoveActivePlat: can't find plat!" fatal ;
: T_PlatRaise { p -- }
  p pt.sector @ p pt.type @ { sec ty }
  p pt.status @ case
    pt-up of
      sec p pt.speed @ p pt.high @ p pt.crush @ 0 1 MovePlane { res }
      ty pt-raiseAndChange = ty pt-raiseToNearestAndChange = or leveltick? and if sec sfx_stnmov sec-sound then
      res crushed = p pt.crush @ 0= and if
        p pt.wait @ p pt.count ! pt-down p pt.status ! sec sfx_pstart sec-sound
      else res pastdest = if
        p pt.wait @ p pt.count ! pt-waiting p pt.status ! sec sfx_pstop sec-sound
        ty pt-perpetualRaise = ty pt-raiseToNearestAndChange = V12? and or 0= if p RemoveActivePlat then then then endof
    pt-down of
      sec p pt.speed @ p pt.low @ 0 0 -1 MovePlane pastdest = if
        p pt.wait @ p pt.count ! pt-waiting p pt.status ! sec sfx_pstop sec-sound then endof
    pt-waiting of
      p pt.count 1-! p pt.count @ 0= if
        sec sec.floorheight @ p pt.low @ = if pt-up else pt-down then p pt.status !
        sec sfx_pstart sec-sound then endof
  endcase ;
: EV_DoPlat { li type amount -- r }
  -1 0 { sn rtn }
  type pt-perpetualRaise = if
    30 0 do activeplats i th @ ?dup if { p }
      p pt.tag @ li li.tag @ = p pt.status @ pt-stasis = and if
        p pt.oldstatus @ p pt.status ! ['] T_PlatRaise p t.func ! then then loop then
  begin li sn FindSectorFromLineTag dup to sn 0>= while
    sn sector> { sec }
    sec sec.specialdata @ 0= if
      1 to rtn
      pt-size 4 ['] T_PlatRaise newthinker { p }
      type p pt.type ! sec p pt.sector ! p sec sec.specialdata ! li li.tag @ p pt.tag !
      sec sec.floorheight @ { fh }
      type case
        pt-raiseToNearestAndChange of FRACUNIT 2/ p pt.speed !
          li li.side0 @ sd.sector @ sec.floorpic @ sec sec.floorpic !
          sec fh NHF p pt.high ! 0 sec sec.special ! sec sfx_stnmov sec-sound endof
        pt-raiseAndChange of FRACUNIT 2/ p pt.speed !
          li li.side0 @ sd.sector @ sec.floorpic @ sec sec.floorpic !
          fh amount FRACUNIT * +w p pt.high ! sec sfx_stnmov sec-sound endof
        pt-perpetualRaise of FRACUNIT p pt.speed !
          sec LFS fh min p pt.low ! sec HFS fh max p pt.high ! 105 p pt.wait !
          P_Random 1 and p pt.status ! sec sfx_pstart sec-sound endof
        \ downWaitUpStay, blazeDWUS
        dup pt-blazeDWUS = if 8 else 4 then FRACUNIT * p pt.speed !
        sec LFS fh min p pt.low ! fh p pt.high ! 105 p pt.wait ! pt-down p pt.status ! sec sfx_pstart sec-sound
      endcase p AddActivePlat then
  repeat rtn ;
: EV_StopPlat { li -- }
  30 0 do activeplats i th @ ?dup if { p }
    p pt.status @ pt-stasis <> p pt.tag @ li li.tag @ = and if
      p pt.status @ p pt.oldstatus ! pt-stasis p pt.status ! 0 p t.func ! then then loop ;

\ a door use on a sector whose mover is not a door touches the field at the DOS offset of "direction"
: (door-dir-field) { t -- addr }
  t t.kind @ case 2 of t fm.newspecial endof 3 of t cl.speed endof 4 of t pt.wait endof t vd.direction swap endcase ;
' (door-dir-field) is door-dir-field

\ ---- lights (kinds 5..8) ----
t-size fld lf.sector fld lf.count fld lf.maxlight fld lf.minlight fld lf.maxtime fld lf.mintime constant lf-size
t-size fld sb.sector fld sb.count fld sb.minlight fld sb.maxlight fld sb.darktime fld sb.brighttime constant sb-size
t-size fld gl.sector fld gl.minlight fld gl.maxlight fld gl.direction constant gl-size
t-size fld ff.sector fld ff.count fld ff.maxlight fld ff.minlight constant ff-size
: T_FireFlicker { f -- }
  f ff.count 1-! f ff.count @ if exit then
  P_Random 3 and 16 * { am } f ff.sector @ sec.lightlevel { ll }
  ll @ am - f ff.minlight @ < if f ff.minlight @ else f ff.maxlight @ am - then ll !
  4 f ff.count ! ;
: SpawnFireFlicker { sec -- }
  0 sec sec.special ! ff-size 8 ['] T_FireFlicker newthinker { f }
  sec f ff.sector ! sec sec.lightlevel @ f ff.maxlight ! sec dup sec.lightlevel @ MinLight 16 + f ff.minlight ! 4 f ff.count ! ;
: T_LightFlash { f -- }
  f lf.count 1-! f lf.count @ if exit then
  f lf.sector @ sec.lightlevel { ll }
  ll @ f lf.maxlight @ = if f lf.minlight @ ll ! P_Random f lf.mintime @ and 1+ f lf.count !
  else f lf.maxlight @ ll ! P_Random f lf.maxtime @ and 1+ f lf.count ! then ;
: SpawnLightFlash { sec -- }
  0 sec sec.special ! lf-size 5 ['] T_LightFlash newthinker { f }
  sec f lf.sector ! sec sec.lightlevel @ f lf.maxlight ! sec dup sec.lightlevel @ MinLight f lf.minlight !
  64 f lf.maxtime ! 7 f lf.mintime ! P_Random 64 and 1+ f lf.count ! ;
: T_StrobeFlash { f -- }
  f sb.count 1-! f sb.count @ if exit then
  f sb.sector @ sec.lightlevel { ll }
  ll @ f sb.minlight @ = if f sb.maxlight @ ll ! f sb.brighttime @ else f sb.minlight @ ll ! f sb.darktime @ then f sb.count ! ;
: SpawnStrobeFlash { sec dark sync -- }
  sb-size 6 ['] T_StrobeFlash newthinker { f }
  sec f sb.sector ! dark f sb.darktime ! 5 f sb.brighttime ! sec sec.lightlevel @ f sb.maxlight !
  sec dup sec.lightlevel @ MinLight dup f sb.maxlight @ = if drop 0 then f sb.minlight !
  0 sec sec.special ! sync if 1 else P_Random 7 and 1+ then f sb.count ! ;
: T_Glow { g -- }
  g gl.sector @ sec.lightlevel { ll }
  g gl.direction @ -1 = if
    -8 ll +! ll @ g gl.minlight @ <= if 8 ll +! 1 g gl.direction ! then
  else 8 ll +! ll @ g gl.maxlight @ >= if -8 ll +! -1 g gl.direction ! then then ;
: SpawnGlowingLight { sec -- }
  gl-size 7 ['] T_Glow newthinker { g }
  sec g gl.sector ! sec dup sec.lightlevel @ MinLight g gl.minlight ! sec sec.lightlevel @ g gl.maxlight !
  -1 g gl.direction ! 0 sec sec.special ! ;
: EV_StartLightStrobing { li -- }
  -1 begin li swap FindSectorFromLineTag dup 0>= while
    dup sector> dup sec.specialdata @ 0= if 35 0 SpawnStrobeFlash else drop then repeat drop ;
: (maxlight) sec.lightlevel @ max ;
: EV_LightTurnOn { li bright -- }
  numsectors 0 do i sector> { sec } sec sec.tag @ li li.tag @ = if
    bright 0= if 0 sec ['] (maxlight) each-neighbour to bright then
    bright sec sec.lightlevel ! then loop ;
: EV_TurnTagLightsOff { li -- }
  numsectors 0 do i sector> { sec } sec sec.tag @ li li.tag @ = if
    sec sec sec.lightlevel @ MinLight sec sec.lightlevel ! then loop ;

\ ---- switches ----
256 cell-array switchlist 0 value numswitches
0 fld bt.line fld bt.where fld bt.texture fld bt.timer fld bt.soundorg constant bt-size
16 constant MAXBUTTONS
create buttonlist bt-size MAXBUTTONS * allot
create zero-origin 0 , 0 ,   \ the button-return sound comes from map (0,0)
: InitSwitchList
  gamemode commercial = if 3 else gamemode shareware = if 1 else 2 then then { ep }
  0 numswitchdefs 0 do switchdefs i 24 * + { sd }
    sd 16 + @ dup 0> swap ep <= and if
      sd name8str TextureNumForName over switchlist swap th ! 1+
      sd 8 + name8str TextureNumForName over switchlist swap th ! 1+ then loop to numswitches ;
: StartButton { li where tex -- }
  MAXBUTTONS 0 do buttonlist i bt-size * + { b } b bt.timer @ 0<> b bt.line @ li = and if unloop exit then loop
  MAXBUTTONS 0 do buttonlist i bt-size * + { b } b bt.timer @ 0= if
    li b bt.line ! where b bt.where ! tex b bt.texture ! 35 b bt.timer ! li li.frontsector @ sec.soundorg b bt.soundorg !
    unloop exit then loop s" P_StartButton: no button slots left!" fatal ;
: sd-tex ( sd where -- addr ) cells swap sd.toptexture + ; \ 0 top 1 bottom 2 mid
create texorder 0 , 2 , 1 ,
: ChangeSwitchTexture { li again -- }
  again 0= if 0 li li.special ! then
  li li.side0 @ { sd }
  li li.special @ 11 = if sfx_swtchx else sfx_swtchn then { snd }
  numswitches 0 ?do 3 0 do
    texorder i th @ { wh } sd wh sd-tex { a }
    switchlist j th @ a @ = if
      buttonlist bt.soundorg @ snd S_StartSound
      switchlist j 1 xor th @ a !
      again if li wh switchlist j th @ StartButton then unloop unloop exit then loop loop ;

\ ---- animated textures / flats, scrollers, buttons ----
0 fld an.istex fld an.picnum fld an.basepic fld an.numpics fld an.speed constant an-size
create anims an-size 32 * allot 0 value numanims
: InitPicAnims
  0 to numanims
  numanimdefs 0 do animdefs i 32 * + { d }
    d 16 + name8str d @ if CheckTextureNumForName else CheckNumForName then -1 <> if
      anims numanims an-size * + { a }
      d @ dup a an.istex ! if
        d 8 + name8str TextureNumForName a an.picnum ! d 16 + name8str TextureNumForName a an.basepic !
      else d 8 + name8str FlatNumForName a an.picnum ! d 16 + name8str FlatNumForName a an.basepic ! then
      a an.picnum @ a an.basepic @ - 1+ dup a an.numpics ! 2 < if s" P_InitPicAnims: bad cycle" fatal then
      d 24 + @ a an.speed ! 1 +to numanims then loop ;
64 cell-array linespeciallist 0 value numlinespecials
0 value levelTimer 0 value levelTimeCount 0 value timer-arg 0 value avg-arg
: UpdateSpecials
  levelTimer if levelTimeCount 1- to levelTimeCount levelTimeCount 0= if G_ExitLevel then then
  numanims 0 ?do anims i an-size * + { a }
    a an.istex @ if texturetranslation else flattranslation then { tr }
    a an.basepic @ a an.numpics @ leveltime a an.speed @ / { bp np phase }
    np 0 do bp phase bp + i + np mod + tr bp i + th ! loop loop
  numlinespecials 0 ?do linespeciallist i th @ { li }
    li li.special @ 48 = if FRACUNIT li li.side0 @ sd.textureoffset +w! then loop
  MAXBUTTONS 0 do buttonlist i bt-size * + { b }
    b bt.timer @ if b bt.timer 1-! b bt.timer @ 0= if
      b bt.texture @ b bt.line @ li.side0 @ b bt.where @ sd-tex !
      zero-origin sfx_swtchn S_StartSound
      b bt-size erase then then loop ;

\ ---- teleport ----
: EV_Teleport { li side th -- r }
  th mo.flags @ MF_MISSILE and side 1 = or if 0 exit then
  numsectors 0 do i sector> { sec } sec sec.tag @ li li.tag @ = if
    thinkercap t.next @ begin dup thinkercap <> while
      dup mobj? if dup mo.type @ MT_TELEPORTMAN = if dup mo.subsector @ ss.sector @ sec = if { m }
        th mo.x @ th mo.y @ th mo.z @ { ox oy oz }
        th m mo.x @ m mo.y @ TeleportMove 0= if 0 unloop exit then
        gameversion exe_final <> if th mo.floorz @ th mo.z ! then
        th mo.player @ ?dup if th mo.z @ over pl.viewheight @ +w swap pl.viewz ! then
        ox oy oz MT_TFOG SpawnMobj sfx_telept S_StartMo
        m mo.x @ 20 m mo.angle @ finecos * +w m mo.y @ 20 m mo.angle @ finesin * +w th mo.z @ MT_TFOG SpawnMobj sfx_telept S_StartMo
        th mo.player @ if 18 th mo.reactiontime ! then
        m mo.angle @ th mo.angle !
        0 th mo.momx ! 0 th mo.momy ! 0 th mo.momz !
        1 unloop exit then then then
    t.next @ repeat drop then loop 0 ;

\ ---- dispatch ----
: cross-action { li side th sp -- clear? } \ W1 specials return true
  sp case
    2 of li dr-open EV_DoDoor drop true endof
    3 of li dr-close EV_DoDoor drop true endof
    4 of li dr-normal EV_DoDoor drop true endof
    5 of li fl-raiseFloor EV_DoFloor drop true endof
    6 of li cl-fastCrushAndRaise EV_DoCeiling drop true endof
    8 of li 0 EV_BuildStairs drop true endof
    10 of li pt-downWaitUpStay 0 EV_DoPlat drop true endof
    12 of li 0 EV_LightTurnOn true endof
    13 of li 255 EV_LightTurnOn true endof
    16 of li dr-close30 EV_DoDoor drop true endof
    17 of li EV_StartLightStrobing true endof
    19 of li fl-lowerFloor EV_DoFloor drop true endof
    22 of li pt-raiseToNearestAndChange 0 EV_DoPlat drop true endof
    25 of li cl-crushAndRaise EV_DoCeiling drop true endof
    30 of li fl-raiseToTexture EV_DoFloor drop true endof
    35 of li 35 EV_LightTurnOn true endof
    36 of li fl-turboLower EV_DoFloor drop true endof
    37 of li fl-lowerAndChange EV_DoFloor drop true endof
    38 of li fl-lowerFloorToLowest EV_DoFloor drop true endof
    39 of li side th EV_Teleport drop true endof
    40 of li cl-raiseToHighest EV_DoCeiling drop li fl-lowerFloorToLowest EV_DoFloor drop true endof
    44 of li cl-lowerAndCrush EV_DoCeiling drop true endof
    52 of G_ExitLevel false endof
    53 of li pt-perpetualRaise 0 EV_DoPlat drop true endof
    54 of li EV_StopPlat true endof
    56 of li fl-raiseFloorCrush EV_DoFloor drop true endof
    57 of li EV_CeilingCrushStop drop true endof
    58 of li fl-raiseFloor24 EV_DoFloor drop true endof
    59 of li fl-raiseFloor24AndChange EV_DoFloor drop true endof
    100 of li 1 EV_BuildStairs drop true endof
    104 of li EV_TurnTagLightsOff true endof
    108 of li dr-blazeRaise EV_DoDoor drop true endof
    109 of li dr-blazeOpen EV_DoDoor drop true endof
    110 of li dr-blazeClose EV_DoDoor drop true endof
    119 of li fl-raiseFloorToNearest EV_DoFloor drop true endof
    121 of li pt-blazeDWUS 0 EV_DoPlat drop true endof
    124 of G_SecretExitLevel false endof
    125 of th mo.player @ 0= if li side th EV_Teleport drop true else false then endof
    130 of li fl-raiseFloorTurbo EV_DoFloor drop true endof
    141 of li cl-silentCrushAndRaise EV_DoCeiling drop true endof
    72 of li cl-lowerAndCrush EV_DoCeiling drop false endof
    73 of li cl-crushAndRaise EV_DoCeiling drop false endof
    74 of li EV_CeilingCrushStop drop false endof
    75 of li dr-close EV_DoDoor drop false endof
    76 of li dr-close30 EV_DoDoor drop false endof
    77 of li cl-fastCrushAndRaise EV_DoCeiling drop false endof
    79 of li 35 EV_LightTurnOn false endof
    80 of li 0 EV_LightTurnOn false endof
    81 of li 255 EV_LightTurnOn false endof
    82 of li fl-lowerFloorToLowest EV_DoFloor drop false endof
    83 of li fl-lowerFloor EV_DoFloor drop false endof
    84 of li fl-lowerAndChange EV_DoFloor drop false endof
    86 of li dr-open EV_DoDoor drop false endof
    87 of li pt-perpetualRaise 0 EV_DoPlat drop false endof
    88 of li pt-downWaitUpStay 0 EV_DoPlat drop false endof
    89 of li EV_StopPlat false endof
    90 of li dr-normal EV_DoDoor drop false endof
    91 of li fl-raiseFloor EV_DoFloor drop false endof
    92 of li fl-raiseFloor24 EV_DoFloor drop false endof
    93 of li fl-raiseFloor24AndChange EV_DoFloor drop false endof
    94 of li fl-raiseFloorCrush EV_DoFloor drop false endof
    95 of li pt-raiseToNearestAndChange 0 EV_DoPlat drop false endof
    96 of li fl-raiseToTexture EV_DoFloor drop false endof
    97 of li side th EV_Teleport drop false endof
    98 of li fl-turboLower EV_DoFloor drop false endof
    105 of li dr-blazeRaise EV_DoDoor drop false endof
    106 of li dr-blazeOpen EV_DoDoor drop false endof
    107 of li dr-blazeClose EV_DoDoor drop false endof
    120 of li pt-blazeDWUS 0 EV_DoPlat drop false endof
    126 of th mo.player @ 0= if li side th EV_Teleport drop then false endof
    128 of li fl-raiseFloorToNearest EV_DoFloor drop false endof
    129 of li fl-raiseFloorTurbo EV_DoFloor drop false endof
    false swap
  endcase ;
: (CrossSpecialLine) { li side th -- }
  li li.special @ { sp }
  V12? if sp 98 > sp 104 <> and if exit then
  else th mo.player @ 0= if th mo.type @ { ty }
    ty MT_ROCKET = ty MT_PLASMA = or ty MT_BFG = or ty MT_TROOPSHOT = or ty MT_HEADSHOT = or ty MT_BRUISERSHOT = or if exit then then then
  th mo.player @ 0= if
    sp 39 = sp 97 = or sp 125 = or sp 126 = or sp 4 = or sp 10 = or sp 88 = or 0= if exit then then
  li side th sp cross-action if 0 li li.special ! then ;
' (CrossSpecialLine) is CrossSpecialLine

: use-action { li th sp -- r again } \ again: 0 = S1, 1 = SR
  sp case
    7 of li 0 EV_BuildStairs 0 endof
    9 of li EV_DoDonut 0 endof
    14 of li pt-raiseAndChange 32 EV_DoPlat 0 endof
    15 of li pt-raiseAndChange 24 EV_DoPlat 0 endof
    18 of li fl-raiseFloorToNearest EV_DoFloor 0 endof
    20 of li pt-raiseToNearestAndChange 0 EV_DoPlat 0 endof
    21 of li pt-downWaitUpStay 0 EV_DoPlat 0 endof
    23 of li fl-lowerFloorToLowest EV_DoFloor 0 endof
    29 of li dr-normal EV_DoDoor 0 endof
    41 of li cl-lowerToFloor EV_DoCeiling 0 endof
    49 of li cl-crushAndRaise EV_DoCeiling 0 endof
    50 of li dr-close EV_DoDoor 0 endof
    55 of li fl-raiseFloorCrush EV_DoFloor 0 endof
    71 of li fl-turboLower EV_DoFloor 0 endof
    101 of li fl-raiseFloor EV_DoFloor 0 endof
    102 of li fl-lowerFloor EV_DoFloor 0 endof
    103 of li dr-open EV_DoDoor 0 endof
    111 of li dr-blazeRaise EV_DoDoor 0 endof
    112 of li dr-blazeOpen EV_DoDoor 0 endof
    113 of li dr-blazeClose EV_DoDoor 0 endof
    122 of li pt-blazeDWUS 0 EV_DoPlat 0 endof
    127 of li 1 EV_BuildStairs 0 endof
    131 of li fl-raiseFloorTurbo EV_DoFloor 0 endof
    133 of li dr-blazeOpen th EV_DoLockedDoor 0 endof
    135 of li dr-blazeOpen th EV_DoLockedDoor 0 endof
    137 of li dr-blazeOpen th EV_DoLockedDoor 0 endof
    140 of li fl-raiseFloor512 EV_DoFloor 0 endof
    42 of li dr-close EV_DoDoor 1 endof
    43 of li cl-lowerToFloor EV_DoCeiling 1 endof
    45 of li fl-lowerFloor EV_DoFloor 1 endof
    60 of li fl-lowerFloorToLowest EV_DoFloor 1 endof
    61 of li dr-open EV_DoDoor 1 endof
    62 of li pt-downWaitUpStay 1 EV_DoPlat 1 endof
    63 of li dr-normal EV_DoDoor 1 endof
    64 of li fl-raiseFloor EV_DoFloor 1 endof
    65 of li fl-raiseFloorCrush EV_DoFloor 1 endof
    66 of li pt-raiseAndChange 24 EV_DoPlat 1 endof
    67 of li pt-raiseAndChange 32 EV_DoPlat 1 endof
    68 of li pt-raiseToNearestAndChange 0 EV_DoPlat 1 endof
    69 of li fl-raiseFloorToNearest EV_DoFloor 1 endof
    70 of li fl-turboLower EV_DoFloor 1 endof
    114 of li dr-blazeRaise EV_DoDoor 1 endof
    115 of li dr-blazeOpen EV_DoDoor 1 endof
    116 of li dr-blazeClose EV_DoDoor 1 endof
    123 of li pt-blazeDWUS 0 EV_DoPlat 1 endof
    132 of li fl-raiseFloorTurbo EV_DoFloor 1 endof
    99 of li dr-blazeOpen th EV_DoLockedDoor 1 endof
    134 of li dr-blazeOpen th EV_DoLockedDoor 1 endof
    136 of li dr-blazeOpen th EV_DoLockedDoor 1 endof
    138 of li 255 EV_LightTurnOn 1 1 endof
    139 of li 35 EV_LightTurnOn 1 1 endof
    0 0 rot
  endcase ;
: (UseSpecialLine) { th li side -- f }
  li li.special @ { sp }
  side sp 124 <> and if false exit then
  th mo.player @ 0= if
    li li.flags @ ML_SECRET and if false exit then
    sp 1 = sp 32 = or sp 33 = or sp 34 = or 0= if false exit then then
  sp 1 = sp 26 >= sp 28 <= and or sp 31 >= sp 34 <= and or sp 117 = or sp 118 = or if li th EV_VerticalDoor true exit then
  sp 11 = if li 0 ChangeSwitchTexture G_ExitLevel true exit then
  sp 51 = if li 0 ChangeSwitchTexture G_SecretExitLevel true exit then
  li th sp use-action swap if li swap ChangeSwitchTexture else drop then true ;
' (UseSpecialLine) is UseSpecialLine
: (ShootSpecialLine) { th li -- }
  li li.special @ { sp }
  th mo.player @ 0= sp 46 <> and if exit then
  sp 24 = if li fl-raiseFloor EV_DoFloor drop li 0 ChangeSwitchTexture exit then
  sp 46 = if li dr-open EV_DoDoor drop li 1 ChangeSwitchTexture exit then
  sp 47 = if li pt-raiseToNearestAndChange 0 EV_DoPlat drop li 0 ChangeSwitchTexture then ;
' (ShootSpecialLine) is ShootSpecialLine

: (PlayerInSpecialSector) { pl -- }
  pl pl.mo @ { mo } mo mo.subsector @ ss.sector @ { sec }
  mo mo.z @ sec sec.floorheight @ <> if exit then
  pl pl.powers pw_ironfeet th @ { suit } leveltime $1f and 0= { tick }
  sec sec.special @ case
    5 of suit 0= tick and if mo 0 0 10 DamageMobj then endof
    7 of suit 0= tick and if mo 0 0 5 DamageMobj then endof
    9 of pl pl.secretcount 1+! 0 sec sec.special ! endof
    11 of CF_GODMODE pl pl.cheats off! tick if mo 0 0 20 DamageMobj then
      pl pl.health @ 10 <= if G_ExitLevel then endof
    dup 4 = over 16 = or 0= if ." P_PlayerInSpecialSector: unknown special " . cr 1 (bye) then
    suit if P_Random 5 < else true then if tick if mo 0 0 20 DamageMobj then then
  endcase ;
' (PlayerInSpecialSector) is PlayerInSpecialSector

: SpawnSpecials
  false to levelTimer
  deathmatch if
    avg-arg if true to levelTimer 20 60 * 35 * to levelTimeCount then
    timer-arg if true to levelTimer timer-arg 60 * 35 * to levelTimeCount then then
  numsectors 0 do i sector> { sec }
    sec sec.special @ case
      0 of endof
      1 of sec SpawnLightFlash endof
      2 of sec 15 0 SpawnStrobeFlash endof
      3 of sec 35 0 SpawnStrobeFlash endof
      4 of sec 15 0 SpawnStrobeFlash 4 sec sec.special ! endof
      8 of sec SpawnGlowingLight endof
      9 of 1 +to totalsecret endof
      10 of sec SpawnDoorCloseIn30 endof
      12 of sec 35 1 SpawnStrobeFlash endof
      13 of sec 15 1 SpawnStrobeFlash endof
      14 of sec SpawnDoorRaiseIn5Mins endof
      17 of V12? 0= if sec SpawnFireFlicker then endof
    endcase loop
  0 to numlinespecials
  numlines 0 do i line> { li } li li.special @ 48 = if
    numlinespecials 64 >= if s" Too many scrolling wall linedefs!" fatal then
    li linespeciallist numlinespecials th ! 1 +to numlinespecials then loop
  activeceilings 30 cells erase activeplats 30 cells erase buttonlist bt-size MAXBUTTONS * erase ;
