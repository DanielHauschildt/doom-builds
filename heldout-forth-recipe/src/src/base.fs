\ base.fs -- basic words: 32-bit arithmetic, fixed point, memory, strings

warnings off

: w32 ( n -- n32 ) $FFFFFFFF and $80000000 xor $80000000 - ;
: u32 ( n -- u32 ) $FFFFFFFF and ;
: w16 ( n -- n16 ) $FFFF and $8000 xor $8000 - ;
: w8  ( n -- n8 ) $FF and $80 xor $80 - ;
: sar ( n u -- n' ) over 0< if >r invert r> rshift invert else rshift then ;
: s/ ( a b -- q ) >r s>d r> sm/rem nip ;      \ division toward zero
: smod ( a b -- r ) >r s>d r> sm/rem drop ;   \ remainder with sign of a
: abs32 ( n -- n ) abs w32 ;
: 3dup  ( a b c -- a b c a b c ) 2 pick 2 pick 2 pick ;
: cell-  1 cells - ;
: 1+! ( addr -- ) 1 swap +! ;
: 1-! ( addr -- ) -1 swap +! ;
: clamp ( n lo hi -- n' ) rot min max ;

65536 constant FRACUNIT
16 constant FRACBITS
$7FFFFFFF constant MAXINT
-2147483648 constant MININT
: units ( n -- fixed ) 16 lshift w32 ;

: fixmul ( a b -- c ) * 16 sar w32 ;
: fixdiv ( a b -- c )
  over abs32 14 sar over abs32 >= if
    xor 0< if MININT else MAXINT then exit then
  >r 65536 m* r> sm/rem nip w32 ;

\ angles
$20000000 constant ANG45
$40000000 constant ANG90
$80000000 constant ANG180
$C0000000 constant ANG270
: a+ ( a b -- c ) + u32 ;
: a- ( a b -- c ) - u32 ;
19 constant ANGLETOFINESHIFT
8192 constant FINEANGLES
8191 constant FINEMASK

\ fields: offsets in cells
: fld ( off "name" -- off' ) create dup , cell+ does> @ + ;
: alloc0 ( u -- addr ) dup allocate throw tuck swap erase ;

\ hex strings in data tables: hs, <hex>  compiles  addr len  ("-" = empty)
: hexdig ( c -- n ) dup [char] a >= if [char] a - 10 + else [char] 0 - then ;
: hs, ( "hex" -- )
  parse-name dup 1 = if 2drop 0 , 0 , exit then
  dup 2/ >r r@ allocate throw ( a u buf ) rot rot drop ( buf a )
  r@ 0 ?do over i + over i 2* + dup c@ hexdig 4 lshift swap 1+ c@ hexdig or swap c! loop
  drop , r> , ;
: 2@str ( addr -- a u ) 2@ swap ;

\ strings
: upc ( c -- C ) dup [char] a [char] z 1+ within if 32 - then ;
: s-upper ( a u -- ) bounds ?do i c@ upc i c! loop ;
: istr= ( a1 u1 a2 u2 -- f )
  rot over <> if 2drop drop false exit then
  0 ?do over i + c@ upc over i + c@ upc <> if 2drop unloop false exit then loop 2drop true ;
\ 8-char lump name -> cell key (uppercase, zero padded, stops at NUL)
: name>key ( a u -- key )
  8 min 0 swap 0 ?do ( a key ) over i + c@ dup 0= if drop leave then
    upc i 8 * lshift or loop nip ;
: key>name ( key -- a u ) pad ! 8 0 do pad i + c@ 0= if pad i unloop exit then loop pad 8 ;

\ number output to string
create numbuf 32 allot
: n>str ( n -- a u ) dup abs s>d <# #s rot sign #> ;
: str-append ( a u dst-counted -- ) \ dst: cell len then bytes
  >r r@ @ r@ cell+ + swap dup r@ +! move r> drop ;

\ stderr output
: etype ( a u -- ) stderr write-file drop ;
: ecr s\" \n" etype ;
defer at-fatal ' noop is at-fatal
: fatal ( a u -- ) at-fatal etype ecr 1 (bye) ;
: fatal-n ( a u n -- ) >r etype s"  " etype r> n>str fatal ;

\ files
: slurp ( a u -- buf size true | false )
  r/o bin open-file if drop false exit then >r
  r@ file-size throw d>s dup 8 + allocate throw swap ( buf size )
  2dup r@ read-file throw drop r> close-file throw true ;
: file-exists? ( a u -- f ) r/o bin open-file if drop false else close-file drop true then ;
: spit ( buf size a u -- ) w/o bin create-file throw >r r@ write-file throw r> close-file throw ;

: ?of ( compile: -- ) 1+ >r postpone if postpone drop r> ; immediate
: +place { a u dst -- } dst c@ { n } u 255 n - min to u  a dst 1+ n + u move  n u + dst c! ;
: s+ ( a u a2 u2 -- a3 u3 ) { a u a2 u2 } u u2 + allocate throw { d } a d u move a2 d u + u2 move d u u2 + ;
: 2!str ( a u addr -- ) tuck cell+ ! ! ;
