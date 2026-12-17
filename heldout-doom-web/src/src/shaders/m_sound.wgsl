// Sounds: which start, on which channel, how loud and from where (chapter 11 sections 2 to 4).
case P_SOUNDS:{ if(g[G_SNDSTOP]!=0){ g[G_SNDSTOP]=0; for(var c=0;c<16;c++){ g[CHAN+c*8]=0; } } a0=0; pc=P_SND1; }
case P_SND1:{ for(var it=0;it<8;it++){ if(a0>=g[G_SNDN]){ g[G_SNDN]=0; ret(); break; } let q=SNDQ+a0*8; a0+=1; let id=g[q]; let o=g[q+1]; let nc=min(g[G_SNDCHANS],16);
  if(id<0){ for(var c=0;c<nc;c++){ let h=CHAN+c*8; if(g[h]!=0&&g[h+1]==o){ g[h]=0; break; } } continue; } if(id>109){ fatal(60); break; }
  let V=g[G_SFXVOL]*8; var vol=V; var sep=128; if(o!=0&&o!=g[q+7]&&g[q+7]!=0){ let r=sndpos(g[q+2],g[q+3],g[q+4],g[q+5],g[q+6],V); if(r.x<=0){ continue; } vol=r.x; sep=r.y; if(g[q+2]==g[q+4]&&g[q+3]==g[q+5]){ sep=128; } }
  if(id!=SFX_itemup&&id!=SFX_tink){ let d=mrnd(); }
  for(var c=0;c<nc;c++){ let h=CHAN+c*8; if(g[h]!=0&&g[h+1]==o){ g[h]=0; break; } }
  let pr=g[SFXT+id*4+2]; var ch=-1; for(var c=0;c<nc;c++){ if(g[CHAN+c*8]==0){ ch=c; break; } } if(ch<0){ for(var c=0;c<nc;c++){ if(g[CHAN+c*8+7]>=pr){ ch=c; break; } } } if(ch<0){ continue; }
  let h=CHAN+ch*8; g[h]=id; g[h+1]=o; g[h+2]=vol; g[h+3]=sep; g[h+7]=pr; g[h+4]=0; g[h+5]=0; g[h+6]=0; let l=find_lump(g[SFXT+id*4],g[SFXT+id*4+1]); if(l<0){ if(g[G_AUDIO]!=0){ g[G_ERRARG]=id; fatal(74); } continue; }
  let p=g[LDIR+l*4]; let n=g[LDIR+l*4+1]; if(n<8||ws(p)!=3){ continue; } let cn=wi(p+4); if(cn>n-8||cn<=48){ continue; } g[h+4]=p+24; g[h+5]=cn-32; g[h+6]=(ws(p+2)&0xffff)<<16u; } }
case P_SNDUPD:{ // once per picture; the mixed block follows in a parallel pass
  ret(); let m=g[PLR+g[G_CONSOLE]*PLSZ+PL_MO]; let nc=min(g[G_SNDCHANS],16); for(var c=0;c<nc;c++){ let h=CHAN+c*8; if(g[h]==0){ continue; } if(g[h+5]<=0){ g[h]=0; continue; } let o=g[h+1]; if(o==0||o==m||m==0){ continue; }
   var x=0; var y=0; if(o>=THK){ x=g[o+O_X]; y=g[o+O_Y]; } else if(o>=SEC&&o<SEC_END){ x=g[o+S_SOX]; y=g[o+S_SOY]; } else if(o>=BTN&&o<BTN_END){ x=select(g[o+BTNSZ+B_TIMER],0,o+BTNSZ>=BTN_END); }
   let r=sndpos(x,y,g[m+O_X],g[m+O_Y],g[m+O_ANG],g[G_SFXVOL]*8); if(r.x<=0){ g[h]=0; } else { g[h+2]=r.x; g[h+3]=r.y; } } }
case P_WMIX:{ if(g[G_PARDONE]==0){ run=false; } else { g[G_AUN]+=1; for(var c=0;c<16;c++){ let h=CHAN+c*8; if(g[h]!=0&&g[h+5]>0){ let k=(315*(g[h+6]>>16u))/11025; g[h+4]+=k; g[h+5]-=k; } } ret(); } }
case P_WSHOW:{ if(g[G_PARDONE]==0){ run=false; } else { g[G_FRAMES]+=1; pc=P_WAIT; } }
