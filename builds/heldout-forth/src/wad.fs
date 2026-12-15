\ wad.fs - WAD container (chapter 03)
0 value numlumps
0 fld lu.name fld lu.ptr fld lu.size constant lu-size
0 value lumpinfo
0 value lumphash  \ last-wins hash: bucket heads (index+1), chained via lumpnext
0 value lumpnext
: lump> ( n -- lu ) lu-size * lumpinfo + ;
: name-hash ( x -- h ) dup 17 rshift xor dup 33 rshift xor 4095 and ;
: AddFile ( addr u -- ) \ only complete WADs are supported here
  slurp { buf len }
  buf c@ [char] I = buf c@ [char] P = or buf 1+ 3 s" WAD" compare 0= and 0= if
    s" Wad file doesn't have IWAD or PWAD id" fatal then
  buf 4 + sl@ buf 8 + sl@ buf + { n dir }
  numlumps n + lu-size * xalloc dup { new }
  numlumps if lumpinfo swap numlumps lu-size * move else drop then
  new to lumpinfo
  n 0 ?do dir i 16 * + { e } numlumps i + lump> { lu }
    e 8 + 8 lu lu.name s>name8
    e sl@ buf + lu lu.ptr !  e 4 + sl@ lu lu.size ! loop
  n +to numlumps
  4096 cells xalloc to lumphash numlumps cells xalloc to lumpnext
  numlumps 0 ?do i lump> lu.name @ name-hash cells lumphash + dup @ lumpnext i th ! i 1+ swap ! loop ;
create keybuf 16 allot
: CheckNumForKey ( key64 -- n | -1 )
  dup name-hash cells lumphash + @
  begin dup while ( key i+1 ) dup 1- lump> lu.name @ 2 pick = if nip 1- exit then
    1- cells lumpnext + @ repeat 2drop -1 ;
: CheckNumForName ( addr u -- n | -1 ) keybuf s>name8 keybuf name8up keybuf @ CheckNumForKey ;
: GetNumForName ( addr u -- n )
  2dup CheckNumForName dup -1 = if drop ." W_GetNumForName: not found: " type cr 1 (bye) then nip nip ;
: lumpdata ( n -- addr ) lump> lu.ptr @ ;
: lumplen ( n -- len ) lump> lu.size @ ;
: CacheName ( addr u -- addr len ) GetNumForName dup lumpdata swap lumplen ;
