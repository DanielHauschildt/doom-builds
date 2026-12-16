\ base.fs - 32-bit arithmetic on 64-bit cells, structs, tables, RNG
\ Convention: every int32 value lives sign-extended in a cell; angles (uint32)
\ live zero-extended.  Macros are immediate words that compile inline code.

variable s32tmp  0 s32tmp !
: s32 ]] s32tmp l! s32tmp sl@ [[ ; immediate          \ wrap to signed 32
: u32 ]] $ffffffff and [[ ; immediate                  \ wrap to unsigned 32
: +w ]] + s32 [[ ; immediate
: -w ]] - s32 [[ ; immediate
: *w ]] * s32 [[ ; immediate
: +a ]] + u32 [[ ; immediate                           \ angle add / sub
: -a ]] - u32 [[ ; immediate
: sra ]] rshift s32 [[ ; immediate                     \ arithmetic shift of an int32
: negw ]] negate s32 [[ ; immediate
: fmul ]] * 16 rshift s32 [[ ; immediate               \ FixedMul
: i>s32 ( n -- n ) s32 ;                               \ callable versions
: abs32 ( n -- n ) dup 0< if negate s32 then ;
: c/ ( a b -- q )                                      \ C division, truncating
  dup 0= if true abort" division by zero" then
  2dup xor 0< >r abs swap abs swap / r> if negate then ;
: cmod ( a b -- r ) 2dup c/ * - ;

: fatal ( addr u -- ) stderr write-line drop 1 (bye) ;

65536 constant FRACUNIT   $7fffffff constant MAXINT   -$80000000 constant MININT
$20000000 constant ANG45  $40000000 constant ANG90  $80000000 constant ANG180  $c0000000 constant ANG270

: fdiv { a b -- q }                                    \ FixedDiv
  a abs32 14 sra b abs32 >= if
    a b xor 0< if MININT else MAXINT then exit then
  b 0= if s" FixedDiv: divide by zero" fatal then
  a 65536 * b c/ s32 ;

\ ---- structs: cell fields compiled inline as "lit +" ----
: fld ( off "name" -- off' )
  create immediate dup , cell+
  does> @ state @ if dup if ]] literal + [[ else drop then else + then ;
: flds ( off n "name" -- off' )
  >r create immediate dup , r> cells +
  does> @ state @ if dup if ]] literal + [[ else drop then else + then ;
: on! ( mask addr -- ) tuck @ or swap ! ;
: off! ( mask addr -- ) tuck @ swap invert and swap ! ;
: +w! ( n addr -- ) tuck @ + s32 swap ! ;
: 1-! ( addr -- ) -1 swap +! ;
: 1+! ( addr -- ) 1 swap +! ;
: th ]] cells + [[ ; immediate                         \ ( addr n -- addr' )
: [] ]] cells + [[ ; immediate                         \ same, usable next to a local called th
: cell-array ( n "name" -- ) create here over cells allot swap cells erase ;


: +to ( n "name" -- ) ' >body state @ if ]] literal +! [[ else +! then ; immediate

\ zeroed memory that is never recycled (dangling mobj pointers stay readable)
0 value arena  0 value arena-left
: zalloc ( bytes -- addr )
  7 + -8 and
  dup arena-left > if
    dup $100000 max dup allocate throw dup to arena over erase to arena-left then
  arena swap dup +to arena negate +to arena-left ;
: xalloc ( bytes -- addr ) 8 + dup allocate throw dup rot erase ;

\ ---- names (8 bytes, NUL padded) ----
: upc ( c -- c' ) dup [char] a >= over [char] z <= and if 32 - then ;
: s>name8 ( addr u dest -- ) \ copy up to NUL / 8 chars, rest 0
  dup 8 erase -rot 8 min 0 ?do ( dest src )
    dup i + c@ dup 0= if drop leave then 2 pick i + c! loop 2drop ;
: name8up ( dest -- ) 8 bounds do i c@ upc i c! loop ;
: ,name8" ( "ccc<quote>" -- ) [char] " parse here 8 allot s>name8 ;
: name8len ( a -- n ) 8 0 do dup i + c@ 0= if drop i unloop exit then loop drop 8 ;
: name8str ( a -- a u ) dup name8len ;

\ ---- files ----
: slurp ( addr u -- buf len )
  2dup r/o bin open-file if drop ." cannot open " type cr 1 (bye) then nip nip
  dup file-size throw drop { fid len }
  len xalloc dup len fid read-file throw len <> abort" short read"
  fid close-file throw len ;

\ ---- tables ----
create srcdir 512 allot  variable srcdirlen
: in-dir ( addr u -- addr' u' ) \ file below the program directory
  { a u } srcdir srcdirlen @ pad swap move a pad srcdirlen @ + u move
  pad srcdirlen @ u + ;
: sourcefile-dir ( addr u -- ) begin dup while 2dup + 1- c@ [char] / <> while 1- repeat then
  dup srcdirlen ! srcdir swap move ;
: load32 ( addr u n -- table ) { n } \ little-endian int32 file -> cells
  in-dir slurp drop n cells xalloc { src dst }
  n 0 ?do src i 4 * + sl@ dst i th ! loop dst ;

0 value finesine   0 value finecosine  0 value finetangent
0 value tantoangle 0 value rndtable    0 value gammatable
: load-tables
  \ finetangent[4096] and finesine[10240] are contiguous, as in the original (ch. 09 6.4)
  14336 cells xalloc dup to finetangent 4096 cells + dup to finesine 2048 cells + to finecosine
  s" gen/finetangent.bin" 4096 load32 finetangent 4096 cells move
  s" gen/finesine.bin" 10240 load32 finesine 10240 cells move
  s" gen/tantoangle.bin" 2049 load32 to tantoangle
  2049 0 do tantoangle i th dup @ u32 swap ! loop
  s" gen/rndtable.bin" 256 load32 to rndtable
  s" gen/gammatable.bin" 1280 load32 to gammatable ;
: finesin ]] 19 rshift cells finesine + @ [[ ; immediate      \ ( angle -- sin )
: finecos ]] 19 rshift cells finecosine + @ [[ ; immediate

\ ---- random numbers ----
variable prndindex  variable rndindex
: P_Random ( -- n ) prndindex @ 1+ 255 and dup prndindex ! cells rndtable + @ ;
: M_Random ( -- n ) rndindex @ 1+ 255 and dup rndindex ! cells rndtable + @ ;
: P_SubRandom ( -- n ) P_Random P_Random - ;
: M_ClearRandom 0 prndindex ! 0 rndindex ! ;

\ ---- geometry on angles ----
: SlopeDiv ( num den -- i ) \ arguments as int32, reinterpreted unsigned
  u32 dup 512 u< if 2drop 2048 exit then
  8 rshift swap u32 3 lshift u32 swap / 2048 min ;
: >tan ( num den -- angle ) SlopeDiv cells tantoangle + @ ;
: PointToAngle2 { x1 y1 x2 y2 -- angle }
  x2 x1 -w y2 y1 -w { x y }
  x 0= y 0= and if 0 exit then
  x 0>= if
    y 0>= if x y > if y x >tan else ANG90 1- x y >tan - then
    else y negw to y  x y > if 0 y x >tan - else ANG270 x y >tan + then then
  else
    x negw to x
    y 0>= if x y > if ANG180 1- y x >tan - else ANG90 x y >tan + then
    else y negw to y x y > if ANG180 y x >tan + else ANG270 1- x y >tan - then then
  then u32 ;
: AproxDistance ( dx dy -- d )
  abs32 swap abs32 { dy dx }
  dx dy + s32  dx dy < if dx else dy then 1 sra -w ;

0 constant BOXTOP 1 constant BOXBOTTOM 2 constant BOXLEFT 3 constant BOXRIGHT
: ClearBox ( box -- ) MININT over ! MININT over 3 th ! MAXINT over 1 th ! MAXINT swap 2 th ! ;
: AddToBox { box x y -- }
  x box 2 th @ < if x box 2 th ! else x box 3 th @ > if x box 3 th ! then then
  y box 1 th @ < if y box 1 th ! else y box @ > if y box ! then then ;
