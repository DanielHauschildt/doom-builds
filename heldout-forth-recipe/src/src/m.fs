\ m.fs -- menus (spec 10 §4): main, episode, skill, options, sound.  Load/save are not offered.

\ menu record: x y title-xt prev nitems items...   item: name-addr name-len letter action-xt (4 cells)
0 value curmenu
variable skull-tics 10 skull-tics ! variable which-skull 0 which-skull !
create menu-item-on 8 cells allot
: mi-name ( menu i -- a u ) 4 * 5 + cells + 2@str ;
: mi-letter ( menu i -- c ) 4 * 7 + cells + @ ;
: mi-action ( menu i -- xt ) 4 * 8 + cells + @ ;
create itemon-tab 16 cells allot   \ remembered item per menu (indexed by menu id)
variable mitem 0 mitem !
variable epi 1 epi !
: menu-sound ( sfx -- ) 0 swap S_StartSound ;
: M_SetupNextMenu ( menu -- ) to curmenu 0 mitem ! ;
: M_ClearMenus false menuactive ! ;
: draw-title-main 94 2 s" M_DOOM" V_DrawPatchName ;
: draw-title-epi 54 38 s" M_EPISOD" V_DrawPatchName ;
: draw-title-skill 96 14 s" M_NEWG" V_DrawPatchName 54 38 s" M_SKILL" V_DrawPatchName ;
: draw-title-opt 108 15 s" M_OPTTTL" V_DrawPatchName ;
: draw-title-snd 60 38 s" M_SVOL" V_DrawPatchName ;
: slider { x y n v -- }
  x y s" M_THERML" V_DrawPatchName
  n 0 ?do x 8 + i 8 * + y s" M_THERMM" V_DrawPatchName loop
  x 8 + n 8 * + y s" M_THERMR" V_DrawPatchName
  x 8 + v 8 * + y s" M_THERMO" V_DrawPatchName ;
: draw-opt draw-title-opt
  180 53 show-messages @ if s" M_MSGON" else s" M_MSGOFF" then V_DrawPatchName
  235 69 setdetail if s" M_GDLOW" else s" M_GDHIGH" then V_DrawPatchName
  60 101 9 setblocks 3 - slider ;
: draw-snd draw-title-snd 80 80 16 sfxvolume @ slider 80 112 16 musicvolume @ slider ;

defer menu-main defer menu-epi defer menu-skill defer menu-opt defer menu-snd
: act-newgame commercial? if ['] menu-skill execute M_SetupNextMenu 2 mitem ! else ['] menu-epi execute M_SetupNextMenu then ;
: act-options ['] menu-opt execute M_SetupNextMenu ;
: act-quit I_Quit 0 (bye) ;
: act-none ;
: act-epi mitem @ 1+ epi ! ['] menu-skill execute M_SetupNextMenu 2 mitem ! ;
: act-skill mitem @ commercial? if 1 else epi @ then 1 G_DeferedInitNew M_ClearMenus
  false demoplayback ! false singledemo ! ;
: act-endgame ;
: act-messages show-messages @ 0= show-messages ! ;
: act-detail setblocks setdetail 0= 1 and R_SetViewSize ;
: act-sound ['] menu-snd execute M_SetupNextMenu ;
: str-item ( a u letter xt -- ) >r >r str, r> , r> , ;
create main-menu 97 , 64 , ' draw-title-main , 0 , 5 ,
  s" M_NGAME" char n ' act-newgame str-item  s" M_OPTION" char o ' act-options str-item
  s" M_LOADG" char l ' act-none str-item  s" M_SAVEG" char s ' act-none str-item
  s" M_QUITG" char q ' act-quit str-item
create epi-menu 48 , 63 , ' draw-title-epi , main-menu , 4 ,
  s" M_EPI1" char k ' act-epi str-item  s" M_EPI2" char t ' act-epi str-item
  s" M_EPI3" char i ' act-epi str-item  s" M_EPI4" char t ' act-epi str-item
create skill-menu 48 , 63 , ' draw-title-skill , epi-menu , 5 ,
  s" M_JKILL" char i ' act-skill str-item  s" M_ROUGH" char h ' act-skill str-item
  s" M_HURT" char h ' act-skill str-item  s" M_ULTRA" char u ' act-skill str-item
  s" M_NMARE" char n ' act-skill str-item
create opt-menu 60 , 37 , ' draw-opt , main-menu , 8 ,
  s" M_ENDGAM" char e ' act-endgame str-item  s" M_MESSG" char m ' act-messages str-item
  s" M_DETAIL" char g ' act-detail str-item  s" M_SCRNSZ" char s ' act-none str-item
  0 0 0 ' act-none str-item  s" M_MSENS" char m ' act-none str-item
  0 0 0 ' act-none str-item  s" M_SVOL" char s ' act-sound str-item
create snd-menu 80 , 64 , ' draw-snd , opt-menu , 4 ,
  s" M_SFXVOL" char s ' act-none str-item  0 0 0 ' act-none str-item
  s" M_MUSVOL" char m ' act-none str-item  0 0 0 ' act-none str-item
:noname main-menu ; is menu-main  :noname epi-menu ; is menu-epi  :noname skill-menu ; is menu-skill
:noname opt-menu ; is menu-opt  :noname snd-menu ; is menu-snd
: menu-x curmenu @ ; : menu-y curmenu cell+ @ ;
: (M_Drawer)
  menuactive @ 0= if exit then
  curmenu 2 cells + @ execute
  curmenu 4 cells + @ 0 ?do
    curmenu i mi-name dup if menu-x menu-y i 16 * + 2swap V_DrawPatchName else 2drop then
  loop
  menu-x 32 - menu-y mitem @ 16 * + 5 - which-skull @ if s" M_SKULL2" else s" M_SKULL1" then V_DrawPatchName ;
' (M_Drawer) is M_Drawer
: (M_Ticker) skull-tics 1-! skull-tics @ 0<= if which-skull @ 1 xor which-skull ! 8 skull-tics ! then ;
' (M_Ticker) is M_Ticker
: slider-step ( d -- )
  curmenu opt-menu = mitem @ 3 = and if setblocks + 3 max 11 min setdetail R_SetViewSize sfx_stnmov menu-sound exit then
  curmenu snd-menu = if mitem @ 0= if sfxvolume else musicvolume then
    swap over @ + 0 max 15 min swap ! sfx_stnmov menu-sound exit then
  drop ;
: menu-move ( d -- )
  begin mitem @ over + curmenu 4 cells + @ + curmenu 4 cells + @ mod mitem ! sfx_pstop menu-sound
    curmenu mitem @ mi-name nip until drop ;
: M_Responder ( c -- used? )
  menuactive @ 0= if 27 = if true menuactive ! main-menu to curmenu commercial? if 72 else 64 then main-menu cell+ ! sfx_swtchn menu-sound true else false then exit then
  case
    27 of M_ClearMenus sfx_swtchx menu-sound endof
    13 of curmenu mitem @ mi-action dup ['] act-none = if drop 1 slider-step else execute sfx_pistol menu-sound then endof
    127 of curmenu 3 cells + @ ?dup if to curmenu 0 mitem ! sfx_swtchn menu-sound then endof
    8 of curmenu 3 cells + @ ?dup if to curmenu 0 mitem ! sfx_swtchn menu-sound then endof
    1001 of -1 menu-move endof 1002 of 1 menu-move endof
    1003 of -1 slider-step endof 1004 of 1 slider-step endof
  endcase true ;
