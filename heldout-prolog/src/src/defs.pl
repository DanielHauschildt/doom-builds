% Record layouts (see macros.pl).  All mutable state lives in these terms and is
% changed with nb_setarg/3, so each tic can run inside \+ \+ and leave no garbage.
:- rec(mobj,[id,tkind,tnext,x,y,z,snext,sprev,angle,sprite,frame,bnext,bprev,secnum,
    floorz,ceilingz,radius,height,momx,momy,momz,type,tics,state,flags,health,movedir,movecount,
    target,reactiontime,threshold,player,lastlook,spx,spy,spang,sptype,spopt,tracer,midx,mstamp]).
% special thinkers share the thinker slots.  tkind: 0 mobj, -1 removed, 1 door 2 floor 3 ceiling
% 4 plat 5 lightflash 6 strobe 7 glow 8 fireflicker
:- rec(spc,[id,tkind,tnext,ttype,tsec,tspeed,tdir,tcrush,ttag,topheight,bottomheight,topwait,topcount,
    newspecial,ftexture,fdest,olddir,low,high,wait,count,status,oldstatus,maxlight,minlight,
    maxtime,mintime,darktime,brighttime,tstasis]).
:- rec(state,[st_sprite,st_frame,st_tics,st_action,st_next,st_misc1,st_misc2]).
:- rec(info,[doomednum,spawnstate,spawnhealth,seestate,seesound,ireactiontime,attacksound,painstate,
    painchance,painsound,meleestate,missilestate,deathstate,xdeathstate,deathsound,ispeed,iradius,iheight,
    mass,damage,activesound,iflags,raisestate]).
:- rec(weapon,[wammo,upstate,downstate,readystate,atkstate,flashstate]).
:- rec(player,[pnum,mo,playerstate,cfwd,cside,cangle,cbuttons,viewz,viewheight,deltaviewheight,bob,
    phealth,armorpoints,armortype,readyweapon,pendingweapon,ammo,maxammo,weaponowned,cards,powers,frags,
    backpack,killcount,itemcount,secretcount,damagecount,bonuscount,extralight,fixedcolormap,refire,
    attackdown,usedown,cheats,attacker,message,didsecret,psps]).
:- rec(psp,[pstate,ptics,psx,psy]).
:- rec(mt,[mtx,mty,mtang,mttype,mtopt]).
:- rec(sector,[sid,floorheight,ceilingheight,floorpic,ceilingpic,lightlevel,sspecial,stag,soundtraversed,
    soundtarget,svalid,specialdata,thinglist,sox,soy,sbt,sbb,sbl,sbr,slines,linecount,sfirst,srvalid]).
:- rec(side,[textureoffset,rowoffset,toptexture,bottomtexture,midtexture,sidesec,sideid]).
:- rec(line,[lid,l1x,l1y,ldx,ldy,l2x,l2y,lflags,lspecial,ltag,side0,side1,lslope,bbt,bbb,bbl,bbr,
    frontsec,backsec,lvalid,lside0,lside1]).
:- rec(seg,[sg1x,sg1y,sg2x,sg2y,sgangle,sgoffset,sgline,sgside,sgfront,sgback]).
:- rec(ss,[sssector,sscount,sssegs,ssid]).
:- rec(node,[nx,ny,ndx,ndy,child0,child1,nb0,nb1]).
:- rec(g,[
  % tables
  finesine,finetangent,tantoangle,rndtable,states,mobjinfo,weaponinfo,
  % modes
  gamemode,gameversion,gamemission,
  % random
  prnd,mrnd,
  % game
  gameaction,gamestate,gametic,leveltime,gameskill,gameepisode,gamemap,deathmatch,netgame,netdemo,
  respawnparm,fastparm,nomonsters,respawnmonsters,consoleplayer,displayplayer,playeringame,players,paused,
  menuactive,demoplayback,singledemo,usergame,secretexit,wmnext,totalkills,totalitems,totalsecret,
  demodata,demop,demoend,quit,timingdemo,
  d_skill,d_episode,d_map,
  % thinkers
  pool,nextid,allocid,thead,ttail,
  % level
  sectors,numsectors,lines,numlines,sides,numsides,subsectors,rootnode,reject,rejectlen,
  blockmap,blocklinks,bmapwidth,bmapheight,bmaporgx,bmaporgy,sharedlines,totallines,
  playerstarts,dmstarts,numdmstarts,bodyque,bodyqueslot,
  itemque,itemtime,iquehead,iquetail,
  % collision globals
  tmthing,tmflags,tmx,tmy,tmtop,tmbottom,tmleft,tmright,tmfloorz,tmceilingz,tmdropoffz,ceilingline,
  floatok,spechit,numspechit,opentop,openbottom,openrange,lowfloor,linetarget,shootz,ladamage,attackrange,
  aimslope,topslope,bottomslope,validcount,trx,try,trdx,trdy,crushchange,nofit,bulletslope,onground,
  bestslidefrac,bestslideline,tmxmove,tmymove,sightzstart,stx,sty,stdx,stdy,st2x,st2y,
  braintargets,numbraintargets,braintargeton,braineasy,corpsehit,
  % specials
  activeceilings,activeplats,buttons,scrollers,switchlist,numswitches,anims,leveltimer,leveltimecount,
  textrans,flattrans,skyflat,textureheight,numtextures,numflats,firstflat,
  % sound
  channels,sfxdefs,sfxvol,numchannels,sndout,musvol,
  % output
  hashfile,dumptic,hashname,maxtics,nodraw,startedlevel,ldirty,lhash,framedump,framefile,videoout,audioout,
  stamp,
  % ui
  ui,rend,wi,automap,skytex,fstage,fcount,ftextlen
  ]).
% button slots
:- rec(button,[btline,btwhere,bttexture,bttimer]).
:- rec(channel,[chsfx,chorigin,chox,choy,chhandle,chpos,chlen,chleft,chright]).

:- decl_fn([prandom/1,mrandom/1,fdiv/2,approxdist/2,pta2/5,mobj/2,onlineside/3,tfind/2]).
