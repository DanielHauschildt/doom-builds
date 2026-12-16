\ deh.fs - strings table and the DEHACKED subset (chapter 15)
\ string table: linked list of name/value pairs
0 value strings
0 fld str.next fld str.name fld str.nlen fld str.val fld str.vlen constant str-size
: >heap ( a u -- a' u ) dup 1+ xalloc swap 2dup 2>r move 2r> ;
: find-str ( a u -- str|0 )
  strings begin dup while >r 2dup r@ str.name @ r@ str.nlen @ compare 0= if 2drop r> exit then r> str.next @ repeat nip nip ;
: defstr { va vu na nu -- } \ ( value name -- )
  str-size xalloc { s } va vu >heap s str.vlen ! s str.val ! na nu >heap s str.nlen ! s str.name !
  strings s str.next ! s to strings ;
: $$ ( a u -- a' u' ) \ look a message identifier up
  2dup find-str dup if nip nip dup str.val @ swap str.vlen @ else drop then ;
: parse-str: ( "NAME text..." -- ) parse-name 0 parse 2swap defstr ;

: unesc ( a u -- a' u' ) \ turn \n \" \\ escapes into characters
  dup 1+ xalloc 0 { a u d n }
  0 begin dup u < while
    dup a + c@ dup [char] \ = if drop 1+ dup a + c@ dup [char] n = if drop 10 then then
    d n + c! n 1+ to n 1+ repeat drop d n ;
: str: ( "NAME text..." -- ) parse-name 0 parse unesc 2swap defstr ;

\ ---- lump parser ----
0 value dp0 0 value dend
: deh-line ( -- addr u f ) \ next line without CR/LF
  dp0 dend >= if 0 0 false exit then
  dp0 begin dup dend < if dup c@ 10 <> else false then while 1+ repeat
  dp0 over dp0 - rot 1+ to dp0 true ;
: white? ( c -- f ) 33 < ;
: trim ( a u -- a' u' )
  begin dup while over c@ white? while 1 /string repeat then
  begin dup while 2dup + 1- c@ white? while 1- repeat then ;
: prefix? { a u pa pu -- f } u pu >= if a pu pa pu compare 0= else false then ;
: a>n { a u -- n } \ atoi
  a u trim to u to a false { neg }
  u if a c@ [char] - = if true to neg a 1+ to a u 1- to u then then
  0 a u bounds ?do i c@ 48 - dup 10 u< if swap 10 * + else drop leave then loop neg if negate then ;
: split= { a u -- ka ku va vu f }
  a u s" =" search if { e eu } a e a - trim e 1+ eu 1- trim true else 2drop a u 0 0 false then ;
0 value deh-mode 0 value deh-idx
create pars 5 10 * cells allot
create cpars 30 , 90 , 120 , 120 , 90 , 150 , 120 , 120 , 270 , 90 , 210 , 150 , 150 , 150 , 210 , 150 , 420 , 150 , 210 , 150 ,
  240 , 150 , 180 , 150 , 150 , 300 , 330 , 420 , 300 , 180 , 120 , 30 ,
: init-pars pars 50 cells erase
  165 30 180 180 165 90 120 75 30 9 0 do pars 11 i + th ! loop
  170 30 240 360 90 120 90 90 90 9 0 do pars 21 i + th ! loop
  135 30 165 90 90 150 90 45 90 9 0 do pars 31 i + th ! loop ;
init-pars
create strbuf 8192 allot 0 value strlen
: str+ ( c -- ) strlen 8190 < if strbuf strlen + c! 1 +to strlen else drop then ;
: next-word ( a u -- a' u' wa wu ) trim 2dup begin dup if over c@ white? 0= else false then while 1 /string repeat
  { a u ra ru } ra ru a ra a - ;
: deh-par { a u -- }
  a u next-word 2drop 0 { n } ( rest )
  4 0 do next-word dup if 2dup drop c@ [char] # = if 2drop leave then a>n rot rot n 1+ to n else 2drop leave then loop
  2drop
  n 3 = if { ep m s } ep 1 5 within m 1 10 within and if s pars ep 10 * m + th ! then
  else n 2 = if { m s } m 1 33 within if s cpars m 1- th ! then else n 0 ?do drop loop then then ;
: deh-string { a u -- }
  a u split= 0= if 2drop 2drop exit then { ka ku va vu }
  0 to strlen
  begin
    va vu bounds ?do
      i c@ [char] \ = if
        i 1+ va vu + < if i 1+ c@ [char] n = if 10 str+ 2 else [char] \ str+ 1 then else 1 then
      else i c@ str+ 1 then +loop
    vu if va vu + 1- c@ [char] \ = else false then
  while deh-line 0= if 2drop true else trim to vu to va false then until then
  ka ku find-str ?dup if strbuf strlen >heap rot dup >r str.vlen ! r> str.val ! then ;
: deh-frame { ka ku v -- }
  deh-idx NUMSTATES u>= if exit then deh-idx state> { st }
  ka ku s" Sprite number" compare 0= if v st st.sprite ! then
  ka ku s" Sprite subnumber" compare 0= if v st st.frame ! then
  ka ku s" Duration" compare 0= if v st st.tics ! then
  ka ku s" Next frame" compare 0= if v st st.next ! then
  ka ku s" Unknown 1" compare 0= if v st st.misc1 ! then
  ka ku s" Unknown 2" compare 0= if v st st.misc2 ! then ;
: header? { a u -- f } \ "Word <n>..." without "=", or a [SECTION]
  a u s" =" search nip nip if false exit then
  a u s" [PARS]" prefix? if 2 to deh-mode true exit then
  a u s" [STRINGS]" prefix? if 3 to deh-mode true exit then
  a u s" par " prefix? if false exit then
  a u s" Frame " prefix? if 1 to deh-mode a 6 + u 6 - a>n to deh-idx true exit then
  0 to deh-mode true ;
: LoadDehacked
  s" DEHACKED" CheckNumForName { l } l 0< if exit then
  l lumpdata to dp0 l lumplen dp0 + to dend 0 to deh-mode
  begin deh-line while trim { a u }
    u if a c@ [char] # <> if
      a u header? 0= if
        deh-mode 1 = if a u split= if a>n deh-frame else 2drop 2drop then then
        deh-mode 2 = if a u deh-par then
        deh-mode 3 = if a u deh-string then then then then
  repeat 2drop ;
