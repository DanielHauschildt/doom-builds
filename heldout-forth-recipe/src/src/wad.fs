\ wad.fs -- WAD files and lumps

8192 constant MAXLUMPS
create lumpinfo MAXLUMPS 3 * cells allot   \ addr size key
variable numlumps 0 numlumps !
: lump-rec ( n -- addr ) 3 * cells lumpinfo + ;
: lump-data ( n -- addr ) lump-rec @ ;
: lump-size ( n -- u ) lump-rec cell+ @ ;
: lump-key ( n -- key ) lump-rec 2 cells + @ ;
: lump-name ( n -- a u ) lump-key key>name ;

: add-lump ( addr size key -- )
  numlumps @ MAXLUMPS >= if s" too many lumps" fatal then
  numlumps @ lump-rec >r r@ 2 cells + ! r@ cell+ ! r> ! numlumps 1+! ;

: ends-wad? ( a u -- f ) dup 3 < if 2drop false exit then + 3 - 3 s" wad" istr= ;
: basename ( a u -- a' u' )
  2dup begin dup while 2dup + 1- c@ [char] / = if nip /string exit then 1- repeat 2drop ;

: W_AddFile ( a u -- )
  2dup slurp 0= if s" couldn't open " etype etype ecr exit then ( a u buf size )
  2swap 2dup ends-wad? 0= if
    basename 2dup [char] . scan nip - name>key add-lump exit then
  2drop ( buf size )
  over 4 s" IWAD" compare 0<> if over 4 s" PWAD" compare 0<> if
      s" Wad file doesn't have IWAD or PWAD id" fatal then then
  drop ( buf )
  dup 4 + sl@ swap dup 8 + sl@ over + ( n buf dir )
  rot 0 ?do ( buf dir )
    over over sl@ + ( buf dir data ) over 4 + sl@ ( buf dir data size )
    2 pick 8 + 8 name>key add-lump
    16 +
  loop 2drop ;

: W_CheckNumForName ( a u -- n | -1 )
  name>key numlumps @ begin dup while 1- 2dup lump-key = if nip exit then repeat 2drop -1 ;
: W_GetNumForName ( a u -- n )
  2dup W_CheckNumForName dup 0< if drop s" W_GetNumForName: not found: " etype fatal then nip nip ;
: W_CacheLumpName ( a u -- addr ) W_GetNumForName lump-data ;
