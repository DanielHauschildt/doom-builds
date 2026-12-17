// The order of drawing one picture (chapter 10 section 0.4), view border (chapter 09 section 14.1), beginning of a melt.
case P_FLUSH:{ g[G_PARDONE]=0; pc=P_WUI; }
case P_WUI:{ if(g[G_PARDONE]==0){ run=false; } else { g[G_NCMD]=0; ret(); } }
case P_DRAW:{ call(P_SNDUPD,P_DRAWA); }
case P_DRAWA:{ g[G_NCMD]=0; g[G_UIDST]=FB; if(g[G_VSIZENEW]!=0||g[G_COLS]==0){ g[G_BORDERN]=3; call(P_VSIZE,P_DRAW0); } else { pc=P_DRAW0; } }
case P_DRAW0:{ let ph=g[G_PHASE]; let melt=ph!=g[G_LASTKIND]||g[G_MELTREQ]!=0; g[G_MELTNOW]=bi(melt); g[G_MELTREQ]=0; pc=P_DRAW1; if(melt&&g[G_FREE]==0){ g[G_PARDONE]=0; pc=P_WOLD; } }
case P_WOLD:{ if(g[G_PARDONE]==0){ run=false; } else { pc=P_DRAW1; } }
case P_DRAW1:{ let ph=g[G_PHASE]; pc=P_DRAW4;
  if(ph==0){ if(g[G_GAMETIC]!=0){ if(g[G_AMACTIVE]!=0){ call(P_AMDRAW,P_DRAW2); } else { pc=P_DRAW2; if(g[G_VW]<320){ // the rows of message and chat line get the border back
      let n=2*(fh()+1)-1; let t=g[G_VT]; let l=g[G_VL]; border(0,319,0,min(n,t-1)); if(n>=t){ border(0,l-1,t,n); var r=l+g[G_VW]; var e=319; if(g[G_DD]==2){ r=l+g[G_VW]/2; e=r+l-1; } border(r,e,t,n); } } } } }
  else if(ph==1){ call(P_WIDRAW,P_DRAW4); } else if(ph==2){ call(P_FINDRAW,P_DRAW4); } else if(g[G_PAGELUMP]>=0){ pic(g[G_PAGELUMP],0,0); } cost+=8; }
case P_DRAW2:{ call(P_SBAR,P_DRAW3); }
case P_DRAW3:{ if(g[G_AMACTIVE]!=0){ pc=P_DRAW3B; } else if(g[G_DD]==2&&g[G_VW]<320){ call(P_FLUSH,P_DRAW3A); } else { pc=P_DRAW3A; } }
case P_DRAW3A:{ call(P_VIEW,P_DRAW3B); }
case P_DRAW3B:{ // texts over the view
  pc=P_DRAW4; if(g[G_MSGON]!=0){ let x=text(HMSG*4,g[G_MSGLEN],0,0); } if(g[G_CHATON]!=0){ let y=fh()+1; let x=text(CHATB*4,g[G_CHATLEN],0,y); let w=lw(g[LN_STCFN+62]); if(x+w<=320){ pic(g[LN_STCFN+62],x,y); } }
  if(g[G_AMACTIVE]!=0){ let t=maptitle(); if(t>=0){ let x=text(ta(t),min(tn(t),80),0,167-fh()); } } }
case P_DRAW4:{ let ph=g[G_PHASE]; if(ph!=g[G_LASTKIND]&&ph!=0){ g[G_PALSHOWN]=0; }
  if(ph==0&&g[G_GAMETIC]!=0){ if(g[G_AMACTIVE]==0&&g[G_VW]<320){ if(g[G_MENUON]!=0||g[G_MENUOLD]!=0||g[G_AMHIDEOLD]!=0||g[G_LASTKIND]!=0){ g[G_BORDERN]=3; } if(g[G_BORDERN]>0){ g[G_BORDERN]-=1; let l=g[G_VL]; let t=g[G_VT]; border(0,319,0,t-1); border(0,319,t+g[G_VH],167); border(0,l-1,t,t+g[G_VH]-1); border(l+g[G_VW],319,t,t+g[G_VH]-1); } } }
  g[G_MENUOLD]=g[G_MENUON]; g[G_AMHIDEOLD]=g[G_AMHIDE]; g[G_LASTKIND]=ph; if(g[G_PAUSED]!=0){ var y=4; if(g[G_AMACTIVE]==0){ y+=g[G_VT]; } pic(g[LN_M_PAUSE],g[G_VL]+(g[G_VW]-68)/2,y); }
  cost+=8; call(P_MENUDRAW,P_DRAW5); }
case P_DRAW5:{ call(P_FLUSH,P_DRAW6); }
case P_DRAW6:{ // colors of the display (chapter 09 section 1.3); the melt and its display draws (chapter 10 section 7)
  let key=g[G_PALSHOWN]*8+g[G_GAMMA]+1; if(key!=g[G_PALKEY]){ g[G_PALKEY]=key; let p=lumpadr(g[LN_PLAYPAL])+g[G_PALSHOWN]*768; let gm=GAMMAT+g[G_GAMMA]*256; for(var i=0;i<256;i++){ g[PALRGB+i]=(g[gm+wb(p+i*3)]&252)|((g[gm+wb(p+i*3+1)]&252)<<8u)|((g[gm+wb(p+i*3+2)]&252)<<16u); } cost+=8; }
  if(g[G_MELTNOW]!=0){ var v=-(mrnd()%16); g[MELT]=v; for(var i=1;i<320;i++){ v=min(0,v+mrnd()%3-1); if(v==-16){ v=-15; } if(i<160){ g[MELT+i]=v; } } cost+=8; if(g[G_FREE]==0){ g[G_MELTING]=1; } }
  pc=P_DRAW7; }
case P_DRAW7:{ if(g[G_FREE]!=0&&g[G_PHASE]==0){ if(g[G_GAMETIC]-1==g[G_FDTIC]&&g[G_FDUMP]==0){ g[G_FDUMP]=1; } if(g[G_FDUMP]==1){ run=false; } else if(g[G_AUDIO]!=0){ if(g[G_AUN]>=AUMAX){ run=false; } else { g[G_PARDONE]=0; call(P_WMIX,P_DRAW8); } } else { pc=P_DRAW8; } }
  else { ret(); } }
case P_DRAW8:{ if(g[G_VIDEO]==0){ ret(); } else if(g[G_FRN]>=FRMAX){ run=false; } else { g[G_PARDONE]=0; pc=P_WPACK; } }
case P_WPACK:{ if(g[G_PARDONE]==0){ run=false; } else { g[G_FRN]+=1; ret(); } }
// ---- the status bar (chapter 10 section 1)
case P_SBAR:{ let p=PLR+g[G_CONSOLE]*PLSZ; let fs=g[G_VBLOCKS]==11; let full=g[G_SBFULL]!=0||g[G_MELTNOW]!=0||(g[G_LASTFULL]!=0&&!fs)||g[G_HELPGONE]!=0; g[G_HELPGONE]=0; g[G_LASTFULL]=bi(fs); g[G_SBFULL]=0; 
  // palette of the level (section 1.5)
  var r=g[p+PL_DMGCNT]; if(g[p+PL_POWER+1]!=0){ r=max(r,12-(g[p+PL_POWER+1]>>6u)); } var pal=0; if(r!=0){ pal=1+min(7,(r+7)>>3u); } else if(g[p+PL_BONUSCNT]!=0){ pal=9+min(3,(g[p+PL_BONUSCNT]+7)>>3u); } else if(g[p+PL_POWER+3]>128||(g[p+PL_POWER+3]&8)!=0){ pal=13; } if(pal!=g[G_STPAL]){ g[G_STPAL]=pal; g[G_PALSHOWN]=pal; }
  ret(); if(!fs||g[G_AMACTIVE]!=0){ let dm=g[G_DEATHMATCH]!=0; if(full){ empty(0,319,168,199); }
   let am=g[WPT+g[p+PL_READY]*8]; num(44,171,select(1994,g[p+PL_AMMO+clamp(am,0,3)],am<4),3,g[LN_STTNUM],LN_STTNUM,LN_STTMINUS);
   for(var h=0;h<2;h++){ for(var i=0;i<4;i++){ var y=173+6*i; if(i==2){ y=191; } if(i==3){ y=185; } num(select(288,314,h==1),y,g[p+select(PL_AMMO,PL_MAXAMMO,h==1)+i],3,g[LN_STYSNUM],LN_STYSNUM,LN_STTMINUS); } }
   if(full){ pic(g[LN_STTPRCNT],90,171); } num(90,171,g[p+PL_HEALTH],3,g[LN_STTNUM],LN_STTNUM,LN_STTMINUS); if(full){ pic(g[LN_STTPRCNT],221,171); } num(221,171,g[p+PL_ARMOR],3,g[LN_STTNUM],LN_STTNUM,LN_STTMINUS);
   if(!dm){ if(full){ pic(g[LN_STARMS],104,168); } for(var i=0;i<6;i++){ let v=g[p+PL_OWNED+1+i]; icon(i,v,full,g[select(LN_STGNUM,LN_STYSNUM,v!=0)+2+i],g[select(LN_STGNUM,LN_STYSNUM,g[SBOLD+i]!=0)+2+i],111+12*(i%3),172+10*(i/3)); } }
   icon(6,g[G_STFACE],full,g[LN_FACE+g[G_STFACE]],g[LN_FACE+max(g[SBOLD+6],0)],143,168);
   for(var i=0;i<3;i++){ let v=g[STKEY+i]; if(v>=0){ icon(7+i,v,full,g[LN_STKEYS+v],g[LN_STKEYS+max(g[SBOLD+7+i],0)],239,171+10*i); } }
   if(dm){ num(138,171,g[G_STFRAGS],2,g[LN_STTNUM],LN_STTNUM,LN_STTMINUS); } } cost+=8; }
