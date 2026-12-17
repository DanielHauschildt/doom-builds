// Traces: aiming, shots, using, sliding (chapter 05 sections 6 to 10).
case P_PATH:{ // a0,a1 start  a2,a3 end  a4 bit 1 lines, bit 2 objects.  Collects the crossings.
 var x1=a0; var y1=a1; let ox=g[G_BMX]; let oy=g[G_BMY];
 if(((x1-ox)&0x7fffff)==0){ x1+=FU; } if(((y1-oy)&0x7fffff)==0){ y1+=FU; }
 let dx=a2-x1; let dy=a3-y1; g[G_TRX]=x1; g[G_TRY]=y1; g[G_TRDX]=dx; g[G_TRDY]=dy;
 let vc=g[G_VALID]+1; g[G_VALID]=vc; var cnt=0; let ex=a2; let ey=a3;
 let rx=x1-ox; let ry=y1-oy; let sx=ex-ox; let sy=ey-oy; let cx2=sx>>23u; let cy2=sy>>23u; var mx=rx>>23u; var my=ry>>23u;
 var stx=0; var sty=0; var px=FU; var py=FU; var ystep=256*FU; var xstep=256*FU;
 if(cx2!=mx){ stx=select(-1,1,cx2>mx); let fr=(rx>>7u)&0xffff; px=select(fr,FU-fr,cx2>mx); ystep=fdiv(sy-ry,abs(sx-rx)); }
 if(cy2!=my){ sty=select(-1,1,cy2>my); let fr=(ry>>7u)&0xffff; py=select(fr,FU-fr,cy2>my); xstep=fdiv(sx-rx,abs(sy-ry)); }
 var yi=(ry>>7u)+fmul(px,ystep); var xi=(rx>>7u)+fmul(py,xstep);
 let lng=dx>16*FU||dy>16*FU||dx< -16*FU||dy< -16*FU; let pos=(dx^dy)>0;
 for(var n=0;n<64;n++){
  let bx=mx; let by=my; let inb=bx>=0&&by>=0&&bx<g[G_BMW]&&by<g[G_BMH];
  if(inb&&(a4&1)!=0){ var t=BMAP+(g[BMAP+4+by*g[G_BMW]+bx]&0xffff);
   loop{ let l=g[t]; if(l==-1){ break; } t+=1; let ld=LIN+l*LSZ; if(g[ld+L_VALID]==vc){ continue; } g[ld+L_VALID]=vc; cost+=1;
    let v1x=g[ld+L_V1X]; let v1y=g[ld+L_V1Y]; let lx=g[ld+L_DX]; let ly=g[ld+L_DY]; var s1=0; var s2=0;
    if(lng){ s1=dside(v1x,v1y,x1,y1,dx,dy); s2=dside(g[ld+L_V2X],g[ld+L_V2Y],x1,y1,dx,dy); }
    else { s1=lside(ld,x1,y1); s2=lside(ld,ex,ey); }
    if(s1==s2){ continue; }
    let fr=inter(x1,y1,dx,dy,v1x,v1y,lx,ly); if(fr<0){ continue; }
    if(cnt<1024){ let q=INTC+cnt*4; g[q]=fr; g[q+1]=1; g[q+2]=ld; } cnt+=1; if(cnt>130){ over(cnt,1,fr); } } }
  if((a4&2)!=0&&bx>=0&&by>=0&&bx<g[G_BMW]&&by<g[G_BMH]){ var t=g[BLINK+by*g[G_BMW]+bx];
   loop{ if(t==0){ break; } let tx=g[t+O_X]; let ty=g[t+O_Y]; let r=g[t+O_RADIUS]; cost+=1;
    let ya=select(ty-r,ty+r,pos); let yb=select(ty+r,ty-r,pos);
    if(dside(tx-r,ya,x1,y1,dx,dy)!=dside(tx+r,yb,x1,y1,dx,dy)){
     let fr=inter(x1,y1,dx,dy,tx-r,ya,2*r,yb-ya);
     if(fr>=0){ if(cnt<1024){ let q=INTC+cnt*4; g[q]=fr; g[q+1]=0; g[q+2]=t; } cnt+=1; if(cnt>130){ over(cnt,0,fr); } } }
    t=g[t+O_BNEXT]; } }
  if(mx==cx2&&my==cy2){ break; }
  if((yi>>16u)==my){ yi+=ystep; mx+=stx; } else if((xi>>16u)==mx){ xi+=xstep; my+=sty; } }
 g[G_INTN]=min(cnt,1024); ret(); }
case P_AIM:{ // a0 object, a1 angle, a2 range; rv slope, G_AIMED object
 push(a0); push(a2); g[G_SHOTRANGE]=a2; g[G_AIMED]=0; let o=a0; let an=a1; let w=a2>>16u;
 a0=g[o+O_X]; a1=g[o+O_Y]; a2=a0+w*fcos(an); a3=a1+w*fsin(an); a4=3; call(P_PATH,P_AIM1); }
case P_AIM1:{ let rg=pop(); let o=pop(); let z=g[o+O_Z]+(g[o+O_HEIGHT]>>1u)+8*FU; var top=40960; var bot=-40960; rv=0;
 loop{ let q=next_crossing(); if(q==0){ break; } let t=g[q+2]; let d=fmul(rg,g[q]); g[q]=MAXI;
  if(g[q+1]!=0){ if((g[t+L_FLAGS]&4)==0){ break; } opening(t); let ob=g[G_OPENBOT]; let ot=g[G_OPENTOP]; if(ob>=ot){ break; }
   let b=g[t+L_BACK]; let f=g[t+L_FRONT];
   if(b==0||g[f+S_FLOORH]!=g[b+S_FLOORH]){ bot=max(bot,fdiv(ob-z,d)); } if(b==0||g[f+S_CEILH]!=g[b+S_CEILH]){ top=min(top,fdiv(ot-z,d)); }
   if(top<=bot){ break; } continue; }
  if(t==o||(g[t+O_FLAGS]&MF_shootable)==0){ continue; }
  let ts=fdiv(g[t+O_Z]+g[t+O_HEIGHT]-z,d); if(ts<bot){ continue; } let bs=fdiv(g[t+O_Z]-z,d); if(bs>top){ continue; }
  g[G_AIMED]=t; rv=(min(ts,top)+max(bs,bot))/2; break; }
 ret(); }
case P_SHOT:{ // a0 shooter, a1 angle, a2 range, a3 slope, a4 damage.  Frame: shooter, range, slope, damage, shot height
 push(a0); push(a2); push(a3); push(a4); push(g[a0+O_Z]+(g[a0+O_HEIGHT]>>1u)+8*FU); g[G_SHOTRANGE]=a2; let o=a0; let an=a1; let w=a2>>16u;
 a0=g[o+O_X]; a1=g[o+O_Y]; a2=a0+w*fcos(an); a3=a1+w*fsin(an); a4=3; call(P_PATH,P_SHOT1); }
case P_SHOT1:{ let q=next_crossing(); if(q==0){ sp-=5; ret(); } else { pc=P_SHOT2; push(q);
  let t=g[q+2]; if(g[q+1]!=0&&g[t+L_SPECIAL]!=0){ a0=g[STK+sp-6]; a1=t; call(P_SHOOTLINE,P_SHOT2); } } }
case P_SHOT2:{ let q=pop(); let f=STK+sp-5; let o=g[f]; let rg=g[f+1]; let sl=g[f+2]; let dm=g[f+3]; let z=g[f+4]; let t=g[q+2]; let fr=g[q]; g[q]=MAXI; let d=fmul(rg,fr);
 pc=P_SHOT1; var off=0; var puff=false;
 if(g[q+1]!=0){ var hit=(g[t+L_FLAGS]&4)==0; let fs=g[t+L_FRONT]; let b=g[t+L_BACK];
  if(!hit){ opening(t);
   if(b==0||g[fs+S_FLOORH]!=g[b+S_FLOORH]){ hit=fdiv(g[G_OPENBOT]-z,d)>sl; }
   if(!hit&&(b==0||g[fs+S_CEILH]!=g[b+S_CEILH])){ hit=fdiv(g[G_OPENTOP]-z,d)<sl; } }
  if(hit){ off=4*FU; } }
 else if(t!=o&&(g[t+O_FLAGS]&MF_shootable)!=0){
  if(fdiv(g[t+O_Z]+g[t+O_HEIGHT]-z,d)>=sl&&fdiv(g[t+O_Z]-z,d)<=sl){ off=10*FU; } }
 if(off!=0){ let h=fr-fdiv(off,rg); let x=g[G_TRX]+fmul(g[G_TRDX],h); let y=g[G_TRY]+fmul(g[G_TRDY],h); let hz=z+fmul(sl,fmul(h,rg)); sp-=5;
  if(g[q+1]!=0){ let fs=g[t+L_FRONT]; let b=g[t+L_BACK]; let sky=g[G_SKYFLAT];
   if(g[fs+S_CPIC]==sky&&(hz>g[fs+S_CEILH]||(b!=0&&g[max(b,0)+S_CPIC]==sky))){ ret(); } else { a0=x; a1=y; a2=hz; pc=P_PUFF; } }
  else { push(t); push(o); push(dm); a0=x; a1=y; a2=hz; a3=dm; if((g[t+O_FLAGS]&MF_no_blood)!=0){ call(P_PUFF,P_SHOT3); } else { call(P_BLOOD,P_SHOT3); } } } }
case P_SHOT3:{ a3=pop(); a1=pop(); a2=a1; a0=pop(); if(a3!=0){ pc=P_DAMAGE; } else { ret(); } }
case P_PUFF:{ a2+=spread(10u); a3=MT_bullet_puff; call(P_SPAWN,P_PUFF1); }
case P_PUFF1:{ let o=rv; g[o+O_MZ]=FU; g[o+O_TICS]=max(1,g[o+O_TICS]-(rnd()&3)); if(g[G_SHOTRANGE]==64*FU){ a0=o; a1=ST_bullet_puff_3; pc=P_SETST; } else { ret(); } }
case P_BLOOD:{ push(a3); a2+=spread(10u); a3=MT_blood; call(P_SPAWN,P_BLOOD1); }
case P_BLOOD1:{ let d=pop(); let o=rv; g[o+O_MZ]=2*FU; g[o+O_TICS]=max(1,g[o+O_TICS]-(rnd()&3)); if(d<=12){ a0=o; a1=select(ST_blood_2,ST_blood_3,d<9); pc=P_SETST; } else { ret(); } }
case P_USELINES:{ // a0 body
 push(a0); let an=g[a0+O_ANG]; let o=a0; a0=g[o+O_X]; a1=g[o+O_Y]; a2=a0+64*fcos(an); a3=a1+64*fsin(an); a4=1; call(P_PATH,P_USELINES1); }
case P_USELINES1:{ let o=pop(); var l=0; var stop=false;
 loop{ let q=next_crossing(); if(q==0){ break; } g[q]=MAXI; l=g[q+2]; if(g[l+L_SPECIAL]!=0){ break; } opening(l); l=0; if(g[G_OPENRANGE]<=0){ snd(o,SFX_noway); break; } }
 if(l!=0){ a0=o; a1=l; a2=lside(l,g[o+O_X],g[o+O_Y]); pc=P_USELINE; } else { ret(); } }
// ---- sliding; a0 player's object
case P_SLIDE:{ g[G_SLMO]=a0; g[G_SLN]=0; pc=P_SLIDE1; }
case P_SLIDE1:{ let n=g[G_SLN]+1; g[G_SLN]=n; g[G_SLK]=0; g[G_SLFRAC]=FU+1; g[G_SLLINE]=0; pc=select(P_SLTRACE,P_STAIR,n==3); }
case P_SLTRACE:{ let o=g[G_SLMO]; let k=g[G_SLK]; let r=g[o+O_RADIUS]; let mx=g[o+O_MX]; let my=g[o+O_MY];
 let x=g[o+O_X]+select(-r,r,(mx>0)!=(k==1)); let y=g[o+O_Y]+select(-r,r,(my>0)!=(k==2));
 a0=x; a1=y; a2=x+mx; a3=y+my; a4=1; call(P_PATH,P_SLTRACE1); }
case P_SLTRACE1:{ let o=g[G_SLMO];
 loop{ let q=next_crossing(); if(q==0){ break; } let l=g[q+2]; let fr=g[q]; g[q]=MAXI;
  if((g[l+L_FLAGS]&4)==0){ if(lside(l,g[o+O_X],g[o+O_Y])!=0){ continue; } }
  else { opening(l); if(g[G_OPENRANGE]>=g[o+O_HEIGHT]&&g[G_OPENTOP]-g[o+O_Z]>=g[o+O_HEIGHT]&&g[G_OPENBOT]-g[o+O_Z]<=24*FU){ continue; } }
  if(fr<g[G_SLFRAC]){ g[G_SLFRAC]=fr; g[G_SLLINE]=l; } break; }
 let k=g[G_SLK]+1; g[G_SLK]=k; pc=P_SLTRACE;
 if(k==3){ let fr=g[G_SLFRAC];
  if(fr==FU+1){ pc=P_STAIR; } else { let c=fr-0x800; pc=P_SLIDE2; rv=1; if(c>0){ a0=o; a1=g[o+O_X]+fmul(g[o+O_MX],c); a2=g[o+O_Y]+fmul(g[o+O_MY],c); call(P_TRYMOVE,P_SLIDE2); } } } }
case P_SLIDE2:{ let o=g[G_SLMO];
 if(rv==0){ pc=P_STAIR; } else { let rem=min(FU,FU-(g[G_SLFRAC]-0x800)-0x800);
  if(rem<=0){ ret(); } else { var x=fmul(g[o+O_MX],rem); var y=fmul(g[o+O_MY],rem); let l=g[G_SLLINE]; let sl=g[l+L_SLOPE];
   if(sl==0){ y=0; } else if(sl==1){ x=0; } else { var la=p2a(g[l+L_DX],g[l+L_DY]); if(lside(l,g[o+O_X],g[o+O_Y])==1){ la+=MINI; }
    var d=p2a(x,y)-la; if(u32(d)>0x80000000u){ d+=MINI; } let nl=fmul(adist(x,y),fcos(d)); x=fmul(nl,fcos(la)); y=fmul(nl,fsin(la)); }
   g[o+O_MX]=x; g[o+O_MY]=y; a0=o; a1=g[o+O_X]+x; a2=g[o+O_Y]+y; call(P_TRYMOVE,P_SLIDE3); } } }
case P_SLIDE3:{ if(rv!=0){ ret(); } else { pc=P_SLIDE1; } }
case P_STAIR:{ let o=g[G_SLMO]; a0=o; a1=g[o+O_X]; a2=g[o+O_Y]+g[o+O_MY]; call(P_TRYMOVE,P_STAIR1); }
case P_STAIR1:{ if(rv!=0){ ret(); } else { let o=g[G_SLMO]; a0=o; a1=g[o+O_X]+g[o+O_MX]; a2=g[o+O_Y]; pc=P_TRYMOVE; } }
