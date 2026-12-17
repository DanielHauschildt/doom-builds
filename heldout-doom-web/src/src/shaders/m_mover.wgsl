// Turns of doors, floors, ceilings and lifts (chapter 08 sections 5 to 8).
case P_MOVER:{ let m=g[G_CURTH]; let k=g[m]; pc=P_MOVER1;
 if(k==K_DOOR){ let ty=g[m+M_0]; let s=g[m+M_1]; let d=g[m+M_4];
  if(d==1||d==-1){ a0=s; a1=g[m+M_3]; a2=select(g[s+S_FLOORH],g[m+M_2],d==1); a3=0; a4=1; a5=d; call(P_PLANE,P_MOVER1); }
  else { ret(); if(d==0||d==2){ let c=g[m+M_6]-1; g[m+M_6]=c; if(c==0){
    if(d==0){ if(ty==0){ g[m+M_4]=-1; snd(s,SFX_dorcls); } if(ty==5){ g[m+M_4]=-1; snd(s,SFX_bdcls); } if(ty==1){ g[m+M_4]=1; snd(s,SFX_doropn); } }
    else if(ty==4){ g[m+M_4]=1; g[m+M_0]=0; snd(s,SFX_doropn); } } } } }
 else if(k==K_FLOOR){ a0=g[m+M_2]; a1=g[m+M_7]; a2=g[m+M_6]; a3=g[m+M_1]; a4=0; a5=g[m+M_3]; call(P_PLANE,P_MOVER1); }
 else if(k==K_CEIL){ let d=g[m+M_6]; if(d==0){ ret(); } else { a0=g[m+M_1]; a1=g[m+M_4]; a2=select(g[m+M_2],g[m+M_3],d==1); a3=select(g[m+M_5],0,d==1); a4=1; a5=d; call(P_PLANE,P_MOVER1); } }
 else { let ph=g[m+M_6]; let s=g[m+M_0];
  if(ph<=1){ a0=s; a1=g[m+M_1]; a2=select(g[m+M_2],g[m+M_3],ph==0); a3=select(0,g[m+M_8],ph==0); a4=0; a5=select(-1,1,ph==0); call(P_PLANE,P_MOVER1); }
  else { ret(); if(ph==2){ let c=g[m+M_5]-1; g[m+M_5]=c; if(c==0){ g[m+M_6]=select(1,0,g[s+S_FLOORH]==g[m+M_2]); snd(s,SFX_pstart); } } } } }
case P_MOVER1:{ let m=g[G_CURTH]; let k=g[m]; let r=rv; let t8=(g[G_LEVELTIME]&7)==0; ret();
 if(k==K_DOOR){ let ty=g[m+M_0]; let s=g[m+M_1];
  if(g[m+M_4]==-1){ if(r==2){ if(ty==0||ty==2||ty==5||ty==7){ if(ty>=5){ snd(s,SFX_bdcls); } g[s+S_MOVER]=0; g[m]=0; } else if(ty==1){ g[m+M_4]=0; g[m+M_6]=1050; } }
   else if(r==1&&ty!=2&&ty!=7){ g[m+M_4]=1; snd(s,SFX_doropn); } }
  else if(r==2){ if(ty==0||ty==5){ g[m+M_4]=0; g[m+M_6]=g[m+M_5]; } else if(ty==1||ty==3||ty==6){ g[s+S_MOVER]=0; g[m]=0; } } }
 else if(k==K_FLOOR){ let ty=g[m+M_0]; let s=g[m+M_2]; if(t8){ snd(s,SFX_stnmov); }
  if(r==2){ g[s+S_MOVER]=0; let d=g[m+M_3]; if((d==1&&ty==11)||(d==-1&&ty==6)){ g[s+S_SPECIAL]=g[m+M_4]; g[s+S_FPIC]=g[m+M_5]; } g[m]=0; if(t8){ sp+=1; a0=s; pc=P_PSTOP; } else { snd(s,SFX_pstop); } } }
 else if(k==K_CEIL){ let ty=g[m+M_0]; let s=g[m+M_1]; let d=g[m+M_6]; if(t8&&ty!=5){ snd(s,SFX_stnmov); } var end=false;
  if(d==1){ if(r==2){ if(ty==1){ end=true; } else if(ty>=3){ g[m+M_6]=-1; if(ty==5){ snd(s,SFX_pstop); } } } }
  else { if(r==2){ if(ty==3||ty==5){ g[m+M_4]=FU; } if(ty==5){ snd(s,SFX_pstop); } if(ty>=3){ g[m+M_6]=1; } else if(ty==0||ty==2){ end=true; } } else if(r==1&&(ty==2||ty==3||ty==5)){ g[m+M_4]=FU/8; } }
  if(end){ for(var i=0;i<30;i++){ if(g[CEILL+i]==m){ g[CEILL+i]=0; g[s+S_MOVER]=0; g[m]=0; break; } } } }
 else { let ty=g[m+M_10]; let s=g[m+M_0]; let ph=g[m+M_6];
  if(ph==0){ if(t8&&(ty==2||ty==3)){ snd(s,SFX_stnmov); }
   if(r==1){ g[m+M_5]=g[m+M_4]; g[m+M_6]=1; snd(s,SFX_pstart); }
   else if(r==2){ g[m+M_5]=g[m+M_4]; g[m+M_6]=2; if(ty!=0){ for(var i=0;i<30;i++){ if(g[LIFTL+i]==m){ g[LIFTL+i]=0; } } g[s+S_MOVER]=0; g[m]=0; } if(t8&&(ty==2||ty==3)){ sp+=1; a0=s; pc=P_PSTOP; } else { snd(s,SFX_pstop); } } }
  else if(r==2){ g[m+M_5]=g[m+M_4]; g[m+M_6]=2; snd(s,SFX_pstop); } } }
case P_PSTOP:{ snd(a0,SFX_pstop); ret(); }
// ---- moving a floor or ceiling: a0 sector, a1 speed, a2 goal, a3 crushing, a4 1 for ceilings, a5 direction; rv 0 moved, 1 blocked, 2 arrived
case P_PLANE:{ let h=a0+select(S_FLOORH,S_CEILH,a4==1); let v=g[h]; g[G_PLH]=h; g[G_PLOLD]=v; let nv=v+a5*a1; let last=select((nv<a2),(nv>a2),a5==1); g[G_PLCRUSH]=a3;
 g[h]=select(nv,a2,last); g[G_PLMODE]=select(select(1,2,(a4==0&&a5==1)||(a4==1&&a5==-1)),0,last); if(a4==1&&a5==1&&!last){ g[G_PLMODE]=3; } g[G_PLSEC]=a0; a1=a3; call(P_SQUEEZE,P_PLANE1); }
case P_PLANE1:{ let m=g[G_PLMODE]; let no=rv!=0; rv=select(1,2,m==0);
 if(!no||m==3){ rv=select(0,2,m==0); ret(); } else if(m==2&&g[G_PLCRUSH]==1){ ret(); } else { g[g[G_PLH]]=g[G_PLOLD]; a0=g[G_PLSEC]; a1=g[G_PLCRUSH]; call(P_SQUEEZE,P_PLANE2); } }
case P_PLANE2:{ rv=select(1,2,g[G_PLMODE]==0); ret(); }
// ---- squeeze check (chapter 05 section 12): a0 sector, a1 crushing; rv 1 if something doesn't fit
case P_SQUEEZE:{ g[G_SQSEC]=a0; g[G_CRUSH]=a1; g[G_NOFIT]=0; g[G_INSQUEEZE]=1; g[G_SQX]=g[a0+S_BXL]; g[G_SQY]=g[a0+S_BYL]; g[G_SQT]=-1; pc=P_SQ1; }
case P_SQ1:{ let s=g[G_SQSEC]; let xh=g[s+S_BXH]; let yl=g[s+S_BYL]; let yh=g[s+S_BYH]; var bx=g[G_SQX]; var by=g[G_SQY]; var t=g[G_SQT]; let w=g[G_BMW]; let h=g[G_BMH];
 loop{ if(t==-1){ if(bx>xh||yl>yh){ break; } t=0; if(bx>=0&&by>=0&&bx<w&&by<h){ t=g[BLINK+by*w+bx]; } } if(t!=0){ break; } t=-1; by+=1; if(by>yh){ by=yl; bx+=1; } }
 g[G_SQX]=bx; g[G_SQY]=by; g[G_SQT]=t;
 if(t==-1){ g[G_INSQUEEZE]=0; rv=g[G_NOFIT]; ret(); } else { push(bi(g[t+O_Z]==g[t+O_FLOORZ])); a0=t; a1=g[t+O_X]; a2=g[t+O_Y]; call(P_CHKPOS,P_SQ2); } }
case P_SQ2:{ let on=pop(); let t=g[G_SQT]; let fz=g[G_TMFLOOR]; let cz=g[G_TMCEIL]; let h=g[t+O_HEIGHT]; g[t+O_FLOORZ]=fz; g[t+O_CEILZ]=cz; let f=g[t+O_FLAGS]; pc=P_SQN;
 if(on!=0){ g[t+O_Z]=fz; } else if(g[t+O_Z]+h>cz){ g[t+O_Z]=cz-h; }
 if(cz-fz<h){
  if(g[t+O_HEALTH]<=0){ a0=t; a1=ST_crushed_remains; call(P_SETST,P_SQ3); }
  else if((f&MF_dropped)!=0){ a0=t; call(P_REMOVE,P_SQN); }
  else if((f&MF_shootable)!=0){ g[G_NOFIT]=1; if(g[G_CRUSH]!=0&&(g[G_LEVELTIME]&3)==0){ a0=t; a1=0; a2=0; a3=10; call(P_DAMAGE,P_SQ4); } } } }
case P_SQ3:{ let t=g[G_SQT]; g[t+O_FLAGS]&=~MF_solid; g[t+O_HEIGHT]=0; g[t+O_RADIUS]=0; pc=P_SQN; }
case P_SQ4:{ let t=g[G_SQT]; a0=g[t+O_X]; a1=g[t+O_Y]; a2=g[t+O_Z]+g[t+O_HEIGHT]/2; a3=MT_blood; call(P_SPAWN,P_SQ5); }
case P_SQ5:{ g[rv+O_MX]=spread(12u); g[rv+O_MY]=spread(12u); pc=P_SQN; }
case P_SQN:{ g[G_SQT]=g[g[G_SQT]+O_BNEXT]; pc=P_SQ1; }
