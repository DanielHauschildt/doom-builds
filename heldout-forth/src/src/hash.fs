\ hash.fs - per-tic state hash and JSON state dump (chapter 14)
0 value hv
$01000193 constant FNVP
: h! $811C9DC5 to hv ;
: hi { v -- }
  hv v 255 and xor FNVP * u32
  v 8 rshift 255 and xor FNVP * u32
  v 16 rshift 255 and xor FNVP * u32
  v 24 rshift 255 and xor FNVP * u32 to hv ;
: hn ( addr n -- ) cells bounds ?do i @ hi cell +loop ;   \ n consecutive cells
: hb ( f -- ) 0<> 1 and hi ;
0 value hstamp 0 value mobjcount
: index-mobjs
  1 +to hstamp 0 to mobjcount
  thinkercap t.next @ begin dup thinkercap <> while
    dup mobj? if mobjcount over mo.hidx ! hstamp over mo.hstamp ! 1 +to mobjcount then t.next @ repeat drop ;
: midx ( mo|0 -- i ) dup if dup mo.hstamp @ hstamp = if mo.hidx @ else drop -1 then else drop -1 then ;
: st>i ( st|0 -- i ) dup if st.idx @ else drop -1 then ;
: pl>i ( pl|0 -- i ) dup if pl.idx @ else drop -1 then ;

\ a field list is written once and used by both the hash and the JSON dump
defer fv ( v addr u -- )   \ value with its name
: f: ( v "name" -- ) parse-name ]] sliteral fv [[ ; immediate
: f[] { addr n a u -- } n 0 ?do addr i th @ a u fv loop ;
: player-fields { p -- }
  p pl.playerstate @ f: playerstate  p pl.mo @ { mo } mo midx f: mo
  mo mo.x @ f: x mo mo.y @ f: y mo mo.z @ f: z mo mo.angle @ f: angle
  mo mo.momx @ f: momx mo mo.momy @ f: momy mo mo.momz @ f: momz
  p pl.viewz @ f: viewz p pl.viewheight @ f: viewheight p pl.deltaviewheight @ f: deltaviewheight p pl.bob @ f: bob
  p pl.health @ f: health p pl.armorpoints @ f: armorpoints p pl.armortype @ f: armortype
  p pl.readyweapon @ f: readyweapon p pl.pendingweapon @ f: pendingweapon
  p pl.ammo 4 s" ammo" f[] p pl.maxammo 4 s" maxammo" f[] p pl.weaponowned 9 s" weaponowned" f[]
  p pl.cards 6 s" cards" f[] p pl.powers 6 s" powers" f[]
  p pl.backpack @ f: backpack p pl.killcount @ f: killcount p pl.itemcount @ f: itemcount p pl.secretcount @ f: secretcount
  p pl.damagecount @ f: damagecount p pl.bonuscount @ f: bonuscount p pl.extralight @ f: extralight
  p pl.fixedcolormap @ f: fixedcolormap p pl.refire @ f: refire p pl.attackdown @ f: attackdown p pl.usedown @ f: usedown
  p pl.cheats @ f: cheats p pl.attacker @ midx f: attacker
  p 0 psprite { q } q psp.state @ st>i f: psp0state q psp.tics @ f: psp0tics q psp.sx @ f: psp0sx q psp.sy @ f: psp0sy
  p 1 psprite to q q psp.state @ st>i f: psp1state q psp.tics @ f: psp1tics q psp.sx @ f: psp1sx q psp.sy @ f: psp1sy ;
: mobj-fields { m -- }
  m mo.type @ f: type m mo.x @ f: x m mo.y @ f: y m mo.z @ f: z m mo.angle @ f: angle
  m mo.momx @ f: momx m mo.momy @ f: momy m mo.momz @ f: momz m mo.floorz @ f: floorz m mo.ceilingz @ f: ceilingz
  m mo.radius @ f: radius m mo.height @ f: height m mo.health @ f: health m mo.state @ st>i f: state m mo.tics @ f: tics
  m mo.sprite @ f: sprite m mo.frame @ f: frame m mo.flags @ f: flags m mo.movedir @ f: movedir m mo.movecount @ f: movecount
  m mo.reactiontime @ f: reactiontime m mo.threshold @ f: threshold m mo.lastlook @ f: lastlook
  m mo.target @ midx f: target m mo.tracer @ midx f: tracer m mo.player @ pl>i f: player ;
: sector-fields { s -- }
  s sec.floorheight @ f: floorheight s sec.ceilingheight @ f: ceilingheight s sec.lightlevel @ f: lightlevel
  s sec.special @ f: special s sec.tag @ f: tag s sec.floorpic @ f: floorpic s sec.ceilingpic @ f: ceilingpic
  s sec.specialdata @ 0<> 1 and f: specialdata s sec.soundtraversed @ f: soundtraversed s sec.soundtarget @ midx f: soundtarget ;
: secidx ( a -- i ) @ sec.idx @ ;
: thinker-fields { t -- }
  t t.kind @ dup f: kind
  t t-size + { d } \ fields are stored in hash order; only the sector pointer needs converting
  case
    1 of d @ f: type d cell+ secidx f: sector d 2 th @ f: topheight d 3 th @ f: speed d 4 th @ f: direction d 5 th @ f: topwait d 6 th @ f: topcountdown endof
    2 of d @ f: type d 1 th @ f: crush d 2 th secidx f: sector d 3 th @ f: direction d 4 th @ f: newspecial d 5 th @ f: texture d 6 th @ f: floordestheight d 7 th @ f: speed endof
    3 of d @ f: type d 1 th secidx f: sector d 2 th @ f: bottomheight d 3 th @ f: topheight d 4 th @ f: speed d 5 th @ f: crush d 6 th @ f: direction d 7 th @ f: tag d 8 th @ f: olddirection endof
    4 of d secidx f: sector d 1 th @ f: speed d 2 th @ f: low d 3 th @ f: high d 4 th @ f: wait d 5 th @ f: count d 6 th @ f: status d 7 th @ f: oldstatus d 8 th @ f: crush d 9 th @ f: tag d 10 th @ f: type endof
    5 of d secidx f: sector d 1 th @ f: count d 2 th @ f: maxlight d 3 th @ f: minlight d 4 th @ f: maxtime d 5 th @ f: mintime endof
    6 of d secidx f: sector d 1 th @ f: count d 2 th @ f: minlight d 3 th @ f: maxlight d 4 th @ f: darktime d 5 th @ f: brighttime endof
    7 of d secidx f: sector d 1 th @ f: minlight d 2 th @ f: maxlight d 3 th @ f: direction endof
    8 of d secidx f: sector d 1 th @ f: count d 2 th @ f: maxlight d 3 th @ f: minlight endof
  endcase ;
: hfv ( v a u -- ) 2drop hi ;

: hash-R ( -- h ) h! prndindex @ hi hv ;
: hash-P ( -- h ) h! 4 0 do i in-game? hb i in-game? if i player> player-fields then loop hv ;
: hash-M ( -- h ) h! mobjcount hi
  thinkercap t.next @ begin dup thinkercap <> while { m }
    m mobj? if \ direct version of mobj-fields
      m mo.type @ hi m mo.x 3 hn m mo.angle @ hi m mo.momx 3 hn m mo.floorz 4 hn
      m mo.health @ hi m mo.state @ st>i hi m mo.tics @ hi m mo.sprite 2 hn m mo.flags @ hi m mo.movedir 2 hn
      m mo.reactiontime 2 hn m mo.lastlook @ hi m mo.target @ midx hi m mo.tracer @ midx hi m mo.player @ pl>i hi then
    m t.next @ repeat drop hv ;
: hash-S ( -- h ) h! numsectors 0 ?do i sector> { s }
    s sec.floorheight 2 hn s sec.lightlevel 3 hn s sec.floorpic 2 hn
    s sec.specialdata @ hb s sec.soundtraversed @ hi s sec.soundtarget @ midx hi loop hv ;
: hash-L ( -- h ) h!
  numlines 0 ?do i line> dup li.special @ hi li.flags @ $100 invert and hi loop
  numsides 0 ?do i side> sd.textureoffset 5 hn loop hv ;
: hash-T ( -- h ) h!
  thinkercap t.next @ begin dup thinkercap <> while
    dup t.kind @ 0<> over t.func @ -1 <> and if dup thinker-fields then t.next @ repeat drop
  numspechit @ hi hv ;

\ ---- output ----
0 value hashfile  0 value dumptic  create hashname 256 allot 0 value hashnamelen
create obuf 256 allot 0 value olen
: oc ( c -- ) obuf olen + c! 1 +to olen ;
: os ( a u -- ) bounds ?do i c@ oc loop ;
: hexd ( n -- c ) 15 and dup 10 < if 48 + else 87 + then ;
: ohex ( v digits -- ) 0 swap 1- ?do dup i 4 * rshift hexd oc -1 +loop drop ;
: onum ( n -- ) dup abs 0 <# #s rot sign #> os ;
: write-hash
  ['] hfv is fv index-mobjs
  hash-R hash-P hash-M hash-S hash-L hash-T { r p m s l t }
  h! leveltime hi gametic hi gameepisode hi gamemap hi r hi p hi m hi s hi l hi t hi
  0 to olen
  gametic onum s"  E" os gameepisode onum [char] M oc gamemap onum 32 oc leveltime onum
  s"  R=" os prndindex @ 2 ohex s"  P=" os p 8 ohex s"  M=" os m 8 ohex s"  S=" os s 8 ohex
  s"  L=" os l 8 ohex s"  T=" os t 8 ohex s"  ALL=" os hv 8 ohex 10 oc
  obuf olen hashfile write-file throw ;

\ JSON dump
0 value jf 0 value jfirst
: jw ( a u -- ) jf write-file throw ;
: jn ( n -- ) dup abs 0 <# #s rot sign #> jw ;
create jprev 64 allot 0 value jprevlen 0 value jidx
: jfv2 { v a u -- } \ repeated names (arrays) get an index suffix
  a u jprev jprevlen compare 0= if 1 +to jidx else 0 to jidx a jprev u move u to jprevlen then
  jfirst if 0 to jfirst else s" ," jw then
  s\" \"" jw a u jw
  a u s" ammo" compare 0= a u s" maxammo" compare 0= or a u s" weaponowned" compare 0= or
  a u s" cards" compare 0= or a u s" powers" compare 0= or if s" [" jw jidx jn s" ]" jw then
  s\" \":" jw v jn ;
: jopen ( sep? -- ) if s\" ,\n" jw then s" {" jw 1 to jfirst 0 to jprevlen ;
: jclose s" }" jw ;
: write-dump
  ['] jfv2 is fv index-mobjs
  0 to olen hashname hashnamelen os [char] . oc gametic onum s" .json" os
  obuf olen w/o create-file throw to jf
  s\" {\"gametic\":" jw gametic jn s\" ,\"leveltime\":" jw leveltime jn s\" ,\"R\":" jw prndindex @ jn
  s\" ,\n\"P\":[" jw 4 0 do i 0<> jopen i in-game? 1 and s" playeringame" fv i in-game? if i player> player-fields then jclose loop
  s\" ],\n\"M\":[" jw 0 thinkercap t.next @ begin dup thinkercap <> while
    dup mobj? if over jopen dup mobj-fields jclose nip 1 swap then t.next @ repeat 2drop
  s\" ],\n\"S\":[" jw numsectors 0 ?do i 0<> jopen i sector> sector-fields jclose loop
  s\" ],\n\"L\":{\"lines\":[" jw numlines 0 ?do i 0<> jopen i line> dup li.special @ s" special" fv li.flags @ $100 invert and s" flags" fv jclose loop
  s\" ],\n\"sides\":[" jw numsides 0 ?do i 0<> jopen i side> { d }
    d sd.textureoffset @ s" textureoffset" fv d sd.rowoffset @ s" rowoffset" fv d sd.toptexture @ s" toptexture" fv
    d sd.bottomtexture @ s" bottomtexture" fv d sd.midtexture @ s" midtexture" fv jclose loop
  s\" ]},\n\"T\":[" jw 0 thinkercap t.next @ begin dup thinkercap <> while
    dup t.kind @ 0<> over t.func @ -1 <> and if over jopen dup thinker-fields jclose nip 1 swap then t.next @ repeat 2drop
  s\" ],\n\"numspechit\":" jw numspechit @ jn s\" }\n" jw jf close-file throw ;
