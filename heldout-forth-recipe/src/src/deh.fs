\ deh.fs -- the DEHACKED subset of spec 15

: str-copy ( a u -- a2 u ) dup 1 max allocate throw swap 2dup 2>r move 2r> ;
: str, ( a u -- ) str-copy swap , , ;

\ cheat codes: name(2) original(2) current(2)
17 constant NUMCHEATS
create cheat-tab
s" Change music" str, s" idmus" str, s" idmus" str,
s" Chainsaw" str, s" idchoppers" str, s" idchoppers" str,
s" God mode" str, s" iddqd" str, s" iddqd" str,
s" Ammo & Keys" str, s" idkfa" str, s" idkfa" str,
s" Ammo" str, s" idfa" str, s" idfa" str,
s" No Clipping 1" str, s" idspispopd" str, s" idspispopd" str,
s" No Clipping 2" str, s" idclip" str, s" idclip" str,
s" Invincibility" str, s" idbeholdv" str, s" idbeholdv" str,
s" Berserk" str, s" idbeholds" str, s" idbeholds" str,
s" Invisibility" str, s" idbeholdi" str, s" idbeholdi" str,
s" Radiation Suit" str, s" idbeholdr" str, s" idbeholdr" str,
s" Auto-map" str, s" idbeholda" str, s" idbeholda" str,
s" Lite-Amp Goggles" str, s" idbeholdl" str, s" idbeholdl" str,
s" BEHOLD menu" str, s" idbehold" str, s" idbehold" str,
s" Level Warp" str, s" idclev" str, s" idclev" str,
s" Player Position" str, s" idmypos" str, s" idmypos" str,
s" Map cheat" str, s" iddt" str, s" iddt" str,
: cheat# ( i -- rec ) 6 * cells cheat-tab + ;
: cheat-code ( i -- a u ) cheat# 4 cells + 2@str ;

\ finale backgrounds that a patch may change: name(2) value(2)
create bgflat-tab
s" BGFLATE1" str, s" FLOOR4_8" str,  s" BGFLATE2" str, s" SFLR6_1" str,
s" BGFLATE3" str, s" MFLR8_4" str,   s" BGFLATE4" str, s" MFLR8_3" str,
s" BGFLAT06" str, s" SLIME16" str,   s" BGFLAT11" str, s" RROCK14" str,
s" BGFLAT20" str, s" RROCK07" str,   s" BGFLAT30" str, s" RROCK17" str,
s" BGFLAT15" str, s" RROCK13" str,   s" BGFLAT31" str, s" RROCK19" str,
s" BGCASTCALL" str, s" BOSSBACK" str,
11 constant NUMBGFLATS
: bgflat ( i -- rec ) 4 cells * bgflat-tab + ;
: bgflat-value ( a u -- a' u' ) \ look up by name
  NUMBGFLATS 0 do 2dup i bgflat 2@str str= if 2drop i bgflat 2 cells + 2@str unloop exit then loop ;

variable nocheats
variable deh-p variable deh-end
create deh-line 4096 allot variable deh-len
variable allow-strings

: deh-getc ( -- c | -1 ) deh-p @ deh-end @ >= if -1 exit then deh-p @ c@ deh-p 1+! ;
\ raw line: strip CR before LF, drop NULs; returns false at end of data
: deh-rawline ( -- f )
  0 deh-len ! deh-p @ deh-end @ >= if false exit then
  begin deh-getc dup -1 <> over 10 <> and while
    dup 0<> over 13 <> and if deh-line deh-len @ + c! deh-len 1+! else
      dup 13 = if deh-p @ deh-end @ < if deh-p @ c@ 10 <> if deh-line deh-len @ + c! deh-len 1+! else drop then else drop then
      else drop then then
  repeat drop true ;
: deh-text ( -- a u ) deh-line deh-len @ ;
: skip-ws ( a u -- a' u' ) begin dup while over c@ bl <= while 1 /string repeat then ;
: trim-end ( a u -- a u' ) begin dup while 2dup + 1- c@ bl <= while 1- repeat then ;
: trim ( a u -- a' u' ) skip-ws trim-end ;
: first-word ( a u -- a u w wl ) skip-ws 2dup 2dup bl scan nip - ;
: split= ( a u -- name nl value vl true | false )
  2dup [char] = scan dup 0= if 2drop 2drop false exit then
  ( a u a2 u2 ) 2swap drop 2 pick over - trim 2swap 1 /string trim true ;
: deh-number ( a u -- n )
  0 0 { a u neg acc }
  u if a c@ [char] - = if a u 1 /string to u to a true to neg
    else a c@ [char] + = if a u 1 /string to u to a then then then
  begin u if a c@ [char] 0 - 0 10 within else false then while
    acc 10 * a c@ [char] 0 - + to acc a u 1 /string to u to a repeat
  neg if acc negate else acc then ;

\ backslash handling for text blocks: returns the processed line in deh-line, reading continuation lines
create deh-out 8192 allot variable deh-outlen
: out-c ( c -- ) deh-out deh-outlen @ + c! deh-outlen 1+! ;
: process-text-line ( -- )
  0 deh-outlen !
  begin
    false { more }
    deh-text { a u }
    0 { i }
    begin i u < while
      a i + c@ [char] \ = if
        i 1+ u = if true to more u to i else
          a i 1+ + c@ dup [char] n = if drop 10 then out-c i 2 + to i then
      else a i + c@ out-c i 1+ to i then
    repeat
    more
  while
    deh-rawline 0= if deh-out deh-line deh-outlen @ move deh-outlen @ deh-len ! exit then
    deh-text skip-ws dup >r deh-line swap move r> deh-len !
  repeat
  deh-out deh-line deh-outlen @ move deh-outlen @ deh-len ! ;

\ ---- blocks ----
0 constant B_NONE 1 constant B_FRAME 2 constant B_TEXT 3 constant B_CHEAT 4 constant B_SKIP
variable block variable frame#
variable deh-error

: frame-line ( name nl value vl -- )
  deh-number { v } { n nl }
  frame# @ 0< if exit then
  frame# @ 966 = if
    0 wi { w }
    n nl s" Duration" istr= if v w wi.ammo ! exit then
    n nl s" Codep frame" istr= if v w wi.upstate ! exit then
    n nl s" Next frame" istr= if v w wi.downstate ! exit then
    n nl s" Unknown 1" istr= if v w wi.readystate ! exit then
    n nl s" Unknown 2" istr= if v w wi.atkstate ! exit then
    true deh-error ! exit then
  frame# @ { st }
  n nl s" Sprite number" istr= if v st st-sprite ! exit then
  n nl s" Sprite subnumber" istr= if v st st-frame ! exit then
  n nl s" Duration" istr= if v st st-tics ! exit then
  n nl s" Next frame" istr= if v st st-next ! exit then
  n nl s" Unknown 1" istr= if v st st-misc1 ! exit then
  n nl s" Unknown 2" istr= if v st st-misc2 ! exit then ;

\ texts: patch name exact; replace that text and every text with the same English wording
create orig-texts NUMTEXTS 2* cells allot
: save-orig-texts NUMTEXTS 0 do i 4 * cells texts-tab + 2@str i 2* cells orig-texts + 2! loop ;
save-orig-texts
: orig-text ( i -- a u ) 2* cells orig-texts + 2@ ;
: count-pct ( a u -- n-s n-other )
  0 0 2swap begin dup 1 > while
    over c@ [char] % = if over 1+ c@ [char] s = if 2swap swap 1+ swap 2swap else 2swap 1+ 2swap then 2 /string
    else 1 /string then
  repeat 2drop ;
: text-line ( name nl value vl -- )
  2swap { n nl } str-copy { v vl }
  n nl s" D_CDROM" str= if exit then
  NUMBGFLATS 0 do n nl i bgflat 2@str str= if v vl i bgflat 2 cells + 2!str unloop exit then loop
  NUMTEXTS 0 do
    i 4 * cells texts-tab + 2 cells + 2@str n nl str= if
      i T:ask-quicksave = i T:ask-quickload = or if
        v vl count-pct { ns no } ns 1 > no 0> or if unloop exit then then
      i orig-text { oa ol }
      NUMTEXTS 0 do i orig-text oa ol str= if v vl i 4 * cells texts-tab + 2!str then loop
      unloop exit
    then
  loop ;

: cheat-line ( name nl value vl -- )
  nocheats @ if 2drop 2drop exit then
  2swap { n nl } { v vl }
  NUMCHEATS 0 do
    i cheat# 2@str n nl istr= if
      i cheat# 2 cells + 2@str nip { olen }
      v vl 2dup 255 scan nip - vl min olen min to vl drop
      v vl str-copy i cheat# 4 cells + 2!str
      unloop exit then
  loop ;

: deh-block-start ( a u -- ) \ a u = trimmed line
  first-word { w wl }
  w wl s" Frame" istr= if
    B_FRAME block !
    w wl s" Frame" str= 0= if -1 frame# ! exit then
    wl /string skip-ws dup 0= if 2drop -1 frame# ! exit then
    2dup deh-number dup 0 967 within 0= if drop 2drop -1 frame# ! exit then
    >r 2drop r> frame# ! exit then
  w wl s" [STRINGS]" istr= allow-strings @ and if 2drop B_TEXT block ! exit then
  w wl s" Cheat" istr= if 2drop B_CHEAT block ! exit then
  w wl s" Thing" istr= w wl s" Weapon" istr= or w wl s" Ammo" istr= or w wl s" Misc" istr= or
  w wl s" Sound" istr= or w wl s" Text" istr= or w wl s" Pointer" istr= or if 2drop B_SKIP block ! exit then
  2drop ;

: apply-deh ( addr size -- )
  over + deh-end ! deh-p !
  false allow-strings ! B_NONE block ! false deh-error !
  deh-rawline 0= if exit then
  deh-text s" Patch File for DeHackEd v3.0" str= deh-text s" Patch File for DeHackEd v2.3" str= or 0= if exit then
  begin deh-rawline deh-error @ 0= and while
    block @ B_TEXT = if process-text-line then
    deh-text skip-ws { a u }
    u 0= if B_NONE block !
    else a c@ [char] # = if
        a u s" *allow-extended-strings*" search nip nip if true allow-strings ! then
    else block @ B_NONE = if a u trim deh-block-start
    else a u split= if
        block @ case
          B_FRAME of frame-line endof
          B_TEXT of text-line endof
          B_CHEAT of cheat-line endof
          >r 2drop 2drop r>
        endcase
    then then then then
  repeat ;
