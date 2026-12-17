// Time steps, reports from keyboard and mouse, commands, cheats (chapter 01 sections 2, 3.5 and 9).
case P_PACE:{ let now=g[G_NOW]; let st=(now/1000)*35+((now%1000)*35)/1000; if(g[G_STARTED]==0){ g[G_STARTED]=1; g[G_LASTSTEP]=st-1; g[G_SKULLCNT]=10; } let d=st-g[G_LASTSTEP]; g[G_LASTSTEP]=st; g[G_AUTODO]=select(0,clamp(d,0,4),g[G_AUDIO]!=0);
  if(d<=0){ pc=P_WAIT; } else if(g[G_MELTING]!=0){ a0=min(d,40); pc=P_MELTSTEP; } else { g[G_STEPSLEFT]=min(d,8); pc=P_PACE1; } }
case P_MELTSTEP:{ var ch=false; for(var k=0;k<a0;k++){ for(var i=0;i<160;i++){ let v=g[MELT+i]; if(v<0){ g[MELT+i]=v+1; ch=true; } else if(v<200){ g[MELT+i]=min(200,v+select(8,v+1,v<16)); ch=true; } } } cost+=8; if(!ch){ g[G_MELTING]=0; g[G_SHOWADR]=FB; pc=P_PACE7; } else { g[G_PARDONE]=0; call(P_WMELT,P_MELTMENU); } }
case P_MELTMENU:{ g[G_NCMD]=0; call(P_MENUDRAW,P_MELTMENU1); }
case P_MELTMENU1:{ g[G_UIDST]=SHOWB; call(P_FLUSH,P_MELTMENU2); }
case P_MELTMENU2:{ g[G_UIDST]=FB; g[G_SHOWADR]=SHOWB; pc=P_PACE7; }
case P_PACE1:{ if(g[G_AMCLOSED]!=0){ g[G_AMCLOSED]=0; a0=0; if(g[G_PHASE]==0){ call(P_CHEATKEY,P_PACE1); } }
  else if(g[G_EVUSED]!=g[G_EVMADE]){ if(g[G_EVMADE]-g[G_EVUSED]>=64){ g[G_EVUSED]=g[G_EVMADE]; } else { let q=EVQ+(g[G_EVUSED]&63)*4; g[G_EVUSED]+=1; g[G_EVT]=g[q]; g[G_EVK]=g[q+1]; g[G_EVX]=g[q+2]; g[G_EVY]=g[q+3]; if(g[G_NOINPUT]==0){ call(P_MENUEV,P_REP1); } } } else { pc=P_PACE2; } }
case P_PACE2:{ g[G_SKULLCNT]-=1; if(g[G_SKULLCNT]<=0){ g[G_SKULLCNT]=8; g[G_SKULL]^=1; } g[G_STEPSLEFT]-=1; if(g[G_CMDMADE]-g[G_CMDUSED]<=2){ call(P_MKCMD,P_PACE3); } else { pc=P_PACE3; } }
case P_PACE3:{ if(g[G_STEPSLEFT]>0){ pc=P_PACE1; } else { call(P_SOUNDS,P_PACE4); } }
case P_PACE4:{ if(g[G_DONE]!=0){ pc=P_PACE7; } else if(g[G_CMDMADE]!=g[G_CMDUSED]){ push(g[G_CMDUSED]+1); call(P_TIC,P_PACE5); } else if(g[G_FIRSTGROUP]==0){ g[G_FIRSTGROUP]=1; pc=P_PACE7; } else { call(P_DRAW,P_PACE6); } }
case P_PACE5:{ g[G_CMDUSED]=pop(); pc=P_PACE4; }
case P_PACE6:{ if(g[G_MELTING]!=0){ a0=1; g[G_SHOWADR]=OLD; } else { g[G_SHOWADR]=FB; } pc=P_PACE7; }
case P_PACE7:{ if(g[G_AUTODO]>0){ g[G_AUTODO]-=1; g[G_AUN]=g[G_AUSEQ]&(AUMAX-1); g[G_PARDONE]=0; call(P_WMIX,P_PACE8); } else { g[G_PARDONE]=0; pc=P_WSHOW; } }
case P_PACE8:{ g[G_AUSEQ]+=1; pc=P_PACE7; }
// ---- who gets a report (section 2.2)
case P_REP1:{ let t=g[G_EVT]; let k=g[G_EVK]; let ph=g[G_PHASE]; if(rv!=0){ pc=P_PACE1; }
  else if(ph==0&&t==1&&k==K_F12&&(g[G_DEATHMATCH]==0||g[G_SINGLEDEMO]!=0)){ var n=g[G_VIEWP]; loop{ n=(n+1)&3; if(g[PLR+n*PLSZ+PL_IN]!=0||n==g[G_CONSOLE]){ break; } } g[G_VIEWP]=n; pc=P_PACE1; }
  else if(g[G_ACTION]==0&&g[G_SINGLEDEMO]==0&&(ph==3||g[G_DEMOPLAY]!=0)){ pc=P_PACE1; if(t==1||(t==2&&k!=0)){ call(P_MENUOPEN,P_PACE1); } }
  else if(ph==0){ if(t==1&&k==13){ g[G_MSGON]=bi(g[G_MSGLEN]>0); g[G_MSGCNT]=140; pc=P_PACE1; } else if(t==1){ a0=k; call(P_CHEATKEY,P_REP2); } else { pc=P_REP2; } }
  else if(ph==2&&t==1){ a0=k; call(P_FINKEY,P_REP3); } else { pc=P_REP4; } }
case P_REP2:{ if(g[G_EVT]<2){ a1=g[G_EVT]; a2=g[G_EVK]; call(P_AMKEY,P_REP3); } else { pc=P_REP4; } }
case P_REP3:{ if(rv!=0){ pc=P_PACE1; } else { pc=P_REP4; } }
case P_REP4:{ let t=g[G_EVT]; let k=g[G_EVK]&255; pc=P_PACE1; if(t==1){ if(k==K_PAUSE){ g[G_SENDPAUSE]=1; } else if(k==K_NEXTW){ g[G_WPREQ]=1; } else if(k==K_PREVW){ g[G_WPREQ]=-1; } else { g[KEYS+k]=1; } } else if(t==0){ g[KEYS+k]=0; } else { g[G_MB]=k; g[G_MDX]=(g[G_EVX]*(g[G_MSENS]+5))/10; g[G_MDY]=(g[G_EVY]*(g[G_MSENS]+5))/10; } }
// ---- a command (section 2.5)
case P_MKCMD:{ ret(); let run=g[KEYS+K_SHIFT]!=0||g[G_ALWAYSRUN]!=0; let mb=g[G_MB]; let strafe=g[KEYS+K_ALT]!=0||(mb&2)!=0; let w=g[G_OPTWASD]!=0; let tb=select(g[G_TURBO],100,g[G_TURBO]==0);
  let fs=select(25,50,run)*tb/100; let ss=select(24,40,run)*tb/100; let lim=50*tb/100; var f=0; var s=0; var t=0; var b=0; let kr=g[KEYS+K_RIGHT]!=0; let kl=g[KEYS+K_LEFT]!=0;
  if(kr||kl){ g[G_TURNHELD]+=1; } else { g[G_TURNHELD]=0; } let tv=select(select(640,1280,run),320,g[G_TURNHELD]<6); if(kr){ if(strafe){ s+=ss; } else { t-=tv; } } if(kl){ if(strafe){ s-=ss; } else { t+=tv; } }
  if(g[KEYS+K_UP]!=0||(w&&g[KEYS+119]!=0)){ f+=fs; } if(g[KEYS+K_DOWN]!=0||(w&&g[KEYS+115]!=0)){ f-=fs; } if(g[KEYS+44]!=0||(w&&g[KEYS+97]!=0)){ s-=ss; } if(g[KEYS+46]!=0||(w&&g[KEYS+100]!=0)){ s+=ss; }
  if(g[KEYS+K_CTRL]!=0||(mb&1)!=0){ b|=1; } if(g[KEYS+32]!=0){ b|=2; g[G_DCCOUNT]=0; }
  var wn=-1; if(g[G_WPREQ]!=0&&g[G_PHASE]==0){ let p=PLR+g[G_CONSOLE]*PLSZ; var cur=g[p+PL_PENDING]; if(cur==10){ cur=g[p+PL_READY]; } var i=0; for(;i<9;i++){ if(g[T_WPORDER+i]==cur){ break; } } let st=i; let md=g[G_MODE];
    loop{ i=(i+9+g[G_WPREQ])%9; let c=g[T_WPORDER+i]; let ok=g[p+PL_OWNED+c]!=0&&!(c==8&&md!=MODE_DOOM2)&&!((c==5||c==6)&&md==MODE_SHAREWARE)&&!(c==0&&g[p+PL_OWNED+7]!=0&&g[p+PL_POWER+1]==0); if(ok||i==st){ break; } } wn=g[T_WPORDER+i]; if(wn==7){ wn=0; } if(wn==8){ wn=2; } }
  else { for(var i=0;i<8;i++){ if(g[KEYS+49+i]!=0){ wn=i; break; } } } g[G_WPREQ]=0; if(wn>=0){ b|=4|(wn<<3u); }
  if((mb&4)!=0){ f+=fs; } for(var i=0;i<2;i++){ // double clicks: middle button, strafe button
    let q=DCLK+i*3; let on=select(mb&2,mb&4,i==0)!=0; if(i==0&&g[KEYS+32]!=0){ g[q+2]=0; } if(bi(on)!=g[q]&&g[q+1]>1){ g[q]=bi(on); if(on){ g[q+2]+=1; } if(g[q+2]==2){ b|=2; g[q+2]=0; } else { g[q+1]=0; } } else { g[q+1]+=1; if(g[q+1]>20){ g[q+2]=0; g[q]=0; } } }
  f+=g[G_MDY]; if(strafe){ s+=g[G_MDX]*2; } else { t-=g[G_MDX]*8; } g[G_MDX]=0; g[G_MDY]=0; f=clamp(f,-lim,lim); s=clamp(s,-lim,lim);
  if(g[G_SENDPAUSE]!=0){ g[G_SENDPAUSE]=0; b=129; } if(g[G_SENDSAVE]!=0){ b=130+(g[G_SENDSAVE]-1)*4; g[G_SENDSAVE]=0; }
  let c=CMDQ+(g[G_CMDMADE]&7)*5; g[c]=(f<<24u)>>24u; g[c+1]=(s<<24u)>>24u; g[c+2]=(t<<16u)>>16u; g[c+3]=b; g[c+4]=0; g[G_CMDMADE]+=1; }
// ---- cheats (section 9): a0 the key
case P_CHEATKEY:{ ret(); let k=a0; let p=PLR+g[G_CONSOLE]*PLSZ; let m=g[p+PL_MO]; let d2=g[G_MODE]==MODE_DOOM2; var t=-1; if(g[G_NETGAME]==0){
  if(g[G_SKILL]!=4){
   if(cheat(2,k)){ g[p+PL_CHEATS]^=2; let on=(g[p+PL_CHEATS]&2)!=0; if(on){ g[p+PL_HEALTH]=100; if(m!=0){ g[m+O_HEALTH]=100; } } t=select(TX_cheat_god_mode_off,TX_cheat_god_mode_on,on); }
   else if(cheat(4,k)){ arm(p); t=TX_cheat_weapons; } else if(cheat(3,k)){ arm(p); for(var i=0;i<6;i++){ g[p+PL_CARDS+i]=1; } t=TX_cheat_weapons_and_keys; }
   else if(cheat(0,k)){ let a=g[CHPAR]-48; let b=g[CHPAR+1]-48; t=TX_cheat_music; if(d2||g[G_VERSION]<VER_ULTIMATE){ let n=10*a+b; if(n>35){ t=TX_cheat_no_such_music; } else { g[G_MUSICWANT]=MUS_runnin+n-1; } } else { let n=9*(a-1)+b-1; if(n>31){ t=TX_cheat_no_such_music; } else { g[G_MUSICWANT]=MUS_e1m1+n; } } }
   else if(cheat(select(5,6,d2),k)){ g[p+PL_CHEATS]^=1; t=select(TX_cheat_no_clipping_off,TX_cheat_no_clipping_on,(g[p+PL_CHEATS]&1)!=0); }
   for(var i=0;i<6;i++){ if(cheat(7+i,k)){ let q=p+PL_POWER+i; if(g[q]==0){ let z=give_power(p,i); } else { g[q]=select(1,0,i==1); } t=TX_cheat_power_up_toggled; } }
   if(cheat(13,k)){ t=TX_cheat_power_up_list; } else if(cheat(1,k)){ g[p+PL_OWNED+7]=1; g[p+PL_POWER]=1; t=TX_cheat_chainsaw; } else if(cheat(15,k)){ t=TX_cheat_position; } }
  if(cheat(14,k)){ let a=g[CHPAR+2]-48; let b=g[CHPAR+3]-48; var e=a; var mp=b; var ok=false; if(d2){ e=1; mp=a*10+b; ok=mp>=1&&mp<=40; } else { ok=e>=1&&e<=select(3,4,g[G_VERSION]>=VER_ULTIMATE)&&mp>=1&&mp<=9; }
    if(ok){ t=TX_cheat_changing_level; g[G_NEWSKILL]=g[G_SKILL]; g[G_NEWEP]=e; g[G_NEWMAP]=mp; g[G_ACTION]=GA_NEWGAME; } } }
  if(t>=0){ g[p+PL_MSG]=t+1; } }
case P_WMELT:{ if(g[G_PARDONE]==0){ run=false; } else { ret(); } }
