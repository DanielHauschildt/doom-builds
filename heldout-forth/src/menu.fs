\ menu.fs - menus and messages (chapter 10.4)
\ items: status patch-name hotkey xt ; load/save slots are not supported by this engine
0 fld mn.n fld mn.prev fld mn.items fld mn.draw fld mn.x fld mn.y fld mn.last constant mn-size
0 fld it.status fld it.name fld it.nlen fld it.key fld it.xt constant it-size
0 value currentMenu 0 value itemOn 0 value whichSkull 10 value skullAnim 0 value msgtext 0 value msgtextlen
0 value msgpending 0 value msgroutine 0 value msginput 0 value msgwasactive
0 value epi
8 value sfxvol 8 value musvol 5 value mousesens
0 value defmenu 0 value MainDef 0 value EpiDef 0 value NewDef 0 value OptDef 0 value SndDef 0 value Read1 0 value Read2
: begin-menu ( x y lastOn drawxt prev -- menu )
  here { last draw prev m } mn-size allot m mn-size erase m mn.y ! m mn.x ! last m mn.last ! draw m mn.draw ! prev m mn.prev !
  here m mn.items ! m to defmenu m ;
: item { st a u key xt -- }
  here it-size allot { it } xt it it.xt ! key it it.key ! a u >heap it it.nlen ! it it.name ! st it it.status ! defmenu mn.n 1+! ;
: item> ( i menu -- it ) mn.items @ swap it-size * + ;
: setup-menu ( m -- ) dup to currentMenu mn.last @ to itemOn ;
: clear-menus false to menuactive ;
: ui-sfx ( sfx -- ) 0 swap S_StartSound ;
: start-message ( a u xt input -- ) to msginput to msgroutine $$ to msgtextlen to msgtext
  menuactive to msgwasactive true to msgpending true to menuactive ;
: string-width ( a u -- w ) 0 -rot bounds ?do i c@ glyph ?dup if pt.width else 4 then + loop ;
: string-lines ( a u -- n ) 1 -rot bounds ?do i c@ 10 = if 1+ then loop ;
: draw-message
  100 msgtext msgtextlen string-lines fonth * 2/ - { y } msgtext msgtextlen { a u }
  begin 0 { n } begin n u < if a n + c@ 10 <> else false then while n 1+ to n repeat
    a n 160 a n string-width 2/ - y drawTextLine drop y fonth + to y
    n u < while a n 1+ + to a u n 1+ - to u repeat ;
: pic ( x y a u -- ) patch-named >r 0 r> DrawPatch ;
: thermo { x y w dot -- }
  x y s" M_THERML" pic w 0 do x 8 + i 8 * + y s" M_THERMM" pic loop
  x 8 + w 8 * + y s" M_THERMR" pic x 8 + dot 8 * + y s" M_THERMO" pic ;
\ item routines take the item index (or 0/1 for sliders)
: yes? ( key -- f ) [char] y = ;
: quit-answer yes? if quit-game then ;
: M_Quit drop s" QUITTEXT" ['] quit-answer true start-message ;
: M_NoSave drop s" NOSAVES" 0 false start-message ;
: M_NewGame drop netgame demoplayback 0= and if s" NEWGAME" 0 false start-message else
  gamemode commercial = if NewDef else EpiDef then setup-menu then ;
: M_Episode gamemode shareware = over 0<> and if drop s" SWSTRING" 0 false start-message else to epi NewDef setup-menu then ;
: nightmare-answer yes? if sk_nightmare epi 1+ 1 G_DeferedInitNew clear-menus then ;
: M_ChooseSkill dup sk_nightmare = if drop s" NIGHTMARE" ['] nightmare-answer true start-message
  else epi 1+ 1 G_DeferedInitNew clear-menus then ;
: M_Options drop OptDef setup-menu ;   : M_Sound drop SndDef setup-menu ;
: endgame-answer yes? if itemOn currentMenu mn.last ! clear-menus D_StartTitle then ;
: M_EndGame drop usergame 0= if sfx_oof ui-sfx else netgame if s" NETEND" 0 false start-message
  else s" ENDGAME" ['] endgame-answer true start-message then then ;
: M_Messages drop showMessages 0= to showMessages showMessages if s" MSGON" else s" MSGOFF" then msg true to msg_force ;
: M_Detail drop detaillevel 1 xor to detaillevel screenblocks detaillevel SetViewSize detaillevel if s" DETAILLO" else s" DETAILHI" then msg ;
: M_SizeDisplay if screenblocks 1+ 11 min else screenblocks 1- 3 max then to screenblocks screenblocks detaillevel SetViewSize ;
: slide ( dir n max -- n' ) rot if swap 1+ min else drop 1- 0 max then ;
: M_Sens mousesens 9 slide to mousesens ;
: M_SfxVol sfxvol 15 slide to sfxvol sfxvol 8 * to snd_SfxVolume ;
: M_MusVol musvol 15 slide to musvol ;
: M_ReadThis drop Read1 setup-menu ;  : M_ReadThis2 drop Read2 setup-menu ;  : M_FinishRead drop MainDef setup-menu ;

: drawMain 94 2 s" M_DOOM" pic ;
: drawEpi 54 38 s" M_EPISOD" pic ;
: drawNew 96 14 s" M_NEWG" pic 54 38 s" M_SKILL" pic ;
: drawOpt 108 15 s" M_OPTTTL" pic 235 69 detaillevel if s" M_GDLOW" else s" M_GDHIGH" then pic
  180 53 showMessages if s" M_MSGON" else s" M_MSGOFF" then pic 60 133 10 mousesens thermo 60 101 9 screenblocks 3 - thermo ;
: drawSnd 60 38 s" M_SVOL" pic 80 80 16 sfxvol thermo 80 112 16 musvol thermo ;
: helppic true to inhelpscreens 0 0 2swap pic ;
: drawRead1 gamemode commercial = if s" HELP" else s" HELP1" then helppic ;
: drawRead2 gamemode commercial = gamemode retail = or if s" CREDIT" else s" HELP2" then helppic ;
: init-menus
  gamemode commercial = { c }
  97 c if 72 else 64 then 0 ['] drawMain 0 begin-menu to MainDef
  1 s" M_NGAME" [char] n ['] M_NewGame item 1 s" M_OPTION" [char] o ['] M_Options item
  1 s" M_LOADG" [char] l ['] M_NoSave item 1 s" M_SAVEG" [char] s ['] M_NoSave item
  c 0= if 1 s" M_RDTHIS" [char] r ['] M_ReadThis item then 1 s" M_QUITG" [char] q ['] M_Quit item
  48 63 0 ['] drawEpi MainDef begin-menu to EpiDef
  1 s" M_EPI1" [char] k ['] M_Episode item 1 s" M_EPI2" [char] t ['] M_Episode item 1 s" M_EPI3" [char] i ['] M_Episode item
  gamemode retail = if 1 s" M_EPI4" [char] t ['] M_Episode item then
  48 63 2 ['] drawNew c if MainDef else EpiDef then begin-menu to NewDef
  1 s" M_JKILL" [char] i ['] M_ChooseSkill item 1 s" M_ROUGH" [char] h ['] M_ChooseSkill item 1 s" M_HURT" [char] h ['] M_ChooseSkill item
  1 s" M_ULTRA" [char] u ['] M_ChooseSkill item 1 s" M_NMARE" [char] n ['] M_ChooseSkill item
  60 37 0 ['] drawOpt MainDef begin-menu to OptDef
  1 s" M_ENDGAM" [char] e ['] M_EndGame item 1 s" M_MESSG" [char] m ['] M_Messages item 1 s" M_DETAIL" [char] g ['] M_Detail item
  2 s" M_SCRNSZ" [char] s ['] M_SizeDisplay item -1 s" " 0 0 item 2 s" M_MSENS" [char] m ['] M_Sens item -1 s" " 0 0 item
  1 s" M_SVOL" [char] s ['] M_Sound item
  80 64 0 ['] drawSnd OptDef begin-menu to SndDef
  2 s" M_SFXVOL" [char] s ['] M_SfxVol item -1 s" " 0 0 item 2 s" M_MUSVOL" [char] m ['] M_MusVol item -1 s" " 0 0 item
  c if 330 165 else 280 185 then 0 ['] drawRead1 MainDef begin-menu to Read1
  1 s" " 0 c if ['] M_FinishRead else ['] M_ReadThis2 then item
  330 175 0 ['] drawRead2 Read1 begin-menu to Read2 1 s" " 0 ['] M_FinishRead item
  MainDef to currentMenu ;
: start-menu menuactive 0= if true to menuactive MainDef setup-menu then ;
: menu-move { dir -- } begin itemOn dir + currentMenu mn.n @ + currentMenu mn.n @ mod to itemOn sfx_pstop ui-sfx itemOn currentMenu item> it.status @ -1 <> until ;
: fkey ( n -- key ) KEY_F0 + ;
: next-gamma usegamma 1+ 5 mod to usegamma s" GAMMALVL" l$ usegamma l+n lname lnamelen >heap msg 0 SetPalette ;
: hotkeys { key -- eaten }
  automapactive 0= if key [char] - = key [char] = = or if key [char] = = 1 and M_SizeDisplay sfx_stnmov ui-sfx true exit then then
  true key case
    1 fkey of start-menu gamemode retail = if Read2 else Read1 then to currentMenu 0 to itemOn sfx_swtchn ui-sfx endof
    2 fkey of sfx_swtchn ui-sfx 0 M_NoSave endof  3 fkey of sfx_swtchn ui-sfx 0 M_NoSave endof
    4 fkey of start-menu SndDef to currentMenu 0 to itemOn sfx_swtchn ui-sfx endof
    5 fkey of 0 M_Detail sfx_swtchn ui-sfx endof
    7 fkey of sfx_swtchn ui-sfx 0 M_EndGame endof 8 fkey of 0 M_Messages sfx_swtchn ui-sfx endof
    10 fkey of sfx_swtchn ui-sfx 0 M_Quit endof 11 fkey of next-gamma endof
    KEY_ESC of start-menu sfx_swtchn ui-sfx endof
    nip false swap endcase ;
: run-item { arg it -- } arg it it.xt @ execute ;
: menu-hotkey { key -- eaten }
  currentMenu mn.n @ { n } n 0 ?do itemOn 1+ i + n mod { k } k currentMenu item> it.key @ key = key 0<> and if
    k to itemOn sfx_pstop ui-sfx true unloop exit then loop false ;
: menu-key { key -- eaten }
  msgpending if
    msginput if key 32 = key [char] n = or key [char] y = or key KEY_ESC = or 0= if false exit then then
    msgwasactive to menuactive false to msgpending msgroutine if key msgroutine execute then
    false to menuactive sfx_swtchx ui-sfx true exit then
  menuactive 0= if key hotkeys exit then
  itemOn currentMenu item> { it } it it.status @ { st }
  true key case
    KEY_DOWN of 1 menu-move endof KEY_UP of -1 menu-move endof
    KEY_LEFT of st 2 = if sfx_stnmov ui-sfx 0 it run-item then endof
    KEY_RIGHT of st 2 = if sfx_stnmov ui-sfx 1 it run-item then endof
    KEY_ENTER of st 0> if itemOn currentMenu mn.last !
      st 2 = if 1 it run-item sfx_stnmov ui-sfx else itemOn it run-item sfx_pistol ui-sfx then then endof
    KEY_ESC of itemOn currentMenu mn.last ! clear-menus sfx_swtchx ui-sfx endof
    KEY_BACKSPACE of itemOn currentMenu mn.last ! currentMenu mn.prev @ ?dup if setup-menu sfx_swtchn ui-sfx then endof
    nip dup menu-hotkey swap endcase ;
: M_Ticker -1 +to skullAnim skullAnim 0<= if whichSkull 1 xor to whichSkull 8 to skullAnim then ;
:noname
  false to inhelpscreens
  msgpending if draw-message exit then
  menuactive 0= if exit then
  currentMenu { m } m mn.draw @ execute
  m mn.n @ 0 do i m item> { it } it it.nlen @ if m mn.x @ m mn.y @ 16 i * + it it.name @ it it.nlen @ pic then loop
  m mn.x @ 32 - m mn.y @ 5 - itemOn 16 * + whichSkull if s" M_SKULL2" else s" M_SKULL1" then pic ; is M_Drawer
