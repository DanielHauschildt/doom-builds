// Turns of objects and movers (chapter 04 sections 1 to 4).
case P_THINK:{ // quick way for everything that only counts down
 var o=g[G_CURTH]; var n=0; var slow=false;
 loop{
  if(o==0||n>=64){ break; } n+=1;
  let k=g[o];
  if(k==K_OBJ){
   let t=g[o+O_TICS];
   if((g[o+O_MX]|g[o+O_MY]|g[o+O_MZ])==0&&g[o+O_Z]==g[o+O_FLOORZ]&&(t>1||t==-1)){
    let f=g[o+O_FLAGS];
    if((f&MF_charging)==0&&(t>1||g[G_RESPAWN]==0||(f&MF_counts_as_kill)==0)){
     if(t>1){ g[o+O_TICS]=t-1; } o=g[o+O_NEXT]; continue; } }
   slow=true; break; }
  if(k==0){ // removed: leaves the order now, its values stay for those who still refer to it
   let p=g[o+O_PREV]; let nx=g[o+O_NEXT]; if(p!=0){ g[p+O_NEXT]=nx; } else { g[G_THFIRST]=nx; }
   if(nx!=0){ g[nx+O_PREV]=p; } else { g[G_THLAST]=p; }
   g[o+O_NUM]=0; let fl=g[G_THFREEL]; if(fl!=0&&g[G_THFREE]!=0){ g[fl+O_NUM]=o; } else { g[G_THFREE]=o; } g[G_THFREEL]=o;
   o=nx; continue; }
  if(k>=K_BROKEN){ if(k!=K_GLOW){ let c=g[o+M_1]; if(c!=1){ g[o+M_1]=c-1; o=g[o+O_NEXT]; continue; } } slow=true; break; }
  if((k==K_LIFT&&g[o+M_6]==3)||(k==K_CEIL&&g[o+M_6]==0)){ o=g[o+O_NEXT]; continue; }
  slow=true; break;
 }
 cost+=n>>2u;
 g[G_CURTH]=o;
 if(o==0){ pc=P_THINKEND; } else if(slow){ push(P_THINKN); if(g[o]==K_OBJ){ pc=P_MOBJ; } else if(g[o]>=K_BROKEN){ pc=P_LIGHT; } else { pc=P_MOVER; } }
}
case P_THINKN:{ g[G_CURTH]=g[g[G_CURTH]+O_NEXT]; pc=P_THINK; }
case P_LIGHT:{ // count of a light is 1 here (chapter 08 section 4)
 let o=g[G_CURTH]; let k=g[o]; let s=g[o+M_0]; let lv=g[s+S_LIGHT];
 if(k==K_BROKEN){ if(lv==g[o+M_2]){ g[s+S_LIGHT]=g[o+M_3]; g[o+M_1]=(rnd()&g[o+M_5])+1; } else { g[s+S_LIGHT]=g[o+M_2]; g[o+M_1]=(rnd()&g[o+M_4])+1; } }
 else if(k==K_STROBE){ if(lv==g[o+M_2]){ g[s+S_LIGHT]=g[o+M_3]; g[o+M_1]=g[o+M_5]; } else { g[s+S_LIGHT]=g[o+M_2]; g[o+M_1]=g[o+M_4]; } }
 else if(k==K_FIRE){ let a=(rnd()&3)*16; if(lv-a<g[o+M_3]){ g[s+S_LIGHT]=g[o+M_3]; } else { g[s+S_LIGHT]=g[o+M_2]-a; } g[o+M_1]=4; }
 else { let d=g[o+M_3]; let v=lv+8*d; if((d<0&&v<=g[o+M_1])||(d>0&&v>=g[o+M_2])){ g[o+M_3]=-d; } else { g[s+S_LIGHT]=v; } }
 ret(); }
case P_MOBJ:{ let o=g[G_CURTH]; pc=P_MOBJ1; if((g[o+O_MX]|g[o+O_MY])!=0||(g[o+O_FLAGS]&MF_charging)!=0){ call(P_XY,P_MOBJ1); } }
case P_MOBJ1:{ let o=g[G_CURTH]; if(g[o]!=K_OBJ){ ret(); } else { pc=P_MOBJ2; if(g[o+O_Z]!=g[o+O_FLOORZ]||g[o+O_MZ]!=0){ call(P_ZM,P_MOBJ2); } } }
case P_MOBJ2:{ let o=g[G_CURTH]; let t=g[o+O_TICS];
 if(g[o]!=K_OBJ){ ret(); }
 else if(t!=-1){ g[o+O_TICS]=t-1; if(t==1){ a0=o; a1=g[STT+g[o+O_STATE]*STSZ+4]; pc=P_SETST; } else { ret(); } }
 else if(g[G_RESPAWN]==0||(g[o+O_FLAGS]&MF_counts_as_kill)==0){ ret(); }
 else { let c=g[o+O_MOVECOUNT]+1; g[o+O_MOVECOUNT]=c;
  if(c<420||(g[G_LEVELTIME]&31)!=0){ ret(); } else if(rnd()>4){ ret(); } else { a0=o; pc=P_NIGHTMARE; } } }
// ---- sideways
case P_XY:{ let o=g[G_CURTH]; let mx=clamp(g[o+O_MX],-30*FU,30*FU); let my=clamp(g[o+O_MY],-30*FU,30*FU);
 if((mx|my)==0){ g[o+O_FLAGS]&=~MF_charging; g[o+O_MX]=0; g[o+O_MY]=0; g[o+O_MZ]=0; a0=o; a1=info(o,I_SPAWNST); pc=P_SETST; }
 else { g[o+O_MX]=mx; g[o+O_MY]=my; g[G_XM_X]=mx; g[G_XM_Y]=my; pc=P_XY1; } }
case P_XY1:{ let o=g[G_CURTH]; let x=g[G_XM_X]; let y=g[G_XM_Y]; a0=o;
 if(x>15*FU||y>15*FU){ a1=g[o+O_X]+x/2; a2=g[o+O_Y]+y/2; g[G_XM_X]=x>>1u; g[G_XM_Y]=y>>1u; }
 else { a1=g[o+O_X]+x; a2=g[o+O_Y]+y; g[G_XM_X]=0; g[G_XM_Y]=0; }
 call(P_TRYMOVE,P_XY2); }
case P_XY2:{ let o=g[G_CURTH]; pc=P_XY3;
 if(rv==0){
  if(g[o+O_PLAYER]>=0){ a0=o; call(P_SLIDE,P_XY3); }
  else if((g[o+O_FLAGS]&MF_missile)!=0){ a0=o; let l=g[G_CEILLINE];
   if(l!=0&&g[l+L_BACK]!=0&&g[g[l+L_BACK]+S_CPIC]==g[G_SKYFLAT]){ pc=P_REMOVE; } else { call(P_EXPLODE,P_XY3); } }
  else { g[o+O_MX]=0; g[o+O_MY]=0; } } }
case P_XY3:{ let o=g[G_CURTH]; let pl=g[o+O_PLAYER]; let p=PLR+pl*PLSZ; let f=g[o+O_FLAGS]; let mx=g[o+O_MX]; let my=g[o+O_MY];
 if((g[G_XM_X]|g[G_XM_Y])!=0){ pc=P_XY1; }
 else if(pl>=0&&(g[p+PL_CHEATS]&4)!=0){ g[o+O_MX]=0; g[o+O_MY]=0; ret(); }
 else if((f&(MF_missile|MF_charging))!=0||g[o+O_Z]>g[o+O_FLOORZ]){ ret(); }
 else if((f&MF_corpse)!=0&&(mx>16384||mx< -16384||my>16384||my< -16384)&&g[o+O_FLOORZ]!=g[g[o+O_SECTOR]+S_FLOORH]){ ret(); }
 else if(mx>-4096&&mx<4096&&my>-4096&&my<4096&&(pl<0||(g[p+PL_FWD]==0&&g[p+PL_SIDE]==0))){
  g[o+O_MX]=0; g[o+O_MY]=0; ret();
  if(pl>=0){ let b=g[p+PL_MO]; let q=g[b+O_STATE]; if(q>=ST_player_chase_1&&q<=ST_player_chase_4){ a0=b; a1=ST_player; sp+=1; pc=P_SETST; } } }
 else { g[o+O_MX]=fmul(mx,0xe800); g[o+O_MY]=fmul(my,0xe800); ret(); } }
// ---- vertical
case P_ZM:{ let o=g[G_CURTH]; let pl=g[o+O_PLAYER]; let p=PLR+pl*PLSZ; var z=g[o+O_Z]; let fz=g[o+O_FLOORZ]; var mz=g[o+O_MZ]; let f=g[o+O_FLAGS];
 let h=g[o+O_HEIGHT]; var boom=false; let ult=g[G_VERSION]>=VER_ULTIMATE; ret();
 if(pl>=0&&z<fz){ let v=g[p+PL_VHEIGHT]-(fz-z); g[p+PL_VHEIGHT]=v; g[p+PL_DVH]=(41*FU-v)>>3u; }
 z+=mz; let t=g[o+O_TARGET];
 if((f&MF_floats)!=0&&t!=0&&(f&(MF_charging|MF_adjusting_height))==0){
  let d=adist(g[o+O_X]-g[t+O_X],g[o+O_Y]-g[t+O_Y]); let dz=g[t+O_Z]+(h>>1u)-z;
  if(dz<0&&d< -(dz*3)){ z-=4*FU; } else if(dz>0&&d<dz*3){ z+=4*FU; } }
 if(z<=fz){
  if(ult&&(f&MF_charging)!=0){ mz=-mz; }
  if(mz<0){ if(pl>=0&&mz< -8*FU){ g[p+PL_DVH]=mz>>3u; snd(o,SFX_oof); } mz=0; }
  z=fz;
  if(!ult&&(f&MF_charging)!=0){ mz=-mz; }
  if((f&MF_missile)!=0&&(f&MF_no_clipping)==0){ boom=true; }
 } else if((f&MF_no_gravity)==0){ mz=select(mz-FU,-2*FU,mz==0); }
 if(!boom&&z+h>g[o+O_CEILZ]){ if(mz>0){mz=0;} z=g[o+O_CEILZ]-h; if((f&MF_charging)!=0){ mz=-mz; }
  if((f&MF_missile)!=0&&(f&MF_no_clipping)==0){ boom=true; } }
 g[o+O_Z]=z; g[o+O_MZ]=mz;
 if(boom){ sp+=1; a0=o; pc=P_EXPLODE; } }
