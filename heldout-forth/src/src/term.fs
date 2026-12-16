\ term.fs - playable front end in a text terminal: 24-bit colour half blocks, raw keyboard input
\ One character cell shows two pixels (upper half block), so the picture is scaled to the terminal size.
0 value tcols 0 value trows 0 value out 0 value outlen
create rgbcache 256 4 * allot
: o ( a u -- ) dup >r out outlen + swap move r> +to outlen ;
: oc1 ( c -- ) out outlen + c! 1 +to outlen ;
: odec ( n -- ) dup 100 >= if 100 /mod 48 + oc1 10 /mod 48 + oc1 48 + oc1 else dup 10 >= if 10 /mod 48 + oc1 48 + oc1 else 48 + oc1 then then ;
: ocolor ( pal -- ) 3 * palrgb + dup c@ odec [char] ; oc1 dup 1+ c@ odec [char] ; oc1 2 + c@ odec [char] m oc1 ;
0 value truecolor-fg 0 value truecolor-bg
: esc$ ( a u -- ) 27 oc1 o ;
: term-flush out outlen stdout write-file drop 0 to outlen stdout flush-file drop ;
: term-size form to tcols to trows tcols 320 min 20 max to tcols trows 1- 100 min 5 max to trows ;
: pixel ( x y -- pal ) 200 * trows 2* / 320 * swap 320 * tcols / + 0 screen + c@ ;
: term-show
  0 to outlen s" [H" esc$ -1 -1 { fg bg }
  trows 0 do
    tcols 0 do i j 2* pixel i j 2* 1+ pixel { u d }
      u fg <> if s" [38;2;" esc$ u ocolor u to fg then
      d bg <> if s" [48;2;" esc$ d ocolor d to bg then
      $E2 oc1 $96 oc1 $80 oc1 loop
    s" [0m" esc$ -1 to fg -1 to bg i 1+ trows < if 13 oc1 10 oc1 then loop
  term-flush ;
: term-on term-size trows tcols * 48 * 4096 + xalloc to out
  s" [?1049h" esc$ s" [?25l" esc$ s" [2J" esc$ s" [>11u" esc$ term-flush ;   \ 11u: ask for key release events (kitty protocol)
: term-off s" [<u" esc$ s" [?25h" esc$ s" [0m" esc$ s" [?1049l" esc$ term-flush ;

\ ---- keyboard ----
false value has-release
: now-ms ( -- ms ) utime drop 1000 / ;
: hold-ms ( key -- ms ) dup KEY_LEFT = swap KEY_RIGHT = or if 130 else 350 then ;
: key-press { k -- }
  k menu-key if exit then
  gamestate GS_LEVEL <> demoplayback or menuactive 0= and singledemo 0= and gameaction ga_nothing = and
  gamestate GS_INTERMISSION <> and gamestate GS_FINALE <> and if start-menu sfx_swtchn ui-sfx exit then
  gamestate GS_LEVEL = if k cheats k am-key if exit then then
  gamestate GS_FINALE = finalestage 2 = and if cast-key exit then
  k KEY_PAUSE = k [char] p = or if true to sendpause exit then
  k [char] r = if autorun 0= to autorun exit then
  k 256 u< if has-release if -1 else now-ms k hold-ms + then keydown k th ! then ;
: key-release ( k -- ) dup am-keyup dup 256 u< if 0 keydown rot th ! else drop then ;
: expire-keys has-release 0= if now-ms 256 0 do keydown i th { c } c @ 0<> c @ 2 pick < and if 0 c ! i am-keyup then loop drop then ;
create csi 16 cells allot 0 value csin 0 value csisub
: next-byte ( -- c | -1 ) key? if key else -1 then ;
: code>key ( n -- k ) \ kitty key codes
  case 57441 of KEY_RSHIFT endof 57447 of KEY_RSHIFT endof 57442 of KEY_RCTRL endof 57448 of KEY_RCTRL endof
    57443 of KEY_ALT endof 57449 of KEY_ALT endof 8 of KEY_BACKSPACE endof 57362 of KEY_PAUSE endof dup endcase ;
: tilde>key ( n -- k ) case 11 of 1 fkey endof 12 of 2 fkey endof 13 of 3 fkey endof 14 of 4 fkey endof 15 of 5 fkey endof
    17 of 6 fkey endof 18 of 7 fkey endof 19 of 8 fkey endof 20 of 9 fkey endof 21 of 10 fkey endof 23 of 11 fkey endof drop 0 0 endcase ;
: final>key ( c -- k ) case
    [char] A of KEY_UP endof [char] B of KEY_DOWN endof [char] C of KEY_RIGHT endof [char] D of KEY_LEFT endof
    [char] P of 1 fkey endof [char] Q of 2 fkey endof [char] R of 3 fkey endof [char] S of 4 fkey endof
    [char] u of csi @ code>key endof [char] ~ of csi @ tilde>key endof drop 0 0 endcase ;
\ parse "ESC [ n ; mods : event X"; event 3 is a key release
: parse-csi
  csi 16 cells erase 0 0 0 { n sub event }
  begin next-byte dup -1 = if drop exit then { c }
    c [char] 0 >= c [char] 9 <= and if
      sub 0= if csi n th dup @ 10 * c 48 - + swap ! else n 1 = sub 1 = and if event 10 * c 48 - + to event then then true
    else c [char] ; = if n 1+ 15 min to n 0 to sub true else c [char] : = if sub 1+ to sub true else false then then then
    if false else c final>key { k }
      event if true to has-release then
      k if event 3 = if k key-release else k key-press then then true then until ;
: escape-seq
  next-byte case
    -1 of KEY_ESC key-press endof
    [char] [ of parse-csi endof
    [char] O of next-byte final>key ?dup if key-press then endof
    KEY_ESC key-press endcase ;
: poll-keys
  begin key? while key { c }
    c 27 = if escape-seq else c case 10 of KEY_ENTER endof 8 of KEY_BACKSPACE endof dup endcase
      dup 3 = if drop quit-game then dup [char] A >= over [char] Z <= and if 32 + then key-press then repeat expire-keys ;

\ ---- melt ----
: melt-step ( -- done? )
  true 160 0 do wipey i th { y }
    y @ 0< if y 1+! drop false else y @ 200 < if drop false
      y @ 16 < if y @ 1+ else 8 then y @ + 200 min y !
      y @ 0 ?do 3 screen i 320 * + j 2* + uw@ 0 screen i 320 * + j 2* + w! loop
      200 y @ ?do 2 screen i y @ - 320 * + j 2* + uw@ 0 screen i 320 * + j 2* + w! loop then then loop ;
0 value tictime  \ microsecond clock of the next tic
28571 constant USTIC
: now-us ( -- us ) utime drop ;
: melt
  0 screen 3 screen SCREENSIZE move 2 screen 0 screen SCREENSIZE move
  begin melt-step term-show begin now-us tictime < while 1 ms repeat USTIC +to tictime until
  3 screen 0 screen SCREENSIZE move now-us to tictime ;
: run-interactive
  ['] live-cmd is get-netcmd ['] melt is do-wipe
  term-on now-us to tictime
  begin
    poll-keys
    begin now-us tictime < while 1 ms repeat
    5 begin now-us tictime >= over 0> and while
      advancedemo if D_DoAdvanceDemo then M_Ticker tic USTIC +to tictime 1- repeat
    0= if now-us to tictime then
    S_UpdateSounds D_Display term-show
  again ;
