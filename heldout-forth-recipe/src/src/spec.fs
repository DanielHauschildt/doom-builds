\ spec.fs -- sector movers, lights, switches, teleports, line and sector specials

\ mover: thinker header, 12 value cells (laid out like the original structs), kind
THINKER-SIZE
fld mv0 fld mv1 fld mv2 fld mv3 fld mv4 fld mv5 fld mv6 fld mv7 fld mv8 fld mv9 fld mv10 fld mv11 fld mv.kind
constant MOVER-SIZE
0 constant K_CEILING 1 constant K_DOOR 2 constant K_FLOOR 3 constant K_PLAT
4 constant K_FLASH 5 constant K_STROBE 6 constant K_GLOW 7 constant K_FIRE
\ door: type sector topheight speed direction topwait topcountdown
: dr.type mv0 ; : dr.sector mv1 ; : dr.topheight mv2 ; : dr.speed mv3 ; : dr.direction mv4 ; : dr.topwait mv5 ; : dr.topcountdown mv6 ;
\ floor: type crush sector direction newspecial texture destheight speed
: fl.type mv0 ; : fl.crush mv1 ; : fl.sector mv2 ; : fl.direction mv3 ; : fl.newspecial mv4 ; : fl.texture mv5 ; : fl.dest mv6 ; : fl.speed mv7 ;
\ ceiling: type sector bottomheight topheight speed crush direction tag olddirection
: ce.type mv0 ; : ce.sector mv1 ; : ce.bottom mv2 ; : ce.top mv3 ; : ce.speed mv4 ; : ce.crush mv5 ; : ce.direction mv6 ; : ce.tag mv7 ; : ce.olddirection mv8 ;
\ plat: sector speed low high wait count status oldstatus crush tag type
: pl.sector mv0 ; : pl.speed mv1 ; : pl.low mv2 ; : pl.high mv3 ; : pl.wait mv4 ; : pl.count mv5 ; : pl.status mv6 ; : pl.oldstatus mv7 ; : pl.crush mv8 ; : pl.tag mv9 ; : pl.type mv10 ;
\ lights: sector count max min maxtime mintime (flash); sector count min max darktime brighttime (strobe); sector min max direction (glow); sector count max min (fire)
: li.sector mv0 ;

: new-mover ( kind xt -- mv ) MOVER-SIZE alloc0 tuck th.func ! tuck mv.kind ! dup P_AddThinker ;

: sec-sound ( sec sfx -- ) swap sec.soundorg @ swap S_StartSound ;

\ ---------- neighbors ----------
: sec-line ( sec i -- line ) cells swap sec.lines @ + @ ;
: getNextSector ( line sec -- sec2|0 )
  over l.flags @ ML_TWOSIDED and 0= if 2drop 0 exit then
  over l.frontsector @ = if l.backsector @ else l.frontsector @ then ;
: each-neighbor ( sec xt -- ) \ xt ( other -- )
  { sec xt } sec sec.linecount @ 0 ?do sec i sec-line sec getNextSector ?dup if xt execute then loop ;
variable nb-acc
: nbh0 ( sec -- ) sec.floorheight @ nb-acc @ min nb-acc ! ;
: nbh1 ( sec -- ) sec.floorheight @ nb-acc @ max nb-acc ! ;
: nbh2 ( sec -- ) sec.ceilingheight @ nb-acc @ min nb-acc ! ;
: nbh3 ( sec -- ) sec.ceilingheight @ nb-acc @ max nb-acc ! ;
: nbh4 ( sec -- ) sec.lightlevel @ nb-acc @ min nb-acc ! ;
: nbh5 ( sec -- ) sec.lightlevel @ nb-acc @ max nb-acc ! ;
: P_FindLowestFloorSurrounding ( sec -- h )
  dup sec.floorheight @ nb-acc ! ['] nbh0 each-neighbor nb-acc @ ;
: P_FindHighestFloorSurrounding ( sec -- h )
  -500 units nb-acc ! ['] nbh1 each-neighbor nb-acc @ ;
: P_FindLowestCeilingSurrounding ( sec -- h )
  MAXINT nb-acc ! ['] nbh2 each-neighbor nb-acc @ ;
: P_FindHighestCeilingSurrounding ( sec -- h )
  0 nb-acc ! ['] nbh3 each-neighbor nb-acc @ ;
: P_FindMinSurroundingLight ( sec max -- l )
  nb-acc ! ['] nbh4 each-neighbor nb-acc @ ;
create heightlist 32 cells allot
: P_FindNextHighestFloor ( sec currentheight -- h )
  { sec cur }
  0 cur { h cmp }
  sec sec.linecount @ 0 ?do
    sec i sec-line sec getNextSector ?dup if
      sec.floorheight @ dup cmp > if
        h cells heightlist + ! h 1+ to h
        h 22 = if h 1- cells heightlist + @ to cmp then
        h 23 = if s" Sector with more than 22 adjoining sectors" fatal then
      else drop then
    then
  loop
  h 0= if cur exit then
  heightlist @ h 1 ?do i cells heightlist + @ min loop ;
: P_FindSectorFromLineTag ( line start -- secnum|-1 )
  swap l.tag @ swap
  1+ begin dup numsectors @ < while over over sector# sec.tag @ = if nip exit then 1+ repeat 2drop -1 ;

\ ---------- moving planes ----------
0 constant RES_OK 1 constant RES_CRUSHED 2 constant RES_PASTDEST
: T_MovePlane ( sector speed dest crush floorOrCeiling direction -- res )
  { sector speed dest crush foc direction }
  foc 0= if sector sec.floorheight else sector sec.ceilingheight then { hp }
  hp @ { lastpos }
  direction -1 = if
    hp @ speed - w32 dest < if
      dest hp ! sector crush P_ChangeSector if lastpos hp ! sector crush P_ChangeSector drop then
      RES_PASTDEST exit then
    hp @ speed - w32 hp !
    sector crush P_ChangeSector if
      foc 1 = crush 1 = and if RES_CRUSHED exit then
      lastpos hp ! sector crush P_ChangeSector drop RES_CRUSHED exit then
    RES_OK exit then
  direction 1 = if
    hp @ speed + w32 dest > if
      dest hp ! sector crush P_ChangeSector if lastpos hp ! sector crush P_ChangeSector drop then
      RES_PASTDEST exit then
    hp @ speed + w32 hp !
    sector crush P_ChangeSector if
      foc 1 = if RES_OK exit then
      crush 1 = if RES_CRUSHED exit then
      lastpos hp ! sector crush P_ChangeSector drop RES_CRUSHED exit then
  then RES_OK ;

\ ---------- doors ----------
2 units constant VDOORSPEED
150 constant VDOORWAIT
: end-mover ( mv sec -- ) 0 swap sec.specialdata ! P_RemoveThinker ;
: T_VerticalDoor ( door -- )
  { door }
  door dr.sector @ { sec }
  door dr.direction @ case
    0 of door dr.topcountdown @ 1- dup door dr.topcountdown ! 0= if
        door dr.type @ case
          5 of -1 door dr.direction ! sec sfx_bdcls sec-sound endof
          0 of -1 door dr.direction ! sec sfx_dorcls sec-sound endof
          1 of 1 door dr.direction ! sec sfx_doropn sec-sound endof
        endcase then endof
    2 of door dr.topcountdown @ 1- dup door dr.topcountdown ! 0= if
        door dr.type @ 4 = if 1 door dr.direction ! 0 door dr.type ! sec sfx_doropn sec-sound then then endof
    -1 of sec door dr.speed @ sec sec.floorheight @ 0 1 -1 T_MovePlane { res }
        res RES_PASTDEST = if
          door dr.type @ case
            5 of door sec end-mover sec sfx_bdcls sec-sound endof
            7 of door sec end-mover sec sfx_bdcls sec-sound endof
            0 of door sec end-mover endof
            2 of door sec end-mover endof
            1 of 0 door dr.direction ! 1050 door dr.topcountdown ! endof
          endcase
        else res RES_CRUSHED = if
          door dr.type @ dup 7 = swap 2 = or 0= if 1 door dr.direction ! sec sfx_doropn sec-sound then
        then then endof
    1 of sec door dr.speed @ door dr.topheight @ 0 1 1 T_MovePlane RES_PASTDEST = if
          door dr.type @ case
            5 of 0 door dr.direction ! door dr.topwait @ door dr.topcountdown ! endof
            0 of 0 door dr.direction ! door dr.topwait @ door dr.topcountdown ! endof
            1 of door sec end-mover endof
            6 of door sec end-mover endof
            3 of door sec end-mover endof
          endcase then endof
  endcase ;

: new-door ( sec -- door ) K_DOOR ['] T_VerticalDoor new-mover tuck swap sec.specialdata ! ;
: (EV_DoDoor) ( line type -- f )
  { line type }
  -1 0 { secnum rtn }
  begin line secnum P_FindSectorFromLineTag dup to secnum 0>= while
    secnum sector# { sec }
    sec sec.specialdata @ 0= if
      1 to rtn
      sec new-door { door }
      sec door dr.sector ! type door dr.type ! VDOORWAIT door dr.topwait ! VDOORSPEED door dr.speed !
      type case
        7 of sec P_FindLowestCeilingSurrounding 4 units - w32 door dr.topheight ! -1 door dr.direction !
             VDOORSPEED 4 * door dr.speed ! sec sfx_bdcls sec-sound endof
        2 of sec P_FindLowestCeilingSurrounding 4 units - w32 door dr.topheight ! -1 door dr.direction !
             sec sfx_dorcls sec-sound endof
        1 of sec sec.ceilingheight @ door dr.topheight ! -1 door dr.direction ! sec sfx_dorcls sec-sound endof
        dup 5 = over 6 = or ?of 1 door dr.direction ! sec P_FindLowestCeilingSurrounding 4 units - w32 door dr.topheight !
             VDOORSPEED 4 * door dr.speed !
             door dr.topheight @ sec sec.ceilingheight @ <> if sec sfx_bdopn sec-sound then endof
        dup 0= over 3 = or ?of 1 door dr.direction ! sec P_FindLowestCeilingSurrounding 4 units - w32 door dr.topheight !
             door dr.topheight @ sec sec.ceilingheight @ <> if sec sfx_doropn sec-sound then endof
      endcase
    then
  repeat rtn ;
' (EV_DoDoor) is EV_DoDoor

: has-key? ( p a b -- f ) rot >r r@ p.card @ swap r> p.card @ or 0<> ;
: key-fail ( p txt -- ) set-message 0 sfx_oof S_StartSound ;
: EV_DoLockedDoor ( line type thing -- f )
  { line type thing }
  thing m.player @ { p }
  p 0= if false exit then
  line l.special @ case
    dup 99 = over 133 = or ?of p 0 3 has-key? 0= if p T:need-blue-key-for-switch key-fail false exit then endof
    dup 134 = over 135 = or ?of p 2 5 has-key? 0= if p T:need-red-key-for-switch key-fail false exit then endof
    dup 136 = over 137 = or ?of p 1 4 has-key? 0= if p T:need-yellow-key-for-switch key-fail false exit then endof
  endcase
  line type EV_DoDoor ;

: EV_VerticalDoor ( line thing -- )
  { line thing }
  thing m.player @ { player }
  line l.special @ case
    dup 26 = over 32 = or ?of player 0= if exit then player 0 3 has-key? 0= if player T:need-blue-key-for-door key-fail exit then endof
    dup 27 = over 34 = or ?of player 0= if exit then player 1 4 has-key? 0= if player T:need-yellow-key-for-door key-fail exit then endof
    dup 28 = over 33 = or ?of player 0= if exit then player 2 5 has-key? 0= if player T:need-red-key-for-door key-fail exit then endof
  endcase
  line l.side1 @ -1 = if s" EV_VerticalDoor: DR special type on 1-sided linedef" fatal then
  line l.side1 @ side# si.sector @ { sec }
  sec sec.specialdata @ ?dup if { door }
    line l.special @ dup 1 = over 26 = or over 27 = or over 28 = or swap 117 = or if
      door dr.direction @ -1 = if 1 door dr.direction !
      else player if -1 door dr.direction ! else door dr.direction @ -1 = if 1 door dr.direction ! then then then
      exit then
  then
  line l.special @ dup 117 = swap 118 = or if sec sfx_bdopn else sec sfx_doropn then sec-sound
  sec new-door { door }
  sec door dr.sector ! 1 door dr.direction ! VDOORSPEED door dr.speed ! VDOORWAIT door dr.topwait !
  line l.special @ case
    dup 1 = over 26 = or over 27 = or over 28 = or ?of 0 door dr.type ! endof
    dup 31 = over 32 = or over 33 = or over 34 = or ?of 3 door dr.type ! 0 line l.special ! endof
    117 of 5 door dr.type ! VDOORSPEED 4 * door dr.speed ! endof
    118 of 6 door dr.type ! 0 line l.special ! VDOORSPEED 4 * door dr.speed ! endof
  endcase
  sec P_FindLowestCeilingSurrounding 4 units - w32 door dr.topheight ! ;

: P_SpawnDoorCloseIn30 ( sec -- )
  dup new-door { door }
  dup door dr.sector ! 0 door dr.direction ! 0 door dr.type ! VDOORSPEED door dr.speed ! 1050 door dr.topcountdown !
  0 swap sec.special ! ;
: P_SpawnDoorRaiseIn5Mins ( sec -- )
  dup new-door { door }
  dup door dr.sector ! 2 door dr.direction ! 4 door dr.type ! VDOORSPEED door dr.speed !
  dup P_FindLowestCeilingSurrounding 4 units - w32 door dr.topheight !
  VDOORWAIT door dr.topwait ! 10500 door dr.topcountdown !
  0 swap sec.special ! ;

\ ---------- floors ----------
FRACUNIT constant FLOORSPEED
: T_MoveFloor ( floor -- )
  { floor }
  floor fl.sector @ { sec }
  sec floor fl.speed @ floor fl.dest @ floor fl.crush @ 0 floor fl.direction @ T_MovePlane { res }
  leveltime @ 7 and 0= if sec sfx_stnmov sec-sound then
  res RES_PASTDEST = if
    0 sec sec.specialdata !
    floor fl.direction @ 1 = floor fl.type @ 11 = and
    floor fl.direction @ -1 = floor fl.type @ 6 = and or if
      floor fl.newspecial @ sec sec.special ! floor fl.texture @ sec sec.floorpic ! then
    floor P_RemoveThinker
    sec sfx_pstop sec-sound
  then ;
: new-floor ( sec -- floor ) K_FLOOR ['] T_MoveFloor new-mover tuck swap sec.specialdata ! ;

variable textureheight-xt   \ (texnum -- height fixed)
: tex-height ( n -- h ) texture# tx.height @ 16 lshift w32 ;
: lines-total ( -- n ) linebuffer-count @ ;
: (EV_DoFloor) ( line type -- f )
  { line type }
  -1 0 { secnum rtn }
  begin line secnum P_FindSectorFromLineTag dup to secnum 0>= while
    secnum sector# { sec }
    sec sec.specialdata @ 0= if
      1 to rtn
      sec new-floor { floor }
      type floor fl.type ! 0 floor fl.crush ! sec floor fl.sector !
      type case
        0 of -1 floor fl.direction ! FLOORSPEED floor fl.speed ! sec P_FindHighestFloorSurrounding floor fl.dest ! endof
        1 of -1 floor fl.direction ! FLOORSPEED floor fl.speed ! sec P_FindLowestFloorSurrounding floor fl.dest ! endof
        2 of -1 floor fl.direction ! FLOORSPEED 4 * floor fl.speed ! sec P_FindHighestFloorSurrounding floor fl.dest !
             floor fl.dest @ sec sec.floorheight @ <> if floor fl.dest @ 8 units + w32 floor fl.dest ! then endof
        dup 9 = over 3 = or ?of type 9 = if 1 floor fl.crush ! then
             1 floor fl.direction ! FLOORSPEED floor fl.speed ! sec P_FindLowestCeilingSurrounding
             sec sec.ceilingheight @ min type 9 = if 8 units - w32 then floor fl.dest ! endof
        10 of 1 floor fl.direction ! FLOORSPEED 4 * floor fl.speed ! sec sec sec.floorheight @ P_FindNextHighestFloor floor fl.dest ! endof
        4 of 1 floor fl.direction ! FLOORSPEED floor fl.speed ! sec sec sec.floorheight @ P_FindNextHighestFloor floor fl.dest ! endof
        7 of 1 floor fl.direction ! FLOORSPEED floor fl.speed ! sec sec.floorheight @ 24 units + w32 floor fl.dest ! endof
        12 of 1 floor fl.direction ! FLOORSPEED floor fl.speed ! sec sec.floorheight @ 512 units + w32 floor fl.dest ! endof
        8 of 1 floor fl.direction ! FLOORSPEED floor fl.speed ! sec sec.floorheight @ 24 units + w32 floor fl.dest !
             line l.frontsector @ sec.floorpic @ sec sec.floorpic ! line l.frontsector @ sec.special @ sec sec.special ! endof
        5 of 1 floor fl.direction ! FLOORSPEED floor fl.speed !
             MAXINT { minsize }
             sec sec.linecount @ 0 ?do
               sec i sec-line { ln }
               ln l.flags @ ML_TWOSIDED and if
                 ln l.side0 @ side# si.bottomtexture @ tex-height minsize min to minsize
                 ln l.side1 @ side# si.bottomtexture @ tex-height minsize min to minsize
               then
             loop
             sec sec.floorheight @ minsize + w32 floor fl.dest ! endof
        6 of -1 floor fl.direction ! FLOORSPEED floor fl.speed ! sec P_FindLowestFloorSurrounding floor fl.dest !
             sec sec.floorpic @ floor fl.texture !
             sec sec.linecount @ { cnt }
             0 { i }
             begin i cnt < i secnum sector# sec.lines @ linebuffer @ - cell / + lines-total < and while
               secnum sector# i sec-line { ln }
               ln l.flags @ ML_TWOSIDED and if
                 ln l.side0 @ side# si.sector @ secnum sector# = if ln l.side1 @ else ln l.side0 @ then side# si.sector @ { s2 }
                 s2 sec.linecount @ to cnt
                 s2 sec.floorheight @ floor fl.dest @ = if
                   s2 sec.floorpic @ floor fl.texture ! s2 sec.special @ floor fl.newspecial ! cnt to i then
               then
               i 1+ to i
             repeat endof
      endcase
    then
  repeat rtn ;
' (EV_DoFloor) is EV_DoFloor

: EV_BuildStairs ( line type -- f )
  { line type }
  -1 0 { secnum rtn }
  type 0= if FLOORSPEED 4 / 8 units else FLOORSPEED 4 * 16 units then { speed stairsize }
  begin line secnum P_FindSectorFromLineTag dup to secnum 0>= while
    secnum sector# { sec }
    sec sec.specialdata @ 0= if
      1 to rtn
      sec new-floor { floor }
      1 floor fl.direction ! sec floor fl.sector ! speed floor fl.speed ! 10 floor fl.crush !
      sec sec.floorheight @ stairsize + w32 { height }
      height floor fl.dest !
      sec sec.floorpic @ { texture }
      begin
        false { ok }
        sec sec.linecount @ 0 ?do
          sec i sec-line { ln }
          ln l.flags @ ML_TWOSIDED and if
            ln l.frontsector @ sec.index @ secnum = if
              ln l.backsector @ { tsec }
              tsec sec.floorpic @ texture = if
                height stairsize + w32 to height
                tsec sec.specialdata @ 0= if
                  tsec to sec tsec sec.index @ to secnum
                  sec new-floor to floor
                  1 floor fl.direction ! sec floor fl.sector ! speed floor fl.speed ! height floor fl.dest ! 10 floor fl.crush !
                  true to ok leave
                then
              then
            then
          then
        loop
        ok 0=
      until
    then
  repeat rtn ;

: EV_DoDonut ( line -- f )
  { line }
  -1 0 { secnum rtn }
  begin line secnum P_FindSectorFromLineTag dup to secnum 0>= while
    secnum sector# { s1 }
    s1 sec.specialdata @ 0= if
      1 to rtn
      s1 0 sec-line s1 getNextSector { s2 }
      s2 0= if rtn exit then
      s2 sec.linecount @ 0 ?do
        s2 i sec-line { ln }
        ln l.backsector @ s1 <> if
          ln l.backsector @ { s3 }
          s3 if s3 sec.floorheight @ s3 sec.floorpic @ else 0 22 then { h pic }
          s2 new-floor { floor }
          11 floor fl.type ! 0 floor fl.crush ! 1 floor fl.direction ! s2 floor fl.sector ! FLOORSPEED 2/ floor fl.speed !
          pic floor fl.texture ! 0 floor fl.newspecial ! h floor fl.dest !
          s1 new-floor to floor
          0 floor fl.type ! 0 floor fl.crush ! -1 floor fl.direction ! s1 floor fl.sector ! FLOORSPEED 2/ floor fl.speed !
          h floor fl.dest !
          leave
        then
      loop
    then
  repeat rtn ;

\ ---------- ceilings ----------
FRACUNIT constant CEILSPEED
30 constant MAXCEILINGS
create activeceilings MAXCEILINGS cells allot
: P_RemoveActiveCeiling ( c -- )
  MAXCEILINGS 0 do i cells activeceilings + @ over = if
      dup dup ce.sector @ end-mover 0 i cells activeceilings + ! leave then loop drop ;
: P_AddActiveCeiling ( c -- )
  MAXCEILINGS 0 do i cells activeceilings + @ 0= if i cells activeceilings + ! unloop exit then loop drop ;
: T_MoveCeiling ( c -- )
  { c }
  c ce.sector @ { sec }
  c ce.direction @ case
    1 of sec c ce.speed @ c ce.top @ 0 1 1 T_MovePlane { res }
      leveltime @ 7 and 0= c ce.type @ 5 <> and if sec sfx_stnmov sec-sound then
      res RES_PASTDEST = if
        c ce.type @ case
          1 of c P_RemoveActiveCeiling endof
          5 of sec sfx_pstop sec-sound -1 c ce.direction ! endof
          4 of -1 c ce.direction ! endof
          3 of -1 c ce.direction ! endof
        endcase then endof
    -1 of sec c ce.speed @ c ce.bottom @ c ce.crush @ 1 -1 T_MovePlane { res }
      leveltime @ 7 and 0= c ce.type @ 5 <> and if sec sfx_stnmov sec-sound then
      res RES_PASTDEST = if
        c ce.type @ case
          5 of sec sfx_pstop sec-sound CEILSPEED c ce.speed ! 1 c ce.direction ! endof
          3 of CEILSPEED c ce.speed ! 1 c ce.direction ! endof
          4 of 1 c ce.direction ! endof
          2 of c P_RemoveActiveCeiling endof
          0 of c P_RemoveActiveCeiling endof
        endcase
      else res RES_CRUSHED = if
        c ce.type @ dup 5 = over 3 = or swap 2 = or if CEILSPEED 8 / c ce.speed ! then
      then then endof
  endcase ;
: P_ActivateInStasisCeiling ( line -- )
  l.tag @ { tag }
  MAXCEILINGS 0 do i cells activeceilings + @ ?dup if { c }
      c ce.tag @ tag = c ce.direction @ 0= and if c ce.olddirection @ c ce.direction ! ['] T_MoveCeiling c th.func ! then
    then loop ;
: EV_CeilingCrushStop ( line -- f )
  l.tag @ 0 { tag rtn }
  MAXCEILINGS 0 do i cells activeceilings + @ ?dup if { c }
      c ce.tag @ tag = c ce.direction @ 0<> and if
        c ce.direction @ c ce.olddirection ! 0 c th.func ! 0 c ce.direction ! 1 to rtn then
    then loop rtn ;
: EV_DoCeiling ( line type -- f )
  { line type }
  -1 0 { secnum rtn }
  type 3 = type 4 = or type 5 = or if line P_ActivateInStasisCeiling then
  begin line secnum P_FindSectorFromLineTag dup to secnum 0>= while
    secnum sector# { sec }
    sec sec.specialdata @ 0= if
      1 to rtn
      K_CEILING ['] T_MoveCeiling new-mover { c }
      c sec sec.specialdata ! sec c ce.sector ! 0 c ce.crush !
      type case
        4 of 1 c ce.crush ! sec sec.ceilingheight @ c ce.top ! sec sec.floorheight @ 8 units + w32 c ce.bottom !
             -1 c ce.direction ! CEILSPEED 2* c ce.speed ! endof
        dup 5 = over 3 = or over 2 = or over 0= or ?of
             type 5 = type 3 = or if 1 c ce.crush ! sec sec.ceilingheight @ c ce.top ! then
             sec sec.floorheight @ type 0<> if 8 units + w32 then c ce.bottom !
             -1 c ce.direction ! CEILSPEED c ce.speed ! endof
        1 of sec P_FindHighestCeilingSurrounding c ce.top ! 1 c ce.direction ! CEILSPEED c ce.speed ! endof
      endcase
      sec sec.tag @ c ce.tag ! type c ce.type !
      c P_AddActiveCeiling
    then
  repeat rtn ;

\ ---------- plats ----------
FRACUNIT constant PLATSPEED
30 constant MAXPLATS
create activeplats MAXPLATS cells allot
0 constant PS_UP 1 constant PS_DOWN 2 constant PS_WAITING 3 constant PS_STASIS
: P_RemoveActivePlat ( plat -- )
  MAXPLATS 0 do i cells activeplats + @ over = if
      dup dup pl.sector @ end-mover 0 i cells activeplats + ! drop unloop exit then loop
  s" P_RemoveActivePlat: can't find plat!" fatal ;
: P_AddActivePlat ( plat -- )
  MAXPLATS 0 do i cells activeplats + @ 0= if i cells activeplats + ! unloop exit then loop
  s" P_AddActivePlat: no more plats!" fatal ;
: T_PlatRaise ( plat -- )
  { plat }
  plat pl.sector @ { sec }
  plat pl.status @ case
    PS_UP of sec plat pl.speed @ plat pl.high @ plat pl.crush @ 0 1 T_MovePlane { res }
      plat pl.type @ dup 2 = swap 3 = or if leveltime @ 7 and 0= if sec sfx_stnmov sec-sound then then
      res RES_CRUSHED = plat pl.crush @ 0= and if
        plat pl.wait @ plat pl.count ! PS_DOWN plat pl.status ! sec sfx_pstart sec-sound
      else res RES_PASTDEST = if
        plat pl.wait @ plat pl.count ! PS_WAITING plat pl.status ! sec sfx_pstop sec-sound
        plat pl.type @ 0<> if plat P_RemoveActivePlat then
      then then endof
    PS_DOWN of sec plat pl.speed @ plat pl.low @ 0 0 -1 T_MovePlane RES_PASTDEST = if
        plat pl.wait @ plat pl.count ! PS_WAITING plat pl.status ! sec sfx_pstop sec-sound then endof
    PS_WAITING of plat pl.count @ 1- dup plat pl.count ! 0= if
        sec sec.floorheight @ plat pl.low @ = if PS_UP else PS_DOWN then plat pl.status !
        sec sfx_pstart sec-sound then endof
  endcase ;
: P_ActivateInStasis ( tag -- )
  { tag }
  MAXPLATS 0 do i cells activeplats + @ ?dup if { pl }
      pl pl.tag @ tag = pl pl.status @ PS_STASIS = and if pl pl.oldstatus @ pl pl.status ! ['] T_PlatRaise pl th.func ! then
    then loop ;
: EV_StopPlat ( line -- )
  l.tag @ { tag }
  MAXPLATS 0 do i cells activeplats + @ ?dup if { pl }
      pl pl.status @ PS_STASIS <> pl pl.tag @ tag = and if
        pl pl.status @ pl pl.oldstatus ! PS_STASIS pl pl.status ! 0 pl th.func ! then
    then loop ;
: EV_DoPlat ( line type amount -- f )
  { line type amount }
  -1 0 { secnum rtn }
  type 0= if line l.tag @ P_ActivateInStasis then
  begin line secnum P_FindSectorFromLineTag dup to secnum 0>= while
    secnum sector# { sec }
    sec sec.specialdata @ 0= if
      1 to rtn
      K_PLAT ['] T_PlatRaise new-mover { plat }
      type plat pl.type ! sec plat pl.sector ! plat sec sec.specialdata ! 0 plat pl.crush ! line l.tag @ plat pl.tag !
      type case
        3 of PLATSPEED 2/ plat pl.speed ! line l.side0 @ side# si.sector @ sec.floorpic @ sec sec.floorpic !
             sec sec sec.floorheight @ P_FindNextHighestFloor plat pl.high ! 0 plat pl.wait ! PS_UP plat pl.status !
             0 sec sec.special ! sec sfx_stnmov sec-sound endof
        2 of PLATSPEED 2/ plat pl.speed ! line l.side0 @ side# si.sector @ sec.floorpic @ sec sec.floorpic !
             sec sec.floorheight @ amount 16 lshift + w32 plat pl.high ! 0 plat pl.wait ! PS_UP plat pl.status !
             sec sfx_stnmov sec-sound endof
        dup 1 = over 4 = or ?of type 1 = if PLATSPEED 4 * else PLATSPEED 8 * then plat pl.speed !
             sec P_FindLowestFloorSurrounding sec sec.floorheight @ min plat pl.low !
             sec sec.floorheight @ plat pl.high ! 105 plat pl.wait ! PS_DOWN plat pl.status !
             sec sfx_pstart sec-sound endof
        0 of PLATSPEED plat pl.speed !
             sec P_FindLowestFloorSurrounding sec sec.floorheight @ min plat pl.low !
             sec P_FindHighestFloorSurrounding sec sec.floorheight @ max plat pl.high !
             105 plat pl.wait ! P_Random 1 and plat pl.status ! sec sfx_pstart sec-sound endof
      endcase
      plat P_AddActivePlat
    then
  repeat rtn ;

\ ---------- lights ----------
\ flash: sector count maxlight minlight maxtime mintime
: lt.count mv1 ; : lt.a mv2 ; : lt.b mv3 ; : lt.c mv4 ; : lt.d mv5 ;
: light! ( n sec -- ) swap w16 swap sec.lightlevel ! ;
: T_FireFlicker ( f -- )
  { f } f li.sector @ { sec }
  f lt.count @ 1- dup f lt.count ! if exit then
  P_Random 3 and 16 * { amount }
  sec sec.lightlevel @ amount - f lt.b @ < if f lt.b @ else f lt.a @ amount - then sec light!
  4 f lt.count ! ;
: P_SpawnFireFlicker ( sec -- )
  { sec } 0 sec sec.special !
  K_FIRE ['] T_FireFlicker new-mover { f }
  sec f li.sector ! sec sec.lightlevel @ f lt.a ! sec sec sec.lightlevel @ P_FindMinSurroundingLight 16 + f lt.b ! 4 f lt.count ! ;
: T_LightFlash ( f -- )
  { f } f li.sector @ { sec }
  f lt.count @ 1- dup f lt.count ! if exit then
  sec sec.lightlevel @ f lt.a @ = if f lt.b @ sec light! P_Random f lt.d @ and 1+ f lt.count !
  else f lt.a @ sec light! P_Random f lt.c @ and 1+ f lt.count ! then ;
: P_SpawnLightFlash ( sec -- )
  { sec } 0 sec sec.special !
  K_FLASH ['] T_LightFlash new-mover { f }
  sec f li.sector ! sec sec.lightlevel @ f lt.a ! sec sec sec.lightlevel @ P_FindMinSurroundingLight f lt.b !
  64 f lt.c ! 7 f lt.d ! P_Random 64 and 1+ f lt.count ! ;
\ strobe: sector count minlight maxlight darktime brighttime
: T_StrobeFlash ( f -- )
  { f } f li.sector @ { sec }
  f lt.count @ 1- dup f lt.count ! if exit then
  sec sec.lightlevel @ f lt.a @ = if f lt.b @ sec light! f lt.d @ f lt.count !
  else f lt.a @ sec light! f lt.c @ f lt.count ! then ;
: P_SpawnStrobeFlash ( sec fastOrSlow inSync -- )
  { sec dark insync }
  K_STROBE ['] T_StrobeFlash new-mover { f }
  sec f li.sector ! dark f lt.c ! 5 f lt.d !
  sec sec.lightlevel @ f lt.b ! sec sec sec.lightlevel @ P_FindMinSurroundingLight f lt.a !
  f lt.a @ f lt.b @ = if 0 f lt.a ! then
  0 sec sec.special !
  insync if 1 else P_Random 7 and 1+ then f lt.count ! ;
\ glow: sector minlight maxlight direction
: T_Glow ( g -- )
  { g } g li.sector @ { sec }
  g lt.c @ case
    -1 of sec sec.lightlevel @ 8 - sec light! sec sec.lightlevel @ g lt.a @ <= if
        sec sec.lightlevel @ 8 + sec light! 1 g lt.c ! then endof
    1 of sec sec.lightlevel @ 8 + sec light! sec sec.lightlevel @ g lt.b @ >= if
        sec sec.lightlevel @ 8 - sec light! -1 g lt.c ! then endof
  endcase ;
: P_SpawnGlowingLight ( sec -- )
  { sec }
  K_GLOW ['] T_Glow new-mover { g }
  sec g li.sector ! sec sec sec.lightlevel @ P_FindMinSurroundingLight g lt.a ! sec sec.lightlevel @ g lt.b !
  -1 g lt.c ! 0 sec sec.special ! ;
: EV_StartLightStrobing ( line -- )
  { line } -1 { secnum }
  begin line secnum P_FindSectorFromLineTag dup to secnum 0>= while
    secnum sector# dup sec.specialdata @ 0= if 35 0 P_SpawnStrobeFlash else drop then
  repeat ;
: EV_TurnTagLightsOff ( line -- )
  l.tag @ { tag }
  numsectors @ 0 ?do i sector# { sec }
    sec sec.tag @ tag = if
      sec sec.lightlevel @ nb-acc ! sec ['] nbh4 each-neighbor
      nb-acc @ sec light!
    then loop ;
: EV_LightTurnOn ( line bright -- )
  { line bright }
  numsectors @ 0 ?do i sector# { sec }
    sec sec.tag @ line l.tag @ = if
      bright 0= if
        bright nb-acc ! sec ['] nbh5 each-neighbor nb-acc @ to bright then
      bright sec light!
    then loop ;

\ ---------- switches ----------
create switchlist 200 cells allot
variable numswitches
16 constant MAXBUTTONS
\ button: line where btexture btimer soundorg(sector degen) srcobj
0 fld bt.line fld bt.where fld bt.btexture fld bt.btimer fld bt.soundorg fld bt.src constant BUTTON-SIZE
create buttonlist MAXBUTTONS BUTTON-SIZE * allot
: button# ( i -- b ) BUTTON-SIZE * buttonlist + ;
create button-srcs MAXBUTTONS cells allot
: init-button-srcs MAXBUTTONS 0 do MOBJ-SIZE alloc0 i cells button-srcs + ! loop ;
init-button-srcs
: update-button-srcs
  MAXBUTTONS 0 do i 1+ MAXBUTTONS < if i 1+ button# bt.btimer @ else 0 then i cells button-srcs + @ m.x ! loop ;
: P_InitSwitchList
  gamemode @ case shareware of 1 endof commercial of 3 endof 2 swap endcase { episode }
  0 numswitches !
  NUMSWITCHDEFS 0 ?do
    switch-tab i 5 * cells + { rec }
    rec 4 cells + @ episode <= if
      rec 2@str R_TextureNumForName switchlist numswitches @ cells + ! numswitches 1+!
      rec 2 cells + 2@str R_TextureNumForName switchlist numswitches @ cells + ! numswitches 1+!
    then
  loop ;
: P_StartButton ( line where texture time -- )
  { line where texture time }
  MAXBUTTONS 0 do i button# bt.btimer @ i button# bt.line @ line = and if unloop exit then loop
  MAXBUTTONS 0 do i button# bt.btimer @ 0= if
      i button# { b } line b bt.line ! where b bt.where ! texture b bt.btexture ! time b bt.btimer !
      line l.frontsector @ sec.soundorg @ b bt.soundorg !
      update-button-srcs unloop exit then loop
  s" P_StartButton: no button slots left!" fatal ;
: P_ChangeSwitchTexture ( line useAgain -- )
  { line useagain }
  useagain 0= if 0 line l.special ! then
  line l.side0 @ side# { sd }
  numswitches @ 0 ?do
    i cells switchlist + @ { sw }
    i 1 xor cells switchlist + @ { other }
    sd si.toptexture @ sw = if 0 button# bt.soundorg @ sfx_swtchn S_StartSound other sd si.toptexture !
      useagain if line 0 sw 35 P_StartButton then unloop exit then
    sd si.midtexture @ sw = if 0 button# bt.soundorg @ sfx_swtchn S_StartSound other sd si.midtexture !
      useagain if line 1 sw 35 P_StartButton then unloop exit then
    sd si.bottomtexture @ sw = if 0 button# bt.soundorg @ sfx_swtchn S_StartSound other sd si.bottomtexture !
      useagain if line 2 sw 35 P_StartButton then unloop exit then
  loop ;

\ ---------- teleport ----------
: EV_Teleport ( line side thing -- f )
  { line side thing }
  thing MF:missile mflag? if false exit then
  side 1 = if false exit then
  line l.tag @ { tag }
  numsectors @ 0 ?do
    i sector# sec.tag @ tag = if
      thinkercap th.next @ begin dup thinkercap <> while { th }
        th is-mobj-thinker? if th m.type @ MT:teleport-destination = if
          th m.subsector @ ss.sector @ sec.index @ i = if
            th { m }
            thing m.x @ thing m.y @ thing m.z @ { oldx oldy oldz }
            thing m m.x @ m m.y @ P_TeleportMove 0= if unloop false exit then
            thing m.floorz @ thing m.z !
            thing m.player @ ?dup if thing m.z @ over p.viewheight @ + w32 swap p.viewz ! then
            oldx oldy oldz MT:teleport-fog P_SpawnMobj sfx_telept S_StartSound
            m m.angle @ >fine { an }
            m m.x @ 20 an fcos * + w32 m m.y @ 20 an fsin * + w32 thing m.z @ MT:teleport-fog P_SpawnMobj sfx_telept S_StartSound
            thing m.player @ if 18 thing m.reactiontime ! then
            m m.angle @ thing m.angle !
            0 thing m.momx ! 0 thing m.momy ! 0 thing m.momz !
            unloop true exit
          then then then
        th th.next @ repeat drop
    then
  loop false ;

\ ---------- line specials ----------
: once ( line -- ) 0 swap l.special ! ;
: (P_CrossSpecialLine) ( linenum side thing -- )
  { linenum side thing }
  linenum line# { line }
  thing m.player @ 0= if
    thing m.type @ { t }
    t MT:rocket = t MT:plasma-shot = or t MT:bfg-shot = or t MT:imp-shot = or t MT:cacodemon-shot = or t MT:baron-shot = or if exit then
    line l.special @ { s }
    s 39 = s 97 = or s 125 = or s 126 = or s 4 = or s 10 = or s 88 = or 0= if exit then
  then
  line l.special @ case
    2 of line 3 EV_DoDoor drop line once endof
    3 of line 2 EV_DoDoor drop line once endof
    4 of line 0 EV_DoDoor drop line once endof
    5 of line 3 EV_DoFloor drop line once endof
    6 of line 4 EV_DoCeiling drop line once endof
    8 of line 0 EV_BuildStairs drop line once endof
    10 of line 1 0 EV_DoPlat drop line once endof
    12 of line 0 EV_LightTurnOn line once endof
    13 of line 255 EV_LightTurnOn line once endof
    16 of line 1 EV_DoDoor drop line once endof
    17 of line EV_StartLightStrobing line once endof
    19 of line 0 EV_DoFloor drop line once endof
    22 of line 3 0 EV_DoPlat drop line once endof
    25 of line 3 EV_DoCeiling drop line once endof
    30 of line 5 EV_DoFloor drop line once endof
    35 of line 35 EV_LightTurnOn line once endof
    36 of line 2 EV_DoFloor drop line once endof
    37 of line 6 EV_DoFloor drop line once endof
    38 of line 1 EV_DoFloor drop line once endof
    39 of line side thing EV_Teleport drop line once endof
    40 of line 1 EV_DoCeiling drop line 1 EV_DoFloor drop line once endof
    44 of line 2 EV_DoCeiling drop line once endof
    52 of G_ExitLevel endof
    53 of line 0 0 EV_DoPlat drop line once endof
    54 of line EV_StopPlat line once endof
    56 of line 9 EV_DoFloor drop line once endof
    57 of line EV_CeilingCrushStop drop line once endof
    58 of line 7 EV_DoFloor drop line once endof
    59 of line 8 EV_DoFloor drop line once endof
    104 of line EV_TurnTagLightsOff line once endof
    108 of line 5 EV_DoDoor drop line once endof
    109 of line 6 EV_DoDoor drop line once endof
    100 of line 1 EV_BuildStairs drop line once endof
    110 of line 7 EV_DoDoor drop line once endof
    119 of line 4 EV_DoFloor drop line once endof
    121 of line 4 0 EV_DoPlat drop line once endof
    124 of G_SecretExitLevel endof
    125 of thing m.player @ 0= if line side thing EV_Teleport drop line once then endof
    130 of line 10 EV_DoFloor drop line once endof
    141 of line 5 EV_DoCeiling drop line once endof
    72 of line 2 EV_DoCeiling drop endof
    73 of line 3 EV_DoCeiling drop endof
    74 of line EV_CeilingCrushStop drop endof
    75 of line 2 EV_DoDoor drop endof
    76 of line 1 EV_DoDoor drop endof
    77 of line 4 EV_DoCeiling drop endof
    79 of line 35 EV_LightTurnOn endof
    80 of line 0 EV_LightTurnOn endof
    81 of line 255 EV_LightTurnOn endof
    82 of line 1 EV_DoFloor drop endof
    83 of line 0 EV_DoFloor drop endof
    84 of line 6 EV_DoFloor drop endof
    86 of line 3 EV_DoDoor drop endof
    87 of line 0 0 EV_DoPlat drop endof
    88 of line 1 0 EV_DoPlat drop endof
    89 of line EV_StopPlat endof
    90 of line 0 EV_DoDoor drop endof
    91 of line 3 EV_DoFloor drop endof
    92 of line 7 EV_DoFloor drop endof
    93 of line 8 EV_DoFloor drop endof
    94 of line 9 EV_DoFloor drop endof
    95 of line 3 0 EV_DoPlat drop endof
    96 of line 5 EV_DoFloor drop endof
    97 of line side thing EV_Teleport drop endof
    98 of line 2 EV_DoFloor drop endof
    105 of line 5 EV_DoDoor drop endof
    106 of line 6 EV_DoDoor drop endof
    107 of line 7 EV_DoDoor drop endof
    120 of line 4 0 EV_DoPlat drop endof
    126 of thing m.player @ 0= if line side thing EV_Teleport drop then endof
    128 of line 4 EV_DoFloor drop endof
    129 of line 10 EV_DoFloor drop endof
  endcase ;
' (P_CrossSpecialLine) is P_CrossSpecialLine

: (P_ShootSpecialLine) ( thing line -- )
  { thing line }
  thing m.player @ 0= line l.special @ 46 <> and if exit then
  line l.special @ case
    24 of line 3 EV_DoFloor drop line 0 P_ChangeSwitchTexture endof
    46 of line 3 EV_DoDoor drop line 1 P_ChangeSwitchTexture endof
    47 of line 3 0 EV_DoPlat drop line 0 P_ChangeSwitchTexture endof
  endcase ;
' (P_ShootSpecialLine) is P_ShootSpecialLine

: sw0 ( line f -- ) if 0 P_ChangeSwitchTexture else drop then ;
: sw1 ( line f -- ) if 1 P_ChangeSwitchTexture else drop then ;
: (P_UseSpecialLine) ( thing line side -- f )
  { thing line side }
  side if line l.special @ 124 = if true else false then exit then
  thing m.player @ 0= if
    line l.flags @ ML_SECRET and if false exit then
    line l.special @ dup 1 = over 32 = or over 33 = or swap 34 = or 0= if false exit then
  then
  line l.special @ case
    dup 1 = over 26 = or over 27 = or over 28 = or over 31 = or over 32 = or over 33 = or over 34 = or
    over 117 = or over 118 = or ?of line thing EV_VerticalDoor endof
    7 of line line 0 EV_BuildStairs sw0 endof
    9 of line line EV_DoDonut sw0 endof
    11 of line 0 P_ChangeSwitchTexture G_ExitLevel endof
    14 of line line 2 32 EV_DoPlat sw0 endof
    15 of line line 2 24 EV_DoPlat sw0 endof
    18 of line line 4 EV_DoFloor sw0 endof
    20 of line line 3 0 EV_DoPlat sw0 endof
    21 of line line 1 0 EV_DoPlat sw0 endof
    23 of line line 1 EV_DoFloor sw0 endof
    29 of line line 0 EV_DoDoor sw0 endof
    41 of line line 0 EV_DoCeiling sw0 endof
    71 of line line 2 EV_DoFloor sw0 endof
    49 of line line 3 EV_DoCeiling sw0 endof
    50 of line line 2 EV_DoDoor sw0 endof
    51 of line 0 P_ChangeSwitchTexture G_SecretExitLevel endof
    55 of line line 9 EV_DoFloor sw0 endof
    101 of line line 3 EV_DoFloor sw0 endof
    102 of line line 0 EV_DoFloor sw0 endof
    103 of line line 3 EV_DoDoor sw0 endof
    111 of line line 5 EV_DoDoor sw0 endof
    112 of line line 6 EV_DoDoor sw0 endof
    113 of line line 7 EV_DoDoor sw0 endof
    122 of line line 4 0 EV_DoPlat sw0 endof
    127 of line line 1 EV_BuildStairs sw0 endof
    131 of line line 10 EV_DoFloor sw0 endof
    dup 133 = over 135 = or over 137 = or ?of line line 6 thing EV_DoLockedDoor sw0 endof
    140 of line line 12 EV_DoFloor sw0 endof
    42 of line line 2 EV_DoDoor sw1 endof
    43 of line line 0 EV_DoCeiling sw1 endof
    45 of line line 0 EV_DoFloor sw1 endof
    60 of line line 1 EV_DoFloor sw1 endof
    61 of line line 3 EV_DoDoor sw1 endof
    62 of line line 1 1 EV_DoPlat sw1 endof
    63 of line line 0 EV_DoDoor sw1 endof
    64 of line line 3 EV_DoFloor sw1 endof
    66 of line line 2 24 EV_DoPlat sw1 endof
    67 of line line 2 32 EV_DoPlat sw1 endof
    65 of line line 9 EV_DoFloor sw1 endof
    68 of line line 3 0 EV_DoPlat sw1 endof
    69 of line line 4 EV_DoFloor sw1 endof
    70 of line line 2 EV_DoFloor sw1 endof
    114 of line line 5 EV_DoDoor sw1 endof
    115 of line line 6 EV_DoDoor sw1 endof
    116 of line line 7 EV_DoDoor sw1 endof
    123 of line line 4 0 EV_DoPlat sw1 endof
    132 of line line 10 EV_DoFloor sw1 endof
    dup 99 = over 134 = or over 136 = or ?of line line 6 thing EV_DoLockedDoor sw1 endof
    138 of line 255 EV_LightTurnOn line 1 P_ChangeSwitchTexture endof
    139 of line 35 EV_LightTurnOn line 1 P_ChangeSwitchTexture endof
  endcase true ;
' (P_UseSpecialLine) is P_UseSpecialLine

\ ---------- sector specials ----------
: P_PlayerInSpecialSector ( player -- )
  { player }
  player p.mo @ m.subsector @ ss.sector @ { sec }
  player p.mo @ m.z @ sec sec.floorheight @ <> if exit then
  sec sec.special @ case
    5 of pw_ironfeet player p.power @ 0= if leveltime @ 31 and 0= if player p.mo @ 0 0 10 P_DamageMobj then then endof
    7 of pw_ironfeet player p.power @ 0= if leveltime @ 31 and 0= if player p.mo @ 0 0 5 P_DamageMobj then then endof
    dup 16 = over 4 = or ?of pw_ironfeet player p.power @ 0= if true else P_Random 5 < then if
        leveltime @ 31 and 0= if player p.mo @ 0 0 20 P_DamageMobj then then endof
    9 of player p.secretcount 1+! 0 sec sec.special ! endof
    11 of player p.cheats @ CF_GODMODE invert and player p.cheats !
        leveltime @ 31 and 0= if player p.mo @ 0 0 20 P_DamageMobj then
        player p.health @ 10 <= if G_ExitLevel then endof
    s" P_PlayerInSpecialSector: unknown special " rot fatal-n
  endcase ;

\ ---------- animations ----------
0 fld an.istexture fld an.picnum fld an.basepic fld an.numpics fld an.speed constant ANIM-SIZE
create anims 32 ANIM-SIZE * allot
variable numanims
variable texturetranslation variable flattranslation
: P_InitPicAnims
  0 numanims !
  NUMANIMDEFS 0 ?do
    animdef-tab i 6 * cells + { rec }
    numanims @ ANIM-SIZE * anims + { a }
    rec @ if
      rec 3 cells + 2@str R_CheckTextureNumForName -1 <> if
        rec cell+ 2@str R_TextureNumForName a an.picnum !
        rec 3 cells + 2@str R_TextureNumForName a an.basepic !
        1 a an.istexture ! numanims 1+!
      then
    else
      rec 3 cells + 2@str W_CheckNumForName -1 <> if
        rec cell+ 2@str R_FlatNumForName a an.picnum !
        rec 3 cells + 2@str R_FlatNumForName a an.basepic !
        0 a an.istexture ! numanims 1+!
      then
    then
    numanims @ ANIM-SIZE * anims + a <> if
      a an.picnum @ a an.basepic @ - 1+ dup a an.numpics ! 2 < if s" P_InitPicAnims: bad cycle" fatal then
      rec 5 cells + @ a an.speed !
    then
  loop ;
: init-translations
  numtextures @ 1+ cells allocate throw texturetranslation !
  numtextures @ 1+ 0 do i texturetranslation @ i cells + ! loop
  numflats @ 1+ cells allocate throw flattranslation !
  numflats @ 1+ 0 do i flattranslation @ i cells + ! loop ;

variable levelTimer variable levelTimeCount variable timelimit
create linespeciallist 64 cells allot variable numlinespecials
: P_UpdateSpecials
  levelTimer @ if levelTimeCount 1-! levelTimeCount @ 0= if G_ExitLevel then then
  numanims @ 0 ?do
    i ANIM-SIZE * anims + { a }
    a an.basepic @ a an.numpics @ + a an.basepic @ ?do
      a an.basepic @ leveltime @ a an.speed @ / i + a an.numpics @ mod +
      a an.istexture @ if texturetranslation else flattranslation then @ i cells + !
    loop
  loop
  numlinespecials @ 0 ?do
    i cells linespeciallist + @ { line }
    line l.special @ 48 = if line l.side0 @ side# si.textureoffset dup @ FRACUNIT + w32 swap ! then
  loop
  MAXBUTTONS 0 do
    i button# { b }
    b bt.btimer @ if
      b bt.btimer 1-!
      b bt.btimer @ 0= if
        b bt.line @ l.side0 @ side# { sd }
        b bt.btexture @ b bt.where @ case 0 of sd si.toptexture endof 1 of sd si.midtexture endof 2 of sd si.bottomtexture endof endcase !
        update-button-srcs
        i cells button-srcs + @ sfx_swtchn S_StartSound
        b BUTTON-SIZE erase
      then
    then
  loop
  update-button-srcs ;

: P_SpawnSpecials
  false levelTimer !
  deathmatch @ timelimit @ 0> and if true levelTimer ! timelimit @ 2100 * levelTimeCount ! then
  numsectors @ 0 ?do
    i sector# { sec }
    sec sec.special @ case
      1 of sec P_SpawnLightFlash endof
      2 of sec 15 0 P_SpawnStrobeFlash endof
      3 of sec 35 0 P_SpawnStrobeFlash endof
      4 of sec 15 0 P_SpawnStrobeFlash 4 sec sec.special ! endof
      8 of sec P_SpawnGlowingLight endof
      9 of totalsecret 1+! endof
      10 of sec P_SpawnDoorCloseIn30 endof
      12 of sec 35 1 P_SpawnStrobeFlash endof
      13 of sec 15 1 P_SpawnStrobeFlash endof
      14 of sec P_SpawnDoorRaiseIn5Mins endof
      17 of sec P_SpawnFireFlicker endof
    endcase
  loop
  0 numlinespecials !
  numlines @ 0 ?do
    i line# l.special @ 48 = if
      numlinespecials @ 64 >= if s" Too many scrolling wall linedefs" fatal then
      i line# linespeciallist numlinespecials @ cells + ! numlinespecials 1+! then
  loop
  activeceilings MAXCEILINGS cells erase
  activeplats MAXPLATS cells erase
  buttonlist MAXBUTTONS BUTTON-SIZE * erase
  update-button-srcs ;
