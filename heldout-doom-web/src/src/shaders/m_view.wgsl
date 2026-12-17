// The sequential part of the 3D view: size of the view, the way through the level, stretches, surfaces, objects.
case P_VSIZE:{ // a changed size or detail (chapter 09 sections 2 and 3.1)
  let b=clamp(g[G_SETBLOCKS],3,11); let dt=bi(g[G_SETDETAIL]!=0); g[G_VBLOCKS]=b; g[G_VDETAIL]=dt; g[G_VSIZENEW]=0; g[G_BORDERN]=3; var V=32*b; var H=((168*b)/10)&~7; if(b>=10){ V=320; H=168; } if(b==11){ H=200; }
  g[G_VW]=V; g[G_VH]=H; g[G_VL]=(320-V)/2; g[G_VT]=select((168-H)/2,0,b>=10); g[G_DD]=1+dt; let W=V>>u32(dt); g[G_COLS]=W; g[G_CX]=W/2; g[G_CYM]=H/2; a0=0; pc=P_VSIZE1; }
case P_VSIZE1:{ let c=g[G_CX]*FU; let W=g[G_COLS]; let f=fdiv(c,g[TANT+3072]); for(var i=a0;i<a0+512;i++){ let t=g[TANT+i]; var x=0; if(t>131072){ x=0; } else if(t< -131072){ x=W; } else { x=clamp((c-fmul(t,f)+65535)>>16u,0,W); } g[VXA+i]=x; } a0+=512; cost+=8; if(a0==4096){ a0=0; a1=0; pc=P_VSIZE2; } }
case P_VSIZE2:{ // smallest index with X at most the column: from the right column to the left one, the index grows
  let W=g[G_COLS]; var x=W-a0; var i=a1; var n=0; loop{ if(x<0||n>600){ break; } if(g[VXA+i]<=x){ g[XVA+x]=(i<<19u)-0x40000000; x-=1; } else { i+=1; } n+=1; } a0=W-x; a1=i; cost+=8;
  if(x<0){ let H=g[G_VH]; for(var y=0;y<H;y++){ g[YSL+y]=fdiv(FU*g[G_VW]/2,abs(FU*(y-H/2)+32768)); } for(var k=0;k<W;k++){ g[DSC+k]=fdiv(FU,abs(fcos(g[XVA+k]))); } ret(); } }
case P_VIEW:{ // the eye (section 3), pictures of animations
  let p=PLR+g[G_VIEWP]*PLSZ; let m=g[p+PL_MO]; g[G_VIEWX]=g[m+O_X]; g[G_VIEWY]=g[m+O_Y]; g[G_VIEWZ]=g[p+PL_VIEWZ]; g[G_VIEWANG]=g[m+O_ANG]+g[G_VIEWADD]; g[G_VSIN]=fsin(g[G_VIEWANG]); g[G_VCOS]=fcos(g[G_VIEWANG]); g[G_XLIGHT]=g[p+PL_EXTRALIGHT]; g[G_FIXMAP]=g[p+PL_FIXEDMAP]; g[G_CMAP]=g[LDIR+g[LN_COLORMAP]*4];
  g[G_RFRAME]+=1; g[G_NST]=0; g[G_NPLN]=0; g[G_NVIS]=0; g[G_NPSP]=0; g[G_SUBNO]=0; g[G_OPENINGS]=0; g[G_AREAS]=2; for(var i=0;i<10;i++){ g[CLO+i]=0; } for(var i=0;i<256;i++){ g[PHT+i]=0; }
  if(g[G_ANIMT]!=g[G_ANIMSHOWN]){ let t=g[G_ANIMT]; g[G_ANIMSHOWN]=t; for(var i=0;i<g[G_NANIM];i++){ let q=ANIMT+i*4; let f=g[q+1]; let n=g[q+2]; for(var k=f;k<f+n;k++){ let s=f+(t/g[q+3]+k)%n; if(g[q]!=0){ g[FLATANIM+k]=s; } else { g[TEXANIM+k]=s; } } } }
  push(-1); push(g[G_ROOT]); pc=P_RWALK; cost+=4; }
case P_RWALK:{ // the tree of splits, near part first; an entry with bit 30 is a far part whose box must be checked
  let vx=g[G_VIEWX]; let vy=g[G_VIEWY]; var e=0;
  for(var it=0;it<24;it++){ e=pop(); if(e==-1){ if(g[G_OPENINGS]>20480){ fatal(42); } else { g[G_PARDONE]=0; pc=P_WCOL; } break; }
   if((e&0x40000000)!=0){ let nd=NOD+(e&0xffff)*NODSZ; let s=(e>>16u)&1; let bx=nd+4+s*4; let t=g[bx]; let b=g[bx+1]; let l=g[bx+2]; let r=g[bx+3]; e=g[nd+12+s];
     let xw=vx<=l; let xe=!xw&&vx>=r; let yn=vy>=t; let ys=!yn&&vy<=b;
     if(xw||xe||yn||ys){ var lx=l; var ly=t; var rx=r; var ry=b; // left and right end as seen from the eye
       if(yn){ lx=r; ly=t; rx=l; ry=select(t,b,xw); if(xe){ ly=b; ry=t; } } else if(ys){ lx=l; ly=select(b,t,xw); rx=r; ry=select(b,t,xe); } else if(xw){ lx=l; ly=t; rx=l; ry=b; } else { lx=r; ly=b; rx=r; ry=t; }
       let k=cols(p2a(lx-vx,ly-vy),p2a(rx-vx,ry-vy)); if(k==0){ continue; } if(k==1){ var open=false; for(var w=vc1>>5u;w<=(vc2>>5u);w++){ let m=bits(w,vc1,vc2); if((u32(g[CLO+w])&m)!=m){ open=true; break; } } if(!open){ continue; } } } }
   if((e&0x8000)!=0){ a0=SUB+(e&0x7fff)*SUBSZ; pc=P_RSUB; break; }
   let s=nsd(NOD+e*NODSZ,vx,vy); push(e|((s^1)<<16u)|0x40000000); push(g[NOD+e*NODSZ+12+s]); } }
case P_RSUB:{ // a0 subsector: surfaces, objects
  let s=g[a0]; let z=g[G_VIEWZ]; let n=g[G_SUBNO]; g[G_SUBNO]=n+1; let lt=g[s+S_LIGHT]; g[G_CURF]=-1; g[G_CURC]=-1; a1=0; pc=P_RSEG; if(g[s+S_FLOORH]<z){ g[G_CURF]=surface(g[s+S_FLOORH],g[s+S_FPIC],lt); } if(g[s+S_CEILH]>z||g[s+S_CPIC]==g[G_SKYFLAT]){ g[G_CURC]=surface(g[s+S_CEILH],g[s+S_CPIC],lt); }
  if(g[s+S_RVALID]!=g[G_RFRAME]){ g[s+S_RVALID]=g[G_RFRAME]; if(g[s+S_THLIST]!=0&&pc!=P_HALT){ a2=g[s+S_THLIST]; pc=P_RTHG; } } }
case P_RTHG:{ // a2 objects of a sector (section 8)
  let q0=clamp((g[g[a0]+S_LIGHT]>>4u)+g[G_XLIGHT],0,15); let C=g[G_VCOS]; let Z=g[G_VSIN]; pc=P_RSEG;
  for(var it=0;a2!=0;it++){ if(it==16){ pc=P_RTHG; break; } let o=a2; a2=g[o+O_SNEXT]; let ox=g[o+O_X]-g[G_VIEWX]; let oy=g[o+O_Y]-g[G_VIEWY]; let dp=fmul(ox,C)+fmul(oy,Z); if(dp<4*FU){ continue; } let sd=fmul(ox,Z)-fmul(oy,C); if(abs(sd)>(dp<<2u)){ continue; }
   let n=g[G_NVIS]; let fr=g[o+O_FRAME]; let f=SPRF+(g[o+O_SPRITE]*29+(fr&0x7fff))*9; let k=g[f]; if((fr&0x7fff)>28||k==-1){ g[G_ERRARG]=g[o+O_SPRITE]; fatal(41); break; }
   var vw=0; if(k==1){ vw=i32(u32(p2a(ox,oy)-g[o+O_ANG]+i32(0x90000000u))>>29u); } let a=fdiv(FU*g[G_CX],dp); if(n>=128){ continue; } let v=VIS+n*VISSZ; if(!vis(v,g[f+1+vw],sd,a,fdiv(FU,a),g[o+O_Z])){ continue; } g[G_NVIS]=n+1;
   let fl=g[o+O_FLAGS]; let c=(fl>>26u)&3; g[v+9]=select(16-32*c,0,c==0); if(c==1){ g[v+9]=-16; } g[v+10]=g[o+O_X]; g[v+11]=g[o+O_Y]; g[v+12]=g[o+O_Z];
   var li=0; if((fl&MF_shadowed)!=0){ li=-1; g[v+9]=0; } else if(g[G_FIXMAP]!=0){ li=g[G_FIXMAP]; } else if((fr&0x8000)==0){ li=obj_light(q0,min(g[v+2]>>12u,47)); } g[v+8]=li; } }
case P_RSEG:{ // a0 subsector, a1 number of the wall piece
  let vx=g[G_VIEWX]; let vy=g[G_VIEWY]; let vz=g[G_VIEWZ]; let nsg=g[a0+2]; let f=g[a0]; let sky=g[G_SKYFLAT]; let ffl=g[f+S_FLOORH]; let fce=g[f+S_CEILH]; let W=g[G_COLS];
  for(var it=0;it<8;it++){ if(a1>=nsg){ if(g[G_AREAS]>32){ fatal(43); } else { pc=P_RWALK; } break; } let s=g[a0+1]+a1*SGSZ; a1+=1;
   let b=p2a(g[s+SG_V1X]-vx,g[s+SG_V1Y]-vy); if(cols(b,p2a(g[s+SG_V2X]-vx,g[s+SG_V2Y]-vy))!=1){ continue; }
   let bk=g[s+SG_BACK]; let sd=g[s+SG_SIDE]; var bfl=0; var bce=0; var solid=true; var shut=false; let mid=g[sd+SD_MID]; let X1=vc1; let X2=vc2;
   if(bk!=0){ solid=false; bfl=g[bk+S_FLOORH]; bce=g[bk+S_CEILH]; shut=bce<=ffl||bfl>=fce; if(!shut&&bce==fce&&bfl==ffl&&g[bk+S_CPIC]==g[f+S_CPIC]&&g[bk+S_FPIC]==g[f+S_FPIC]&&g[bk+S_LIGHT]==g[f+S_LIGHT]&&mid==0){ continue; } }
   var x=X1; var first=true; var x1=0; var any=false; var ctop=fce; var fl=0; var o=0; var q=0; var hz=0; var tz=0; var tu=0; var Tu=0; var tl=0; var Tl=0; var mt=0; var Tm=0; let l=g[s+SG_LINE];
   loop{ // stretches: runs of open columns
    loop{ if(x>X2){ break; } let w=u32(g[CLO+(x>>5u)])>>u32(x&31); if((w&1u)==0u){ break; } x+=min(32-(x&31),ctz(~w)); } if(x>X2){ break; } x1=x;
    loop{ if(x>X2){ break; } let w=u32(g[CLO+(x>>5u)])>>u32(x&31); if((w&1u)!=0u){ break; } x+=min(32-(x&31),ctz(w)); } let x2=min(x-1,X2);
    let n=g[G_NST]; if(n>=256){ break; } g[G_NST]=n+1; g[l+L_FLAGS]|=256;
    if(first){ first=false; sgn=g[s+SG_ANG]+0x40000000; let df=sgn-b; var sz=u32(abs(df)); if(sz>0x40000000u){ sz=0x40000000u; } let r=pdist(g[s+SG_V1X]-vx,g[s+SG_V1Y]-vy); sgD=fmul(r,fsin(0x40000000-i32(sz))); o=fmul(r,fsin(i32(sz))); if(u32(df)<0x80000000u){ o=-o; } o+=g[sd+SD_XOFF]+g[s+SG_OFFSET];
     q=(g[f+S_LIGHT]>>4u)+g[G_XLIGHT]; if(g[s+SG_V1Y]==g[s+SG_V2Y]){ q-=1; } else if(g[s+SG_V1X]==g[s+SG_V2X]){ q+=1; } q=clamp(q,0,15); if(g[G_FIXMAP]!=0){ q=-1-g[G_FIXMAP]; }
     let yo=g[sd+SD_YOFF]; let lf=g[l+L_FLAGS]; let closing=solid||shut; if(bk!=0&&g[f+S_CPIC]==sky&&g[bk+S_CPIC]==sky){ ctop=bce; }
     if((closing||ctop!=bce||g[f+S_CPIC]!=g[bk+S_CPIC]||g[f+S_LIGHT]!=g[bk+S_LIGHT])&&(fce>vz||g[f+S_CPIC]==sky)){ fl|=4; } if((closing||ffl!=bfl||g[f+S_FPIC]!=g[bk+S_FPIC]||g[f+S_LIGHT]!=g[bk+S_LIGHT])&&ffl<vz){ fl|=8; }
     hz=MINI; tz=MAXI;
     if(solid){ fl|=1|256|512|1024|2048; hz=MAXI; tz=MINI; if(mid!=0){ fl|=16; tu=mid; Tu=yo-vz+select(fce,ffl+g[TEXH+mid],(lf&16)!=0); } }
     else { let u=g[sd+SD_UPPER]; let w=g[sd+SD_LOWER]; if(bce<ctop&&u!=0){ fl|=32; tu=u; Tu=yo-vz+select(bce+g[TEXH+u],ctop,(lf&8)!=0); } if(bfl>ffl&&w!=0){ fl|=64; tl=w; Tl=yo-vz+select(bfl,ctop,(lf&16)!=0); }
      if(ffl>bfl){ fl|=256; hz=ffl; } else if(bfl>vz){ fl|=256; hz=MAXI; } if(fce<bce){ fl|=512; tz=fce; } else if(bce<vz){ fl|=512; tz=MINI; }
      if(bce<=ffl){ fl|=256|1024; hz=MAXI; } if(bfl>=fce){ fl|=512|2048; tz=MINI; }
      if(mid!=0){ if((fl&256)==0){ fl|=256; hz=MAXI; } if((fl&512)==0){ fl|=512; tz=MINI; } fl|=128; mt=g[TEXANIM+mid]; Tm=yo-vz+select(min(fce,bce),max(ffl,bfl)+g[TEXH+mt],(lf&16)!=0); } }
     tu=g[TEXANIM+tu]; tl=g[TEXANIM+tl]; }
    let S1=tscale(x1); var S2=S1; var e=0; if(x2>x1){ S2=tscale(x2); e=(S2-S1)/(x2-x1); }
    let r=RST+n*RSTSZ; let M=4096*g[G_CYM]; g[r]=x1|(x2<<16u); g[r+1]=S1; g[r+2]=e; g[r+3]=fl; var k=(ctop-vz)>>4u; g[r+4]=M-fmul(k,S1); g[r+5]=fmul(e,k); k=(ffl-vz)>>4u; g[r+6]=M-fmul(k,S1); g[r+7]=fmul(e,k); k=(bce-vz)>>4u; g[r+8]=M-fmul(k,S1); g[r+9]=fmul(e,k); k=(bfl-vz)>>4u; g[r+10]=M-fmul(k,S1); g[r+11]=fmul(e,k);
    g[r+12]=g[G_CURC]; g[r+13]=g[G_CURF]; g[r+14]=s; g[r+15]=o; g[r+16]=sgD; g[r+17]=0x40000000+g[G_VIEWANG]-sgn; g[r+18]=q; g[r+19]=tu; g[r+20]=Tu; g[r+21]=tl; g[r+22]=Tl; g[r+23]=hz; g[r+24]=tz; g[r+25]=mt; g[r+26]=Tm; g[r+27]=max(S1,S2); g[r+28]=min(S1,S2); g[r+29]=g[G_SUBNO];
    g[G_OPENINGS]+=(x2-x1+1)*(bi((fl&128)!=0)+bi((fl&(512|2048))==512)+bi((fl&(256|1024))==256)); }
   if(solid||shut){ // closed areas (section 15)
    var n=0; var pv=false; for(var c=X1-1;c<=X2+1;c++){ let z=closed(c); if(z&&!pv){ n+=1; } pv=z; if(c>=0&&c<W&&(c&31)==0&&c+32<=X2+1){ let w=g[CLO+(c>>5u)]; if((z&&w==-1)||(!z&&w==0)){ c+=31; } } }
    if(n==0){ g[G_AREAS]+=1; } else if(n>1){ g[G_AREAS]+=2-n; } for(var w=X1>>5u;w<=(X2>>5u);w++){ g[CLO+w]|=i32(bits(w,X1,X2)); } } } }
case P_WCOL:{ if(g[G_PARDONE]==0){ run=false; } else { a0=0; a1=-1; pc=P_RPLANE; } }
case P_RPLANE:{ // which surface the rows of every stretch belong to (section 6.1): a0 stretch, a1 subsector
  let n=g[G_NST]; for(var it=0;it<32;it++){ if(a0>=n){ g[G_PARDONE]=0; pc=P_WPAINT; break; } let r=RST+a0*RSTSZ; let f=g[r+3]; if(g[r+29]!=a1){ a1=g[r+29]; a2=g[r+12]; a3=g[r+13]; } let xx=g[r]; let x1=xx&0xffff; let x2=xx>>16u;
   let sm=SMSK+a0*20; for(var h=0;h<2;h++){ if((f&(4<<u32(h)))==0){ continue; } var p=select(a3,a2,h==0); if(p<0){ continue; } var hit=false; for(var w=x1>>5u;w<=(x2>>5u);w++){ if((u32(g[PMSK+p*10+w])&bits(w,x1,x2))!=0u){ hit=true; break; } }
     if(hit){ let q=PLN+p*PLNSZ; p=newsurf(g[q],g[q+1],g[q+2]); } if(h==0){ a2=p; } else { a3=p; } }
   for(var h=0;h<2;h++){ if((f&(4<<u32(h)))==0){ continue; } let p=select(a3,a2,h==0); g[r+12+h]=p; if(p<0){ continue; } for(var w=x1>>5u;w<=(x2>>5u);w++){ g[PMSK+p*10+w]|=g[sm+h*10+w]; } }
   a0+=1; if(pc==P_HALT){ break; } } }
case P_WPAINT:{ if(g[G_PARDONE]==0){ run=false; } else { g[G_PARDONE]=0; pc=P_WFLOOR; run=false; } }
case P_WFLOOR:{ if(g[G_PARDONE]==0){ run=false; } else { // the weapon (section 11), then the objects
  let p=PLR+g[G_VIEWP]*PLSZ; let W=g[G_COLS]; let a=FU*W/320; let iv=g[p+PL_POWER+2]; var fz=false; let q0=clamp((g[g[g[p+PL_MO]+O_SECTOR]+S_LIGHT]>>4u)+g[G_XLIGHT],0,15);
  if(g[G_VIEWADD]==0){ for(var k=0;k<2;k++){ let s=g[p+PL_PSP+k*4]; if(s==0){ continue; } let st=STT+s*STSZ; let fr=g[st+1]; let f=SPRF+(g[st]*29+(fr&0x7fff))*9; if((fr&0x7fff)>28||g[f]==-1){ g[G_ERRARG]=s; fatal(41); break; }
   let v=VIS+(128+g[G_NPSP])*VISSZ; if(!vis(v,g[f+1],g[p+PL_PSP+k*4+2]-160*FU,a,20971520/W,0)){ continue; } g[G_NPSP]+=1; g[v+9]=0; g[v+5]=100*FU+32768-g[p+PL_PSP+k*4+3]+g[v+4];
   var li=0; if(iv>128||(iv&8)!=0){ li=-1; } else if(g[G_FIXMAP]!=0){ li=g[G_FIXMAP]; } else if((fr&0x8000)==0){ li=obj_light(q0,47); } g[v+8]=li; if(li<0){ fz=true; } } }
  for(var i=0;i<g[G_NVIS];i++){ if(g[VIS+i*VISSZ+8]<0){ fz=true; } } if(pc!=P_HALT){ g[G_RMODE]=bi(fz); g[G_PARDONE]=0; pc=P_WMASK; run=false; } } }
case P_WMASK:{ if(g[G_PARDONE]==0){ run=false; } else if(g[G_RMODE]==1){ a0=0; pc=P_RFUZZ; g[G_RMODE]=0; } else { ret(); } }
case P_RFUZZ:{ // where the shadow pattern starts in every column (section 12.1)
  let k=a0; a0+=1; let nv=g[G_NVIS]; if(k>=nv+g[G_NPSP]){ g[G_PARDONE]=0; pc=P_WMASK; run=false; } else { var s=128+k-nv; if(k<nv){ s=g[VORD+k]; } let v=VIS+s*VISSZ; if(g[v+8]<0){ var z=g[G_FUZZPOS]; for(var x=max(0,g[v]);x<=min(g[v+1],g[G_COLS]-1);x++){ let c=g[FZC+s*320+x]; g[FZC+s*320+x]=z; z=(z+c)%50; } g[G_FUZZPOS]=z; cost+=8; } } }
