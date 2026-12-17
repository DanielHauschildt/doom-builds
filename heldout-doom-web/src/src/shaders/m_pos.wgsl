// Position check, moving, crossing lines (chapter 05 sections 3 to 5).
case P_CHKPOS:{ // a0 object, a1 x, a2 y; rv 1 if free
 let r=g[a0+O_RADIUS]; let f=g[a0+O_FLAGS];
 g[G_TMTHING]=a0; g[G_TMFLAGS]=f; g[G_TMX]=a1; g[G_TMY]=a2; g[G_TMT]=a2+r; g[G_TMB]=a2-r; g[G_TML]=a1-r; g[G_TMR]=a1+r;
 let s=g[point_sub(a1,a2)]; g[G_CEILLINE]=0; let fz=g[s+S_FLOORH]; g[G_TMFLOOR]=fz; g[G_TMDROP]=fz; g[G_TMCEIL]=g[s+S_CEILH]; g[G_NUMSPEC]=0;
 g[G_VALID]+=1;
 if((f&MF_no_clipping)!=0){ rv=1; ret(); }
 else { let ox=g[G_BMX]; let oy=g[G_BMY]; let m=32*FU;
  g[G_CPXH]=(a1+r-ox+m)>>23u; let yl=(a2-r-oy-m)>>23u; g[G_CPYL]=yl; g[G_CPYH]=(a2+r-oy+m)>>23u;
  let xl=(a1-r-ox-m)>>23u; g[G_CPX]=xl; g[G_CPY]=yl; g[G_CPT]=-1; pc=P_CPTH; } }
case P_CPTH:{ // objects
 let me=g[G_TMTHING]; let tf=g[G_TMFLAGS]; let x=g[G_TMX]; let y=g[G_TMY]; let r=g[me+O_RADIUS];
 let xh=g[G_CPXH]; let yl=g[G_CPYL]; let yh=g[G_CPYH]; let w=g[G_BMW]; let h=g[G_BMH];
 var bx=g[G_CPX]; var by=g[G_CPY]; var t=g[G_CPT]; var n=0; var hit=0;
 loop{
  if(n>200){ break; } n+=1;
  if(t==-1){ t=0; if(bx>=0&&by>=0&&bx<w&&by<h){ t=g[BLINK+by*w+bx]; } }
  if(t==0){ by+=1; t=-1; if(by>yh){ by=yl; bx+=1; if(bx>xh){ break; } } continue; }
  let f=g[t+O_FLAGS];
  if((f&(MF_solid|MF_pickup|MF_shootable))!=0){ let d=g[t+O_RADIUS]+r;
   if(abs(g[t+O_X]-x)<d&&abs(g[t+O_Y]-y)<d&&t!=me){
    if((tf&(MF_charging|MF_missile))!=0||(f&MF_pickup)!=0){ hit=1; break; }
    if((f&MF_solid)!=0){ hit=2; break; } } }
  t=g[t+O_BNEXT]; }
 cost+=n>>3u;
 g[G_CPX]=bx; g[G_CPY]=by; g[G_CPT]=t;
 if(hit==1){ pc=P_CPHIT; } else if(hit==2){ rv=0; ret(); }
 else if(bx>xh){ // go on with the lines
  g[G_CPXH]=(g[G_TMR]-g[G_BMX])>>23u; let l=(g[G_TMB]-g[G_BMY])>>23u; g[G_CPYL]=l; g[G_CPY]=l; g[G_CPYH]=(g[G_TMT]-g[G_BMY])>>23u; g[G_CPX]=(g[G_TML]-g[G_BMX])>>23u; g[G_CPT]=0; pc=P_CPLN; } }
case P_CPHIT:{ let t=g[G_CPT]; let me=g[G_TMTHING]; let tf=g[G_TMFLAGS]; let f=g[t+O_FLAGS]; let sh=g[me+O_TARGET];
 var res=2; // 0 blocked, 1 goes on, 2 a called rule decides
 if((tf&MF_charging)!=0){ a0=t; a1=me; a2=me; a3=((rnd()&7)+1)*info(me,I_DAMAGE); call(P_DAMAGE,P_CPSKULL); }
 else if((tf&MF_missile)!=0){
  if(g[me+O_Z]>g[t+O_Z]+g[t+O_HEIGHT]||g[me+O_Z]+g[me+O_HEIGHT]<g[t+O_Z]){ res=1; }
  else { res=3;
   if(sh!=0){ let a=g[sh+O_TYPE]; let b=g[t+O_TYPE];
    if(a==b||(a==MT_baron&&b==MT_hell_knight)||(a==MT_hell_knight&&b==MT_baron)){ if(t==sh){ res=1; } else if(b!=MT_player){ res=0; } } }
   if(res==3){ if((f&MF_shootable)==0){ res=select(1,0,(f&MF_solid)!=0); }
    else { a0=t; a1=me; a2=sh; a3=((rnd()&7)+1)*info(me,I_DAMAGE); call(P_DAMAGE,P_CPBLOCK); } } } }
 else if((tf&MF_picks_up_items)!=0){ push(f&MF_solid); a0=t; a1=me; call(P_TOUCH,P_CPPICK); }
 else { res=select(1,0,(f&MF_solid)!=0); }
 if(res==1){ g[G_CPT]=g[t+O_BNEXT]; pc=P_CPTH; } else if(res==0){ rv=0; ret(); } }
case P_CPPICK:{ if(pop()!=0){ rv=0; ret(); } else { g[G_CPT]=g[g[G_CPT]+O_BNEXT]; pc=P_CPTH; } }
case P_CPBLOCK:{ rv=0; ret(); }
case P_CPSKULL:{ let m=g[G_TMTHING]; g[m+O_FLAGS]&=~MF_charging; g[m+O_MX]=0; g[m+O_MY]=0; g[m+O_MZ]=0; a0=m; a1=info(m,I_SPAWNST); call(P_SETST,P_CPBLOCK); }
case P_CPLN:{ // lines.  G_CPT: place in the list of the cell, 0 = start of a cell
 let me=g[G_TMTHING]; let tf=g[G_TMFLAGS]; let pl=g[me+O_PLAYER]; let vc=g[G_VALID];
 let xh=g[G_CPXH]; let yl=g[G_CPYL]; let yh=g[G_CPYH]; let w=g[G_BMW]; let h=g[G_BMH];
 let bt=g[G_TMT]; let bb=g[G_TMB]; let bl=g[G_TML]; let br=g[G_TMR];
 var bx=g[G_CPX]; var by=g[G_CPY]; var t=g[G_CPT]; var n=0; var blocked=false;
 loop{
  if(n>200){ break; } n+=1;
  var l=-1;
  if(t==0&&bx>=0&&by>=0&&bx<w&&by<h){ t=BMAP+(g[BMAP+4+by*w+bx]&0xffff); }
  if(t!=0){ l=g[t]; t+=1; }
  if(l==-1){ t=0; by+=1; if(by>yh){ by=yl; bx+=1; if(bx>xh){ break; } } continue; }
  let ld=LIN+l*LSZ;
  if(g[ld+L_VALID]==vc){ continue; } g[ld+L_VALID]=vc;
  if(br<=g[ld+L_BBL]||bl>=g[ld+L_BBR]||bt<=g[ld+L_BBB]||bb>=g[ld+L_BBT]){ continue; }
  let sl=g[ld+L_SLOPE];
  if(sl==0){ let ly=g[ld+L_V1Y]; var a=bt>ly; var b=bb>ly; if(a==b){ continue; } }
  else if(sl==1){ let lx=g[ld+L_V1X]; if((br<=lx)==(bl<=lx)){ continue; } }
  else { let x1=select(br,bl,sl==2); let x2=select(bl,br,sl==2); if(lside(ld,x1,bt)==lside(ld,x2,bb)){ continue; } }
  if(g[ld+L_BACK]==0){ blocked=true; break; }
  let fl=g[ld+L_FLAGS];
  if((tf&MF_missile)==0&&((fl&1)!=0||(pl<0&&(fl&2)!=0))){ blocked=true; break; }
  opening(ld);
  if(g[G_OPENTOP]<g[G_TMCEIL]){ g[G_TMCEIL]=g[G_OPENTOP]; g[G_CEILLINE]=ld; }
  if(g[G_OPENBOT]>g[G_TMFLOOR]){ g[G_TMFLOOR]=g[G_OPENBOT]; }
  if(g[G_LOWFLOOR]<g[G_TMDROP]){ g[G_TMDROP]=g[G_LOWFLOOR]; }
  if(g[ld+L_SPECIAL]!=0){ let c=g[G_NUMSPEC]; if(c<256){ g[SPECH+c]=ld; } g[G_NUMSPEC]=c+1;
   if(c>=8){ let v=0x01C09C98+62*l; if(c==8){ g[G_TMT]=v; } if(c==9){ g[G_TMB]=v; } if(c==10){ g[G_TML]=v; } if(c==11){ g[G_TMR]=v; }
    if(c==12&&g[G_INSQUEEZE]!=0){ g[G_CRUSH]=1; } if(c==13&&g[G_INSQUEEZE]!=0){ g[G_NOFIT]=0; } break; } } }
 cost+=n>>3u;
 g[G_CPX]=bx; g[G_CPY]=by; g[G_CPT]=t;
 if(blocked){ rv=0; ret(); } else if(bx>xh){ rv=1; ret(); } }
case P_TRYMOVE:{ // a0 object, a1 x, a2 y; rv 1 if it moved
 g[G_FLOATOK]=0; push(a0); push(a1); push(a2); call(P_CHKPOS,P_TRY1); }
case P_TRY1:{ let f=STK+sp-3; let o=g[f]; let x=g[f+1]; let y=g[f+2]; let fl=g[o+O_FLAGS]; var ok=rv!=0;
 if(ok&&(fl&MF_no_clipping)==0){ let fz=g[G_TMFLOOR]; let cz=g[G_TMCEIL]; let h=g[o+O_HEIGHT]; let z=g[o+O_Z];
  if(cz-fz<h){ ok=false; } else { g[G_FLOATOK]=1;
   if((fl&MF_teleporting)==0&&(cz-z<h||fz-z>24*FU)){ ok=false; }
   if((fl&(MF_crosses_ledges|MF_floats))==0&&fz-g[G_TMDROP]>24*FU){ ok=false; } } }
 if(!ok){ sp-=3; rv=0; ret(); }
 else { unset_pos(o); g[f+1]=g[o+O_X]; g[f+2]=g[o+O_Y]; g[o+O_FLOORZ]=g[G_TMFLOOR]; g[o+O_CEILZ]=g[G_TMCEIL]; g[o+O_X]=x; g[o+O_Y]=y; pc=P_TRY2; } }
case P_TRY2:{ let o=g[STK+sp-3]; set_pos(o); pc=P_TRY3; if((g[o+O_FLAGS]&(MF_teleporting|MF_no_clipping))!=0){ sp-=3; rv=1; ret(); } }
case P_TRY3:{ let f=STK+sp-3; let o=g[f]; let ox=g[f+1]; let oy=g[f+2]; var n=g[G_NUMSPEC]; var ld=0; var sd=0;
 loop{ if(n<=0){ n=-1; break; } n-=1; ld=g[SPECH+min(n,255)]; sd=lside(ld,ox,oy);
  if(sd!=lside(ld,g[o+O_X],g[o+O_Y])&&g[ld+L_SPECIAL]!=0){ break; } ld=0; }
 g[G_NUMSPEC]=n;
 if(n<0){ sp-=3; rv=1; ret(); } else { a0=ld; a1=sd; a2=o; call(P_CROSS,P_TRY3); } }
