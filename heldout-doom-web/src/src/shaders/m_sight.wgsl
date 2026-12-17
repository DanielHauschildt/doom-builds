// Sight (chapter 05 section 13).  a0 viewer, a1 seen; rv 1 if it sees
case P_SIGHT:{
 let s1=(g[a0+O_SECTOR]-SEC)/SSZ; let s2=(g[a1+O_SECTOR]-SEC)/SSZ; let bit=s1*g[G_NSEC]+s2; let by=bit>>3u;
 var rj=0; let rl=g[G_REJLEN];
 if(by<rl){ rj=wb(g[G_REJ]+by); } else if(by<rl+16){ let k=by-rl;
  if(k<4){ rj=((4*g[G_NSECLINES]+24)>>u32(k*8))&255; } else if(k==8){ rj=50; } else if(k==12){ rj=0x11; } else if(k==13){ rj=0x4A; } else if(k==14){ rj=0x1D; } }
 rv=0;
 if(((rj>>u32(bit&7))&1)==0){
  let x=g[a0+O_X]; let y=g[a0+O_Y]; let z=g[a0+O_Z]+g[a0+O_HEIGHT]-(g[a0+O_HEIGHT]>>2u);
  let x2=g[a1+O_X]; let y2=g[a1+O_Y]; let dx=x2-x; let dy=y2-y;
  var top=g[a1+O_Z]+g[a1+O_HEIGHT]-z; var bot=g[a1+O_Z]-z;
  let vc=g[G_VALID]+1; g[G_VALID]=vc;
  var n=g[G_ROOT]; var k=0; var see=true; var cnt=0;
  loop{
   cnt+=1;
   if((n&0x8000)==0){
    let q=NOD+n*NODSZ; let lx=g[q]; let ly=g[q+1]; let ldx=g[q+2]; let ldy=g[q+3];
    var s=sside(x,y,lx,ly,ldx,ldy); if(s==2){ s=0; }
    if(s!=sside(x2,y2,lx,ly,ldx,ldy)){ g[SIGHTST+k]=g[q+12+(s^1)]; k+=1; }
    n=g[q+12+s]; continue; }
   let ss=SUB+(n&0x7fff)*SUBSZ; var sg=g[ss+1]; var c=g[ss+2];
   loop{
    if(c<=0){ break; } c-=1; let ld=g[sg+SG_LINE]; sg+=SGSZ;
    if(g[ld+L_VALID]==vc){ continue; } g[ld+L_VALID]=vc;
    let v1x=g[ld+L_V1X]; let v1y=g[ld+L_V1Y]; let lx=g[ld+L_DX]; let ly=g[ld+L_DY];
    if(sside(v1x,v1y,x,y,dx,dy)==sside(g[ld+L_V2X],g[ld+L_V2Y],x,y,dx,dy)){ continue; }
    if(sside(x,y,v1x,v1y,lx,ly)==sside(x2,y2,v1x,v1y,lx,ly)){ continue; }
    let b=g[ld+L_BACK]; if(b==0||(g[ld+L_FLAGS]&4)==0){ see=false; break; }
    let f=g[ld+L_FRONT]; let ff=g[f+S_FLOORH]; let bf=g[b+S_FLOORH]; let fc=g[f+S_CEILH]; let bc=g[b+S_CEILH];
    if(ff==bf&&fc==bc){ continue; }
    let ot=min(fc,bc); let ob=max(ff,bf); if(ob>=ot){ see=false; break; }
    let fr=inter(x,y,dx,dy,v1x,v1y,lx,ly);
    if(ff!=bf){ bot=max(bot,fdiv(ob-z,fr)); } if(fc!=bc){ top=min(top,fdiv(ot-z,fr)); }
    if(top<=bot){ see=false; break; } }
   if(!see||k==0){ break; } k-=1; n=g[SIGHTST+k]; }
  cost+=cnt>>2u; rv=bi(see); }
 ret(); }
