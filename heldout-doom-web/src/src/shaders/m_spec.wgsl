// Line specials (chapter 08).
case P_CROSS:{ // a0 line, a1 side it came from, a2 object
 let sp0=g[a0+L_SPECIAL]; let pl=g[a2+O_PLAYER]; let ty=g[a2+O_TYPE]; var ok=true;
 if(pl<0){ ok=sp0==4||sp0==10||sp0==88||sp0==39||sp0==97||sp0==125||sp0==126; if((ty>=MT_imp_shot&&ty<=MT_BFG_shot)||ty==MT_baron_shot){ ok=false; } }
 else if(sp0==125||sp0==126){ ok=false; }
 let c=cross_code(sp0); if(!ok||c==0){ ret(); } else { let k=c&0xff00;
  push(select(0,a0,(c&0x20000)!=0)); pc=P_CROSS1; a3=a1; a1=c&0xffff; if(k==EV_TELE){ call(P_TELE,P_CROSS1); } else { call(P_EV,P_CROSS1); } } }
case P_CROSS1:{ let l=pop(); if(l!=0){ g[l+L_SPECIAL]=0; } ret(); }
case P_SHOOTLINE:{ // a0 object, a1 line
 let s=g[a1+L_SPECIAL]; let pl=g[a0+O_PLAYER]>=0; a0=a1; push(a1); push(select(0,1,s==46)); a1=0;
 if(s==46){ a1=EV_DOOR+3; } if(pl&&s==24){ a1=EV_FLOOR+3; } if(pl&&s==47){ a1=EV_LIFT+3; }
 if(a1==0){ sp-=2; ret(); } else { call(P_EV,P_SHOOTL1); } }
case P_SHOOTL1:{ a1=pop(); a0=pop(); pc=P_CHSW; }
case P_USELINE:{ // a0 object, a1 line, a2 side; rv 1 if it counts as a success
 let s=g[a1+L_SPECIAL]; let pl=g[a0+O_PLAYER]; let p=PLR+max(pl,0)*PLSZ;
 if(a2!=0){ rv=bi(s==124); ret(); }
 else if(pl<0&&((g[a1+L_FLAGS]&32)!=0||!(s==1||(s>=32&&s<=34)))){ rv=0; ret(); }
 else if(s==1||(s>=26&&s<=28)||(s>=31&&s<=34)||s==117||s==118){ pc=P_VDOOR; }
 else { let c=use_code(s); rv=1; var ok=c!=0; let key=(c>>20u)&3;
  if(key!=0){ if(g[p+PL_CARDS+key-1]==0&&g[p+PL_CARDS+key+2]==0){ ok=false; msg(p,select(select(TX_need_red_key_for_switch,TX_need_yellow_key_for_switch,key==2),TX_need_blue_key_for_switch,key==1)); snd(0,SFX_oof); } }
  if(!ok){ ret(); } else { let k=c&0xff00; push(a1); push(select(0,1,(c&0x10000)!=0)); a0=a1; a1=c&0xffff;
   if(k==EV_EXIT||k==EV_LIGHT){ call(P_EV,P_USEL2); } else { call(P_EV,P_USEL1); } } } }
case P_USEL1:{ if(rv!=0){ pc=P_USEL2; } else { sp-=2; rv=1; ret(); } }
case P_USEL2:{ a1=pop(); a0=pop(); pc=P_CHSW; }
case P_CHSW:{ // a0 line, a1 1 if it can be repeated
 if(a1==0){ g[a0+L_SPECIAL]=0; } let sd=SID+g[a0+L_SIDE0]*SDSZ; let t=g[sd+SD_UPPER]; let m=g[sd+SD_MID]; let b=g[sd+SD_LOWER]; let n=g[G_NSWTEX]; rv=1; ret();
 for(var i=0;i<n;i++){ let q=g[SWTEX+i]; var wh=0; if(q==t){ wh=SD_UPPER; } else if(q==m){ wh=SD_MID; } else if(q==b){ wh=SD_LOWER; } else { continue; }
  snd(g[BTN+B_SECTOR],SFX_swtchn); g[sd+wh]=g[SWTEX+(i^1)]; g[G_LDIRTY]=1;
  if(a1!=0){ var fr=-1; var dup=false; for(var j=15;j>=0;j--){ let e=BTN+j*BTNSZ; if(g[e+B_TIMER]==0){ fr=e; } else if(g[e+B_LINE]==a0){ dup=true; } }
   if(!dup){ if(fr<0){ fatal(16); } else { g[fr+B_LINE]=a0; g[fr+B_WHERE]=sd+wh; g[fr+B_TEX]=q; g[fr+B_TIMER]=35; g[fr+B_SECTOR]=g[a0+L_FRONT]; } } }
  break; } }
// ---- doors used directly
case P_VDOOR:{ let s=g[a1+L_SPECIAL]; let pl=g[a0+O_PLAYER]; let p=PLR+max(pl,0)*PLSZ; rv=1; var key=0; if(s==26||s==32){key=1;} if(s==27||s==34){key=2;} if(s==28||s==33){key=3;}
 var ok=true; ret();
 if(key!=0){ if(pl<0){ ok=false; } else if(g[p+PL_CARDS+key-1]==0&&g[p+PL_CARDS+key+2]==0){ ok=false; msg(p,select(select(TX_need_red_key_for_door,TX_need_yellow_key_for_door,key==2),TX_need_blue_key_for_door,key==1)); snd(0,SFX_oof); } }
 if(ok){ let sc=g[a1+L_BACK]; let m=g[sc+S_MOVER];
  if(sc==0){ fatal(12); }
  else if(m!=0&&(s==1||(s>=26&&s<=28)||s==117)){ if(g[m+M_4]==-1){ g[m+M_4]=1; } else if(pl>=0){ g[m+M_4]=-1; } }
  else { let fast=s==117||s==118; neigh(sc); snd(sc,select(SFX_doropn,SFX_bdopn,fast)); let stay=(s>=31&&s<=34)||s==118;
   g[sc+S_MOVER]=new_mover(K_DOOR,select(0,3,stay)+select(0,select(5,3,stay),fast),sc,nb_lc-4*FU,select(2*FU,8*FU,fast),1,150,0,0);
   if(stay){ g[a1+L_SPECIAL]=0; g[G_LDIRTY]=1; } } } }
// ---- effects on all sectors with the tag of the line: a0 line, a1 effect; rv 1 if something started
case P_EV:{ let k=a1&0xff00; let ty=a1&255; push(a0); push(a1); push(0); push(0); push(0); pc=P_EV1;
 if(k==EV_EXIT){ exit_level(ty); sp-=5; rv=1; ret(); }
 if(k==EV_CEIL&&ty>=3){ for(var i=0;i<30;i++){ let m=g[CEILL+i]; if(m!=0&&g[m+M_7]==g[a0+L_TAG]&&g[m+M_6]==0){ g[m+M_6]=g[m+M_8]; } } }
 if(k==EV_STOPC){ for(var i=0;i<30;i++){ let m=g[CEILL+i]; if(m!=0&&g[m+M_7]==g[a0+L_TAG]&&g[m+M_6]!=0){ g[m+M_8]=g[m+M_6]; g[m+M_6]=0; } } sp-=5; rv=1; ret(); }
 if((k==EV_LIFT&&ty==0)||k==EV_STOPL){ for(var i=0;i<30;i++){ let m=g[LIFTL+i]; if(m!=0&&g[m+M_9]==g[a0+L_TAG]){ let ph=g[m+M_6];
   if(k==EV_STOPL){ if(ph!=3){ g[m+M_7]=ph; g[m+M_6]=3; } } else if(ph==3){ g[m+M_6]=g[m+M_7]; } } } if(k==EV_STOPL){ sp-=5; rv=1; ret(); } } }
case P_EV1:{ // frame: line, effect, number of the next sector, result, brightest light
 let f=STK+sp-5; let l=g[f]; let k=g[f+1]&0xff00; let ty=g[f+1]&255; var i=g[f+2]; let n=g[G_NSEC]; let tag=g[l+L_TAG]; var s=0;
 loop{ if(i>=n){ break; } let q=SEC+i*SSZ; i+=1; if(g[q+S_TAG]==tag&&(g[q+S_MOVER]==0||(k>=EV_LIGHT&&k<=EV_LDARK))){ s=q; break; } }
 g[f+2]=i;
 if(s==0){ rv=g[f+3]; sp-=5; ret(); }
 else { g[f+3]=1; neigh(s); if(nb_many&&((k==EV_FLOOR&&(ty==4||ty==10))||(k==EV_LIFT&&ty==3))){ fatal(8); } let fr=g[l+L_FRONT]; let fh=g[s+S_FLOORH]; let ch=g[s+S_CEILH];
  switch(k){
   case EV_DOOR:{ var top=nb_lc-4*FU; var dir=1; var sv=0; if(ty==1){ top=ch; }
    if(ty==1||ty==2){ dir=-1; sv=SFX_dorcls; } else if(ty==7){ dir=-1; sv=SFX_bdcls; } else if(top!=ch){ sv=select(SFX_doropn,SFX_bdopn,ty>=5); }
    if(sv!=0){ snd(s,sv); } g[s+S_MOVER]=new_mover(K_DOOR,ty,s,top,select(2*FU,8*FU,ty>=5),dir,150,0,0); }
   case EV_FLOOR:{ var dir=1; var spd=FU; var goal=0; var cr=0; var ns=0; var nf=0;
    switch(ty){ case 0:{ dir=-1; goal=nb_hf; } case 1:{ dir=-1; goal=nb_lf; } case 2:{ dir=-1; spd=4*FU; goal=nb_hf; if(goal!=fh){ goal+=8*FU; } }
     case 3:{ goal=min(nb_lc,ch); } case 4:{ goal=nb_nf; } case 7:{ goal=fh+24*FU; } case 9:{ goal=min(nb_lc,ch)-8*FU; cr=1; } case 10:{ spd=4*FU; goal=nb_nf; } case 12:{ goal=fh+512*FU; }
     case 8:{ goal=fh+24*FU; g[s+S_FPIC]=g[fr+S_FPIC]; g[s+S_SPECIAL]=g[fr+S_SPECIAL]; }
     case 5:{ var m=MAXI; let a=g[s+S_LSTART]; for(var j=0;j<g[s+S_LCOUNT];j++){ let ld=g[a+j]; if((g[ld+L_FLAGS]&4)!=0){ m=min(m,g[TEXH+g[SID+g[ld+L_SIDE0]*SDSZ+SD_LOWER]]);
        if(g[ld+L_SIDE1]>=0){ m=min(m,g[TEXH+g[SID+g[ld+L_SIDE1]*SDSZ+SD_LOWER]]); } } } goal=fh+m; }
     default:{ dir=-1; goal=nb_lf; nf=g[s+S_FPIC]; var c=g[s+S_LCOUNT]; let a=g[s+S_LSTART]; let end=SECL+g[G_NSECLINES];
      for(var j=0;j<c;j++){ if(a+j>=end){ break; } let ld=g[a+j]; if((g[ld+L_FLAGS]&4)==0){ continue; } let o=select(g[ld+L_FRONT],g[ld+L_BACK],g[ld+L_FRONT]==s);
       if(o==0){ continue; } if(g[o+S_FLOORH]==goal){ nf=g[o+S_FPIC]; ns=g[o+S_SPECIAL]; break; } c=g[o+S_LCOUNT]; } } }
    g[s+S_MOVER]=new_mover(K_FLOOR,ty,cr,s,dir,ns,nf,goal,spd); }
   case EV_CEIL:{ var bot=0; var top=0; var dir=-1; var cr=0; if(ty==0){ bot=fh; } else if(ty==1){ dir=1; top=nb_hc; } else { bot=fh+8*FU; if(ty>=3){ top=ch; cr=1; } }
    let m=new_mover(K_CEIL,ty,s,bot,top,select(FU,2*FU,ty==4),cr,dir,g[s+S_TAG]); g[s+S_MOVER]=m; for(var j=0;j<30;j++){ if(g[CEILL+j]==0){ g[CEILL+j]=m; break; } } }
   case EV_LIFT:{ var lo=0; var hi=fh; var wt=105; var ph=1; var spd=4*FU; var sv=SFX_pstart; var t2=ty;
    if(ty==0){ spd=FU; lo=nb_lf; hi=max(nb_hf,fh); ph=rnd()&1; } else if(ty==1||ty==4){ lo=nb_lf; if(ty==4){ spd=8*FU; } }
    else { spd=FU/2; wt=0; ph=0; sv=SFX_stnmov; g[s+S_FPIC]=g[fr+S_FPIC]; if(ty==3){ hi=nb_nf; g[s+S_SPECIAL]=0; } else { hi=fh+select(24,32,ty==6)*FU; t2=2; } }
    snd(s,sv); let m=new_mover(K_LIFT,s,spd,lo,hi,wt,0,ph,0); g[m+M_9]=tag; g[m+M_10]=t2; g[s+S_MOVER]=m; var ok=false; for(var j=0;j<30;j++){ if(g[LIFTL+j]==0){ g[LIFTL+j]=m; ok=true; break; } } if(!ok){ fatal(30); } }
   case EV_STAIR:{ let step=select(8,16,ty==1)*FU; let spd=select(FU/4,4*FU,ty==1); let pic=g[s+S_FPIC]; var h=fh+step; var c=s; g[s+S_MOVER]=new_mover(K_FLOOR,0,10,s,1,0,0,h,spd);
    loop{ var nx=0; let a=g[c+S_LSTART]; for(var j=0;j<g[c+S_LCOUNT];j++){ let ld=g[a+j]; if((g[ld+L_FLAGS]&4)==0||g[ld+L_FRONT]!=c){ continue; } let o=g[ld+L_BACK]; if(o==0||g[o+S_FPIC]!=pic){ continue; } h+=step; if(g[o+S_MOVER]!=0){ continue; } nx=o; break; }
     if(nx==0){ break; } c=nx; g[c+S_MOVER]=new_mover(K_FLOOR,0,10,c,1,0,0,h,spd); }
    g[f+2]=(c-SEC)/SSZ+1; }
   case EV_DONUT:{ let ring=across(g[g[s+S_LSTART]],s); if(ring==0){ g[f+2]=n; } else { let a=g[ring+S_LSTART];
     for(var j=0;j<g[ring+S_LCOUNT];j++){ let md=g[g[a+j]+L_BACK]; if(md==s){ continue; } var h=0; var pic=22; if(md!=0){ h=g[md+S_FLOORH]; pic=g[md+S_FPIC]; }
      g[ring+S_MOVER]=new_mover(K_FLOOR,11,0,ring,1,0,pic,h,FU/2); g[s+S_MOVER]=new_mover(K_FLOOR,0,0,s,-1,0,0,h,FU/2); break; } } }
   case EV_LIGHT:{ g[s+S_LIGHT]=select(35,255,ty==1); }
   case EV_LBRIGHT:{ var b=g[f+4]; if(b==0){ b=nb_xl; g[f+4]=b; } g[s+S_LIGHT]=b; }
   case EV_LDARK:{ g[s+S_LIGHT]=nb_ml; }
   case EV_STROBE:{ strobe(s,35,false); }
   default:{} } } }
// ---- teleport (section 9): a0 line, a3 side, a2 object
case P_TELE:{ let o=a2; let tag=g[a0+L_TAG]; var d=0;
 if(a3==0&&(g[o+O_FLAGS]&MF_missile)==0){ let n=g[G_NSEC];
  for(var i=0;i<n;i++){ let s=SEC+i*SSZ; if(g[s+S_TAG]!=tag){ continue; } var t=g[G_THFIRST];
   loop{ if(t==0){ break; } if(g[t]==K_OBJ&&g[t+O_TYPE]==MT_teleport_destination&&g[t+O_SECTOR]==s){ d=t; break; } t=g[t+O_NEXT]; } if(d!=0){ break; } } }
 if(d==0){ ret(); } else { push(o); push(d); push(g[o+O_X]); push(g[o+O_Y]); push(g[o+O_Z]); a0=o; a1=g[d+O_X]; a2=g[d+O_Y]; call(P_TELEMOVE,P_TELE1); } }
case P_TELE1:{ let f=STK+sp-5; if(rv==0){ sp-=5; ret(); } else { let o=g[f]; if(g[G_VERSION]!=VER_FINAL){ g[o+O_Z]=g[o+O_FLOORZ]; } let pl=g[o+O_PLAYER]; if(pl>=0){ let p=PLR+pl*PLSZ; g[p+PL_VIEWZ]=g[o+O_Z]+g[p+PL_VHEIGHT]; }
  a0=g[f+2]; a1=g[f+3]; a2=g[f+4]; a3=MT_teleport_fog; call(P_SPAWN,P_TELE2); } }
case P_TELE2:{ let f=STK+sp-5; snd(rv,SFX_telept); let d=g[f+1]; let a=g[d+O_ANG]; a0=g[d+O_X]+20*fcos(a); a1=g[d+O_Y]+20*fsin(a); a2=g[g[f]+O_Z]; a3=MT_teleport_fog; call(P_SPAWN,P_TELE3); }
case P_TELE3:{ let f=STK+sp-5; snd(rv,SFX_telept); let o=g[f]; let d=g[f+1]; if(g[o+O_PLAYER]>=0){ g[o+O_REACT]=18; } g[o+O_ANG]=g[d+O_ANG]; g[o+O_MX]=0; g[o+O_MY]=0; g[o+O_MZ]=0; sp-=5; ret(); }
case P_TELEMOVE:{ // a0 object, a1 x, a2 y; rv 1 if it worked.  Frame: object, x, y, cell x, cell y, object in the way
 let s=g[point_sub(a1,a2)]; g[G_TMTHING]=a0; g[G_TMFLAGS]=g[a0+O_FLAGS]; let r=g[a0+O_RADIUS]; g[G_TMX]=a1; g[G_TMY]=a2; g[G_TMT]=a2+r; g[G_TMB]=a2-r; g[G_TML]=a1-r; g[G_TMR]=a1+r;
 g[G_CEILLINE]=0; g[G_TMFLOOR]=g[s+S_FLOORH]; g[G_TMDROP]=g[s+S_FLOORH]; g[G_TMCEIL]=g[s+S_CEILH]; g[G_NUMSPEC]=0; g[G_VALID]+=1;
 push(a0); push(a1); push(a2); push((a1-r-32*FU-g[G_BMX])>>23u); push((a2-r-32*FU-g[G_BMY])>>23u); push(-1); pc=P_TELEM1; }
case P_TELEM1:{ let f=STK+sp-6; let o=g[f]; let x=g[f+1]; let y=g[f+2]; let r=g[o+O_RADIUS]; let yl=(y-r-32*FU-g[G_BMY])>>23u; let yh=(y+r+32*FU-g[G_BMY])>>23u; let xh=(x+r+32*FU-g[G_BMX])>>23u;
 var bx=g[f+3]; var by=g[f+4]; var t=g[f+5]; var hit=false; let w=g[G_BMW]; let h=g[G_BMH];
 loop{ if(t==-1){ if(bx>xh){ break; } t=0; if(bx>=0&&by>=0&&bx<w&&by<h){ t=g[BLINK+by*w+bx]; } }
  if(t==0){ t=-1; by+=1; if(by>yh){ by=yl; bx+=1; } continue; }
  if((g[t+O_FLAGS]&MF_shootable)!=0&&t!=o){ let d=g[t+O_RADIUS]+r; if(abs(g[t+O_X]-x)<d&&abs(g[t+O_Y]-y)<d){ hit=true; break; } }
  t=g[t+O_BNEXT]; }
 g[f+3]=bx; g[f+4]=by; g[f+5]=t;
 if(hit){ if(g[o+O_PLAYER]<0&&g[G_MAP]!=30){ sp-=6; rv=0; ret(); } else { a0=t; a1=o; a2=o; a3=10000; call(P_DAMAGE,P_TELEM2); } }
 else { sp-=6; unset_pos(o); g[o+O_FLOORZ]=g[G_TMFLOOR]; g[o+O_CEILZ]=g[G_TMCEIL]; g[o+O_X]=x; g[o+O_Y]=y; rv=1; a0=o; pc=P_TELEM3; } }
case P_TELEM2:{ let f=STK+sp-1; g[f]=g[g[f]+O_BNEXT]; pc=P_TELEM1; }
case P_TELEM3:{ set_pos(a0); rv=1; ret(); }
// ---- end of a tic (sections 10 to 12)
case P_UPDSPEC:{ if(g[G_LEVELTIMER]>0){ let t=g[G_LEVELTIMER]-1; g[G_LEVELTIMER]=t; if(t==0){ exit_level(0); } }
 g[G_ANIMT]=g[G_LEVELTIME]; let n=g[G_NSCROLL]; for(var i=0;i<n;i++){ let l=g[SCROLLL+i]; if(g[l+L_SPECIAL]==48){ g[SID+g[l+L_SIDE0]*SDSZ+SD_XOFF]+=FU; g[G_LDIRTY]=1; } }
 a0=0; pc=P_UPDBTN; }
case P_UPDBTN:{ loop{ if(a0>=16){ break; } let e=BTN+a0*BTNSZ; let t=g[e+B_TIMER]; a0+=1; if(t!=0){ g[e+B_TIMER]=t-1; if(t==1){ g[g[e+B_WHERE]]=g[e+B_TEX]; g[G_LDIRTY]=1; snd(e,SFX_swtchn); for(var i=0;i<BTNSZ;i++){ g[e+i]=0; } break; } } }
 if(a0>=16){ ret(); } }
