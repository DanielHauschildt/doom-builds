\ defs.fs - runtime structures and global game state (chapters 01, 03, 04, 05)
4 constant MAXPLAYERS
41 FRACUNIT * constant EYEHEIGHT
64 FRACUNIT * constant MELEERANGE
2048 FRACUNIT * constant MISSILERANGE
32 FRACUNIT * constant MAXRADIUS
30 FRACUNIT * constant MAXMOVE
MININT constant ONFLOORZ  MAXINT constant ONCEILINGZ
1 constant ML_BLOCKING 2 constant ML_BLOCKMONSTERS 4 constant ML_TWOSIDED
8 constant ML_DONTPEGTOP 16 constant ML_DONTPEGBOTTOM 32 constant ML_SECRET 64 constant ML_SOUNDBLOCK
128 constant ML_DONTDRAW 256 constant ML_MAPPED
0 constant ST_HORIZONTAL 1 constant ST_VERTICAL 2 constant ST_POSITIVE 3 constant ST_NEGATIVE
1 constant BT_ATTACK 2 constant BT_USE 4 constant BT_CHANGE $38 constant BT_WEAPONMASK 128 constant BT_SPECIAL

\ thinkers: func = 0 (stasis), -1 (removed) or an xt; kind = 0 mobj, 1..8 as in chapter 14
0 fld t.prev fld t.next fld t.func fld t.kind constant t-size
\ map things
0 fld mt.x fld mt.y fld mt.angle fld mt.type fld mt.options constant mt-size
\ mobjs (x,y must stay adjacent: a sound origin is the address of an x,y pair)
t-size fld mo.x fld mo.y fld mo.z fld mo.snext fld mo.sprev fld mo.angle fld mo.sprite fld mo.frame
  fld mo.bnext fld mo.bprev fld mo.subsector fld mo.floorz fld mo.ceilingz fld mo.radius fld mo.height
  fld mo.momx fld mo.momy fld mo.momz fld mo.type fld mo.info fld mo.tics fld mo.state fld mo.flags
  fld mo.health fld mo.movedir fld mo.movecount fld mo.target fld mo.reactiontime fld mo.threshold
  fld mo.player fld mo.lastlook 5 flds mo.spawnpoint fld mo.tracer fld mo.hidx fld mo.hstamp constant mo-size
\ players
0 fld pl.mo fld pl.playerstate
  fld pl.forwardmove fld pl.sidemove fld pl.angleturn fld pl.consistancy fld pl.chatchar fld pl.buttons
  fld pl.viewz fld pl.viewheight fld pl.deltaviewheight fld pl.bob fld pl.health fld pl.armorpoints
  fld pl.armortype 6 flds pl.powers 6 flds pl.cards fld pl.backpack 4 flds pl.frags
  fld pl.readyweapon fld pl.pendingweapon 9 flds pl.weaponowned 4 flds pl.ammo 4 flds pl.maxammo
  fld pl.attackdown fld pl.usedown fld pl.cheats fld pl.refire fld pl.killcount fld pl.itemcount
  fld pl.secretcount fld pl.message fld pl.messagelen fld pl.damagecount fld pl.bonuscount fld pl.attacker
  fld pl.extralight fld pl.fixedcolormap fld pl.colormap 8 flds pl.psprites fld pl.didsecret fld pl.idx
  constant pl-size
0 fld psp.state fld psp.tics fld psp.sx fld psp.sy constant psp-size

\ level geometry
0 fld sec.floorheight fld sec.ceilingheight fld sec.floorpic fld sec.ceilingpic fld sec.lightlevel
  fld sec.special fld sec.tag fld sec.soundtraversed fld sec.soundtarget 4 flds sec.blockbox
  3 flds sec.soundorg fld sec.validcount fld sec.thinglist fld sec.specialdata fld sec.linecount
  fld sec.lines fld sec.idx constant sec-size
0 fld sd.textureoffset fld sd.rowoffset fld sd.toptexture fld sd.bottomtexture fld sd.midtexture
  fld sd.sector constant sd-size
0 fld li.v1x fld li.v1y fld li.v2x fld li.v2y fld li.dx fld li.dy fld li.flags fld li.special fld li.tag
  fld li.side0 fld li.side1 fld li.sidenum1 4 flds li.bbox fld li.slopetype fld li.frontsector
  fld li.backsector fld li.validcount fld li.idx constant li-size
0 fld ss.sector fld ss.numlines fld ss.firstline constant ss-size
0 fld sg.v1x fld sg.v1y fld sg.v2x fld sg.v2y fld sg.angle fld sg.offset fld sg.sidedef fld sg.linedef
  fld sg.frontsector fld sg.backsector constant sg-size
0 fld nd.x fld nd.y fld nd.dx fld nd.dy 8 flds nd.bbox 2 flds nd.children constant nd-size

0 value numvertexes 0 value vertexes
0 value numsectors  0 value sectors
0 value numsides    0 value sides
0 value numlines    0 value lines
0 value numsubsectors 0 value subsectors
0 value numnodes    0 value nodes
0 value numsegs     0 value segs
0 value rejectmatrix 0 value rejectlen
0 value blockmaplump
variable bmaporgx variable bmaporgy variable bmapwidth variable bmapheight
0 value blocklinks
0 value linebuffer 0 value totallines
: sector> ( i -- ) ]] sec-size * sectors + [[ ; immediate
: side>   ( i -- ) ]] sd-size * sides + [[ ; immediate
: line>   ( i -- ) ]] li-size * lines + [[ ; immediate
: seg>    ( i -- ) ]] sg-size * segs + [[ ; immediate
: ssec>   ( i -- ) ]] ss-size * subsectors + [[ ; immediate
: node>   ( i -- ) ]] nd-size * nodes + [[ ; immediate

\ game state
create players pl-size MAXPLAYERS * allot  players pl-size MAXPLAYERS * erase
: player> ( i -- pl ) pl-size * players + ;
MAXPLAYERS cell-array playeringame
0 value gamemode 0 value gamemission 0 value gameversion
0 value gamestate 0 value gameaction 0 value gameepisode 0 value gamemap 0 value gameskill
0 value paused 0 value menuactive 0 value usergame 0 value viewactive 0 value automapactive
0 value deathmatch 0 value netgame 0 value netdemo
0 value demoplayback 0 value demorecording 0 value singledemo
0 value respawnmonsters 0 value respawnparm 0 value fastparm 0 value nomonsters
0 value consoleplayer 0 value displayplayer
0 value gametic 0 value leveltime 0 value levelstarttic
0 value totalkills 0 value totalitems 0 value totalsecret
0 value secretexit
0 value skyflatnum 0 value skytexture
0 value nodrawers
1 value validcount
: consoleplr ( -- pl ) consoleplayer player> ;
: in-game? ( i -- f ) playeringame swap th @ ;
: V12? gameversion exe_doom_1_2 = ;

mt-size MAXPLAYERS * 8 / cell-array playerstarts
mt-size 10 * 8 / cell-array deathmatchstarts
0 value numdmstarts
32 cell-array bodyque 0 value bodyqueslot

\ sound hook: origin is the address of an x,y pair (0 = none)
defer S_StartSound ( origin sfx -- )  ' 2drop is S_StartSound
defer S_StopSound ( origin -- )       ' drop is S_StopSound
: S_StartMo ( mo sfx -- ) swap mo.x swap S_StartSound ;
: setmsg ( addr u pl -- ) tuck pl.messagelen ! pl.message ! ;

defer G_ExitLevel  defer G_SecretExitLevel  defer AM_Stop  ' noop is AM_Stop

\ thinker list
create thinkercap t-size allot
: InitThinkers thinkercap dup thinkercap t.prev ! thinkercap t.next ! ;
InitThinkers
: AddThinker { t -- }
  thinkercap t.prev @ { tail }
  t tail t.next ! tail t t.prev ! thinkercap t t.next ! t thinkercap t.prev ! ;
: RemoveThinker ( t -- ) -1 swap t.func ! ;
: mobj? ( t -- f ) dup t.kind @ 0= swap t.func @ -1 <> and ;
: RunThinkers
  thinkercap t.next @ begin dup thinkercap <> while { cur }
    cur t.func @ dup -1 = if drop
      cur t.prev @ cur t.next @ t.prev !  cur t.next @ cur t.prev @ t.next !
    else dup if cur swap execute else drop then then
    cur t.next @
  repeat drop ;
