// One tic, pending changes, recordings, start of games and levels (chapters 01 and 12).
case P_WAIT:{ if(g[G_GO]!=0){ g[G_GO]=0; pc=P_TOP; } else { run=false; } }
case P_TOP:{ // free: tics one after the other as fast as possible; otherwise by time steps
 if(g[G_DONE]!=0||g[G_ERR]!=0){ pc=P_WAIT; }
 else if(g[G_FREE]!=0){ if(g[G_GAMETIC]>=g[G_TICLIMIT]){ pc=P_WAIT; } else { call(P_TIC,P_TOPDRAW); } }
 else { pc=P_PACE; } }
case P_TOPDRAW:{ pc=P_TOP; if(g[G_DRAWON]!=0&&g[G_DONE]==0){ if(g[G_FIRSTGROUP]==0){ g[G_FIRSTGROUP]=1; } else { call(P_DRAW,P_TOPCAP); } } }
case P_TOPCAP:{ pc=P_TOP; if(g[G_MELTING]!=0){ call(P_DRAW,P_TOPCAP); } }
case P_TIC:{ g[G_DEMOENDED]=0; if(g[G_ADVANCE]!=0){ g[G_ADVANCE]=0; call(P_TITLESTEP,P_TIC0); } else { pc=P_TIC0; } }
case P_TIC0:{ push(0); pc=P_TIC1; }
case P_TIC1:{ let i=g[STK+sp-1]; if(i==4){ sp-=1; pc=P_ACT; } else { g[STK+sp-1]=i+1; let p=PLR+i*PLSZ; if(g[p+PL_IN]!=0&&g[p+PL_LIFE]==2){ if(g[G_NETGAME]==0){ g[G_ACTION]=GA_LOADLEVEL; } else { a0=i; call(P_REBORN,P_TIC1); } } } }
case P_ACT:{ let a=g[G_ACTION]; g[G_ACTION]=0; switch(a){
  case 0:{ pc=P_CMDS; } case GA_LOADLEVEL:{ call(P_LOADLEVEL,P_ACT); }
  case GA_NEWGAME:{ g[G_DEMOPLAY]=0; g[G_NETGAME]=0; g[G_DEATHMATCH]=0; for(var i=1;i<4;i++){ g[PLR+i*PLSZ+PL_IN]=0; } g[G_CONSOLE]=0; g[G_OPTRESPAWN]=0; g[G_OPTFAST]=0; g[G_OPTNOMON]=0; a0=g[G_NEWSKILL]; a1=g[G_NEWEP]; a2=g[G_NEWMAP]; call(P_STARTGAME,P_ACT); }
  case GA_LOADGAME:{ call(P_LOADGAME,P_ACT); } case GA_SAVEGAME:{ call(P_SAVEGAME,P_ACT); } case GA_PLAYDEMO:{ call(P_PLAYDEMO,P_ACT); }
  case GA_COMPLETED:{ call(P_COMPLETED,P_ACT); } case GA_VICTORY:{ call(P_FINALE,P_ACT); }
  case GA_WORLDDONE:{ g[G_AMHIDE]=0; g[G_MAP]=g[G_WMNEXT]+1; call(P_LOADLEVEL,P_ACT); } default:{ } } }
case P_CMDS:{ var end=false; pc=P_PHASE; let gt=g[G_GAMETIC];
 for(var i=0;i<4;i++){ let p=PLR+i*PLSZ; if(g[p+PL_IN]==0){ continue; }
  if(i==g[G_CONSOLE]&&g[G_CMDUSED]!=g[G_CMDMADE]){ let c=CMDQ+(g[G_CMDUSED]&7)*5; for(var k=0;k<5;k++){ g[p+PL_FWD+k]=g[c+k]; } g[G_CMDUSED]+=1; } else if(g[G_DEMOPLAY]==0){ for(var k=0;k<5;k++){ g[p+PL_FWD+k]=0; } }
  if(g[G_DEMOPLAY]!=0){ let d=g[G_DEMOP]; if(d>=g[G_DEMOEND]||wb(d)==128){ end=true; 
     g[G_DEMOPLAY]=0; g[G_NETGAME]=0; g[G_DEATHMATCH]=0; for(var k=1;k<4;k++){ g[PLR+k*PLSZ+PL_IN]=0; } g[G_CONSOLE]=0; g[G_OPTRESPAWN]=0; g[G_OPTFAST]=0; g[G_OPTNOMON]=0; g[G_USERGAME]=0; g[G_DEMOENDED]=1;
     if(g[G_SINGLEDEMO]!=0){ g[G_DONE]=1; ret(); break; } g[G_ADVANCE]=1; for(var k=0;k<5;k++){ g[p+PL_FWD+k]=0; } if(i>0){ break; } }
   else { g[p+PL_FWD]=(wb(d)<<24u)>>24u; g[p+PL_SIDE]=(wb(d+1)<<24u)>>24u; g[p+PL_TURN]=(wb(d+2)<<24u)>>16u; g[p+PL_BUTTONS]=wb(d+3); g[G_DEMOP]=d+4; } }
  if(g[p+PL_FWD]>50){ g[G_TURBOED]|=1<<u32(i); }
  if((gt&31)==0&&((gt>>5u)&3)==i&&(g[G_TURBOED]&(1<<u32(i)))!=0){ g[G_TURBOED]&=~(1<<u32(i)); g[G_TURBOWHO]=i; msg(PLR+g[G_CONSOLE]*PLSZ,TX_turbo); } }
 if(g[G_DONE]==0){ for(var i=0;i<4;i++){ let p=PLR+i*PLSZ; let b=g[p+PL_BUTTONS]; if(g[p+PL_IN]!=0&&(b&128)!=0){ if((b&3)==1){ g[G_PAUSED]^=1; } if((b&3)==2){ g[G_SAVESLOT]=(b>>2u)&7; g[G_ACTION]=GA_SAVEGAME; } } } } }
case P_PHASE:{ switch(g[G_PHASE]){ case 0:{ call(P_LEVEL,P_UITIC); } case 1:{ call(P_WITIC,P_TICEND); } case 2:{ call(P_FINTIC,P_TICEND); } default:{ g[G_PAGETIC]-=1; if(g[G_PAGETIC]<0){ g[G_ADVANCE]=1; } pc=P_TICEND; } } }
case P_LEVEL:{ let vz=g[PLR+g[G_CONSOLE]*PLSZ+PL_VIEWZ]; if(g[G_PAUSED]!=0||(g[G_MENUON]!=0&&g[G_NETGAME]==0&&g[G_DEMOPLAY]==0&&vz!=1)){ ret(); } else { push(0); pc=P_LEVEL1; } }
case P_LEVEL1:{ let i=g[STK+sp-1]; if(i==4){ sp-=1; g[G_CURTH]=g[G_THFIRST]; pc=P_THINK; } else { g[STK+sp-1]=i+1; let p=PLR+i*PLSZ; if(g[p+PL_IN]!=0){ a0=p; call(P_PLAYER,P_LEVEL1); } } }
case P_THINKEND:{ call(P_UPDSPEC,P_LEVEL2); }
case P_LEVEL2:{ call(P_ITEMBACK,P_LEVEL3); }
case P_LEVEL3:{ g[G_LEVELTIME]+=1; ret(); }
case P_TICEND:{ call(P_SOUNDS,P_TICEND1); }
case P_TICEND1:{ g[G_GAMETIC]+=1; if(g[G_HASHON]!=0&&g[G_PHASE]==0){ pc=P_HASH; } else { ret(); } }
// ---- starting a game: a0 skill, a1 episode, a2 map (chapter 01 section 4.1)
case P_STARTGAME:{ var ep=a1; var mp=a2; let md=g[G_MODE]; let sk=min(a0,4); g[G_PAUSED]=0;
 if(g[G_VERSION]>=VER_ULTIMATE){ if(ep==0){ ep=4; } } else { ep=clamp(ep,1,3); } if(md==MODE_SHAREWARE){ ep=min(ep,1); } mp=max(mp,1); if(md!=MODE_DOOM2){ mp=min(mp,9); }
 g[G_RNDPOS]=0; g[G_MRNDPOS]=0; g[G_RESPAWN]=bi(sk==4||g[G_OPTRESPAWN]!=0);
 let old=g[G_SKILL]; if(g[G_OPTFAST]!=0||(sk==4&&old!=4)){ for(var i=477;i<=489;i++){ g[STT+i*STSZ+2]=g[STT+i*STSZ+2]>>1u; } g[TIT+MT_baron_shot*TISZ+I_SPEED]=20*FU; g[TIT+MT_cacodemon_shot*TISZ+I_SPEED]=20*FU; g[TIT+MT_imp_shot*TISZ+I_SPEED]=20*FU; }
 else if(old==4&&sk!=4){ for(var i=477;i<=489;i++){ g[STT+i*STSZ+2]*=2; } g[TIT+MT_baron_shot*TISZ+I_SPEED]=15*FU; g[TIT+MT_cacodemon_shot*TISZ+I_SPEED]=10*FU; g[TIT+MT_imp_shot*TISZ+I_SPEED]=10*FU; }
 for(var i=0;i<4;i++){ g[PLR+i*PLSZ+PL_LIFE]=2; } g[G_DEMOPLAY]=0; if(g[G_AMACTIVE]!=0){ g[G_AMACTIVE]=0; g[G_AMCLOSEDEV]=1; } g[G_AMHIDE]=0; g[G_USERGAME]=1; g[G_EPISODE]=ep; g[G_MAP]=mp; g[G_SKILL]=sk;
 var sky=ep; if(md==MODE_DOOM2){ sky=1; if(mp>=12){ sky=2; } if(mp>=21){ sky=3; } } else if(ep<1||ep>4){ sky=1; } g[G_SKYTEX]=tex_find(0x00594b53|((48+sky)<<24u),0); pc=P_LOADLEVEL; }
case P_PLAYDEMO:{ var d=g[G_DEMOADR]; var n=g[G_DEMOLEN]; if(d<0){ let l=find_lump(g[G_DEMON0],g[G_DEMON1]); if(l<0){ fatal(20); d=0; n=0; } else { d=g[LDIR+l*4]; n=g[LDIR+l*4+1]; } }
 if(pc!=P_HALT){ if(wb(d)!=109){ g[G_ERRARG]=wb(d); fatal(21); } else {
  g[G_DEATHMATCH]=wb(d+4); g[G_OPTRESPAWN]=wb(d+5); g[G_OPTFAST]=wb(d+6); g[G_OPTNOMON]=wb(d+7); g[G_CONSOLE]=wb(d+8); for(var i=0;i<4;i++){ g[PLR+i*PLSZ+PL_IN]=bi(wb(d+9+i)!=0); }
  g[G_NETGAME]=bi(wb(d+10)!=0||g[G_OPTSOLONET]!=0); g[G_DEMOP]=d+13; g[G_DEMOEND]=d+n; a0=wb(d+1); a1=wb(d+2); a2=wb(d+3); call(P_STARTGAME,P_PLAYDEMO1); } } }
case P_PLAYDEMO1:{ g[G_USERGAME]=0; g[G_DEMOPLAY]=1; ret(); }
// title loop (section 7)
case P_TITLESTEP:{ let s=g[G_TITLESEQ]; let n=select(6,7,g[G_VERSION]==VER_ULTIMATE||g[G_VERSION]==VER_FINAL); let nx=(s+1)%n; g[G_TITLESEQ]=nx; let d2=g[G_MODE]==MODE_DOOM2; g[PLR+g[G_CONSOLE]*PLSZ+PL_LIFE]=0; g[G_PAUSED]=0; g[G_USERGAME]=0; g[G_ACTION]=0; ret();
 if(nx==0||nx==2||nx==4){ g[G_PHASE]=3; g[G_PAGETIC]=select(200,select(170,385,d2),nx==0||(nx==4&&d2)); g[G_PAGELUMP]=g[select(LN_CREDIT,LN_TITLEPIC,nx==0||(nx==4&&d2))]; if(nx==4&&!d2&&g[G_VERSION]<VER_ULTIMATE){ g[G_PAGELUMP]=g[LN_HELP2]; }
  if(nx==0||(nx==4&&d2)){ g[G_MUSICWANT]=select(MUS_intro,MUS_dm2ttl,d2); } }
 else { g[G_ACTION]=GA_PLAYDEMO; g[G_DEMOADR]=-1; g[G_DEMON0]=0x4f4d4544; g[G_DEMON1]=49+select(nx>>1u,3,nx==6); } }
// ---- end of a level (section 6)
case P_COMPLETED:{ for(var i=0;i<4;i++){ let p=PLR+i*PLSZ; if(g[p+PL_IN]==0){ continue; } for(var k=0;k<6;k++){ g[p+PL_POWER+k]=0; g[p+PL_CARDS+k]=0; } g[g[p+PL_MO]+O_FLAGS]&=~MF_shadowed; g[p+PL_EXTRALIGHT]=0; g[p+PL_FIXEDMAP]=0; g[p+PL_DMGCNT]=0; g[p+PL_BONUSCNT]=0; }
 if(g[G_AMACTIVE]!=0){ g[G_AMACTIVE]=0; g[G_AMCLOSED]=1; } g[G_AMHIDE]=1; let m=g[G_MAP]; let d2=g[G_MODE]==MODE_DOOM2; let ep=g[G_EPISODE]; let sec=g[G_SECRETEXIT]!=0; ret();
 if(!d2&&(m==8||(m==5&&g[G_VERSION]==VER_CHEX))){ g[G_ACTION]=GA_VICTORY; }
 else { if(!d2&&m==9){ for(var i=0;i<4;i++){ g[PLR+i*PLSZ+PL_DIDSECRET]=1; } }
  var nx=g[G_WMNEXT]; if(d2){ if(sec){ if(m==15){ nx=30; } if(m==31){ nx=31; } } else { nx=m; if(m==31||m==32){ nx=15; } } }
  else if(sec){ nx=8; } else if(m==9){ if(ep==1){ nx=3; } if(ep==2){ nx=5; } if(ep==3){ nx=6; } if(ep==4){ nx=2; } } else { nx=m; }
  g[G_WMNEXT]=nx; g[G_WMLAST]=m-1; g[G_WMSECRET]=g[PLR+g[G_CONSOLE]*PLSZ+PL_DIDSECRET]; g[G_WMMAXK]=g[G_TOTALKILLS]; g[G_WMMAXI]=g[G_TOTALITEMS]; g[G_WMMAXS]=g[G_TOTALSECRET]; g[G_WMTIME]=g[G_LEVELTIME];
  g[G_WMPAR]=35*g[select(T_PAR+clamp((ep-1)*9+m-1,0,26),T_PAR+26+clamp(m+select(0,1,!d2),1,33),d2||ep>3)]; if(d2&&m==33){ g[G_WMPAR]=-168538955; }
  g[G_PHASE]=1; pop_start_wi(); } }
// after the intermission (section 6.4)
case P_WORLDDONE:{ let sec=g[G_SECRETEXIT]!=0; let m=g[G_MAP]; g[G_ACTION]=GA_WORLDDONE; if(sec){ g[PLR+g[G_CONSOLE]*PLSZ+PL_DIDSECRET]=1; }
 if(g[G_MODE]==MODE_DOOM2&&(m==6||m==11||m==20||m==30||((m==15||m==31)&&sec))){ g[G_ACTION]=0; pc=P_FINALE; } else { ret(); } }
