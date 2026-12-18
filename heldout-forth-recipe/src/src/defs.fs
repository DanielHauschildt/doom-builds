\ defs.fs -- data structures and globals

\ ---------- states / mobjinfo / weapons accessors ----------
: st-rec ( st -- addr ) 7 * cells states-tab + ;
: st-sprite ( st -- addr ) st-rec ;
: st-frame ( st -- addr ) st-rec cell+ ;
: st-tics ( st -- addr ) st-rec 2 cells + ;
: st-action ( st -- addr ) st-rec 3 cells + ;
: st-next ( st -- addr ) st-rec 4 cells + ;
: st-misc1 ( st -- addr ) st-rec 5 cells + ;
: st-misc2 ( st -- addr ) st-rec 6 cells + ;

: mi ( type -- addr ) 23 * cells mobjinfo-tab + ;
0
fld mi.doomednum fld mi.spawnstate fld mi.spawnhealth fld mi.seestate fld mi.seesound
fld mi.reactiontime fld mi.attacksound fld mi.painstate fld mi.painchance fld mi.painsound
fld mi.meleestate fld mi.missilestate fld mi.deathstate fld mi.xdeathstate fld mi.deathsound
fld mi.speed fld mi.radius fld mi.height fld mi.mass fld mi.damage fld mi.activesound
fld mi.flags fld mi.raisestate
drop

: wi ( w -- addr ) 6 * cells weaponinfo-tab + ;
: wi.ammo ; : wi.upstate cell+ ; : wi.downstate 2 cells + ; : wi.readystate 3 cells + ;
: wi.atkstate 4 cells + ; : wi.flashstate 5 cells + ;

\ ---------- thinkers ----------
0
fld th.prev fld th.next fld th.func
constant THINKER-SIZE
-1 constant TH-REMOVED
create thinkercap THINKER-SIZE allot
: P_InitThinkers thinkercap dup th.prev ! thinkercap dup th.next ! 0 thinkercap th.func ! ;
: P_AddThinker ( th -- )
  dup thinkercap th.prev @ th.next !
  thinkercap over th.next !
  thinkercap th.prev @ over th.prev !
  thinkercap th.prev ! ;
: P_RemoveThinker ( th -- ) TH-REMOVED swap th.func ! ;

\ ---------- mobj ----------
THINKER-SIZE
fld m.x fld m.y fld m.z fld m.snext fld m.sprev fld m.angle fld m.sprite fld m.frame
fld m.bnext fld m.bprev fld m.subsector fld m.floorz fld m.ceilingz fld m.radius fld m.height
fld m.momx fld m.momy fld m.momz fld m.validcount fld m.type fld m.tics fld m.state
fld m.flags fld m.health fld m.movedir fld m.movecount fld m.target fld m.reactiontime
fld m.threshold fld m.player fld m.lastlook
fld m.spx fld m.spy fld m.spangle fld m.sptype fld m.spoptions
fld m.tracer fld m.serial fld m.sndorigin
constant MOBJ-SIZE
: m.info ( mo -- info ) m.type @ mi ;
: mflag? ( mo flag -- f ) swap m.flags @ and 0<> ;
: mflag+ ( mo flag -- ) over m.flags @ or swap m.flags ! ;
: mflag- ( mo flag -- ) invert over m.flags @ and swap m.flags ! ;

\ ---------- map structures ----------
0 fld v.x fld v.y constant VERTEX-SIZE

0
fld sec.floorheight fld sec.ceilingheight fld sec.floorpic fld sec.ceilingpic fld sec.lightlevel
fld sec.special fld sec.tag fld sec.soundtraversed fld sec.soundtarget
fld sec.bbtop fld sec.bbbottom fld sec.bbleft fld sec.bbright
fld sec.soundorg  \ pointer to a degenerate mobj holding x y z
fld sec.validcount fld sec.thinglist fld sec.specialdata fld sec.linecount fld sec.lines
fld sec.index fld sec.skyflat fld sec.blockbox0 fld sec.blockbox1 fld sec.blockbox2 fld sec.blockbox3
constant SECTOR-SIZE

0
fld si.textureoffset fld si.rowoffset fld si.toptexture fld si.bottomtexture fld si.midtexture fld si.sector
fld si.index
constant SIDE-SIZE

0
fld l.v1 fld l.v2 fld l.dx fld l.dy fld l.flags fld l.special fld l.tag fld l.side0 fld l.side1
fld l.bbtop fld l.bbbottom fld l.bbleft fld l.bbright fld l.slopetype fld l.frontsector fld l.backsector
fld l.validcount fld l.specialdata fld l.index
constant LINE-SIZE
0 constant ST_HORIZONTAL 1 constant ST_VERTICAL 2 constant ST_POSITIVE 3 constant ST_NEGATIVE

0
fld seg.v1 fld seg.v2 fld seg.offset fld seg.angle fld seg.sidedef fld seg.linedef fld seg.frontsector fld seg.backsector
constant SEG-SIZE

0 fld ss.sector fld ss.numlines fld ss.firstline constant SUBSECTOR-SIZE

0
fld nd.x fld nd.y fld nd.dx fld nd.dy
fld nd.bb0top fld nd.bb0bottom fld nd.bb0left fld nd.bb0right
fld nd.bb1top fld nd.bb1bottom fld nd.bb1left fld nd.bb1right
fld nd.child0 fld nd.child1
constant NODE-SIZE

\ line flags
1 constant ML_BLOCKING 2 constant ML_BLOCKMONSTERS 4 constant ML_TWOSIDED 8 constant ML_DONTPEGTOP
16 constant ML_DONTPEGBOTTOM 32 constant ML_SECRET 64 constant ML_SOUNDBLOCK 128 constant ML_DONTDRAW
256 constant ML_MAPPED

\ level arrays
variable numvertexes variable vertexes
variable numsectors variable sectors
variable numsides variable sides
variable numlines variable lines
variable numsegs variable segs
variable numsubsectors variable subsectors
variable numnodes variable nodes
variable linebuffer variable linebuffer-count
variable rejectmatrix variable rejectsize
variable blockmaplump variable blockmap  \ blockmap = offsets (cell array copy of lump, sign-extended)
variable bmapwidth variable bmapheight variable bmaporgx variable bmaporgy
variable blocklinks variable blocklinks-count
variable validcount 1 validcount !

: sector# ( n -- addr ) SECTOR-SIZE * sectors @ + ;
: line# ( n -- addr ) LINE-SIZE * lines @ + ;
: side# ( n -- addr ) SIDE-SIZE * sides @ + ;
: vertex# ( n -- addr ) VERTEX-SIZE * vertexes @ + ;
: seg# ( n -- addr ) SEG-SIZE * segs @ + ;
: subsector# ( n -- addr ) SUBSECTOR-SIZE * subsectors @ + ;
: node# ( n -- addr ) NODE-SIZE * nodes @ + ;
: sector-index ( sec -- n ) sec.index @ ;

\ ---------- player ----------
0 constant PST_LIVE 1 constant PST_DEAD 2 constant PST_REBORN
0 constant pw_invulnerability 1 constant pw_strength 2 constant pw_invisibility
3 constant pw_ironfeet 4 constant pw_allmap 5 constant pw_infrared
1050 constant INVULNTICS 2100 constant INVISTICS 4200 constant INFRATICS 2100 constant IRONTICS

0 constant wp_fist 1 constant wp_pistol 2 constant wp_shotgun 3 constant wp_chaingun
4 constant wp_missile 5 constant wp_plasma 6 constant wp_bfg 7 constant wp_chainsaw
8 constant wp_supershotgun 9 constant NUMWEAPONS 10 constant wp_nochange
0 constant am_clip 1 constant am_shell 2 constant am_cell 3 constant am_misl 5 constant am_noammo

0
fld p.mo fld p.playerstate
fld p.forwardmove fld p.sidemove fld p.angleturn fld p.consistancy fld p.chatchar fld p.buttons
fld p.viewz fld p.viewheight fld p.deltaviewheight fld p.bob fld p.health fld p.armorpoints fld p.armortype
fld p.powers 5 cells + fld p.cards 5 cells + fld p.backpack fld p.frags 3 cells +
fld p.readyweapon fld p.pendingweapon fld p.weaponowned 8 cells +
fld p.ammo 3 cells + fld p.maxammo 3 cells +
fld p.attackdown fld p.usedown fld p.cheats fld p.refire fld p.killcount fld p.itemcount fld p.secretcount
fld p.message fld p.messagelen fld p.damagecount fld p.bonuscount fld p.attacker fld p.extralight fld p.fixedcolormap
fld p.colormap
fld p.psp0state fld p.psp0tics fld p.psp0sx fld p.psp0sy
fld p.psp1state fld p.psp1tics fld p.psp1sx fld p.psp1sy
fld p.didsecret fld p.num
constant PLAYER-SIZE
\ psprite record: state tics sx sy  (state 0 = none)
: p.psp ( n p -- addr ) p.psp0state swap 4 * cells + ;
0 constant ps_weapon 1 constant ps_flash

create players PLAYER-SIZE 4 * allot
: player# ( n -- p ) PLAYER-SIZE * players + ;
create playeringame true , false , false , false ,
: ingame? ( n -- f ) cells playeringame + @ 0<> ;
: p.power ( pw p -- addr ) p.powers swap cells + ;
: p.card ( c p -- addr ) p.cards swap cells + ;
: p.weapon ( w p -- addr ) p.weaponowned swap cells + ;
: p.ammo# ( a p -- addr ) p.ammo swap cells + ;
: p.maxammo# ( a p -- addr ) p.maxammo swap cells + ;
: p.frag ( n p -- addr ) p.frags swap cells + ;

\ cheats
1 constant CF_NOCLIP 2 constant CF_GODMODE 4 constant CF_NOMOMENTUM

\ buttons
1 constant BT_ATTACK 2 constant BT_USE 128 constant BT_SPECIAL 3 constant BT_SPECIALMASK
4 constant BT_CHANGE 56 constant BT_WEAPONMASK 3 constant BT_WEAPONSHIFT
1 constant BTS_PAUSE 2 constant BTS_SAVEGAME 28 constant BTS_SAVEMASK 2 constant BTS_SAVESHIFT

\ ---------- game globals ----------
variable gameskill variable gameepisode variable gamemap
variable leveltime variable gametic
variable netgame variable deathmatch variable respawnmonsters variable fastparm variable nomonsters
variable respawnparm variable solonet
variable consoleplayer variable displayplayer
variable totalkills variable totalitems variable totalsecret
variable paused variable menuactive
variable demoplayback variable demorecording variable timingdemo variable singledemo
variable usergame variable viewactive variable automapactive
variable nodrawers variable nosound
variable gamemode   \ 0 shareware 1 registered 2 commercial 3 retail
variable gameversion \ 6 = 1.9  8 = ultimate
0 constant shareware 1 constant registered 2 constant commercial 3 constant retail
6 constant exe_doom_1_9 8 constant exe_ultimate
: commercial? gamemode @ commercial = ;
variable wminfo-maxfrags
variable secretexit
variable levelstarttic

\ starts
create playerstarts 4 5 * cells allot   \ x y angle type options
create deathmatchstarts 10 5 * cells allot
variable deathmatch_p
: pstart# ( n -- addr ) 5 * cells playerstarts + ;

\ ---------- deferred cross-module words ----------
defer P_DamageMobj   ( target inflictor source damage -- )
defer P_SetMobjState ( mo state -- f )
defer P_RemoveMobj   ( mo -- )
defer P_SpawnMobj    ( x y z type -- mo )
defer P_TouchSpecialThing ( special toucher -- )
defer P_CrossSpecialLine ( linenum side thing -- )
defer P_ShootSpecialLine ( thing line -- )
defer P_UseSpecialLine ( thing line side -- f )
defer P_CheckSight ( t1 t2 -- f )
defer P_ChangeSector ( sector crunch -- f )
defer S_StartSound ( origin sfx -- )
defer P_KillMobj ( source target -- )
defer P_SetPsprite ( player pos state -- )
defer P_ExplodeMissile ( mo -- )
defer G_ExitLevel defer G_SecretExitLevel
defer P_NoiseAlert ( target emitter -- )
defer HU_message ( p a u -- )
