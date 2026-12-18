\ d_main.fs -- command line, startup, main loop

\ ---------- arguments ----------
100 constant MAXARGS
create argv-tab MAXARGS 2* cells allot variable argc 0 argc !
: add-arg ( a u -- ) argc @ MAXARGS >= if s" Too many arguments" fatal then
  str-copy argc @ 2* cells argv-tab + 2! argc 1+! ;
: arg ( i -- a u ) 2* cells argv-tab + 2@ ;

\ response files: @name and -response <file>
: add-words-from ( a u -- )
  2dup slurp 0= if s" No such response file: " 2swap s+ fatal then 2swap 2drop { buf size }
  0 { i }
  begin
    begin i size < if buf i + c@ bl <= else false then while i 1+ to i repeat
    i size <
  while
    buf i + c@ [char] " = if
      i 1+ to i i { st }
      begin i size < if buf i + c@ [char] " <> else false then while i 1+ to i repeat
      i size >= if s" Unclosed quote in response file" fatal then
      buf st + i st - add-arg i 1+ to i
    else
      i { st }
      begin i size < if buf i + c@ bl > else false then while i 1+ to i repeat
      buf st + i st - add-arg
    then
  repeat ;
: collect-args
  begin next-arg dup while
    over c@ [char] @ = if 1 /string add-words-from
    else 2dup s" -response" istr= if 2drop next-arg dup if add-words-from else 2drop then
    else add-arg then then
  repeat 2drop ;

: M_CheckParm ( a u -- i | 0 )  \ index+1 of the first occurrence
  argc @ 0 ?do 2dup i arg istr= if 2drop i 1+ unloop exit then loop 2drop 0 ;
: parm-value ( a u -- a' u' true | false ) \ value after the option
  M_CheckParm dup 0= if drop false exit then
  dup argc @ >= if drop false exit then arg true ;

\ ---------- identification (spec 16) ----------
: has-lump? ( a u -- f ) W_CheckNumForName 0>= ;
: has-lump-not-first? ( a u -- f ) W_CheckNumForName 0> ;
variable doom2-game
: demo-version ( a u -- v | -1 )
  W_CheckNumForName dup 0> 0= if drop -1 exit then
  lump-data c@ case
    109 of 6 endof 108 of 5 endof 107 of 4 endof 106 of 3 endof
    dup 5 < ?of 0 endof
    -1 swap
  endcase ;
create iwadpath 512 allot variable iwadpath-len
: lower-basename ( a u -- a' u' ) basename str-copy 2dup 0 ?do dup i + c@ dup [char] A [char] Z 1+ within if 32 + then over i + c! loop drop ;
: identify ( iwad-a iwad-u -- )
  lower-basename { a u }
  2 doom2-game !
  a u s" doom2.wad" str= a u s" doom2f.wad" str= or a u s" freedoom2.wad" str= or a u s" freedm.wad" str= or
  a u s" plutonia.wad" str= or a u s" tnt.wad" str= or if true doom2-game ! then
  a u s" doom.wad" str= a u s" doom1.wad" str= or a u s" freedoom1.wad" str= or a u s" chex.wad" str= or if false doom2-game ! then
  doom2-game @ 2 = if
    numlumps @ 0 ?do
      i lump-key s" MAP01" name>key = if true doom2-game ! leave then
      i lump-key s" E1M1" name>key = if false doom2-game ! leave then
    loop
    doom2-game @ 2 = if s" Unknown or invalid IWAD file." fatal then
  then
  doom2-game @ if commercial
  else s" E4M1" has-lump-not-first? if retail else s" E3M1" has-lump-not-first? if registered else shareware then then then
  gamemode !
  \ version
  doom2-game @ 0= gamemode @ retail = and if exe_ultimate gameversion ! else
    exe_doom_1_9 gameversion !
    s" DEMO1" demo-version dup 0< if drop s" DEMO2" demo-version then
    dup 0< if drop s" DEMO3" demo-version then
    dup 0>= if gameversion ! else drop then
  then ;
\ version names (spec 16.1)
: version-by-name ( a u -- n )
  2dup s" 1.2" str= if 2drop 0 exit then
  2dup s" 1.666" str= if 2drop 3 exit then
  2dup s" 1.7" str= if 2drop 4 exit then
  2dup s" 1.8" str= if 2drop 5 exit then
  2dup s" 1.9" str= if 2drop 6 exit then
  2dup s" ultimate" str= if 2drop 8 exit then
  2dup s" final" str= if 2drop 9 exit then
  2dup s" final2" str= if 2drop 10 exit then
  2dup s" hacx" str= if 2drop 7 exit then
  2dup s" chex" str= if 2drop 11 exit then
  s" Supported game versions: 1.2 1.666 1.7 1.8 1.9 ultimate final final2 hacx chex" etype ecr
  s" Unknown game version " 2swap s+ fatal 0 ;

\ ---------- state hash (for checking) ----------
variable hashv
: h+ ( n -- ) $ffffffff and hashv @ 31 * + $ffffffff and hashv ! ;
: state-hash ( -- n )
  17 hashv !
  prndindex @ h+ leveltime @ h+
  thinkercap th.next @ begin dup thinkercap <> while
    dup is-mobj-thinker? if { m }
      m m.type @ h+ m m.x @ h+ m m.y @ h+ m m.z @ h+ m m.angle @ h+ m m.momx @ h+ m m.momy @ h+
      m m.momz @ h+ m m.health @ h+ m m.state @ h+ m m.tics @ h+ m m.flags @ h+ m m.movedir @ h+ m
    then th.next @ repeat drop
  numsectors @ 0 ?do i sector# dup sec.floorheight @ h+ dup sec.ceilingheight @ h+ sec.lightlevel @ h+ loop
  4 0 do i ingame? if i player# dup p.health @ h+ dup p.armorpoints @ h+ dup p.readyweapon @ h+
      4 0 do i over p.ammo# @ h+ loop drop then loop
  hashv @ ;
variable tichash variable dumpat -1 dumpat !
: (hash-report)
  s" gametic " etype gametic @ n>str etype s"  leveltime " etype leveltime @ n>str etype
  s"  map " etype gameepisode @ n>str etype s" ." etype gamemap @ n>str etype
  s"  prnd " etype prndindex @ n>str etype
  s"  hash " etype state-hash hex n>str decimal etype ecr
  4 0 do i ingame? if s"   player " etype i n>str etype i player# { p }
      s"  health " etype p p.health @ n>str etype
      s"  kills " etype p p.killcount @ n>str etype
      s"  items " etype p p.itemcount @ n>str etype
      s"  secrets " etype p p.secretcount @ n>str etype
      p p.mo @ ?dup if s"  pos " etype dup m.x @ 16 sar n>str etype s" ," etype m.y @ 16 sar n>str etype then
      s"  state " etype p p.playerstate @ n>str etype ecr then loop ;
' (hash-report) is hash-report

\ ---------- startup ----------
variable startskill variable startepisode variable startmap variable autostart
variable nodeh
: digit-of ( a u -- n ) drop c@ [char] 0 - ;
: str>num ( a u -- n ) deh-number ;

defer frontend-init ' noop is frontend-init
defer frontend-frame ' noop is frontend-frame   \ called after each group of tics
defer frontend-input ' noop is frontend-input   \ builds localcmd

: find-iwad ( -- a u )
  s" -iwad" parm-value if
    2dup file-exists? if exit then
    basename 2dup file-exists? if exit then
    s" Game file not found: " 2swap s+ fatal then
  s" doom2.wad plutonia.wad tnt.wad doom.wad doom1.wad doom2f.wad chex.wad hacx.wad freedoom2.wad freedoom1.wad freedm.wad"
  begin dup while
    bl skip 2dup bl scan 2dup 2>r nip - 2dup file-exists? if 2r> 2drop exit then 2drop 2r>
  repeat 2drop
  s" Game mode indeterminate. No IWAD file found." fatal 0 0 ;

: D_DoomMain
  collect-args
  find-iwad 2dup W_AddFile identify
  s" -gameversion" parm-value if version-by-name gameversion ! then
  gameversion @ exe_ultimate < gamemode @ retail = and if registered gamemode ! then
  gameversion @ exe_ultimate >= ultimate-bounce !
  \ patches
  s" -nodeh" M_CheckParm 0= if
    s" -nocheats" M_CheckParm 0<> nocheats !
    s" FREEDOOM" has-lump? if s" DEHACKED" W_CheckNumForName dup 0>= if
        dup lump-data swap lump-size apply-deh else drop then then
  then
  \ added files
  s" -file" M_CheckParm ?dup if
    begin dup argc @ < if dup arg drop c@ [char] - <> else false then while
      dup arg W_AddFile 1+ repeat drop then
  R_InitTextureNames R_InitFlatNames P_InitSwitchList P_InitPicAnims init-translations init-dummy-sector
  s" -nomonsters" M_CheckParm 0<> nomonsters !
  s" -respawn" M_CheckParm 0<> respawnparm !
  s" -fast" M_CheckParm 0<> fastparm !
  s" -solo-net" M_CheckParm if true netgame ! true solonet ! then
  s" -deathmatch" M_CheckParm if 1 deathmatch ! then
  s" -altdeath" M_CheckParm if gameversion @ 0= if 1 else 2 then deathmatch ! then
  s" -timer" parm-value if str>num timelimit ! then
  s" -avg" M_CheckParm if 20 timelimit ! then
  s" -nodraw" M_CheckParm 0<> nodrawers !
  2 startskill ! 1 startepisode ! 1 startmap ! false autostart !
  s" -skill" parm-value if digit-of 1- startskill ! true autostart ! then
  s" -episode" parm-value if digit-of startepisode ! 1 startmap ! true autostart ! then
  s" -warp" M_CheckParm ?dup if dup argc @ < if
      commercial? if dup arg str>num startmap !
      else dup arg digit-of startepisode !
        dup 1+ argc @ < if dup 1+ arg drop c@ [char] - <> if dup 1+ arg digit-of startmap ! else 1 startmap ! then
        else 1 startmap ! then then
      true autostart ! then drop then
  s" -maxdemo" parm-value if str>num 1024 * maxdemo ! then
  frontend-init
  s" -record" parm-value if G_RecordDemo true autostart ! then
  s" -playdemo" parm-value if
    2dup 2dup s" .lmp" s+ { a u a2 u2 }
    a u dup 4 > if 2dup + 4 - 4 s" .lmp" istr= else false then if 2drop a u else 2drop a2 u2 then
    2dup file-exists? if 2dup W_AddFile basename 2dup [char] . scan nip - else 2drop a u then
    G_DeferedPlayDemo true singledemo !
  then
  s" -timedemo" parm-value if
    2dup 2dup s" .lmp" s+ { a u a2 u2 }
    a u dup 4 > if 2dup + 4 - 4 s" .lmp" istr= else false then if 2drop a u else 2drop a2 u2 then
    2dup file-exists? if 2dup W_AddFile basename 2dup [char] . scan nip - else 2drop a u then
    G_DeferedPlayDemo true singledemo ! true timingdemo !
  then
  s" -tichash" M_CheckParm 0<> tichash !
  s" -dumpat" parm-value if str>num dumpat ! true tichash ! then
  gameaction @ ga_playdemo <> if
    autostart @ netgame @ or if startskill @ startepisode @ startmap @ G_InitNew else D_StartTitle then
  then ;

variable maketic
: D_DoomLoop
  demorecording @ if G_BeginRecording then
  timingdemo @ if
    begin frontend-input run-tic tichash @ if hash-report then nodrawers @ 0= if frontend-frame then again
  then
  I_GetTime { last }
  begin
    I_GetTime { now }
    now last > if
      now last - 3 min 0 ?do frontend-input run-tic tichash @ if hash-report then loop
      now to last
      nodrawers @ 0= if frontend-frame then
    else 2 ms then
  again ;

: main D_DoomMain D_DoomLoop ;

: dump-near ( -- )
  0 player# p.mo @ { pm }
  s" --- tic " etype gametic @ n>str etype ecr
  thinkercap th.next @ begin dup thinkercap <> while
    dup is-mobj-thinker? if { m }
      m m.x @ pm m.x @ - w32 abs32 400 units < m m.y @ pm m.y @ - w32 abs32 400 units < and if
        s"  type " etype m m.type @ n>str etype s"  x " etype m m.x @ 16 sar n>str etype s"  y " etype m m.y @ 16 sar n>str etype
        s"  z " etype m m.z @ 16 sar n>str etype s"  hp " etype m m.health @ n>str etype s"  st " etype m m.state @ n>str etype
        s"  tics " etype m m.tics @ n>str etype s"  ang " etype m m.angle @ 24 rshift n>str etype
        s"  fl " etype m m.flags @ hex n>str decimal etype s"  tgt " etype m m.target @ 0<> n>str etype ecr then m
    then th.next @ repeat drop ;
: (hash-report2) (hash-report) gametic @ dumpat @ 1- = if dump-near then ;
' (hash-report2) is hash-report
