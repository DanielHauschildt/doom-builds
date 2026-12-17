// Attacks of monsters (chapter 06 sections 6 to 8).
case P_MBUL:{ // a0 monster, a1 bullets: face, aim, fire
 push(a0); push(a1); call(P_A_face_target,P_MBUL1); }
case P_MBUL1:{ let o=g[STK+sp-2]; a0=o; a1=g[o+O_ANG]; a2=2048*FU; call(P_AIM,P_MBUL2); }
case P_MBUL2:{ push(rv); pc=P_MBUL3; }
case P_MBUL3:{ let f=STK+sp-3; let n=g[f+1]; g[f+1]=n-1; if(n==0){ sp-=3; ret(); } else { let o=g[f]; a0=o; a1=g[o+O_ANG]+spread(20u); a2=2048*FU; a3=g[f+2]; a4=(rnd()%5+1)*3; call(P_SHOT,P_MBUL3); } }
case P_A_zombieman_shot:{ if(g[a0+O_TARGET]==0){ ret(); } else { snd(a0,SFX_pistol); a1=1; pc=P_MBUL; } }
case P_A_shotgun_guy_shot:{ if(g[a0+O_TARGET]==0){ ret(); } else { snd(a0,SFX_shotgn); a1=3; pc=P_MBUL; } }
case P_A_chaingunner_shot:{ if(g[a0+O_TARGET]==0){ ret(); } else { snd(a0,SFX_shotgn); a1=1; pc=P_MBUL; } }
case P_A_chaingunner_keeps_firing:{ push(a0); push(40); call(P_A_face_target,P_REFIRE); }
case P_A_mastermind_keeps_firing:{ push(a0); push(10); call(P_A_face_target,P_REFIRE); }
case P_REFIRE:{ let lim=pop(); let o=g[STK+sp-1]; let t=g[o+O_TARGET];
 if(rnd()<lim){ sp-=1; ret(); } else if(t==0||g[max(t,0)+O_HEALTH]<=0){ rv=0; pc=P_REFIRE1; } else { a0=o; a1=t; call(P_SIGHT,P_REFIRE1); } }
case P_REFIRE1:{ let o=pop(); if(rv!=0){ ret(); } else { a0=o; a1=info(o,I_SEEST); pc=P_SETST; } }
// ---- strike or launch.  Frame: monster, code
case P_REACH:{ // a0 monster; rv 1 if its target is within melee reach
 let t=g[a0+O_TARGET]; if(t!=0&&adist(g[t+O_X]-g[a0+O_X],g[t+O_Y]-g[a0+O_Y])<44*FU+info(t,I_RADIUS)){ a1=t; pc=P_SIGHT; } else { rv=0; ret(); } }
case P_STRIKE:{ if(g[a0+O_TARGET]==0){ ret(); } else { push(a0); push(a1); if(a1==3){ pc=P_STRIKE1; } else { call(P_A_face_target,P_STRIKE1); } } }
case P_STRIKE1:{ if(g[STK+sp-1]>=5){ rv=0; pc=P_STRIKE2; } else { a0=g[STK+sp-2]; call(P_REACH,P_STRIKE2); } }
case P_STRIKE2:{ let k=pop(); let o=pop(); a0=o; a1=g[o+O_TARGET];
 if(rv!=0){ var d=0; a0=a1; a1=o; a2=o; pc=P_DAMAGE;
  switch(k){ case 0:{ snd(o,SFX_claw); d=((rnd()&7)+1)*3; } case 1:{ d=(rnd()%10+1)*4; } case 2:{ d=(rnd()%6+1)*10; } case 3:{ snd(o,SFX_claw); d=((rnd()&7)+1)*10; } default:{ d=(rnd()%10+1)*6; snd(o,SFX_skepch); } }
  a3=d; }
 else { switch(k){ case 0:{ a2=MT_imp_shot; } case 2:{ a2=MT_cacodemon_shot; } case 3:{ a2=MT_baron_shot; } case 5:{ a2=MT_rocket; } case 6:{ a2=MT_arachnotron_shot; } default:{ a2=0; } }
  if(a2==0){ ret(); } else { pc=P_MISSILE; } } }
case P_A_imp_attack:{ a1=0; pc=P_STRIKE; }
case P_A_demon_bite:{ a1=1; pc=P_STRIKE; }
case P_A_cacodemon_attack:{ a1=2; pc=P_STRIKE; }
case P_A_baron_attack:{ a1=3; pc=P_STRIKE; }
case P_A_revenant_punch:{ a1=4; pc=P_STRIKE; }
case P_A_cyberdemon_rocket:{ a1=5; pc=P_STRIKE; }
case P_A_arachnotron_shot:{ a1=6; pc=P_STRIKE; }
case P_A_revenant_swing:{ if(g[a0+O_TARGET]!=0){ snd(a0,SFX_skeswg); pc=P_A_face_target; } else { ret(); } }
// ---- revenant missile
case P_A_revenant_launch:{ if(g[a0+O_TARGET]==0){ ret(); } else { push(a0); call(P_A_face_target,P_RVL1); } }
case P_RVL1:{ let o=g[STK+sp-1]; g[o+O_Z]+=16*FU; a0=o; a1=g[o+O_TARGET]; a2=MT_revenant_missile; call(P_MISSILE,P_RVL2); }
case P_RVL2:{ let o=pop(); let m=rv; g[o+O_Z]-=16*FU; g[m+O_X]+=g[m+O_MX]; g[m+O_Y]+=g[m+O_MY]; g[m+O_TRACER]=g[o+O_TARGET]; ret(); }
case P_A_homing:{ if((g[G_GAMETIC]&3)!=0){ ret(); } else { push(a0); let o=a0; a0=g[o+O_X]; a1=g[o+O_Y]; a2=g[o+O_Z]; call(P_PUFF,P_HOM1); } }
case P_HOM1:{ let o=g[STK+sp-1]; a0=g[o+O_X]-g[o+O_MX]; a1=g[o+O_Y]-g[o+O_MY]; a2=g[o+O_Z]; a3=MT_smoke; call(P_SPAWN,P_HOM2); }
case P_HOM2:{ let o=pop(); let s=rv; g[s+O_MZ]=FU; g[s+O_TICS]=max(1,g[s+O_TICS]-(rnd()&3)); let t=g[o+O_TRACER]; ret();
 if(t!=0&&g[t+O_HEALTH]>0){ let ex=p2a(g[t+O_X]-g[o+O_X],g[t+O_Y]-g[o+O_Y]); var a=g[o+O_ANG];
  if(ex!=a){ if(u32(ex-a)>0x80000000u){ a-=0xc000000; if(u32(ex-a)<0x80000000u){ a=ex; } } else { a+=0xc000000; if(u32(ex-a)>0x80000000u){ a=ex; } } }
  g[o+O_ANG]=a; let sd=info(o,I_SPEED); g[o+O_MX]=fmul(sd,fcos(a)); g[o+O_MY]=fmul(sd,fsin(a));
  let d=max(1,adist(g[t+O_X]-g[o+O_X],g[t+O_Y]-g[o+O_Y])/sd); let sl=(g[t+O_Z]+40*FU-g[o+O_Z])/d; g[o+O_MZ]+=select(FU/8,-FU/8,sl<g[o+O_MZ]); } }
// ---- mancubus.  a1: turn of the monster, a2: first shot, a3: second shot (in units of 1/64 turn)
case P_A_mancubus_ready:{ snd(a0,SFX_manatk); pc=P_A_face_target; }
case P_A_mancubus_volley_1:{ a1=2; a2=0; a3=2; pc=P_MANC; }
case P_A_mancubus_volley_2:{ a1=-2; a2=0; a3=-4; pc=P_MANC; }
case P_A_mancubus_volley_3:{ a1=0; a2=-1; a3=1; pc=P_MANC; }
case P_MANC:{ push(a0); push(a1); push(a2); push(a3); call(P_A_face_target,P_MANC1); }
case P_MANC1:{ let f=STK+sp-4; let o=g[f]; g[o+O_ANG]+=g[f+1]<<26u; a0=o; a1=g[o+O_TARGET]; a2=MT_mancubus_shot; call(P_MISSILE,P_MANC2); }
case P_MANC2:{ let f=STK+sp-4; let o=g[f]; let d=g[f+2]; if(d!=0){ turn_shot(rv,d); } a0=o; a1=g[o+O_TARGET]; a2=MT_mancubus_shot; call(P_MISSILE,P_MANC3); }
case P_MANC3:{ let d=g[STK+sp-1]; sp-=4; turn_shot(rv,d); ret(); }
// ---- arch-vile
case P_A_arch_vile_chase:{ let md=g[a0+O_MOVEDIR]; if(md>=8){ pc=P_A_chase; } else { var ux=FU; if((md&1)!=0){ ux=47000; } var mx=0; var my=0;
  if(md==0||md==1||md==7){ mx=ux; } if(md>=3&&md<=5){ mx=-ux; } if(md>=1&&md<=3){ my=ux; } if(md>=5){ my=-ux; }
  let s=info(a0,I_SPEED); let x=g[a0+O_X]+s*mx; let y=g[a0+O_Y]+s*my;
  push(a0); push(x); push(y); push((x-g[G_BMX]-64*FU)>>23u); push((y-g[G_BMY]-64*FU)>>23u); push(-1); pc=P_VCH1; } }
case P_VCH1:{ let f=STK+sp-6; let x=g[f+1]; let y=g[f+2]; let yl=(y-g[G_BMY]-64*FU)>>23u; let yh=(y-g[G_BMY]+64*FU)>>23u; let xh=(x-g[G_BMX]+64*FU)>>23u;
 var bx=g[f+3]; var by=g[f+4]; var t=g[f+5]; var found=false; var n=0; let w=g[G_BMW]; let h=g[G_BMH];
 loop{ if(n>200){ break; } n+=1;
  if(t==-1){ if(bx>xh){ break; } t=0; if(bx>=0&&by>=0&&bx<w&&by<h){ t=g[BLINK+by*w+bx]; } }
  if(t==0){ t=-1; by+=1; if(by>yh){ by=yl; bx+=1; } continue; }
  if((g[t+O_FLAGS]&MF_corpse)!=0&&g[t+O_TICS]==-1&&info(t,I_RAISEST)!=0){ let r=info(t,I_RADIUS)+g[TIT+MT_arch_vile*TISZ+I_RADIUS];
   if(abs(g[t+O_X]-x)<=r&&abs(g[t+O_Y]-y)<=r){ found=true; break; } }
  t=g[t+O_BNEXT]; }
 g[f+3]=bx; g[f+4]=by; g[f+5]=t;
 if(found){ g[t+O_MX]=0; g[t+O_MY]=0; g[t+O_HEIGHT]=g[t+O_HEIGHT]<<2u; a0=t; a1=g[t+O_X]; a2=g[t+O_Y]; call(P_CHKPOS,P_VCH2); }
 else if(t==-1&&bx>xh){ a0=g[f]; sp-=6; pc=P_A_chase; } }
case P_VCH2:{ let f=STK+sp-6; let t=g[f+5]; let o=g[f]; g[t+O_HEIGHT]=g[t+O_HEIGHT]>>2u;
 if(rv==0){ g[f+5]=g[t+O_BNEXT]; pc=P_VCH1; } else { push(g[o+O_TARGET]); g[o+O_TARGET]=t; a0=o; call(P_A_face_target,P_VCH3); } }
case P_VCH3:{ let f=STK+sp-7; let o=g[f]; g[o+O_TARGET]=g[f+6]; a0=o; a1=ST_arch_vile_heal_1; call(P_SETST,P_VCH4); }
case P_VCH4:{ let t=g[STK+sp-2]; snd(t,SFX_slop); a0=t; a1=info(t,I_RAISEST); call(P_SETST,P_VCH5); }
case P_VCH5:{ let t=g[STK+sp-2]; sp-=7; g[t+O_HEIGHT]=g[t+O_HEIGHT]<<2u; g[t+O_FLAGS]=info(t,I_FLAGS); g[t+O_HEALTH]=info(t,I_HEALTH); g[t+O_TARGET]=0; ret(); }
case P_A_arch_vile_start:{ snd(a0,SFX_vilatk); ret(); }
case P_A_arch_vile_mark:{ if(g[a0+O_TARGET]==0){ ret(); } else { push(a0); call(P_A_face_target,P_VMK1); } }
case P_VMK1:{ let t=g[g[STK+sp-1]+O_TARGET]; a0=g[t+O_X]; a1=g[t+O_X]; a2=g[t+O_Z]; a3=MT_arch_vile_fire; call(P_SPAWN,P_VMK2); }
case P_VMK2:{ let o=pop(); let t=g[o+O_TARGET]; g[o+O_TRACER]=rv; g[rv+O_TARGET]=o; g[rv+O_TRACER]=t; a0=rv; pc=P_A_fire_follows; }
case P_A_fire_starts:{ snd(a0,SFX_flamst); pc=P_A_fire_follows; }
case P_A_fire_follows_with_crackle:{ snd(a0,SFX_flame); pc=P_A_fire_follows; }
case P_A_fire_follows:{ let t=g[a0+O_TRACER]; if(t==0){ ret(); } else { push(a0); a0=g[a0+O_TARGET]; a1=t; call(P_SIGHT,P_FIRE1); } }
case P_FIRE1:{ let o=pop(); if(rv!=0){ let t=g[o+O_TRACER]; let a=g[t+O_ANG]; unset_pos(o); g[o+O_X]=g[t+O_X]+fmul(24*FU,fcos(a)); g[o+O_Y]=g[t+O_Y]+fmul(24*FU,fsin(a)); g[o+O_Z]=g[t+O_Z]; set_pos(o); } ret(); }
case P_A_arch_vile_blast:{ if(g[a0+O_TARGET]==0){ ret(); } else { push(a0); call(P_A_face_target,P_VBL1); } }
case P_VBL1:{ a0=g[STK+sp-1]; a1=g[a0+O_TARGET]; call(P_SIGHT,P_VBL2); }
case P_VBL2:{ let o=g[STK+sp-1]; if(rv==0){ sp-=1; ret(); } else { snd(o,SFX_barexp); a0=g[o+O_TARGET]; a1=o; a2=o; a3=20; push(a0); call(P_DAMAGE,P_VBL3); } }
case P_VBL3:{ let t=pop(); let o=pop(); g[t+O_MZ]=(1000*FU)/info(t,I_MASS); let fi=g[o+O_TRACER]; let a=g[o+O_ANG];
 if(fi==0){ ret(); } else { g[fi+O_X]=g[t+O_X]-fmul(24*FU,fcos(a)); g[fi+O_Y]=g[t+O_Y]-fmul(24*FU,fsin(a)); a0=fi; a1=o; a2=70; pc=P_BLAST; } }
// ---- lost soul, pain elemental
case P_A_lost_soul_charge:{ if(g[a0+O_TARGET]==0){ ret(); } else { g[a0+O_FLAGS]|=MF_charging; snd(a0,info(a0,I_ATKSND)); push(a0); call(P_A_face_target,P_SKULL1); } }
case P_SKULL1:{ let o=pop(); let t=g[o+O_TARGET]; let a=g[o+O_ANG]; g[o+O_MX]=fmul(20*FU,fcos(a)); g[o+O_MY]=fmul(20*FU,fsin(a));
 let d=max(1,adist(g[t+O_X]-g[o+O_X],g[t+O_Y]-g[o+O_Y])/(20*FU)); g[o+O_MZ]=(g[t+O_Z]+(g[t+O_HEIGHT]>>1u)-g[o+O_Z])/d; ret(); }
case P_A_pain_elemental_attack:{ if(g[a0+O_TARGET]==0){ ret(); } else { push(a0); call(P_A_face_target,P_PAIN1); } }
case P_PAIN1:{ a0=pop(); a1=g[a0+O_ANG]; pc=P_SPITSOUL; }
case P_A_pain_elemental_death:{ g[a0+O_FLAGS]&=~MF_solid; push(a0); push(1); pc=P_PAINDIE; }
case P_PAINDIE:{ let f=STK+sp-2; let k=g[f+1]; g[f+1]=k+1; if(k==4){ sp-=2; ret(); } else { a0=g[f]; a1=g[a0+O_ANG]+(k<<30u); call(P_SPITSOUL,P_PAINDIE); } }
case P_SPITSOUL:{ // a0 pain elemental, a1 angle
 var n=0; var t=g[G_THFIRST]; loop{ if(t==0){ break; } if(g[t]==K_OBJ&&g[t+O_TYPE]==MT_lost_soul){ n+=1; } t=g[t+O_NEXT]; }
 if(n>20){ ret(); } else { push(a0); let an=a1; let d=4*FU+3*(info(a0,I_RADIUS)+g[TIT+MT_lost_soul*TISZ+I_RADIUS])/2; let o=a0;
  a0=g[o+O_X]+fmul(d,fcos(an)); a1=g[o+O_Y]+fmul(d,fsin(an)); a2=g[o+O_Z]+8*FU; a3=MT_lost_soul; call(P_SPAWN,P_SPIT1); } }
case P_SPIT1:{ push(rv); a0=rv; a1=g[a0+O_X]; a2=g[a0+O_Y]; call(P_TRYMOVE,P_SPIT2); }
case P_SPIT2:{ let m=pop(); let o=pop(); a0=m; if(rv==0){ a1=o; a2=o; a3=10000; pc=P_DAMAGE; } else { g[m+O_TARGET]=g[o+O_TARGET]; pc=P_A_lost_soul_charge; } }
// ---- last boss
case P_A_last_boss:{ let ty=g[a0+O_TYPE]; let ep=g[G_EPISODE]; let mp=g[G_MAP]; var act=0; // 1 tag 666 to lowest, 2 tag 667 up, 3 level ends, 4 doors
 if(g[G_MODE]==MODE_DOOM2){ if(mp==7){ if(ty==MT_mancubus){ act=1; } if(ty==MT_arachnotron){ act=2; } } }
 else if(g[G_VERSION]<VER_ULTIMATE){ if(mp==8&&(ty!=MT_baron||ep==1)){ act=select(3,1,ep==1); } }
 else { switch(ep){ case 1:{ if(mp==8&&ty==MT_baron){ act=1; } } case 2:{ if(mp==8&&ty==MT_cyberdemon){ act=3; } } case 3:{ if(mp==8&&ty==MT_spider_mastermind){ act=3; } }
   case 4:{ if(mp==6&&ty==MT_cyberdemon){ act=4; } if(mp==8&&ty==MT_spider_mastermind){ act=1; } } default:{ if(mp==8){ act=3; } } } }
 if(act!=0){ var live=false; for(var i=0;i<4;i++){ if(g[PLR+i*PLSZ+PL_IN]!=0&&g[PLR+i*PLSZ+PL_HEALTH]>0){ live=true; } } if(!live){ act=0; } }
 if(act!=0){ var t=g[G_THFIRST]; loop{ if(t==0){ break; } if(g[t]==K_OBJ&&t!=a0&&g[t+O_TYPE]==ty&&g[t+O_HEALTH]>0){ act=0; break; } t=g[t+O_NEXT]; } }
 if(act==0){ ret(); } else if(act==3){ exit_level(0); ret(); }
 else { a0=JUNK; g[JUNK+L_TAG]=select(666,667,act==2); a1=select(select(EV_FLOOR+1,EV_FLOOR+5,act==2),EV_DOOR+6,act==4); pc=P_EV; } }
case P_A_last_Keen:{ g[a0+O_FLAGS]&=~MF_solid; var t=g[G_THFIRST]; var other=false; loop{ if(t==0){ break; } if(g[t]==K_OBJ&&t!=a0&&g[t+O_TYPE]==g[a0+O_TYPE]&&g[t+O_HEALTH]>0){ other=true; break; } t=g[t+O_NEXT]; }
 if(other){ ret(); } else { a0=JUNK; g[JUNK+L_TAG]=666; a1=EV_DOOR+3; pc=P_EV; } }
// ---- Icon of Sin
case P_A_Icon_wakes:{ var n=0; var t=g[G_THFIRST]; loop{ if(t==0){ break; } if(g[t]==K_OBJ&&g[t+O_TYPE]==MT_cube_target&&n<32){ g[BRAINT+n]=t; n+=1; } t=g[t+O_NEXT]; } g[G_BRAINN]=n; g[G_BRAINI]=0; snd(0,SFX_bossit); ret(); }
case P_A_Icon_pain:{ snd(0,SFX_bospn); ret(); }
case P_A_Icon_ends_level:{ exit_level(0); ret(); }
case P_A_Icon_death_explosions:{ push(a0); push(g[a0+O_X]-196*FU); pc=P_ICD1; }
case P_ICD1:{ let f=STK+sp-2; let o=g[f]; let x=g[f+1]; g[f+1]=x+8*FU; if(x>=g[o+O_X]+320*FU){ sp-=2; snd(0,SFX_bosdth); ret(); } else { a0=x; a1=g[o+O_Y]-320*FU; call(P_ICBOOM,P_ICD1); } }
case P_A_Icon_explosion_again:{ let r=rnd(); let o=a0; a0=g[o+O_X]+(r-rnd())*2048; a1=g[o+O_Y]; pc=P_ICBOOM; }
case P_ICBOOM:{ a2=128+rnd()*2*FU; a3=MT_rocket; call(P_SPAWN,P_ICB1); }
case P_ICB1:{ g[rv+O_MZ]=rnd()*512; push(rv); a0=rv; a1=ST_Icon_explosion_1; call(P_SETST,P_ICB2); }
case P_ICB2:{ let m=pop(); g[m+O_TICS]=max(1,g[m+O_TICS]-(rnd()&7)); ret(); }
case P_A_spit_cube:{ g[G_BRAINEASY]^=1; let n=g[G_BRAINN]; if((g[G_SKILL]<=1&&g[G_BRAINEASY]==0)||n==0){ ret(); } else { let i=g[G_BRAINI]; g[G_BRAINI]=(i+1)%n; let t=g[BRAINT+i]; push(a0); push(t); a1=t; a2=MT_spawn_cube; call(P_MISSILE,P_SPC1); } }
case P_SPC1:{ let t=pop(); let o=pop(); let m=rv; g[m+O_TARGET]=t; let my=g[m+O_MY]; let tc=g[STT+g[m+O_STATE]*STSZ+2]; if(my!=0){ g[m+O_REACT]=((g[t+O_Y]-g[o+O_Y])/my)/tc; } snd(0,SFX_bospit); ret(); }
case P_A_cube_flies_with_sound:{ snd(a0,SFX_boscub); pc=P_A_cube_flies; }
case P_A_cube_flies:{ let r=g[a0+O_REACT]-1; g[a0+O_REACT]=r; if(r!=0){ ret(); } else { push(a0); let t=g[a0+O_TARGET]; a0=g[t+O_X]; a1=g[t+O_Y]; a2=g[t+O_Z]; a3=MT_spawn_fire; call(P_SPAWN,P_CUBE1); } }
case P_CUBE1:{ snd(rv,SFX_telept); let t=g[g[STK+sp-1]+O_TARGET]; let r=rnd(); a0=g[t+O_X]; a1=g[t+O_Y]; a2=g[t+O_Z];
 a3=MT_baron; if(r<246){a3=MT_hell_knight;} if(r<222){a3=MT_mancubus;} if(r<192){a3=MT_arachnotron;} if(r<172){a3=MT_revenant;} if(r<162){a3=MT_arch_vile;} if(r<160){a3=MT_cacodemon;} if(r<130){a3=MT_pain_elemental;} if(r<120){a3=MT_spectre;} if(r<90){a3=MT_demon;} if(r<50){a3=MT_imp;}
 call(P_SPAWN,P_CUBE2); }
case P_CUBE2:{ push(rv); a0=rv; a1=1; call(P_LOOKP,P_CUBE3); }
case P_CUBE3:{ if(rv!=0){ a0=g[STK+sp-1]; a1=info(a0,I_SEEST); call(P_SETST,P_CUBE4); } else { pc=P_CUBE4; } }
case P_CUBE4:{ a0=pop(); a1=g[a0+O_X]; a2=g[a0+O_Y]; call(P_TELEMOVE,P_CUBE5); }
case P_CUBE5:{ a0=pop(); pc=P_REMOVE; }
// ---- BFG rays.  Frame: shot, ray
case P_A_BFG_rays:{ push(a0); push(0); pc=P_RAY1; }
case P_RAY1:{ let f=STK+sp-2; let o=g[f]; let i=g[f+1]; if(i==40){ sp-=2; ret(); } else { g[f+1]=i+1; a0=g[o+O_TARGET]; a1=g[o+O_ANG]-0x20000000+i*0x1999999; a2=1024*FU; call(P_AIM,P_RAY2); } }
case P_RAY2:{ let t=g[G_AIMED]; if(t==0){ pc=P_RAY1; } else { a0=g[t+O_X]; a1=g[t+O_Y]; a2=g[t+O_Z]+(g[t+O_HEIGHT]>>2u); a3=MT_BFG_hit; call(P_SPAWN,P_RAY3); } }
case P_RAY3:{ var d=0; for(var i=0;i<15;i++){ d+=(rnd()&7)+1; } a0=g[G_AIMED]; a1=g[g[STK+sp-2]+O_TARGET]; a2=a1; a3=d; call(P_DAMAGE,P_RAY1); }
// ---- monsters and items that come back (chapter 04 section 8)
case P_NIGHTMARE:{ push(a0); a1=g[a0+O_SPX]<<16u; a2=g[a0+O_SPY]<<16u; call(P_CHKPOS,P_NIGHT1); }
case P_NIGHT1:{ let o=g[STK+sp-1]; if(rv==0){ sp-=1; ret(); } else { a0=g[o+O_X]; a1=g[o+O_Y]; a2=g[g[o+O_SECTOR]+S_FLOORH]; a3=MT_teleport_fog; call(P_SPAWN,P_NIGHT2); } }
case P_NIGHT2:{ snd(rv,SFX_telept); let o=g[STK+sp-1]; a0=g[o+O_SPX]<<16u; a1=g[o+O_SPY]<<16u; a2=g[g[point_sub(a0,a1)]+S_FLOORH]; a3=MT_teleport_fog; call(P_SPAWN,P_NIGHT3); }
case P_NIGHT3:{ snd(rv,SFX_telept); let o=g[STK+sp-1]; a0=g[o+O_SPX]<<16u; a1=g[o+O_SPY]<<16u; a3=g[o+O_TYPE]; a2=select(ONFLOOR,ONCEIL,(info(o,I_FLAGS)&MF_hangs_from_ceiling)!=0); call(P_SPAWN,P_NIGHT4); }
case P_NIGHT4:{ let o=pop(); let m=rv; for(var i=0;i<5;i++){ g[m+O_SPX+i]=g[o+O_SPX+i]; } g[m+O_ANG]=(g[o+O_SPX+2]/45)*0x20000000; if((g[o+O_SPX+4]&8)!=0){ g[m+O_FLAGS]|=MF_ambush; } g[m+O_REACT]=18; a0=o; pc=P_REMOVE; }
case P_ITEMBACK:{ let t=g[G_IQTAIL]; let q=IQUE+t*6; if(g[G_DEATHMATCH]!=2||t==g[G_IQHEAD]||g[G_LEVELTIME]-g[q+5]<1050){ ret(); }
 else { a0=g[q]<<16u; a1=g[q+1]<<16u; a2=g[g[point_sub(a0,a1)]+S_FLOORH]; a3=MT_item_fog; call(P_SPAWN,P_ITB1); } }
case P_ITB1:{ snd(rv,SFX_itmbk); let q=IQUE+g[G_IQTAIL]*6; a0=g[q]<<16u; a1=g[q+1]<<16u; var k=0; for(var i=0;i<137;i++){ if(g[TIT+i*TISZ+I_DOOMED]==g[q+3]){ k=i; break; } }
 a3=k; a2=select(ONFLOOR,ONCEIL,(g[TIT+k*TISZ+I_FLAGS]&MF_hangs_from_ceiling)!=0); call(P_SPAWN,P_ITB2); }
case P_ITB2:{ let t=g[G_IQTAIL]; let q=IQUE+t*6; for(var i=0;i<5;i++){ g[rv+O_SPX+i]=g[q+i]; } g[rv+O_ANG]=(g[q+2]/45)*0x20000000; g[G_IQTAIL]=(t+1)&127; ret(); }
