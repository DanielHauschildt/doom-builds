\ input.fs - keys, ticcmd building, cheats, automap keys (chapters 01 sections 2 and 12, 10)
174 constant KEY_RIGHT 172 constant KEY_LEFT 173 constant KEY_UP 175 constant KEY_DOWN
27 constant KEY_ESC 13 constant KEY_ENTER 9 constant KEY_TAB 127 constant KEY_BACKSPACE 255 constant KEY_PAUSE
157 constant KEY_RCTRL 182 constant KEY_RSHIFT 184 constant KEY_ALT 186 constant KEY_F0
256 cell-array keydown  \ 0 = up, otherwise the time (ms) at which a key without release events expires
0 value turnheld 0 value sendpause 0 value autorun
: down? ( key -- f ) keydown swap th @ 0<> ;
: live-cmd { p -- }
  demoplayback if exit then
  0 p pl.forwardmove ! 0 p pl.sidemove ! 0 p pl.angleturn ! 0 p pl.buttons !
  p consoleplr <> if exit then
  KEY_RSHIFT down? autorun xor 0<> 1 and { speed } 0 0 0 0 { fwd side turn btn }
  KEY_ALT down? { strafe }
  KEY_RIGHT down? KEY_LEFT down? or if 1 +to turnheld else 0 to turnheld then
  strafe if speed if 40 else 24 then { sm } KEY_RIGHT down? if side sm + to side then KEY_LEFT down? if side sm - to side then
  else turnheld 6 < if 320 else speed if 1280 else 640 then then { tu }
    KEY_RIGHT down? if turn tu - to turn then KEY_LEFT down? if turn tu + to turn then then
  speed if 50 else 25 then speed if 40 else 24 then { fm sm }
  KEY_UP down? [char] w down? or if fwd fm + to fwd then KEY_DOWN down? [char] s down? or if fwd fm - to fwd then
  [char] . down? [char] d down? or if side sm + to side then [char] , down? [char] a down? or if side sm - to side then
  KEY_RCTRL down? [char] f down? or if btn BT_ATTACK or to btn then
  32 down? [char] e down? or if btn BT_USE or to btn then
  8 0 do [char] 1 i + down? if btn BT_CHANGE or i 3 lshift or to btn leave then loop
  fwd -50 max 50 min p pl.forwardmove ! side -50 max 50 min p pl.sidemove ! turn p pl.angleturn !
  sendpause if false to sendpause BT_SPECIAL 1 or to btn then btn p pl.buttons ! ;

\ ---- cheats ---- (a mismatching key restarts the sequence and is not tested again)
: cheat: ( "seq" nparams -- ) create , 0 , parse-name dup , here over allot swap move align ;  \ nparams pos len text
create cheatparm 2 allot
: cheat-key { c key -- f }
  c @ c 1 th @ c 2 th @ { np pos len }
  pos len >= if key cheatparm pos len - + c! pos 1+ to pos
  else c 3 th pos + c@ key = if pos 1+ to pos else 0 to pos then then
  pos len np + >= if 0 c 1 th ! true else pos c 1 th ! false then ;
0 cheat: c-god iddqd
0 cheat: c-fa idfa
0 cheat: c-kfa idkfa
2 cheat: c-mus idmus
0 cheat: c-spispopd idspispopd
0 cheat: c-clip idclip
1 cheat: c-beholdx idbehold
0 cheat: c-chop idchoppers
0 cheat: c-pos idmypos
2 cheat: c-clev idclev
0 cheat: c-iddt iddt
: msg ( a u -- ) consoleplr setmsg ;
: give-all { p -- } 200 p pl.armorpoints ! 2 p pl.armortype ! 9 0 do 1 p pl.weaponowned i th ! loop 4 0 do p pl.maxammo i th @ p pl.ammo i th ! loop ;
create posbuf 64 allot
: hexstr ( n -- a u ) u32 base @ >r hex 0 <# #s #> r> base ! ;
: position-msg
  0 to lnamelen posbuf 64 erase 0 { n }
  consoleplr pl.mo @ { m }
  s" ang=0x" posbuf swap move 6 to n
  m mo.angle @ hexstr dup >r posbuf n + swap move n r> + to n
  s" ;x,y=(0x" dup >r posbuf n + swap move n r> + to n
  m mo.x @ hexstr dup >r posbuf n + swap move n r> + to n
  s" ,0x" dup >r posbuf n + swap move n r> + to n
  m mo.y @ hexstr dup >r posbuf n + swap move n r> + to n
  [char] ) posbuf n + c! posbuf n 1+ msg ;
: behold { p c -- }
  s" vsiral" drop 6 0 do dup i + c@ c = if
    p pl.powers i th { a } a @ 0= if p i GivePower drop else i pw_strength = if 0 else 1 then a ! then
    s" STSTR_BEHOLDX" msg leave then loop drop ;
: clev cheatparm c@ 48 - cheatparm 1+ c@ 48 - { a b }
  gamemode commercial = if 1 a 10 * b + else a b then { ep mp }
  ep 1 < mp 1 < or if exit then
  gamemode case retail of 4 9 endof registered of 3 9 endof shareware of 1 9 endof drop 1 34 0 endcase { me mm }
  ep me > mp mm > or if exit then
  s" STSTR_CLEV" msg gameskill ep mp G_DeferedInitNew ;
: cheats { key -- }
  consoleplr { p }
  netgame 0= if
    c-god key cheat-key if p pl.cheats dup @ CF_GODMODE xor dup rot ! CF_GODMODE and if
        100 p pl.health ! p pl.mo @ ?dup if 100 swap mo.health ! then s" STSTR_DQDON" else s" STSTR_DQDOFF" then msg
    else c-fa key cheat-key if p give-all s" STSTR_FAADDED" msg
    else c-kfa key cheat-key if p give-all 6 0 do 1 p pl.cards i th ! loop s" STSTR_KFAADDED" msg
    else c-mus key cheat-key if s" STSTR_MUS" msg
    else c-spispopd key cheat-key dup 0= if drop c-clip key cheat-key then if
        p pl.cheats dup @ CF_NOCLIP xor dup rot ! CF_NOCLIP and if s" STSTR_NCON" else s" STSTR_NCOFF" then msg
    then then then then then
    c-beholdx key cheat-key if p cheatparm c@ behold then
    c-chop key cheat-key if 1 p pl.weaponowned wp_chainsaw th ! 1 p pl.powers pw_invulnerability th ! s" STSTR_CHOPPERS" msg
    else c-pos key cheat-key if position-msg then then
  then
  c-clev key cheat-key if clev then ;

\ ---- automap keys ----
create markbuf 40 allot
: mark-msg s" AMSTR_MARKEDSPOT" $$ { a u } a markbuf u move 32 markbuf u + c! marknum 48 + markbuf u 1+ + c! markbuf u 2 + msg ;
: am-key { key -- eaten }
  automapactive 0= if key KEY_TAB = if AM_Start false to viewactive true else false then exit then
  true key case
    KEY_RIGHT of followplayer if drop false else 4 FTOM to pan_x then endof
    KEY_LEFT of followplayer if drop false else 4 FTOM negate to pan_x then endof
    KEY_UP of followplayer if drop false else 4 FTOM to pan_y then endof
    KEY_DOWN of followplayer if drop false else 4 FTOM negate to pan_y then endof
    [char] - of 64250 to mtof_zoom 66846 to ftom_zoom endof
    [char] = of 66846 to mtof_zoom 64250 to ftom_zoom endof
    KEY_TAB of false to bigstate true to viewactive AM_Stop endof
    [char] 0 of bigstate 0= dup to bigstate if saveScale minOut else restoreScale then endof
    [char] f of followplayer 0= to followplayer MAXINT to oldloc_x followplayer if s" AMSTR_FOLLOWON" else s" AMSTR_FOLLOWOFF" then msg endof
    [char] g of am-grid 0= to am-grid am-grid if s" AMSTR_GRIDON" else s" AMSTR_GRIDOFF" then msg endof
    [char] m of mark-msg m_x m_w 2 c/ +w mark_x marknum th ! m_y m_h 2 c/ +w mark_y marknum th ! marknum 1+ 10 mod to marknum endof
    [char] c of clear-marks s" AMSTR_MARKSCLEARED" msg endof
    nip false swap endcase
  deathmatch 0= if c-iddt key cheat-key if drop false am-cheat 1+ 3 mod to am-cheat then then ;
: am-keyup { key -- }
  key KEY_RIGHT = key KEY_LEFT = or if followplayer 0= if 0 to pan_x then then
  key KEY_UP = key KEY_DOWN = or if followplayer 0= if 0 to pan_y then then
  key [char] - = key [char] = = or if FRACUNIT to mtof_zoom FRACUNIT to ftom_zoom then ;
