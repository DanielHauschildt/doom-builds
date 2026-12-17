// Start of the program: directory of the game file, version, patch, texture names, sprites (chapters 03, 15, 16).
case P_INIT:{ let n=wi(4); g[G_NLUMP]=n; if((wi(0)!=0x44415749&&wi(0)!=0x44415750)||n>4096){ fatal(1); } else { a0=0; pc=P_INIT1; for(var i=0;i<8192;i++){ g[LHASH+i]=0; } for(var i=0;i<4096;i++){ g[THASH+i]=0; } } cost+=16; }
case P_INIT1:{ let d=wi(8); let n=g[G_NLUMP]; let e=min(n,a0+128); for(var i=a0;i<e;i++){ let l=LDIR+i*4; g[l]=wi(d+i*16); g[l+1]=wi(d+i*16+4); let nm=rdname(d+i*16+8); g[l+2]=nm.x; g[l+3]=nm.y;
   var h=nhash(nm.x,nm.y,8191); loop{ let q=g[LHASH+h]; if(q==0||(g[LDIR+(q-1)*4+2]==nm.x&&g[LDIR+(q-1)*4+3]==nm.y)){ break; } h=(h+1)&8191; } g[LHASH+h]=i+1; }
  a0=e; cost+=16; if(e==n){ pc=P_INIT2; } }
case P_INIT2:{ // game, edition and version
  g[G_FLATBASE]=find_lump(NM("F_START"))+1; g[G_FLATEND]=find_lump(NM("F_END")); g[G_SPRBASE]=find_lump(NM("S_START"))+1; g[G_SPREND]=find_lump(NM("S_END"));
  var gm=g[G_GAMEKIND]; if(gm==0){ for(var i=0;i<g[G_NLUMP];i++){ let l=LDIR+i*4; if(g[l+3]==49&&g[l+2]==0x3050414d){ gm=2; break; } if(g[l+3]==0&&g[l+2]==0x314d3145){ gm=1; break; } } } // 1 Doom 2 Doom II 3 TNT 4 Plutonia 5 Chex 6 Hacx
  if(gm==0){ fatal(2); } var md=MODE_DOOM2; if(gm==1||gm==5){ md=MODE_SHAREWARE; if(find_lump(NM("E3M1"))>0){ md=MODE_REGISTERED; } if(find_lump(NM("E4M1"))>0){ md=MODE_RETAIL; } }
  var v=g[G_VERSION]; if(v==0){ v=6; if(gm==5){ v=VER_CHEX; } else if(gm==6){ v=7; } else if(gm==3||gm==4){ v=VER_FINAL; } else if(gm==1&&md==MODE_RETAIL){ v=VER_ULTIMATE; }
   else { for(var k=0;k<3;k++){ let l=find_lump(0x4f4d4544,49+k); if(l<=0){ continue; } let b=wb(g[LDIR+l*4]); if(b<=4){ v=1; break; } if(b>=106&&b<=109){ v=b-103; break; } } } }
  if(v==1&&g[G_DEATHMATCH]==2){ g[G_DEATHMATCH]=1; } if(v<VER_ULTIMATE&&md==MODE_RETAIL){ md=MODE_REGISTERED; } if(v<VER_FINAL&&(gm==3||gm==4)){ gm=2; }
  g[G_GAMEKIND]=gm; g[G_MODE]=md; g[G_VERSION]=v; g[G_HASMAP31]=bi(find_lump(NM("MAP31"))>=0); g[G_FREEDOOM]=bi(find_lump(NM("FREEDOOM"))>=0);
  if(pc!=P_HALT){ pc=P_INIT3; let dh=find_lump(NM("DEHACKED")); if(g[G_NODEH]==0&&dh>=0&&(g[G_FREEDOOM]!=0||gm==6)){ g[G_DEHP]=g[LDIR+dh*4]; g[G_DEHE]=g[G_DEHP]+g[LDIR+dh*4+1]; g[G_DEHB]=-1; g[G_DEHX]=0; call(P_DEH,P_INIT3); } } }
case P_INIT3:{ // names of pictures used by the display, then textures
  for(var i=0;i<NLN;i++){ g[LNTAB+i]=find_lump(g[LNNAME+i*2],g[LNNAME+i*2+1]); }
  let t1=find_lump(NM("TEXTURE1")); let t2=find_lump(NM("TEXTURE2")); if(t1<0){ fatal(3); } else {
  let p1=g[LDIR+t1*4]; let n1=wi(p1); g[G_TEXP1]=p1; g[G_TEXN1]=n1; var n2=0; if(t2>=0){ g[G_TEXP2]=g[LDIR+t2*4]; n2=wi(g[G_TEXP2]); } g[G_NTEX]=n1+n2; if(n1+n2>TEXMAX){ fatal(4); } else { a0=0; pc=P_INIT4; g[G_NCOL]=0; } } }
case P_INIT4:{ let n=g[G_NTEX]; let e=min(n,a0+64); let n1=g[G_TEXN1]; for(var i=a0;i<e;i++){ var p=g[G_TEXP1]; var k=i; if(i>=n1){ p=g[G_TEXP2]; k=i-n1; } let d=p+wi(p+4+k*4); let t=TEXD+i*TEXSZ; let nm=rdname(d); let w=ws(d+12); let h=ws(d+14);
   g[t]=nm.x; g[t+1]=nm.y; g[t+2]=w; g[t+3]=h; g[t+4]=ws(d+20); g[t+5]=d+22; g[t+6]=g[G_NCOL]; g[G_NCOL]+=w; var m=1; loop{ if(m*2>w){ break; } m*=2; } g[t+7]=m-1; if(g[G_NCOL]>TCOLMAX){ fatal(9); } g[TEXH+i]=h<<16u; g[TEXANIM+i]=i;
   var q=nhash(nm.x,nm.y,4095); var dup=false; loop{ let z=g[THASH+q]; if(z==0){ break; } if(g[TEXD+(z-1)*TEXSZ]==nm.x&&g[TEXD+(z-1)*TEXSZ+1]==nm.y){ dup=true; break; } q=(q+1)&4095; } if(!dup){ g[THASH+q]=i+1; } }
  a0=e; cost+=16; if(e==n){ pc=P_INIT5; } }
case P_INIT5:{ // switches, animations
  var n=0; let gmn=select(select(2,3,g[G_MODE]==MODE_DOOM2),1,g[G_MODE]==MODE_SHAREWARE);
  for(var i=0;i<NSWD;i++){ let s=SWD+i*5; if(g[s+4]>gmn){ continue; } let a=tex_find(g[s],g[s+1]); let b=tex_find(g[s+2],g[s+3]); if(a<0||b<0){ g[G_ERRARG]=i; fatal(5); } g[SWTEX+n]=a; g[SWTEX+n+1]=b; n+=2; } g[G_NSWTEX]=n;
  var m=0; for(var i=0;i<NANIMD;i++){ let s=ANIMD+i*6; var a=0; var b=0; if(g[s]!=0){ a=find_lump(g[s+1],g[s+2]); if(a<0){ continue; } a-=g[G_FLATBASE]; b=find_lump(g[s+3],g[s+4])-g[G_FLATBASE]; } else { a=tex_find(g[s+1],g[s+2]); if(a<0){ continue; } b=tex_find(g[s+3],g[s+4]); }
    if(b-a<1){ g[G_ERRARG]=i; fatal(6); } let q=ANIMT+m*4; g[q]=g[s]; g[q+1]=a; g[q+2]=b-a+1; g[q+3]=g[s+5]; m+=1; } g[G_NANIM]=m;
  for(var i=0;i<138*29*9;i++){ g[SPRF+i]=-1; } cost+=32; a0=g[G_SPRBASE]; if(pc!=P_HALT){ pc=P_INIT6; } }
case P_INIT6:{ // sprites: 9 words per picture: 1 if it has views, then 8 lumps (with 65536 added if mirrored)
  let e=min(g[G_SPREND],a0+32); for(var i=a0;i<e;i++){ let l=LDIR+i*4; let nm=g[l+2]; let b=g[l+3]; var s=0; for(;s<138;s++){ if(g[SPRN+s]==nm){ break; } } if(s==138){ continue; }
   for(var k=0u;k<32u;k+=16u){ let f=((b>>k)&255)-65; let r=((b>>(k+8u))&255)-48; if(k==16u&&f==-65){ break; } if(f<0||f>28||r<0||r>8){ g[G_ERRARG]=i; fatal(7); break; } let q=SPRF+(s*29+f)*9; let v=i+select(0,65536,k==16u);
    if(r==0){ if(g[q]!=-1){ g[G_ERRARG]=i; fatal(7); } g[q]=0; for(var j=1;j<9;j++){ g[q+j]=v; } } else { if(g[q]==0||g[q+r]!=-1){ g[G_ERRARG]=i; fatal(7); } g[q]=1; g[q+r]=v; } } }
  a0=max(e,a0); cost+=32; if(a0>=g[G_SPREND]&&pc!=P_HALT){ a0=0; pc=P_INIT8; } }
case P_INIT8:{ // the pictures that textures consist of: name numbers to lumps; then the textures themselves in two parallel passes
  let pn=find_lump(NM("PNAMES")); let p=g[LDIR+pn*4]; let n=min(wi(p),PNMAX); let e=min(n,a0+64); for(var i=a0;i<e;i++){ let nm=rdname(p+4+i*8); g[PNL+i]=max(0,find_lump(nm.x,nm.y)); } a0=e; cost+=16; if(e==n){ for(var i=0;i<FLATMAX;i++){ g[FLATANIM+i]=i; } g[G_PARDONE]=0; pc=P_TEXA; } }
case P_TEXA:{ if(g[G_PARDONE]==0){ run=false; } else { var t=0; for(var i=0;i<g[G_NTEX];i++){ let d=TEXD+i*TEXSZ; g[d+8]=t; t+=((g[d+9]+7)>>2u)+40; } if(t>TCOMPMAX){ g[G_ERRARG]=t; fatal(10); } else { g[G_PARDONE]=0; pc=P_TEXB; run=false; } } }
case P_TEXB:{ if(g[G_PARDONE]==0){ run=false; } else { pc=P_INIT7; } }
case P_INIT7:{ g[G_WMNEXT]=0; g[G_SKYFLAT]=find_lump(NM("F_SKY1"))-g[G_FLATBASE]; g[G_SKILL]=0; g[G_INITED]=1; g[PLR+PL_IN]=1; g[G_TITLESEQ]=-1; g[G_PHASE]=3; g[G_PAGETIC]=0; g[G_PAGELUMP]=g[LN_TITLEPIC]; g[G_LDIRTY]=1; g[G_FIRSTGROUP]=0; g[G_STFIRE]=-1; g[G_LASTKIND]=3; g[MSAVE+2]=2; g[G_MUSICLOOP]=0; g[G_SHOWADR]=FB; g[G_AMFOLLOW]=1; g[G_ANIMSHOWN]=-1; g[G_STPAL]=-1;
  for(var i=0;i<4;i++){ g[PLR+i*PLSZ+PL_LIFE]=0; } pc=P_WAIT; if(g[G_OPTSOLONET]!=0){ g[G_NETGAME]=1; }
  if(g[G_BEGIN]==1){ g[G_ACTION]=GA_PLAYDEMO; g[G_SINGLEDEMO]=1; } else if(g[G_BEGIN]==2){ g[G_ACTION]=GA_LOADGAME; g[G_PHASE]=0; } else if(g[G_BEGIN]==3){ a0=g[G_NEWSKILL]; a1=g[G_NEWEP]; a2=g[G_NEWMAP]; call(P_STARTGAME,P_WAIT); } else { g[G_ADVANCE]=1; } }
// ---- the patch (chapter 15): one line at a time goes to LBUF, joined and without escapes
case P_DEH:{ var p=g[G_DEHP]; let e=g[G_DEHE]; let first=g[G_DEHB]==-1; let txt=g[G_DEHB]==2; var n=0; var skip=true; var c=0; if(p>=e){ ret(); } else {
  loop{ if(p>=e){ break; } c=wb(p); p+=1; if(c==10){ break; } if(c==0||(c==13&&p<e&&wb(p)==10)){ continue; } if(skip&&!first&&(c==32||c==9||c==13||c==11||c==12)){ continue; } skip=false;
   if(txt&&c==92){ var d=10; loop{ if(p>=e){ break; } d=wb(p); p+=1; if(d!=0&&d!=13){ break; } } if(d==10){ skip=true; continue; } c=select(d,10,d==110); }
   if(n<4095){ g[LBUF+n]=c; n+=1; } if(n>4090){ break; } }
  g[G_DEHP]=p; g[G_DEHN]=n; cost+=4; pc=P_DEH;
  if(first){ if(lhash(0,n)==HSTR("Patch File for DeHackEd v3.0")||lhash(0,n)==HSTR("Patch File for DeHackEd v2.3")){ g[G_DEHB]=0; } else { ret(); } }
  else if(n==0){ g[G_DEHB]=0; }
  else if(g[LBUF]==35){ for(var i=0;i+24<=n;i++){ if(g[LBUF+i]==42&&lhash(i,i+24)==HSTR("*allow-extended-strings*")){ g[G_DEHX]=1; } } }
  else if(g[G_DEHB]==0){ var w=0; loop{ if(w>=n||g[LBUF+w]<=32){ break; } w+=1; } let h=lhash(0,w);
    if(h==HSTR("Frame")){ g[G_DEHB]=1; var i=w; loop{ if(i>=n||g[LBUF+i]>32){ break; } i+=1; } var v=-1; if(i<n&&g[LBUF+i]>=48&&g[LBUF+i]<=57){ v=lnum(i,n); } if(v>966){ v=-1; } g[G_DEHF]=v; }
    else if(h==HSTR("[STRINGS]")){ if(g[G_DEHX]!=0){ g[G_DEHB]=2; } } else if(h==HSTR("Cheat")){ g[G_DEHB]=3; }
    else if(h==HSTR("Thing")||h==HSTR("Weapon")||h==HSTR("Ammo")||h==HSTR("Misc")||h==HSTR("Sound")||h==HSTR("Text")||h==HSTR("Pointer")){ g[G_DEHB]=4; } }
  else if(g[G_DEHB]!=4){ var q=0; loop{ if(q>=n||g[LBUF+q]==61){ break; } q+=1; } if(q<n){ var ne=q; loop{ if(ne==0||g[LBUF+ne-1]>32){ break; } ne-=1; } var vs=q+1; loop{ if(vs>=n||g[LBUF+vs]>32){ break; } vs+=1; } var ve=n; loop{ if(ve<=vs||g[LBUF+ve-1]>32){ break; } ve-=1; } a0=ne; a1=vs; a2=ve; pc=P_DEHV; } } } }
case P_DEHV:{ let b=g[G_DEHB]; pc=P_DEH; cost+=2;
  if(b==1){ let f=g[G_DEHF]; if(f>=0){ let v=lnum(a1,a2); let h=uhash(0,a0);
    if(f==966){ var k=-1; if(h==HSTR("DURATION")){k=0;} if(h==HSTR("CODEP FRAME")){k=1;} if(h==HSTR("NEXT FRAME")){k=2;} if(h==HSTR("UNKNOWN 1")){k=3;} if(h==HSTR("UNKNOWN 2")){k=4;} if(k<0){ ret(); } else { g[WPT+k]=v; } }
    else { var k=-1; if(h==HSTR("SPRITE NUMBER")){k=0;} if(h==HSTR("SPRITE SUBNUMBER")){k=1;} if(h==HSTR("DURATION")){k=2;} if(h==HSTR("NEXT FRAME")){k=4;} if(h==HSTR("UNKNOWN 1")){k=5;} if(h==HSTR("UNKNOWN 2")){k=6;} if(k>=0){ g[STT+f*STSZ+k]=v; } } } }
  else if(b==2){ let h=lhash(0,a0);
    for(var i=0;i<11;i++){ if(g[BGN+i]==h){ var r=vec2<i32>(0,0); for(var j=0;j<min(8,a2-a1);j++){ let c=upc(g[LBUF+a1+j]); if(j<4){ r.x|=c<<u32(j*8); } else { r.y|=c<<u32(j*8-32); } } g[BGF+i*2]=r.x; g[BGF+i*2+1]=r.y; } }
    for(var i=0;i<NTEXT;i++){ let t=TXTT+i*4; if(g[t+2]!=h||i==TX_startup_CD_ROM){ continue; }
     if(i==TX_ask_quicksave||i==TX_ask_quickload){ var k=0; var bad=false; for(var j=a1;j<a2;j++){ if(g[LBUF+j]==37){ if(j+1<a2&&g[LBUF+j+1]==115){ k+=1; } else if(j+1<a2&&g[LBUF+j+1]==37){ } else { bad=true; } j+=1; } } if(bad||k>1){ continue; } }
     let at=g[G_TXTUSED]+TXTB_USED; if(at+(a2-a1)>98300){ fatal(8); break; } for(var j=a1;j<a2;j++){ gbset(TXTB*4+at+j-a1,g[LBUF+j]); } g[G_TXTUSED]+=a2-a1; let same=g[t+3]; for(var j=0;j<NTEXT;j++){ let u=TXTT+j*4; if(g[u+3]==same){ g[u]=TXTB*4+at; g[u+1]=a2-a1; } } } }
  else if(g[G_NOCHEATDEH]==0){ let h=uhash(0,a0); for(var i=0;i<18;i++){ if(g[CHEATN+i]==h){ let c=CHEATT+i*16; var n=0; for(var j=a1;j<a2;j++){ if(n>=g[c+1]||g[LBUF+j]==255){ break; } g[c+2+n]=g[LBUF+j]; n+=1; } g[c]=n; } } } }
