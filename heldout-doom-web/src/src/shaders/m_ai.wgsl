// Noticing, chasing, walking (chapter 06 sections 2 to 5 and 7).
case P_A_look_for_a_target:{ g[a0+O_THRESH]=0; let t=g[g[a0+O_SECTOR]+S_SNDT]; push(a0); pc=P_LOOK2;
 if(t!=0&&(g[t+O_FLAGS]&MF_shootable)!=0){ g[a0+O_TARGET]=t; if((g[a0+O_FLAGS]&MF_ambush)!=0){ a1=t; call(P_SIGHT,P_LOOK1); } else { pc=P_SEEYOU; } } }
case P_LOOK1:{ pc=select(P_LOOK2,P_SEEYOU,rv!=0); }
case P_LOOK2:{ a0=g[STK+sp-1]; a1=0; call(P_LOOKP,P_LOOK3); }
case P_LOOK3:{ if(rv!=0){ pc=P_SEEYOU; } else { sp-=1; ret(); } }
case P_SEEYOU:{ let o=pop(); var s=info(o,I_SEESND);
 if(s!=0){ if(s>=SFX_posit1&&s<=SFX_posit3){ s=SFX_posit1+rnd()%3; } else if(s==SFX_bgsit1||s==SFX_bgsit2){ s=SFX_bgsit1+rnd()%2; }
  let ty=g[o+O_TYPE]; snd(select(o,0,ty==MT_spider_mastermind||ty==MT_cyberdemon),s); }
 a0=o; a1=info(o,I_SEEST); pc=P_SETST; }
case P_LOOKP:{ // a0 monster, a1 all around; rv 1 if found
 push(a0); push(a1); push(0); push((g[a0+O_LASTLOOK]-1)&3); pc=P_LOOKP1; }
case P_LOOKP1:{ let f=STK+sp-4; let o=g[f]; var c=g[f+2]; var l=g[o+O_LASTLOOK]; var t=0;
 loop{
  if(g[PLR+l*PLSZ+PL_IN]!=0){
   if(c==2||l==g[f+3]){ break; } c+=1;
   if(g[PLR+l*PLSZ+PL_HEALTH]>0){ t=g[PLR+l*PLSZ+PL_MO]; break; } }
  l=(l+1)&3; }
 g[f+2]=c; g[o+O_LASTLOOK]=l;
 if(t==0){ sp-=4; rv=0; ret(); } else { a0=o; a1=t; call(P_SIGHT,P_LOOKP2); } }
case P_LOOKP2:{ let f=STK+sp-4; let o=g[f]; let l=g[o+O_LASTLOOK]; let t=g[PLR+l*PLSZ+PL_MO]; var ok=rv!=0;
 if(ok&&g[f+1]==0){ let dx=g[t+O_X]-g[o+O_X]; let dy=g[t+O_Y]-g[o+O_Y]; let an=u32(p2a(dx,dy)-g[o+O_ANG]);
  if(an>0x40000000u&&an<0xc0000000u&&adist(dx,dy)>64*FU){ ok=false; } }
 if(ok){ g[o+O_TARGET]=t; sp-=4; rv=1; ret(); } else { g[o+O_LASTLOOK]=(l+1)&3; pc=P_LOOKP1; } }
case P_A_face_target:{ let t=g[a0+O_TARGET];
 if(t!=0){ g[a0+O_FLAGS]&=~MF_ambush; var a=p2a(g[t+O_X]-g[a0+O_X],g[t+O_Y]-g[a0+O_Y]); if((g[t+O_FLAGS]&MF_shadowed)!=0){ a+=spread(21u); } g[a0+O_ANG]=a; }
 ret(); }
case P_A_chase_with_hoof_step:{ snd(a0,SFX_hoof); pc=P_A_chase; }
case P_A_chase_with_metal_step:{ snd(a0,SFX_metal); pc=P_A_chase; }
case P_A_chase_with_arachnotron_step:{ snd(a0,SFX_bspwlk); pc=P_A_chase; }
case P_A_chase:{ let o=a0; let t=g[o+O_TARGET]; let f=g[o+O_FLAGS];
 if(g[o+O_REACT]!=0){ g[o+O_REACT]-=1; }
 let th=g[o+O_THRESH]; if(th!=0){ if(t==0){ g[o+O_THRESH]=0; } else { g[o+O_THRESH]=select(th-1,0,g[t+O_HEALTH]<=0); } }
 let md=g[o+O_MOVEDIR]; if(md<8){ let a=i32(u32(g[o+O_ANG])&0xe0000000u); let d=a-(md<<29u); g[o+O_ANG]=select(select(a,a+0x20000000,d<0),a-0x20000000,d>0); }
 push(o);
 if(t==0||(g[max(t,0)+O_FLAGS]&MF_shootable)==0){ a1=1; call(P_LOOKP,P_CHLOST); }
 else if((f&MF_just_attacked)!=0){ g[o+O_FLAGS]=f&~MF_just_attacked; sp-=1; if(g[G_SKILL]!=4&&g[G_OPTFAST]==0){ pc=P_NEWDIR; } else { ret(); } }
 else { pc=P_CHMISS;
  if(info(o,I_MELEEST)!=0&&adist(g[t+O_X]-g[o+O_X],g[t+O_Y]-g[o+O_Y])<44*FU+info(t,I_RADIUS)){ a1=t; call(P_SIGHT,P_CHMELEE); } } }
case P_CHLOST:{ let o=pop(); if(rv!=0){ ret(); } else { a0=o; a1=info(o,I_SPAWNST); pc=P_SETST; } }
case P_CHMELEE:{ pc=P_CHMISS; if(rv!=0){ let o=pop(); let s=info(o,I_ATKSND); if(s!=0){ snd(o,s); } a0=o; a1=info(o,I_MELEEST); pc=P_SETST; } }
case P_CHMISS:{ let o=g[STK+sp-1]; pc=P_CHWALK;
 if(info(o,I_MISSST)!=0&&(g[G_SKILL]>=4||g[G_OPTFAST]!=0||g[o+O_MOVECOUNT]==0)){ a0=o; a1=g[o+O_TARGET]; call(P_SIGHT,P_CHMISS1); } }
case P_CHMISS1:{ let o=g[STK+sp-1]; let t=g[o+O_TARGET]; let ty=g[o+O_TYPE]; pc=P_CHWALK; var go=false;
 if(rv!=0){
  if((g[o+O_FLAGS]&MF_just_hurt)!=0){ g[o+O_FLAGS]&=~MF_just_hurt; go=true; }
  else if(g[o+O_REACT]==0){
   var d=adist(g[o+O_X]-g[t+O_X],g[o+O_Y]-g[t+O_Y])-64*FU; if(info(o,I_MELEEST)==0){ d-=128*FU; } d=d>>16u; var can=true;
   if(ty==MT_arch_vile&&d>896){ can=false; }
   if(ty==MT_revenant){ if(d<196){ can=false; } d=d>>1u; }
   if(ty==MT_cyberdemon||ty==MT_spider_mastermind||ty==MT_lost_soul){ d=d>>1u; }
   d=min(d,200); if(ty==MT_cyberdemon){ d=min(d,160); }
   if(can){ go=rnd()>=d; } } }
 if(go){ a0=o; a1=info(o,I_MISSST); call(P_SETST,P_CHSHOT); } }
case P_CHSHOT:{ let o=pop(); g[o+O_FLAGS]|=MF_just_attacked; ret(); }
case P_CHWALK:{ let o=g[STK+sp-1]; pc=P_CHSTEP; if(g[G_NETGAME]!=0&&g[o+O_THRESH]==0){ a0=o; a1=g[o+O_TARGET]; call(P_SIGHT,P_CHNET); } }
case P_CHNET:{ pc=P_CHSTEP; if(rv==0){ a0=g[STK+sp-1]; a1=1; call(P_LOOKP,P_CHNET1); } }
case P_CHNET1:{ pc=P_CHSTEP; if(rv!=0){ sp-=1; ret(); } }
case P_CHSTEP:{ let o=g[STK+sp-1]; let c=g[o+O_MOVECOUNT]-1; g[o+O_MOVECOUNT]=c; a0=o; if(c<0){ call(P_NEWDIR,P_CHNOISE); } else { call(P_MOVE,P_CHSTEP1); } }
case P_CHSTEP1:{ pc=P_CHNOISE; if(rv==0){ a0=g[STK+sp-1]; call(P_NEWDIR,P_CHNOISE); } }
case P_CHNOISE:{ let o=pop(); let s=info(o,I_ACTSND); if(s!=0){ if(rnd()<3){ snd(o,s); } } ret(); }
// ---- one step; a0 monster, rv 1 if it worked
case P_MOVE:{ let d=g[a0+O_MOVEDIR]; if(d>=8){ rv=0; ret(); } else { push(a0); let s=info(a0,I_SPEED);
  var ux=FU; if((d&1)!=0){ ux=47000; } var mx=0; var my=0;
  if(d==0||d==1||d==7){ mx=ux; } if(d>=3&&d<=5){ mx=-ux; } if(d>=1&&d<=3){ my=ux; } if(d>=5){ my=-ux; }
  a1=g[a0+O_X]+s*mx; a2=g[a0+O_Y]+s*my; call(P_TRYMOVE,P_MOVE1); } }
case P_MOVE1:{ let o=g[STK+sp-1]; let f=g[o+O_FLAGS];
 if(rv!=0){ g[o+O_FLAGS]=f&~MF_adjusting_height; if((f&MF_floats)==0){ g[o+O_Z]=g[o+O_FLOORZ]; } sp-=1; ret(); }
 else if((f&MF_floats)!=0&&g[G_FLOATOK]!=0){ g[o+O_Z]+=select(-4*FU,4*FU,g[o+O_Z]<g[G_TMFLOOR]); g[o+O_FLAGS]=f|MF_adjusting_height; sp-=1; rv=1; ret(); }
 else if(g[G_NUMSPEC]==0){ sp-=1; ret(); }
 else { g[o+O_MOVEDIR]=8; push(0); rv=0; pc=P_MOVE2; } }
case P_MOVE2:{ let f=STK+sp-2; if(rv!=0){ g[f+1]=1; } let n=g[G_NUMSPEC]; g[G_NUMSPEC]=n-1;
 if(n<=0){ g[G_NUMSPEC]=-1; rv=g[f+1]; sp-=2; ret(); } else { a0=g[f]; a1=g[SPECH+min(n-1,255)]; a2=0; call(P_USELINE,P_MOVE2); } }
// ---- a new direction; a0 monster.  Frame: monster, old, back, first, second, step
case P_NEWDIR:{ let t=g[a0+O_TARGET]; let old=g[a0+O_MOVEDIR]; let dx=g[t+O_X]-g[a0+O_X]; let dy=g[t+O_Y]-g[a0+O_Y];
 push(a0); push(old); push(select(old^4,8,old==8));
 push(select(select(8,4,dx< -10*FU),0,dx>10*FU)); push(select(select(8,2,dy>10*FU),6,dy< -10*FU)); push(0); pc=P_NEWDIR1; }
case P_NEWDIR1:{ let f=STK+sp-6; let o=g[f]; let back=g[f+2]; var k=g[f+5]; var c=8;
 loop{
  if(k==0){ let a=g[f+3]; let b=g[f+4]; if(a!=8&&b!=8){ c=select(select(3,1,a==0),select(5,7,a==0),b==6); if(c==back){ c=8; } } }
  else if(k==1){ let t=g[o+O_TARGET]; var a=g[f+3]; var b=g[f+4];
   if(rnd()>200||abs(g[t+O_Y]-g[o+O_Y])>abs(g[t+O_X]-g[o+O_X])){ let w=a; a=b; b=w; } if(a==back){a=8;} if(b==back){b=8;} g[f+3]=a; g[f+4]=b; c=a; }
  else if(k==2){ c=g[f+4]; } else if(k==3){ c=g[f+1]; }
  else if(k<12){ if(k==4){ g[f+3]=rnd()&1; } c=select(11-k,k-4,g[f+3]!=0); if(c==back){ c=8; } }
  else { c=back; break; }
  k+=1; if(c!=8){ break; } }
 if(k==12&&c==back){ k=13; } else if(k==12&&c==8){ k=13; c=back; }
 g[f+5]=k; g[o+O_MOVEDIR]=c;
 if(c==8){ sp-=6; ret(); } else { a0=o; call(P_MOVE,P_NEWDIR2); } }
case P_NEWDIR2:{ let f=STK+sp-6; let o=g[f]; if(rv!=0){ g[o+O_MOVECOUNT]=rnd()&15; sp-=6; ret(); } else if(g[f+5]>=13){ g[o+O_MOVEDIR]=8; sp-=6; ret(); } else { pc=P_NEWDIR1; } }
// ---- small ones
case P_A_pain_sound:{ let s=info(a0,I_PAINSND); if(s!=0){ snd(a0,s); } ret(); }
case P_A_become_passable:{ g[a0+O_FLAGS]&=~MF_solid; ret(); }
case P_A_gib_sound:{ snd(a0,SFX_slop); ret(); }
case P_A_death_cry:{ var s=info(a0,I_DEATHSND); if(s!=0){ if(s>=SFX_podth1&&s<=SFX_podth3){ s=SFX_podth1+rnd()%3; } else if(s==SFX_bgdth1||s==SFX_bgdth2){ s=SFX_bgdth1+rnd()%2; }
  let ty=g[a0+O_TYPE]; snd(select(a0,0,ty==MT_spider_mastermind||ty==MT_cyberdemon),s); } ret(); }
case P_A_player_death_cry:{ snd(a0,select(SFX_pldeth,SFX_pdiehi,g[G_MODE]==MODE_DOOM2&&g[a0+O_HEALTH]< -50)); ret(); }
