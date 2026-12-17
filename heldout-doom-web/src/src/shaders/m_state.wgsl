// States, creation, removal, explosion of missiles (chapter 04 sections 2, 3, 6.1).
case P_SETST:{ // a0 object, a1 state.  rv 0 if it was removed
 let q=STT+a1*STSZ;
 if(a1==0){ g[a0+O_STATE]=0; pc=P_REMOVE; }
 else { g[a0+O_STATE]=a1; let t=g[q+2]; g[a0+O_TICS]=t; g[a0+O_SPRITE]=g[q]; g[a0+O_FRAME]=g[q+1];
  if(g[q+3]!=0){ push(a0); push(g[q+4]); push(P_SETSTR); pc=g[q+3]; }
  else if(t==0){ a1=g[q+4]; } else { rv=1; ret(); } } }
case P_SETSTR:{ a1=pop(); a0=pop(); if(g[a0+O_TICS]==0){ pc=P_SETST; } else { rv=1; ret(); } }
case P_REMOVE:{ // a0
 let f=g[a0+O_FLAGS]; let ty=g[a0+O_TYPE];
 if((f&MF_pickup)!=0&&(f&MF_dropped)==0&&ty!=MT_invulnerability&&ty!=MT_partial_invisibility){
  let h=g[G_IQHEAD]; let q=IQUE+h*6; for(var i=0;i<5;i++){ g[q+i]=g[a0+O_SPX+i]; } g[q+5]=g[G_LEVELTIME];
  g[G_IQHEAD]=(h+1)&127; if(g[G_IQHEAD]==g[G_IQTAIL]){ g[G_IQTAIL]=(g[G_IQTAIL]+1)&127; } }
 unset_pos(a0); g[a0]=0; snd(a0,-1); rv=0; ret(); }
case P_SPAWN:{ // a0 x, a1 y, a2 z, a3 type; rv the object
 let o=new_thinker(); let ti=TIT+a3*TISZ; let st=g[ti+I_SPAWNST]; let q=STT+st*STSZ; let h=g[ti+I_HEIGHT];
 g[o]=K_OBJ; g[o+O_TYPE]=a3; g[o+O_TI]=ti; g[o+O_X]=a0; g[o+O_Y]=a1; g[o+O_RADIUS]=g[ti+I_RADIUS]; g[o+O_HEIGHT]=h;
 g[o+O_FLAGS]=g[ti+I_FLAGS]; g[o+O_HEALTH]=g[ti+I_HEALTH]; if(g[G_SKILL]!=4){ g[o+O_REACT]=g[ti+I_REACT]; }
 g[o+O_LASTLOOK]=rnd()&3; g[o+O_STATE]=st; g[o+O_TICS]=g[q+2]; g[o+O_SPRITE]=g[q]; g[o+O_FRAME]=g[q+1]; g[o+O_PLAYER]=-1;
 set_pos(o); let s=g[o+O_SECTOR]; let fz=g[s+S_FLOORH]; let cz=g[s+S_CEILH]; g[o+O_FLOORZ]=fz; g[o+O_CEILZ]=cz;
 g[o+O_Z]=select(select(a2,cz-h,a2==ONCEIL),fz,a2==ONFLOOR); rv=o; ret(); }
case P_EXPLODE:{ g[a0+O_MX]=0; g[a0+O_MY]=0; g[a0+O_MZ]=0; push(a0); a1=info(a0,I_DEATHST); call(P_SETST,P_EXPLODE1); }
case P_EXPLODE1:{ let o=pop(); g[o+O_TICS]=max(1,g[o+O_TICS]-(rnd()&3)); g[o+O_FLAGS]&=~MF_missile; let s=info(o,I_DEATHSND); if(s!=0){ snd(o,s); } ret(); }
