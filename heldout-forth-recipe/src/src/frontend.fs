\ frontend.fs -- playable terminal front end: 24-bit colour half blocks and keyboard (BUILD priority 4)
\ Start with -term.  Keys: arrows/WASD move and turn, , . strafe, Ctrl-F or f fire, space/e use,
\ 1-7 weapons, Tab automap, p pause, Enter starts a new game on the title screen, q or Esc quits.

variable term-on false term-on !
2 value tsx 4 value tsy        \ pixels per character cell horizontally / per half-cell vertically*2
create outbuf 1024 1024 * allot
variable outp
: o, ( c -- ) outp @ c! outp 1+! ;
: os, ( a u -- ) tuck outp @ swap move outp +! ;
: on, ( n -- ) 0 <# #s #> os, ;
: esc[ 27 o, [char] [ o, ;
variable lastfg variable lastbg
: rgb@ ( pix -- rgb ) 3 * rgbpal + dup c@ 16 lshift over 1+ c@ 8 lshift or swap 2 + c@ or ;
: rgb, ( rgb -- ) dup 16 rshift on, [char] ; o, dup 8 rshift 255 and on, [char] ; o, 255 and on, ;
: term-present
  term-on @ 0= if exit then
  build-rgbpal
  outbuf outp ! esc[ s" H" os,
  -1 lastfg ! -1 lastbg !
  200 tsy / 0 ?do
    320 tsx / 0 ?do
      screen j tsy * 320 * + i tsx * + dup c@ rgb@ swap tsy 2/ 320 * + c@ rgb@ { fg bg }
      fg lastfg @ <> if esc[ s" 38;2;" os, fg rgb, [char] m o, fg lastfg ! then
      bg lastbg @ <> if esc[ s" 48;2;" os, bg rgb, [char] m o, bg lastbg ! then
      $E2 o, $96 o, $80 o,
    loop
    esc[ s" 0m" os, -1 lastfg ! -1 lastbg ! 13 o, 10 o,
  loop
  outbuf outp @ over - stdout write-file throw stdout flush-file throw ;

\ ---------- keyboard ----------
create held 16 cells allot  held 16 cells erase   \ tics left for each action
0 constant A-FWD 1 constant A-BACK 2 constant A-LEFT 3 constant A-RIGHT 4 constant A-SLEFT 5 constant A-SRIGHT
6 constant A-FIRE 7 constant A-USE 8 constant A-RUN 9 constant A-ZIN 10 constant A-ZOUT
variable pending-weapon 0 pending-weapon !
variable pending-pause 0 pending-pause !
defer automap-key ' noop is automap-key
: hold ( action -- ) 9 swap cells held + ! ;
: held? ( action -- f ) cells held + @ 0> ;
: start-game
  gamestate @ GS_DEMOSCREEN = demoplayback @ or if
    false demoplayback ! false singledemo !
    2 1 1 G_DeferedInitNew then ;
: term-key ( c -- )
  case
    [char] w of A-FWD hold endof [char] s of A-BACK hold endof
    [char] a of A-LEFT hold endof [char] d of A-RIGHT hold endof
    [char] , of A-SLEFT hold endof [char] . of A-SRIGHT hold endof
    [char] f of A-FIRE hold endof 6 of A-FIRE hold endof
    bl of A-USE hold endof [char] e of A-USE hold endof
    [char] p of true pending-pause ! endof
    9 of automap-key endof
    [char] = of A-ZIN hold endof [char] - of A-ZOUT hold endof
    [char] g of am-grid @ 0= am-grid ! endof
    [char] F of followplayer @ 0= followplayer ! MAXINT oldloc-x ! endof
    13 of start-game endof 10 of start-game endof
    [char] q of demorecording @ if G_StopRecording then I_Quit page 0 (bye) endof
    dup [char] 1 [char] 8 within if dup [char] 0 - pending-weapon ! then
  endcase ;
: read-keys
  begin key? while
    key dup 27 = if drop
      key? if key [char] [ = if key case
          [char] A of menuactive @ if 1001 M_Responder drop else A-FWD hold then endof
          [char] B of menuactive @ if 1002 M_Responder drop else A-BACK hold then endof
          [char] C of menuactive @ if 1004 M_Responder drop else A-RIGHT hold then endof
          [char] D of menuactive @ if 1003 M_Responder drop else A-LEFT hold then endof
        endcase then
      else 27 M_Responder drop then
    else menuactive @ if dup 10 = if drop 13 then M_Responder drop else term-key then then
  repeat ;
: term-input
  term-on @ 0= if exit then
  read-keys
  0 0 0 0 { fwd side turn buttons }
  A-FWD held? if fwd 25 + to fwd then A-BACK held? if fwd -25 + to fwd then
  A-LEFT held? if turn 640 + to turn then A-RIGHT held? if turn -640 + to turn then
  A-SLEFT held? if side -24 + to side then A-SRIGHT held? if side 24 + to side then
  A-FIRE held? if buttons BT_ATTACK + to buttons then
  A-USE held? if buttons BT_USE + to buttons then
  pending-weapon @ ?dup if 1- BT_WEAPONSHIFT lshift BT_CHANGE or buttons or to buttons 0 pending-weapon ! then
  pending-pause @ if BT_SPECIAL BTS_PAUSE or to buttons 0 pending-pause ! then
  A-ZIN held? if 66846 else A-ZOUT held? if 64250 else FRACUNIT then then am-zoom !
  fwd localcmd ! side localcmd cell+ ! turn localcmd 2 cells + ! buttons localcmd 3 cells + !
  16 0 do held i cells + dup @ 1- 0 max swap ! loop ;

: term-init
  s" -term" M_CheckParm 0= if exit then
  true term-on !
  s" -termscale" parm-value if str>num dup 2* to tsy to tsx then
  page ;
' term-present is frontend-present
' term-input is frontend-input
' term-init is extra-init
: (quit)
  demorecording @ if G_WriteDemoFile s" Demo " etype demorecord-name 2@ etype s"  recorded" etype ecr then
  wav-close ;
' (quit) is I_Quit
' (quit) is at-fatal
' am-toggle is automap-key
