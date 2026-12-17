// The automap: window, keys, what is drawn (chapter 10 section 3).  Lines are colored in by p_amap.wgsl.
case P_AMTIC:{ let p=ammo_p(); let m=g[p+PL_MO]; ret();
  if(g[G_AMFOLLOW]!=0&&(g[G_AMFRESH]!=0||g[m+O_X]!=g[G_AMLX]||g[m+O_Y]!=g[G_AMLY])){ g[G_AMFRESH]=0; g[G_AMLX]=g[m+O_X]; g[G_AMLY]=g[m+O_Y]; g[G_AMX]=units(pixels(g[m+O_X]))-(g[G_AMW]>>1u); g[G_AMY]=units(pixels(g[m+O_Y]))-(g[G_AMH]>>1u); }
  if(g[G_AMZOOM]!=0){ var s=fmul(g[G_AMSCALE],select(64250,66846,g[G_AMZOOM]>0)); s=min(max(s,g[G_AMMINS]),344064); rescale(s); }
  if(g[G_AMPANX]!=0||g[G_AMPANY]!=0){ g[G_AMFOLLOW]=0; g[G_AMFRESH]=1; g[G_AMX]+=g[G_AMPANX]; g[G_AMY]+=g[G_AMPANY]; limitwin(); } }
case P_AMOPEN:{ let id=g[G_EPISODE]*256+g[G_MAP]; if(g[G_AMCLOSEDEV]!=0){ g[G_AMCLOSEDEV]=0; g[G_AMCLOSED]=1; }
  if(g[G_AMLEVEL]!=id){ g[G_AMLEVEL]=id; g[G_AMMARKN]=0; for(var i=0;i<30;i++){ g[MARKS+i]=0; } var x0=MAXI; var x1=-MAXI; var y0=MAXI; var y1=-MAXI; for(var i=0;i<g[G_NVERT];i++){ let x=g[VERT+i*2]; let y=g[VERT+i*2+1]; if(x<x0){ x0=x; } else if(x>x1){ x1=x; } if(y<y0){ y0=y; } else if(y>y1){ y1=y; } }
    g[G_AMX0]=x0; g[G_AMX1]=x1; g[G_AMY0]=y0; g[G_AMY1]=y1; let ms=min(fdiv(320*FU,x1-x0),fdiv(168*FU,y1-y0)); g[G_AMMINS]=ms; var s=fdiv(ms,45875); if(s>344064){ s=ms; } g[G_AMSCALE]=s; g[G_AMINV]=fdiv(FU,s); }
  g[G_AMACTIVE]=1; g[G_AMHIDE]=1; g[G_AMPANX]=0; g[G_AMPANY]=0; g[G_AMZOOM]=0; g[G_AMFRESH]=1; let m=g[ammo_p()+PL_MO]; g[G_AMW]=units(320); g[G_AMH]=units(168); g[G_AMX]=g[m+O_X]-g[G_AMW]/2; g[G_AMY]=g[m+O_Y]-g[G_AMH]/2; limitwin(); remember(); g[G_SBFULL]=1; cost+=16; ret(); }
case P_AMKEY:{ // a1 1 if the key goes down, a2 the key; rv 1 if it is used up
  rv=0; ret(); let k=a2; if(a1==0){ if(g[G_AMACTIVE]!=0){ if(g[G_AMFOLLOW]==0){ if(k==K_RIGHT||k==K_LEFT){ g[G_AMPANX]=0; } if(k==K_UP||k==K_DOWN){ g[G_AMPANY]=0; } } if(k==45||k==61){ g[G_AMZOOM]=0; } } }
  else if(g[G_AMACTIVE]==0){ if(k==9){ rv=1; sp+=1; pc=P_AMOPEN; } }
  else { let p=PLR+g[G_CONSOLE]*PLSZ; rv=1; let d=units(4); switch(k){
    case K_RIGHT,K_LEFT,K_UP,K_DOWN:{ if(g[G_AMFOLLOW]!=0){ rv=0; } else if(k==K_RIGHT){ g[G_AMPANX]=d; } else if(k==K_LEFT){ g[G_AMPANX]=-d; } else if(k==K_UP){ g[G_AMPANY]=d; } else { g[G_AMPANY]=-d; } }
    case 45:{ g[G_AMZOOM]=-1; } case 61:{ g[G_AMZOOM]=1; } case 9:{ g[G_AMACTIVE]=0; g[G_AMHIDE]=0; g[G_AMBIG]=0; g[G_AMCLOSED]=1; }
    case 48:{ g[G_AMBIG]^=1; if(g[G_AMBIG]!=0){ remember(); rescale(g[G_AMMINS]); } else { g[G_AMW]=g[G_AMOW]; g[G_AMH]=g[G_AMOH]; if(g[G_AMFOLLOW]==0){ g[G_AMX]=g[G_AMOX]; g[G_AMY]=g[G_AMOY]; } else { let m=g[ammo_p()+PL_MO]; g[G_AMX]=g[m+O_X]-g[G_AMW]/2; g[G_AMY]=g[m+O_Y]-g[G_AMH]/2; } g[G_AMSCALE]=fdiv(320*FU,g[G_AMW]); g[G_AMINV]=fdiv(FU,g[G_AMSCALE]); } }
    case 102:{ g[G_AMFOLLOW]^=1; g[G_AMFRESH]=1; g[p+PL_MSG]=1+select(TX_follow_mode_off,TX_follow_mode_on,g[G_AMFOLLOW]!=0); }
    case 103:{ g[G_AMGRID]^=1; g[p+PL_MSG]=1+select(TX_grid_off,TX_grid_on,g[G_AMGRID]!=0); }
    case 109:{ let n=g[G_AMMARKN]; g[G_AMLASTMARK]=n; g[p+PL_MSG]=1+TX_marked_spot; let q=MARKS+n*3; g[q]=1; g[q+1]=g[G_AMX]+g[G_AMW]/2; g[q+2]=g[G_AMY]+g[G_AMH]/2; g[G_AMMARKN]=(n+1)%10; }
    case 99:{ for(var i=0;i<30;i++){ g[MARKS+i]=0; } g[G_AMMARKN]=0; g[p+PL_MSG]=1+TX_marks_cleared; } default:{ rv=0; } }
   if(g[G_DEATHMATCH]==0){ let c=CHEATT+16*16; var n=g[CHPROG+16]; if(k==g[c+2+n]){ n+=1; } else { n=0; } if(n>=g[c]){ n=0; g[G_AMCHEAT]=(g[G_AMCHEAT]+1)%3; rv=0; } g[CHPROG+16]=n; } } }
case P_AMDRAW:{ // the lines first, then the marks
  let p=ammo_p(); let m=g[p+PL_MO]; g[G_CMAP]=g[LDIR+g[LN_COLORMAP]*4]; g[G_AMPOW]=g[p+PL_POWER+4]; g[G_AMPL]=p;
  let org=g[G_BMX]; let cell=128*FU; var s=g[G_AMX]; var r=(s-org)%cell; if(r!=0){ s+=cell-r; } g[G_AMGX]=s; var n=0; let e=g[G_AMX]+g[G_AMW]; if(g[G_AMGRID]!=0&&s<e){ n=(e-s+cell-1)/cell; } g[G_AMGNX]=n;
  s=g[G_AMY]; r=(s-g[G_BMY])%cell; if(r!=0){ s+=cell-r; } g[G_AMGY]=s; n=0; let f=g[G_AMY]+g[G_AMH]; if(g[G_AMGRID]!=0&&s<f){ n=(f-s+cell-1)/cell; } g[G_AMGNY]=n; g[G_AMMODE]=0; g[G_PARDONE]=0; pc=P_WAM; }
case P_WAM:{ if(g[G_PARDONE]==0){ run=false; } else if(g[G_AMMODE]<2){ g[G_AMMODE]+=1; g[G_PARDONE]=0; run=false; } else { fill(160,160,84,84,96);
  for(var i=0;i<10;i++){ let q=MARKS+i*3; if(g[q]==0){ continue; } let x=pixels(g[q+1]-g[G_AMX]); let y=168-pixels(g[q+2]-g[G_AMY]); if(x>=0&&x<=315&&y>=0&&y<=162){ pic(g[LN_AMMNUM+i],x,y); } } ret(); } }
