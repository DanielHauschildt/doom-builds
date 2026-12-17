// Loading a map (chapter 03 sections 2 and 3, chapter 08 section 12, chapter 04 section 5).
case P_LOADLEVEL:{ g[G_PHASE]=0; g[G_MELTREQ]=1; g[G_ACTION]=0; g[G_GAVEW]=0;
 for(var i=0;i<4;i++){ let p=PLR+i*PLSZ; if(g[p+PL_IN]!=0&&g[p+PL_LIFE]==1){ g[p+PL_LIFE]=2; } for(var k=0;k<4;k++){ g[p+PL_FRAGS+k]=0; } g[p+PL_KILLS]=0; g[p+PL_ITEMS]=0; g[p+PL_SECRETS]=0; g[p+PL_MO]=0; g[p+PL_ATTACKER]=0; }
 g[G_TOTALKILLS]=0; g[G_TOTALITEMS]=0; g[G_TOTALSECRET]=0; g[PLR+g[G_CONSOLE]*PLSZ+PL_VIEWZ]=1; g[G_SNDSTOP]=1; g[G_VIEWP]=g[G_CONSOLE]; for(var i=0;i<256;i++){ g[KEYS+i]=0; } g[G_MB]=0; g[G_MDX]=0; g[G_MDY]=0; g[G_SENDPAUSE]=0; g[G_SENDSAVE]=0; g[G_PAUSED]=0; g[G_MUSICLEVEL]=1; g[G_THFIRST]=0; g[G_THLAST]=0; g[G_THTOP]=0; g[G_THFREE]=0; g[G_THFREEL]=0; g[G_BODYN]=0; g[G_NDM]=0; g[G_LEVELTIME]=0;
 g[G_BRAINN]=0; g[G_VALID]=0; g[G_NOISEID]=0; g[G_LDIRTY]=1; g[G_LVLNEW]=1; g[G_TURBOED]=0;
 let m=g[G_MAP]; var n0=0; var n1=0; if(g[G_MODE]==MODE_DOOM2){ n0=0x50414D|((48+m/10)<<24u); n1=48+m%10; } else { n0=69|((48+g[G_EPISODE])<<8u)|(77<<16u)|((48+m)<<24u); }
 let l=find_lump(n0,n1); if(l<0){ fatal(22); } else { g[G_MAPLUMP]=l; pc=P_LD1; a0=0;
  g[G_NVERT]=g[LDIR+(l+4)*4+1]/4; g[G_NLINE]=g[LDIR+(l+2)*4+1]/14; g[G_NSIDE]=g[LDIR+(l+3)*4+1]/30; g[G_NSEG]=g[LDIR+(l+5)*4+1]/12; g[G_NSUB]=g[LDIR+(l+6)*4+1]/4; g[G_NNODE]=g[LDIR+(l+7)*4+1]/28; g[G_NSEC]=g[LDIR+(l+8)*4+1]/26; g[G_NTHING]=g[LDIR+(l+1)*4+1]/10;
  g[G_REJ]=g[LDIR+(l+9)*4]; g[G_REJLEN]=g[LDIR+(l+9)*4+1]; if(g[G_NNODE]==0){ g[G_ROOT]=0x8000; } else { g[G_ROOT]=g[G_NNODE]-1; }
  if(g[G_NVERT]>8192||g[G_NLINE]>8192||g[G_NSIDE]>12288||g[G_NSEG]>16384||g[G_NSUB]>8192||g[G_NNODE]>8192||g[G_NSEC]>1023){ fatal(23); } } }
case P_LD1:{ let p=g[LDIR+(g[G_MAPLUMP]+4)*4]; let n=g[G_NVERT]; let e=min(n,a0+512); for(var i=a0;i<e;i++){ g[VERT+i*2]=ws(p+i*4)<<16u; g[VERT+i*2+1]=ws(p+i*4+2)<<16u; } a0=e; cost+=8; if(e==n){ a0=0; pc=P_LD2; } }
case P_LD2:{ let p=g[LDIR+(g[G_MAPLUMP]+8)*4]; let n=g[G_NSEC]; let e=min(n,a0+64); for(var i=a0;i<e;i++){ let q=p+i*26; let s=SEC+i*SSZ; for(var k=0;k<SSZ;k++){ g[s+k]=0; } g[s+S_FLOORH]=ws(q)<<16u; g[s+S_CEILH]=ws(q+2)<<16u; let f=flat_at(q+4); let c=flat_at(q+12); if(f==MINI||c==MINI){ g[G_ERRARG]=i; fatal(24); } g[s+S_FPIC]=f; g[s+S_CPIC]=c; g[s+S_LIGHT]=ws(q+20); g[s+S_SPECIAL]=ws(q+22); g[s+S_TAG]=ws(q+24); } a0=e; cost+=8;
 if(e==n&&pc!=P_HALT){ a0=0; pc=P_LD3; let s=SEC+1023*SSZ; for(var k=0;k<SSZ;k++){ g[s+k]=0; } g[s+S_FLOORH]=1675863; g[s+S_CEILH]=7341812; } }
case P_LD3:{ let p=g[LDIR+(g[G_MAPLUMP]+3)*4]; let n=g[G_NSIDE]; let e=min(n,a0+64); for(var i=a0;i<e;i++){ let q=p+i*30; let s=SID+i*SDSZ; g[s+SD_XOFF]=ws(q)<<16u; g[s+SD_YOFF]=ws(q+2)<<16u; let u=tex_at(q+4); let l=tex_at(q+12); let m=tex_at(q+20); if(u<0||l<0||m<0){ g[G_ERRARG]=i; fatal(25); } g[s+SD_UPPER]=u; g[s+SD_LOWER]=l; g[s+SD_MID]=m; g[s+SD_SECTOR]=SEC+ws(q+28)*SSZ; } a0=e; cost+=8; if(e==n&&pc!=P_HALT){ a0=0; pc=P_LD4; } }
case P_LD4:{ let p=g[LDIR+(g[G_MAPLUMP]+2)*4]; let n=g[G_NLINE]; let e=min(n,a0+128); for(var i=a0;i<e;i++){ let q=p+i*14; let l=LIN+i*LSZ; let v=VERT+(ws(q)&0xffff)*2; let w=VERT+(ws(q+2)&0xffff)*2; let x1=g[v]; let y1=g[v+1]; let x2=g[w]; let y2=g[w+1]; let dx=x2-x1; let dy=y2-y1;
  g[l+L_V1X]=x1; g[l+L_V1Y]=y1; g[l+L_V2X]=x2; g[l+L_V2Y]=y2; g[l+L_DX]=dx; g[l+L_DY]=dy; g[l+L_FLAGS]=ws(q+4); g[l+L_SPECIAL]=ws(q+6); g[l+L_TAG]=ws(q+8); let s0=ws(q+10); let s1=ws(q+12); g[l+L_SIDE0]=s0; g[l+L_SIDE1]=s1;
  var sl=0; if(dx==0){ sl=1; } else if(dy!=0){ sl=select(3,2,fdiv(dy,dx)>0); } g[l+L_SLOPE]=sl; g[l+L_BBT]=max(y1,y2); g[l+L_BBB]=min(y1,y2); g[l+L_BBL]=min(x1,x2); g[l+L_BBR]=max(x1,x2); g[l+L_VALID]=0;
  if(s0==-1){ g[G_ERRARG]=i; fatal(26); g[l+L_FRONT]=0; } else { g[l+L_FRONT]=g[SID+s0*SDSZ+SD_SECTOR]; } if(s1==-1){ g[l+L_BACK]=0; } else { g[l+L_BACK]=g[SID+s1*SDSZ+SD_SECTOR]; } } a0=e; cost+=8; if(e==n&&pc!=P_HALT){ a0=0; pc=P_LD5; } }
case P_LD5:{ let p=g[LDIR+(g[G_MAPLUMP]+5)*4]; let n=g[G_NSEG]; let e=min(n,a0+128); for(var i=a0;i<e;i++){ let q=p+i*12; let s=SEG+i*SGSZ; let v=VERT+(ws(q)&0xffff)*2; let w=VERT+(ws(q+2)&0xffff)*2; g[s+SG_V1X]=g[v]; g[s+SG_V1Y]=g[v+1]; g[s+SG_V2X]=g[w]; g[s+SG_V2Y]=g[w+1]; g[s+SG_ANG]=ws(q+4)<<16u; g[s+SG_OFFSET]=ws(q+10)<<16u;
  let l=LIN+(ws(q+6)&0xffff)*LSZ; let sd=ws(q+8); g[s+SG_LINE]=l; let si=g[l+L_SIDE0+sd]; let so=g[l+L_SIDE0+1-sd]; if(si<0){ g[G_ERRARG]=i; fatal(27); continue; } g[s+SG_SIDE]=SID+si*SDSZ; g[s+SG_FRONT]=g[SID+si*SDSZ+SD_SECTOR]; g[s+SG_BACK]=0; if((g[l+L_FLAGS]&4)!=0){ g[s+SG_BACK]=select(SEC+1023*SSZ,g[SID+max(so,0)*SDSZ+SD_SECTOR],so>=0); } } a0=e; cost+=8; if(e==n&&pc!=P_HALT){ a0=0; pc=P_LD6; } }
case P_LD6:{ let p=g[LDIR+(g[G_MAPLUMP]+6)*4]; let n=g[G_NSUB]; let e=min(n,a0+256); for(var i=a0;i<e;i++){ let s=SUB+i*SUBSZ; let f=SEG+(ws(p+i*4+2)&0xffff)*SGSZ; g[s]=g[f+SG_FRONT]; g[s+1]=f; g[s+2]=ws(p+i*4); } a0=e; cost+=8; if(e==n){ a0=0; pc=P_LD7; } }
case P_LD7:{ let p=g[LDIR+(g[G_MAPLUMP]+7)*4]; let n=g[G_NNODE]; let e=min(n,a0+128); for(var i=a0;i<e;i++){ let q=p+i*28; let d=NOD+i*NODSZ; for(var k=0;k<12;k++){ g[d+k]=ws(q+k*2)<<16u; } g[d+12]=ws(q+24)&0xffff; g[d+13]=ws(q+26)&0xffff; } a0=e; cost+=8; if(e==n){ a0=0; pc=P_LD8; } }
case P_LD8:{ let l=LDIR+(g[G_MAPLUMP]+10)*4; let p=g[l]; let n=min(65536,g[l+1]/2); let e=min(n,a0+1024); for(var i=a0;i<e;i++){ g[BMAP+i]=ws(p+i*2); } a0=e; cost+=8; if(e==n){ a0=0; a1=0; pc=P_LD9; g[G_BMX]=g[BMAP]<<16u; g[G_BMY]=g[BMAP+1]<<16u; g[G_BMW]=g[BMAP+2]; g[G_BMH]=g[BMAP+3]; if(g[BMAP+2]*g[BMAP+3]>32768){ fatal(23); } for(var i=0;i<g[BMAP+2]*g[BMAP+3];i++){ g[BLINK+i]=0; } } }
// lists of lines of the sectors: a0 number of the line, a1 pass
case P_LD9:{ let n=g[G_NLINE]; let e=min(n,a0+512); for(var i=a0;i<e;i++){ let l=LIN+i*LSZ; let f=g[l+L_FRONT]; let b=g[l+L_BACK]; if(a1==1){ g[g[f+S_LSTART]+g[f+S_LCOUNT]]=l; } g[f+S_LCOUNT]+=1; if(b!=0&&b!=f){ if(a1==1){ g[g[b+S_LSTART]+g[b+S_LCOUNT]]=l; } g[b+S_LCOUNT]+=1; } }
 a0=e; cost+=8; if(e==n){ a0=0; if(a1==0){ a1=1; var t=SECL; for(var i=0;i<g[G_NSEC];i++){ let s=SEC+i*SSZ; g[s+S_LSTART]=t; t+=g[s+S_LCOUNT]; g[s+S_LCOUNT]=0; } g[G_NSECLINES]=t-SECL; } else { pc=P_LD10; } } }
case P_LD10:{ let n=g[G_NSEC]; let e=min(n,a0+64); for(var i=a0;i<e;i++){ let s=SEC+i*SSZ; var w=MAXI; var so=MAXI; var ea=MINI; var no=MINI; for(var j=0;j<g[s+S_LCOUNT];j++){ let l=g[g[s+S_LSTART]+j]; for(var k=0;k<4;k+=2){ let x=g[l+L_V1X+k]; let y=g[l+L_V1Y+k]; if(x<w){ w=x; } else if(x>ea){ ea=x; } if(y<so){ so=y; } else if(y>no){ no=y; } } }
  g[s+S_SOX]=(ea+w)/2; g[s+S_SOY]=(no+so)/2; let bx=g[G_BMX]; let by=g[G_BMY]; g[s+S_BXL]=max(0,(w-bx-32*FU)>>23u); g[s+S_BXH]=min(g[G_BMW]-1,(ea-bx+32*FU)>>23u); g[s+S_BYL]=max(0,(so-by-32*FU)>>23u); g[s+S_BYH]=min(g[G_BMH]-1,(no-by+32*FU)>>23u); }
 a0=e; cost+=16; if(e==n){ push(0); pc=P_THG; } }
// ---- things
case P_THG:{ let i=g[STK+sp-1]; if(i>=g[G_NTHING]){ sp-=1; pc=P_THGEND; } else { g[STK+sp-1]=i+1; let q=g[LDIR+(g[G_MAPLUMP]+1)*4]+i*10; let x=ws(q); let y=ws(q+2); let an=ws(q+4); let ty=ws(q+6); let op=ws(q+8);
 let sk=g[G_SKILL]; let d2=g[G_MODE]==MODE_DOOM2;
 if(!d2&&((ty>=64&&ty<=69)||ty==71||ty==84||ty==88||ty==89)){ g[STK+sp-1]=0x7fffffff; }
 else if(ty==11){ let n=g[G_NDM]; if(n<10){ let d=DMST+n*5; g[d]=x; g[d+1]=y; g[d+2]=an; g[d+3]=ty; g[d+4]=op; g[G_NDM]=n+1; } }
 else if(ty<=0){ } else if(ty<=4){ let d=PSTART+(ty-1)*5; g[d]=x; g[d+1]=y; g[d+2]=an; g[d+3]=ty; g[d+4]=op; if(g[G_DEATHMATCH]==0){ a0=d; call(P_PLSPAWN,P_THG); } }
 else if((op&16)!=0&&g[G_NETGAME]==0){ }
 else { var bit=2; if(sk==0||sk==1){ bit=1; } if(sk>=3){ bit=4; } if(sk<0){ bit=1<<30u; }
  if((op&bit)!=0){ var t=0; for(;t<137;t++){ if(g[TIT+t*TISZ+I_DOOMED]==ty){ break; } }
   if(t==137){ g[G_ERRARG]=ty; fatal(28); } else { let f=g[TIT+t*TISZ+I_FLAGS];
    if((g[G_DEATHMATCH]!=0&&(f&MF_not_in_deathmatch)!=0)||(g[G_OPTNOMON]!=0&&((f&MF_counts_as_kill)!=0||t==MT_lost_soul))){ }
    else { push(q); a0=x<<16u; a1=y<<16u; a2=select(ONFLOOR,ONCEIL,(f&MF_hangs_from_ceiling)!=0); a3=t; call(P_SPAWN,P_THG1); } } } } } }
case P_THG1:{ let q=pop(); let o=rv; for(var i=0;i<5;i++){ g[o+O_SPX+i]=ws(q+i*2); } let t=g[o+O_TICS]; if(t>0){ g[o+O_TICS]=1+rnd()%t; } let f=g[o+O_FLAGS]; if((f&MF_counts_as_kill)!=0){ g[G_TOTALKILLS]+=1; } if((f&MF_counts_as_item)!=0){ g[G_TOTALITEMS]+=1; }
 g[o+O_ANG]=(ws(q+4)/45)*0x20000000; if((ws(q+8)&8)!=0){ g[o+O_FLAGS]=f|MF_ambush; } pc=P_THG; }
case P_THGEND:{ push(0); pc=P_THGDM; }
case P_THGDM:{ let i=g[STK+sp-1]; if(i==4||g[G_DEATHMATCH]==0){ sp-=1; g[G_IQHEAD]=0; g[G_IQTAIL]=0; for(var k=0;k<4;k++){ if(g[PLR+k*PLSZ+PL_IN]!=0&&g[PLR+k*PLSZ+PL_MO]==0){ fatal(29); } } if(pc!=P_HALT){ pc=P_SPECIALS; a0=0; a1=0; } } else { g[STK+sp-1]=i+1; if(g[PLR+i*PLSZ+PL_IN]!=0){ a0=i; call(P_DMSPAWN,P_THGDM); } } }
case P_SPECIALS:{ // a0 sector
 if(a0==0){ g[G_LEVELTIMER]=0; if(g[G_DEATHMATCH]!=0&&g[G_OPTTIMER]>0){ g[G_LEVELTIMER]=g[G_OPTTIMER]*2100; } for(var i=0;i<30;i++){ g[CEILL+i]=0; g[LIFTL+i]=0; } for(var i=0;i<16*BTNSZ;i++){ g[BTN+i]=0; } }
 let e=min(g[G_NSEC],a0+64);
 for(var i=a0;i<e;i++){ let s=SEC+i*SSZ; let sp1=g[s+S_SPECIAL]; if(sp1==0){ continue; } let b=g[s+S_LIGHT]; neigh(s); var o=0; var z=true;
  switch(sp1){ case 1:{ o=new_mover(K_BROKEN,s,(rnd()&64)+1,b,nb_ml,64,7,0,0); } case 2:{ strobe(s,15,false); } case 3:{ strobe(s,35,false); } case 4:{ strobe(s,15,false); z=false; g[s+S_SPECIAL]=4; }
   case 8:{ o=new_mover(K_GLOW,s,nb_ml,b,-1,0,0,0,0); } case 9:{ g[G_TOTALSECRET]+=1; z=false; }
   case 10:{ g[s+S_MOVER]=new_mover(K_DOOR,0,s,0,2*FU,0,0,1050,0); } case 12:{ strobe(s,35,true); } case 13:{ strobe(s,15,true); }
   case 14:{ g[s+S_MOVER]=new_mover(K_DOOR,4,s,nb_lc-4*FU,2*FU,2,150,10500,0); } case 17:{ o=new_mover(K_FIRE,s,4,b,nb_ml+16,0,0,0,0); } default:{ z=false; } }
  if(z){ g[s+S_SPECIAL]=0; } }
 a0=e; cost+=8; if(e==g[G_NSEC]){ var n=0; for(var i=0;i<g[G_NLINE];i++){ if(g[LIN+i*LSZ+L_SPECIAL]==48){ if(n<64){ g[SCROLLL+n]=LIN+i*LSZ; } else { fatal(31); } n+=1; } } g[G_NSCROLL]=min(n,64); if(pc!=P_HALT){ ret(); } } }
