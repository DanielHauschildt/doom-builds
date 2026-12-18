\ f.fs -- finale: text, end pictures, cast (spec 10 §6)

variable finalestage variable finalecount
2variable finaletext 2variable finaleflat
variable castnum variable caststate variable casttics variable castdeath
variable castframes variable castonmelee variable castattacking
variable laststage
: set-finale ( textidx flatidx -- ) bgflat 2 cells + 2@str finaleflat 2!str txt finaletext 2!str ;
: (F_StartFinale)
  ga_nothing gameaction ! GS_FINALE gamestate ! false viewactive ! false automapactive !
  commercial? if
    gamemap @ case
      6 of T:finale-map06 4 set-finale endof 11 of T:finale-map11 5 set-finale endof
      20 of T:finale-map20 6 set-finale endof 30 of T:finale-map30 7 set-finale endof
      15 of T:finale-map15 8 set-finale endof 31 of T:finale-map31 9 set-finale endof
    endcase
    mus_read_m 1 S_ChangeMusic
  else
    gameepisode @ case
      1 of T:finale-e1 0 set-finale endof 2 of T:finale-e2 1 set-finale endof
      3 of T:finale-e3 2 set-finale endof 4 of T:finale-e4 3 set-finale endof
    endcase
    mus_victor 1 S_ChangeMusic
  then
  0 finalestage ! 0 finalecount ! ;
' (F_StartFinale) is F_StartFinale

create castorder
 T:cast-zombieman , MT:zombieman ,  T:cast-shotgun-guy , MT:shotgun-guy ,  T:cast-chaingunner , MT:chaingunner ,
 T:cast-imp , MT:imp ,  T:cast-demon , MT:demon ,  T:cast-lost-soul , MT:lost-soul ,
 T:cast-cacodemon , MT:cacodemon ,  T:cast-hell-knight , MT:hell-knight ,  T:cast-baron , MT:baron ,
 T:cast-arachnotron , MT:arachnotron ,  T:cast-pain-elemental , MT:pain-elemental ,
 T:cast-revenant , MT:revenant ,  T:cast-mancubus , MT:mancubus ,  T:cast-arch-vile , MT:arch-vile ,
 T:cast-spider-mastermind , MT:spider-mastermind ,  T:cast-cyberdemon , MT:cyberdemon ,  T:cast-player , MT:player ,
: cast-type ( -- t ) castnum @ 2* 1+ cells castorder + @ ;
: cast-info ( -- mi ) cast-type mi ;
: F_StartCast
  -1 wipegamestate ! 0 castnum ! cast-info mi.seestate @ caststate !
  caststate @ st-tics @ casttics ! false castdeath ! 2 finalestage ! 0 castframes ! 0 castonmelee !
  false castattacking ! mus_evil 1 S_ChangeMusic ;
: cast-sound ( st -- sfx )
  case
    154 of sfx_dshtgn endof 185 of sfx_pistol endof 218 of sfx_shotgn endof 256 of sfx_vilatk endof
    336 of sfx_skeswg endof 338 of sfx_skepch endof 340 of sfx_skeatk endof
    377 of sfx_firsht endof 380 of sfx_firsht endof 383 of sfx_firsht endof
    417 of sfx_shotgn endof 418 of sfx_shotgn endof 419 of sfx_shotgn endof
    454 of sfx_claw endof 486 of sfx_sgtatk endof
    505 of sfx_firsht endof 538 of sfx_firsht endof 567 of sfx_firsht endof
    590 of sfx_sklatk endof 616 of sfx_shotgn endof 617 of sfx_shotgn endof 648 of sfx_plasma endof
    685 of sfx_rlaunc endof 687 of sfx_rlaunc endof 689 of sfx_rlaunc endof 710 of sfx_sklatk endof
    0 swap
  endcase ;
: stop-attack false castattacking ! 0 castframes ! cast-info mi.seestate @ caststate ! ;
: F_CastTicker
  casttics 1-! casttics @ 0> if exit then
  false { stopped }
  caststate @ st-tics @ -1 = caststate @ st-next @ 0= or if
    castnum 1+! false castdeath ! castnum @ 17 = if 0 castnum ! then
    cast-info mi.seesound @ ?dup if snd0 then
    cast-info mi.seestate @ caststate ! 0 castframes !
  else
    caststate @ 154 = if stop-attack true to stopped
    else
      caststate @ st-next @ dup caststate ! castframes 1+!
      cast-sound ?dup if snd0 then
    then
  then
  stopped 0= if
    castframes @ 12 = if
      true castattacking !
      castonmelee @ if cast-info mi.meleestate @ else cast-info mi.missilestate @ then caststate !
      castonmelee @ 0= castonmelee !
      caststate @ 0= if castonmelee @ if cast-info mi.meleestate @ else cast-info mi.missilestate @ then caststate ! then
    then
    castattacking @ if castframes @ 24 = caststate @ cast-info mi.seestate @ = or if stop-attack then then
  then
  caststate @ st-tics @ dup -1 = if drop 15 then casttics ! ;
: F_CastResponder ( -- )   \ a key went down during the cast
  castdeath @ if exit then
  true castdeath ! cast-info mi.deathstate @ caststate ! caststate @ st-tics @ casttics !
  0 castframes ! false castattacking !
  cast-info mi.deathsound @ ?dup if snd0 then ;
: (F_Ticker)
  commercial? finalecount @ 50 > and if
    false 4 0 do i player# p.buttons @ or loop if
      gamemap @ 30 = if F_StartCast else ga_worlddone gameaction ! then then then
  finalecount 1+!
  finalestage @ 2 = if F_CastTicker exit then
  commercial? if exit then
  finalestage @ 0= finalecount @ finaletext 2@str nip 3 * 250 + > and if
    0 finalecount ! 1 finalestage ! -1 wipegamestate !
    gameepisode @ 3 = if mus_bunny 0 S_ChangeMusic then then ;
' (F_Ticker) is F_Ticker

: draw-flat-screen ( a u -- )
  W_GetNumForName lump-data { src }
  200 0 do 320 0 do src j 63 and 64 * + i 63 and + c@ screen j 320 * + i + c! loop loop ;
: F_TextWrite
  finaleflat 2@str draw-flat-screen
  10 10 { cx cy }
  finalecount @ 10 - 3 / 0 max { count }
  finaletext 2@str count min 0 ?do
    dup i + c@ { c }
    c 10 = if 10 to cx cy 11 + to cy else
      c char-patch ?dup if dup pw@ cx + 320 > if drop leave then
        dup pw@ >r cx cy rot V_DrawPatch cx r> + to cx
      else cx 4 + to cx then
    then
  loop drop ;
: F_DrawPatchCol { x patch col -- }
  patch 8 + col 4 * + sl@ patch + { c }
  begin c c@ $ff <> while
    screen x + c c@ 320 * + { dest }
    c 1+ c@ 0 ?do c 3 + i + c@ dest c! dest 320 + to dest loop
    c dup 1+ c@ + 4 + to c
  repeat ;
: F_BunnyScroll
  s" PFUB2" patch-named s" PFUB1" patch-named { p1 p2 }
  320 finalecount @ 230 - 2 s/ - 0 max 320 min { scrolled }
  320 0 do
    i scrolled + 320 < if i p1 i scrolled + F_DrawPatchCol else i p2 i scrolled + 320 - F_DrawPatchCol then
  loop
  finalecount @ 1130 < if exit then
  finalecount @ 1180 < if 108 68 s" END0" V_DrawPatchName 0 laststage ! exit then
  finalecount @ 1180 - 5 / 6 min { stage }
  stage laststage @ > if sfx_pistol snd0 stage laststage ! then
  108 68 s" END" stage 1 pnd V_DrawPatch ;
: F_CastDrawer
  10 bgflat 2 cells + 2@str patch-named 0 0 rot V_DrawPatch
  castnum @ 2* cells castorder + @ txt 2dup text-width 2/ 160 swap - 180 2swap draw-text
  caststate @ st-sprite @ caststate @ st-frame @ FF_FRAMEMASK and sprframe { fr }
  firstspritelump @ fr 1 cells + @ + patch@ 160 170 rot
  fr 9 cells + @ if V_DrawPatchFlipped else V_DrawPatch then ;
: (F_Drawer)
  finalestage @ 2 = if F_CastDrawer exit then
  finalestage @ 0= if F_TextWrite exit then
  gameepisode @ case
    1 of 0 0 gameversion @ exe_ultimate >= if s" CREDIT" else s" HELP2" then V_DrawPatchName endof
    2 of 0 0 s" VICTORY2" V_DrawPatchName endof
    3 of F_BunnyScroll endof
    4 of 0 0 s" ENDPIC" V_DrawPatchName endof
  endcase ;
' (F_Drawer) is F_Drawer
