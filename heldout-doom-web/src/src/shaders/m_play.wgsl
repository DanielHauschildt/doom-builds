// A player's tic (chapter 04 section 9): a0 player
case P_PLAYER:{ let p=a0; let m=g[p+PL_MO]; push(p); var f=g[m+O_FLAGS]&~MF_no_clipping; if((g[p+PL_CHEATS]&1)!=0){ f|=MF_no_clipping; }
 if((f&MF_just_attacked)!=0){ g[p+PL_TURN]=0; g[p+PL_FWD]=100; g[p+PL_SIDE]=0; f&=~MF_just_attacked; } g[m+O_FLAGS]=f;
 if(g[p+PL_LIFE]==1){ call(P_PSPTIC,P_PLDEAD); }
 else if(g[m+O_REACT]!=0){ g[m+O_REACT]-=1; pc=P_PLAY2; }
 else { let a=g[m+O_ANG]+(g[p+PL_TURN]<<16u); g[m+O_ANG]=a; let gr=bi(g[m+O_Z]<=g[m+O_FLOORZ]); g[G_ONGROUND]=gr; let fw=g[p+PL_FWD]; let sd=g[p+PL_SIDE];
  if(gr!=0&&fw!=0){ push_body(m,a,fw*2048); } if(gr!=0&&sd!=0){ push_body(m,a-0x40000000,sd*2048); }
  pc=P_PLAY2; if((fw|sd)!=0&&g[m+O_STATE]==ST_player){ a0=m; a1=ST_player_chase_1; call(P_SETST,P_PLAY2); } } }
case P_PLAY2:{ let p=g[STK+sp-1]; eye(p); let m=g[p+PL_MO]; let s=g[m+O_SECTOR]; let sc=g[s+S_SPECIAL]; pc=P_PLAY4; var d=0; let lt=(g[G_LEVELTIME]&31)==0; let suit=g[p+PL_POWER+3]!=0;
 if(sc!=0&&g[m+O_Z]==g[s+S_FLOORH]){ switch(sc){ case 5:{ if(!suit&&lt){ d=10; } } case 7:{ if(!suit&&lt){ d=5; } } case 4,16:{ var go=!suit; if(suit){ go=rnd()<5; } if(go&&lt){ d=20; } }
   case 9:{ g[p+PL_SECRETS]+=1; g[s+S_SPECIAL]=0; } case 11:{ g[p+PL_CHEATS]&=~2; if(lt){ d=20; } pc=P_PLAY3; } default:{ fatal(10); } }
  if(d!=0){ a0=m; a1=0; a2=0; a3=d; let r=pc; call(P_DAMAGE,r); } } }
case P_PLAY3:{ if(g[g[STK+sp-1]+PL_HEALTH]<=10){ exit_level(0); } pc=P_PLAY4; }
case P_PLAY4:{ let p=g[STK+sp-1]; var b=g[p+PL_BUTTONS]; if((b&128)!=0){ b=0; g[p+PL_BUTTONS]=0; }
 if((b&4)!=0){ var w=(b>>3u)&7; let r=g[p+PL_READY]; let o=p+PL_OWNED; if(w==0&&g[o+7]!=0&&!(r==7&&g[p+PL_POWER+1]!=0)){ w=7; } if(g[G_MODE]==MODE_DOOM2&&w==2&&g[o+8]!=0&&r!=8){ w=8; }
  if(g[o+w]!=0&&w!=r&&!((w==5||w==6)&&g[G_MODE]==MODE_SHAREWARE)){ g[p+PL_PENDING]=w; } }
 pc=P_PLAY5; if((b&2)!=0){ if(g[p+PL_USEDOWN]==0){ a0=g[p+PL_MO]; g[p+PL_USEDOWN]=1; call(P_USELINES,P_PLAY5); } } else { g[p+PL_USEDOWN]=0; } }
case P_PLAY5:{ a0=g[STK+sp-1]; call(P_PSPTIC,P_PLAY6); }
case P_PLAY6:{ let p=pop(); let w=p+PL_POWER; if(g[w+1]!=0){ g[w+1]+=1; } if(g[w]!=0){ g[w]-=1; } if(g[w+2]!=0){ g[w+2]-=1; if(g[w+2]==0){ g[g[p+PL_MO]+O_FLAGS]&=~MF_shadowed; } }
 if(g[w+5]!=0){ g[w+5]-=1; } if(g[w+3]!=0){ g[w+3]-=1; } if(g[p+PL_DMGCNT]!=0){ g[p+PL_DMGCNT]-=1; } if(g[p+PL_BONUSCNT]!=0){ g[p+PL_BONUSCNT]-=1; }
 var t=0; if(g[w]!=0){ if(g[w]>128||(g[w]&8)!=0){ t=32; } } else if(g[w+5]!=0){ if(g[w+5]>128||(g[w+5]&8)!=0){ t=1; } } g[p+PL_FIXEDMAP]=t; ret(); }
case P_PLDEAD:{ let p=pop(); let m=g[p+PL_MO]; if(g[p+PL_VHEIGHT]>6*FU){ g[p+PL_VHEIGHT]=max(6*FU,g[p+PL_VHEIGHT]-FU); } g[p+PL_DVH]=0; g[G_ONGROUND]=bi(g[m+O_Z]<=g[m+O_FLOORZ]); eye(p);
 let k=g[p+PL_ATTACKER]; var fade=true; if(k!=0&&k!=m){ let an=p2a(g[k+O_X]-g[m+O_X],g[k+O_Y]-g[m+O_Y]); let d=u32(an-g[m+O_ANG]); let sm=0x038E38E3u;
  if(d<sm||d>0u-sm){ g[m+O_ANG]=an; } else { fade=false; if(d<0x80000000u){ g[m+O_ANG]+=0x038E38E3; } else { g[m+O_ANG]-=0x038E38E3; } } }
 if(fade&&g[p+PL_DMGCNT]!=0){ g[p+PL_DMGCNT]-=1; } if((g[p+PL_BUTTONS]&2)!=0){ g[p+PL_LIFE]=2; } ret(); }
// ---- bodies (section 7): a0 start (x, y, angle, player + 1, options)
case P_PLSPAWN:{ let n=g[a0+3]-1; if(n<0||n>3||g[PLR+n*PLSZ+PL_IN]==0){ ret(); } else { let p=PLR+n*PLSZ; if(g[p+PL_LIFE]==2){ start_values(p); } push(p); push(a0); a2=ONFLOOR; a3=MT_player; a1=g[a0+1]<<16u; a0=g[a0]<<16u; call(P_SPAWN,P_PLSPAWN1); } }
case P_PLSPAWN1:{ let q=pop(); let p=g[STK+sp-1]; let m=rv; let n=(p-PLR)/PLSZ; g[m+O_FLAGS]+=n<<26u; g[m+O_ANG]=(g[q+2]/45)*0x20000000; g[m+O_PLAYER]=n; g[m+O_HEALTH]=g[p+PL_HEALTH]; g[p+PL_MO]=m; g[p+PL_LIFE]=0; g[p+PL_REFIRE]=0; g[p+PL_MSG]=0;
 g[p+PL_DMGCNT]=0; g[p+PL_BONUSCNT]=0; g[p+PL_EXTRALIGHT]=0; g[p+PL_FIXEDMAP]=0; g[p+PL_VHEIGHT]=41*FU; g[p+PL_PSP]=0; g[p+PL_PSP+4]=0; g[p+PL_PENDING]=g[p+PL_READY]; a0=p; call(P_BRINGUP,P_PLSPAWN2); }
case P_PLSPAWN2:{ let p=pop(); if(g[G_DEATHMATCH]!=0){ for(var i=0;i<6;i++){ g[p+PL_CARDS+i]=1; } } if(p==PLR+g[G_CONSOLE]*PLSZ){ g[G_HUDNEW]=1; g[p+PL_MSG]=0; var o=0; for(var i=0;i<9;i++){ o|=bi(g[p+PL_OWNED+i]!=0)<<u32(i); } g[G_STOWN]=o; } ret(); }
// coming back in a network game: a0 number of the player
case P_REBORN:{ let m=g[PLR+a0*PLSZ+PL_MO]; if(m!=0){ g[m+O_PLAYER]=-1; } if(g[G_DEATHMATCH]!=0){ pc=P_DMSPAWN; } else { push(a0); push(-1); a1=PSTART+a0*5; call(P_CHKSPOT,P_REB1); } }
case P_REB1:{ let f=STK+sp-2; let n=g[f]; var k=g[f+1]; if(rv!=0||k==4){ if(k<0||k==4){ k=n; } sp-=2; pc=P_SPAWNAS; a0=PSTART+k*5; a1=n; }
 else { k+=1; g[f+1]=k; if(k<4){ a0=n; a1=PSTART+k*5; call(P_CHKSPOT,P_REB1); } else { rv=0; } } }
case P_SPAWNAS:{ for(var i=0;i<5;i++){ g[SPOT+i]=g[a0+i]; } g[SPOT+3]=a1+1; a0=SPOT; pc=P_PLSPAWN; }
case P_DMSPAWN:{ if(g[G_NDM]<4){ fatal(13); } else { push(a0); push(0); pc=P_DMS1; } }
case P_DMS1:{ let f=STK+sp-2; let i=g[f+1]; let n=g[f]; if(i==20){ sp-=2; if(g[PSTART+n*5+3]==0){ if(g[PLR+n*PLSZ+PL_MO]==0){ fatal(13); } else { ret(); } } else { a0=PSTART+n*5; a1=n; pc=P_SPAWNAS; } }
 else { g[f+1]=i+1; a1=DMST+(rnd()%g[G_NDM])*5; push(a1); a0=n; call(P_CHKSPOT,P_DMS2); } }
case P_DMS2:{ let q=pop(); if(rv!=0){ sp-=1; a1=pop(); a0=q; pc=P_SPAWNAS; } else { pc=P_DMS1; } }
case P_CHKSPOT:{ // a0 player number, a1 start; rv 1 if free
 let m=g[PLR+a0*PLSZ+PL_MO]; let x=g[a1]<<16u; let y=g[a1+1]<<16u;
 if(m==0){ rv=1; for(var i=0;i<a0;i++){ let p=PLR+i*PLSZ; let o=g[p+PL_MO]; if(g[p+PL_IN]!=0&&o!=0&&g[o+O_X]==x&&g[o+O_Y]==y){ rv=0; } } ret(); }
 else { push(m); push(a1); a0=m; a1=x; a2=y; call(P_CHKPOS,P_CHKS1); } }
case P_CHKS1:{ let f=STK+sp-2; if(rv==0){ sp-=2; ret(); } else { let k=g[G_BODYN]; g[G_BODYN]=k+1; let e=BODYQ+(k&31); let old=g[e]; g[e]=g[f]; pc=P_CHKS2; if(k>=32){ a0=old; call(P_REMOVE,P_CHKS2); } } }
case P_CHKS2:{ let q=pop(); sp-=1; let k=(g[q+2]/45)&7; a0=(g[q]<<16u); a1=(g[q+1]<<16u); a2=g[g[point_sub(a0,a1)]+S_FLOORH]; a0+=g[T_FOGX+k]; a1+=g[T_FOGY+k]; a3=MT_teleport_fog; call(P_SPAWN,P_CHKS3); }
case P_CHKS3:{ if(g[PLR+g[G_CONSOLE]*PLSZ+PL_VIEWZ]!=1){ snd(rv,SFX_telept); } rv=1; ret(); }
