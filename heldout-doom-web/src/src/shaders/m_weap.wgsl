// Weapons (chapter 07 sections 1 to 3).  Weapon actions get the player in a0 and the number of the picture in a1.
case P_SETPSP:{ // a0 player, a1 picture, a2 state
 let q=a0+PL_PSP+a1*4; g[q]=a2;
 if(a2==0){ ret(); } else { let s=STT+a2*STSZ; g[q+1]=g[s+2]; if(g[s+5]!=0){ g[q+2]=g[s+5]<<16u; g[q+3]=g[s+6]<<16u; }
  push(a0); push(a1); pc=P_SETPSP1; let ac=g[s+3]; if(ac!=0){ call(ac,P_SETPSP1); } } }
case P_SETPSP1:{ a1=pop(); a0=pop(); let q=a0+PL_PSP+a1*4; let s=g[q]; if(s==0||g[q+1]!=0){ ret(); } else { a2=g[STT+s*STSZ+4]; pc=P_SETPSP; } }
case P_PSPTIC:{ // a0 player
 push(a0); pc=P_PSPT1; let q=a0+PL_PSP; let t=g[q+1]; if(g[q]!=0&&t!=-1){ g[q+1]=t-1; if(t==1){ a1=0; a2=g[STT+g[q]*STSZ+4]; call(P_SETPSP,P_PSPT1); } } }
case P_PSPT1:{ a0=g[STK+sp-1]; pc=P_PSPT2; let q=a0+PL_PSP+4; let t=g[q+1]; if(g[q]!=0&&t!=-1){ g[q+1]=t-1; if(t==1){ a1=1; a2=g[STT+g[q]*STSZ+4]; call(P_SETPSP,P_PSPT2); } } }
case P_PSPT2:{ let q=pop()+PL_PSP; g[q+6]=g[q+2]; g[q+7]=g[q+3]; ret(); }
case P_BRINGUP:{ if(g[a0+PL_PENDING]==10){ g[a0+PL_PENDING]=g[a0+PL_READY]; } let w=g[a0+PL_PENDING]; if(w==7){ snd(g[a0+PL_MO],SFX_sawup); }
 g[a0+PL_PENDING]=10; g[a0+PL_PSP+3]=128*FU; a1=0; a2=g[WPT+w*8+1]; pc=P_SETPSP; }
case P_A_raise_weapon:{ let y=g[a0+PL_PSP+3]-6*FU; if(y>32*FU){ g[a0+PL_PSP+3]=y; ret(); } else { g[a0+PL_PSP+3]=32*FU; a1=0; a2=g[WPT+g[a0+PL_READY]*8+3]; pc=P_SETPSP; } }
case P_A_lower_weapon:{ let y=g[a0+PL_PSP+3]+6*FU; g[a0+PL_PSP+3]=y;
 if(y<128*FU){ ret(); } else if(g[a0+PL_LIFE]==1){ g[a0+PL_PSP+3]=128*FU; ret(); } else if(g[a0+PL_HEALTH]==0){ a1=0; a2=0; pc=P_SETPSP; }
 else { g[a0+PL_READY]=g[a0+PL_PENDING]; pc=P_BRINGUP; } }
case P_A_weapon_ready:{ let m=g[a0+PL_MO]; let s=g[m+O_STATE]; push(a0); pc=P_WREADY1; if(s==ST_player_attack_1||s==ST_player_attack_2){ a0=m; a1=ST_player; call(P_SETST,P_WREADY1); } }
case P_WREADY1:{ let p=pop(); a0=p; let w=g[p+PL_READY]; if(w==7&&g[p+PL_PSP]==ST_chainsaw_ready){ snd(g[p+PL_MO],SFX_sawidl); }
 if(g[p+PL_PENDING]!=10||g[p+PL_HEALTH]==0){ a1=0; a2=g[WPT+w*8+2]; pc=P_SETPSP; }
 else if((g[p+PL_BUTTONS]&1)!=0&&(g[p+PL_ATKDOWN]==0||(w!=4&&w!=6))){ g[p+PL_ATKDOWN]=1; pc=P_FIREW; }
 else { if((g[p+PL_BUTTONS]&1)==0){ g[p+PL_ATKDOWN]=0; } let a=(128*g[G_LEVELTIME])&8191; let b=g[p+PL_BOB];
  g[p+PL_PSP+2]=FU+fmul(b,g[SINT+2048+a]); g[p+PL_PSP+3]=32*FU+fmul(b,g[SINT+(a&4095)]); ret(); } }
case P_FIREW:{ push(a0); call(P_CHKAMMO,P_FIREW1); }
case P_FIREW1:{ if(rv==0){ sp-=1; ret(); } else { a0=g[g[STK+sp-1]+PL_MO]; a1=ST_player_attack_1; call(P_SETST,P_FIREW2); } }
case P_FIREW2:{ a0=g[STK+sp-1]; a1=0; a2=g[WPT+g[a0+PL_READY]*8+4]; call(P_SETPSP,P_FIREW3); }
case P_FIREW3:{ a0=g[pop()+PL_MO]; pc=P_NOISE; }
case P_A_check_reload:{ pc=P_CHKAMMO; }
case P_CHKAMMO:{ // a0 player; rv 1 if there is enough
 let p=a0; let w=g[p+PL_READY]; let am=g[WPT+w*8]; let a=p+PL_AMMO; var need=1; if(w==6){ need=40; } if(w==8){ need=2; }
 if(am>=4||g[a+(am&3)]>=need){ rv=1; ret(); }
 else { let o=p+PL_OWNED; var n=0; let sw=g[G_MODE]==MODE_SHAREWARE;
  if(g[o+5]!=0&&g[a+2]>0&&!sw){ n=5; } else if(g[o+8]!=0&&g[a+1]>2&&g[G_MODE]==MODE_DOOM2){ n=8; } else if(g[o+3]!=0&&g[a]>0){ n=3; } else if(g[o+2]!=0&&g[a+1]>0){ n=2; }
  else if(g[a]>0){ n=1; } else if(g[o+7]!=0){ n=7; } else if(g[o+4]!=0&&g[a+3]>0){ n=4; } else if(g[o+6]!=0&&g[a+2]>40&&!sw){ n=6; }
  g[p+PL_PENDING]=n; a1=0; a2=g[WPT+w*8+2]; call(P_SETPSP,P_CHKAMMO1); } }
case P_CHKAMMO1:{ rv=0; ret(); }
case P_A_refire:{ if((g[a0+PL_BUTTONS]&1)!=0&&g[a0+PL_PENDING]==10&&g[a0+PL_HEALTH]!=0){ g[a0+PL_REFIRE]+=1; pc=P_FIREW; } else { g[a0+PL_REFIRE]=0; pc=P_CHKAMMO; } }
case P_A_gun_flash:{ push(a0); a0=g[a0+PL_MO]; a1=ST_player_attack_2; call(P_SETST,P_GFLASH1); }
case P_GFLASH1:{ a0=pop(); a1=1; a2=g[WPT+g[a0+PL_READY]*8+5]; pc=P_SETPSP; }
case P_A_light_off:{ g[a0+PL_EXTRALIGHT]=0; ret(); }
case P_A_light_1:{ g[a0+PL_EXTRALIGHT]=1; ret(); }
case P_A_light_2:{ g[a0+PL_EXTRALIGHT]=2; ret(); }
case P_A_BFG_charge_sound:{ snd(g[a0+PL_MO],SFX_bfg); ret(); }
case P_A_open_super_shotgun:{ snd(g[a0+PL_MO],SFX_dbopn); ret(); }
case P_A_load_super_shotgun:{ snd(g[a0+PL_MO],SFX_dbload); ret(); }
case P_A_close_super_shotgun:{ snd(g[a0+PL_MO],SFX_dbcls); pc=P_A_refire; }
// fist and chainsaw.  Frame: player, saw, damage, angle
case P_A_punch:{ a1=0; pc=P_HIT; }
case P_A_saw:{ a1=1; pc=P_HIT; }
case P_HIT:{ var d=2*(rnd()%10+1); if(a1==0&&g[a0+PL_POWER+1]!=0){ d*=10; } let m=g[a0+PL_MO]; let an=g[m+O_ANG]+spread(18u); push(a0); push(a1); push(d); push(an);
 a2=64*FU+a1; a0=m; a1=an; call(P_AIM,P_HIT1); }
case P_HIT1:{ let f=STK+sp-4; a3=rv; a0=g[g[f]+PL_MO]; a1=g[f+3]; a2=64*FU+g[f+1]; a4=g[f+2]; call(P_SHOT,P_HIT2); }
case P_HIT2:{ sp-=2; let saw=pop(); let m=g[pop()+PL_MO]; let t=g[G_AIMED]; ret();
 if(t==0){ if(saw!=0){ snd(m,SFX_sawful); } }
 else { let a=p2a(g[t+O_X]-g[m+O_X],g[t+O_Y]-g[m+O_Y]);
  if(saw==0){ snd(m,SFX_punch); g[m+O_ANG]=a; }
  else { snd(m,SFX_sawhit); let dl=u32(a-g[m+O_ANG]); var n=0;
   if(dl>0x80000000u){ if(dl<0xFCCCCCCDu){ n=a+0x030C30C3; } else { n=g[m+O_ANG]-0x03333333; } } else if(dl>0x03333333u){ n=a-0x030C30C3; } else { n=g[m+O_ANG]+0x03333333; }
   g[m+O_ANG]=n; g[m+O_FLAGS]|=MF_just_attacked; } } }
// aiming for shots and missiles: a0 body; rv slope, G_AIMANG the angle, G_AIMED the object
case P_PAIM:{ push(a0); push(g[a0+O_ANG]); a1=g[a0+O_ANG]; a2=1024*FU; call(P_AIM,P_PAIM1); }
case P_PAIM1:{ let f=STK+sp-2; let an=g[f+1]; if(g[G_AIMED]!=0){ g[G_AIMANG]=an; sp-=2; ret(); } else { a0=g[f]; a1=an+0x04000000; a2=1024*FU; call(P_AIM,P_PAIM2); } }
case P_PAIM2:{ let f=STK+sp-2; let an=g[f+1]; if(g[G_AIMED]!=0){ g[G_AIMANG]=an+0x04000000; sp-=2; ret(); } else { a0=g[f]; a1=an-0x04000000; a2=1024*FU; call(P_AIM,P_PAIM3); } }
case P_PAIM3:{ let an=pop(); sp-=1; if(g[G_AIMED]!=0){ g[G_AIMANG]=an-0x04000000; } else { g[G_AIMANG]=an; rv=0; } ret(); }
// guns: a0 player, a1 bullets, a2 flash state, a3 kind (0 accurate, 1 inaccurate, 2 super shotgun)
case P_A_fire_pistol:{ snd(g[a0+PL_MO],SFX_pistol); a1=1; a2=ST_pistol_flash; a3=select(0,1,g[a0+PL_REFIRE]!=0); pc=P_GUN; }
case P_A_fire_shotgun:{ snd(g[a0+PL_MO],SFX_shotgn); a1=7; a2=0; a3=1; pc=P_GUN; }
case P_A_fire_super_shotgun:{ snd(g[a0+PL_MO],SFX_dshtgn); a1=20; a2=0; a3=2; pc=P_GUN; }
case P_A_fire_chaingun:{ snd(g[a0+PL_MO],SFX_pistol); if(g[a0+PL_AMMO]==0){ ret(); } else { a1=1; a2=ST_chaingun_flash_1+g[a0+PL_PSP]-ST_chaingun_fire_1; a3=select(0,1,g[a0+PL_REFIRE]!=0); pc=P_GUN; } }
case P_GUN:{ if(a2==0||a2==ST_pistol_flash){ a2=g[WPT+g[a0+PL_READY]*8+5]; } push(a0); push(a1); push(a3); push(a2); a0=g[a0+PL_MO]; a1=ST_player_attack_2; call(P_SETST,P_GUN1); }
case P_GUN1:{ a2=pop(); let f=STK+sp-3; let p=g[f]; let w=WPT+g[p+PL_READY]*8; let am=g[w]; if(am<4){ g[p+PL_AMMO+am]-=select(1,2,g[f+2]==2); } a0=p; a1=1; call(P_SETPSP,P_GUN2); }
case P_GUN2:{ a0=g[g[STK+sp-3]+PL_MO]; call(P_PAIM,P_GUN3); }
case P_GUN3:{ g[G_BULSLOPE]=rv; pc=P_GUN4; }
case P_GUN4:{ let f=STK+sp-3; let n=g[f+1]; let k=g[f+2]; let m=g[g[f]+PL_MO]; if(n==0){ sp-=3; ret(); } else { g[f+1]=n-1; a0=m; a4=5*(rnd()%3+1); a1=g[m+O_ANG]; a2=2048*FU; a3=g[G_BULSLOPE];
  if(k==1){ a1+=spread(18u); } if(k==2){ a1+=spread(19u); a3+=spread(5u); } call(P_SHOT,P_GUN4); } }
case P_A_fire_rocket:{ g[a0+PL_AMMO+3]-=1; a1=MT_rocket; pc=P_PMIS; }
case P_A_fire_BFG:{ g[a0+PL_AMMO+2]-=40; a1=MT_BFG_shot; pc=P_PMIS; }
case P_A_fire_plasma:{ g[a0+PL_AMMO+2]-=1; push(a0); a1=1; a2=g[WPT+g[a0+PL_READY]*8+5]+(rnd()&1); call(P_SETPSP,P_PLASMA1); }
case P_PLASMA1:{ a0=pop(); a1=MT_plasma_shot; pc=P_PMIS; }
case P_PMIS:{ let m=g[a0+PL_MO]; push(m); push(a1); a0=m; call(P_PAIM,P_PMIS1); }
case P_PMIS1:{ a3=pop(); let m=g[STK+sp-1]; push(rv); a0=g[m+O_X]; a1=g[m+O_Y]; a2=g[m+O_Z]+32*FU; call(P_SPAWN,P_PMIS2); }
case P_PMIS2:{ let sl=pop(); let m=pop(); let o=rv; let s=info(o,I_SEESND); if(s!=0){ snd(o,s); } g[o+O_TARGET]=m; let an=g[G_AIMANG]; g[o+O_ANG]=an; let v=info(o,I_SPEED);
 g[o+O_MX]=fmul(v,fcos(an)); g[o+O_MY]=fmul(v,fsin(an)); g[o+O_MZ]=fmul(v,sl); a0=o; pc=P_CHKMIS; }
// ---- noise (chapter 06 section 1): a0 player's body.  Frames beyond the stack: sector, lines passed that block sound, place in its lines
case P_NOISE:{ let t=a0; let v=g[G_NOISEID]+1; g[G_NOISEID]=v; var s=g[t+O_SECTOR]; var f=STK+sp; let base=f; g[s+S_NVALID]=v; g[s+S_NOISE]=1; g[s+S_SNDT]=t; g[f]=s; g[f+1]=0; g[f+2]=0; var n=0;
 loop{ n+=1; s=g[f]; let i=g[f+2]; if(i>=g[s+S_LCOUNT]){ f-=3; if(f<base){ break; } continue; } g[f+2]=i+1; let l=g[g[s+S_LSTART]+i]; if((g[l+L_FLAGS]&4)==0){ continue; }
  opening(l); if(g[G_OPENRANGE]<=0){ continue; } let o=select(g[l+L_FRONT],g[l+L_BACK],g[l+L_FRONT]==s); let b=g[f+1]; var nb=b; if((g[l+L_FLAGS]&64)!=0){ if(b!=0){ continue; } nb=1; }
  if(g[o+S_NVALID]==v&&g[o+S_NOISE]<=nb+1){ continue; } g[o+S_NVALID]=v; g[o+S_NOISE]=nb+1; g[o+S_SNDT]=t; f+=3; if(f>STK+STKSZ-8){ g[G_ERR]=91; break; } g[f]=o; g[f+1]=nb; g[f+2]=0; }
 cost+=n>>4u; ret(); }
// ---- items (section 5): a0 item, a1 toucher
case P_TOUCH:{ let it=a0; let t=a1; let dz=g[it+O_Z]-g[t+O_Z]; let pl=g[t+O_PLAYER];
 if(dz>g[t+O_HEIGHT]||dz< -8*FU||g[t+O_HEALTH]<=0||pl<0){ ret(); }
 else { let p=PLR+pl*PLSZ; let b=g[p+PL_MO]; let net=g[G_NETGAME]!=0; let dr=(g[it+O_FLAGS]&MF_dropped)!=0; var s=SFX_itemup; var m=-1; var ok=true; var keyp=-1;
  switch(g[it+O_SPRITE]){
   case SPR_ARM1:{ ok=give_armor(p,1); m=TXP_GOTARMOR; } case SPR_ARM2:{ ok=give_armor(p,2); m=TXP_GOTMEGA; }
   case SPR_BON1:{ let h=min(200,g[p+PL_HEALTH]+1); g[p+PL_HEALTH]=h; g[b+O_HEALTH]=h; m=TXP_GOTHTHBONUS; }
   case SPR_BON2:{ g[p+PL_ARMOR]=min(200,g[p+PL_ARMOR]+1); if(g[p+PL_ARMCLASS]==0){ g[p+PL_ARMCLASS]=1; } m=TXP_GOTARMBONUS; }
   case SPR_SOUL:{ let h=min(200,g[p+PL_HEALTH]+100); g[p+PL_HEALTH]=h; g[b+O_HEALTH]=h; m=TXP_GOTSUPER; s=SFX_getpow; }
   case SPR_MEGA:{ if(g[G_MODE]!=MODE_DOOM2){ ok=false; } else { g[p+PL_HEALTH]=200; g[b+O_HEALTH]=200; ok=give_armor(p,2); ok=true; m=TXP_GOTMSPHERE; s=SFX_getpow; } }
   case SPR_BKEY:{ keyp=0; m=TXP_GOTBLUECARD; } case SPR_YKEY:{ keyp=1; m=TXP_GOTYELWCARD; } case SPR_RKEY:{ keyp=2; m=TXP_GOTREDCARD; }
   case SPR_BSKU:{ keyp=3; m=TXP_GOTBLUESKUL; } case SPR_YSKU:{ keyp=4; m=TXP_GOTYELWSKUL; } case SPR_RSKU:{ keyp=5; m=TXP_GOTREDSKULL; }
   case SPR_STIM:{ ok=give_body(p,10); m=TXP_GOTSTIM; } case SPR_MEDI:{ ok=give_body(p,25); m=select(TXP_GOTMEDIKIT,TXP_GOTMEDINEED,g[p+PL_HEALTH]<25); }
   case SPR_PINV:{ ok=give_power(p,0); m=TXP_GOTINVUL; s=SFX_getpow; } case SPR_PSTR:{ ok=give_power(p,1); m=TXP_GOTBERSERK; s=SFX_getpow; if(g[p+PL_READY]!=0){ g[p+PL_PENDING]=0; } }
   case SPR_PINS:{ ok=give_power(p,2); m=TXP_GOTINVIS; s=SFX_getpow; } case SPR_SUIT:{ ok=give_power(p,3); m=TXP_GOTSUIT; s=SFX_getpow; }
   case SPR_PMAP:{ ok=give_power(p,4); m=TXP_GOTMAP; s=SFX_getpow; } case SPR_PVIS:{ ok=give_power(p,5); m=TXP_GOTVISOR; s=SFX_getpow; }
   case SPR_CLIP:{ ok=give_ammo(p,0,select(1,0,dr)); m=TXP_GOTCLIP; } case SPR_AMMO:{ ok=give_ammo(p,0,5); m=TXP_GOTCLIPBOX; }
   case SPR_ROCK:{ ok=give_ammo(p,3,1); m=TXP_GOTROCKET; } case SPR_BROK:{ ok=give_ammo(p,3,5); m=TXP_GOTROCKBOX; }
   case SPR_CELL:{ ok=give_ammo(p,2,1); m=TXP_GOTCELL; } case SPR_CELP:{ ok=give_ammo(p,2,5); m=TXP_GOTCELLBOX; }
   case SPR_SHEL:{ ok=give_ammo(p,1,1); m=TXP_GOTSHELLS; } case SPR_SBOX:{ ok=give_ammo(p,1,5); m=TXP_GOTSHELLBOX; }
   case SPR_BPAK:{ if(g[p+PL_BACKPACK]==0){ for(var i=0;i<4;i++){ g[p+PL_MAXAMMO+i]*=2; } g[p+PL_BACKPACK]=1; } for(var i=0;i<4;i++){ ok=give_ammo(p,i,1); } ok=true; m=TXP_GOTBACKPACK; }
   case SPR_BFUG:{ ok=give_weapon(p,6,false); m=TXP_GOTBFG9000; s=SFX_wpnup; } case SPR_MGUN:{ ok=give_weapon(p,3,dr); m=TXP_GOTCHAINGUN; s=SFX_wpnup; }
   case SPR_CSAW:{ ok=give_weapon(p,7,false); m=TXP_GOTCHAINSAW; s=SFX_wpnup; } case SPR_LAUN:{ ok=give_weapon(p,4,false); m=TXP_GOTLAUNCHER; s=SFX_wpnup; }
   case SPR_PLAS:{ ok=give_weapon(p,5,false); m=TXP_GOTPLASMA; s=SFX_wpnup; } case SPR_SHOT:{ ok=give_weapon(p,2,dr); m=TXP_GOTSHOTGUN; s=SFX_wpnup; }
   case SPR_SGN2:{ ok=give_weapon(p,8,dr); m=TXP_GOTSHOTGUN2; s=SFX_wpnup; }
   default:{ ok=false; fatal(11); } }
  if(keyp>=0){ if(g[p+PL_CARDS+keyp]==0){ msg(p,m); g[p+PL_BONUSCNT]=6; g[p+PL_CARDS+keyp]=1; } m=-1; if(net){ ok=false; } }
  if(pc!=P_HALT){
   if(!ok){ if(g[G_GAVEW]!=0&&pl==g[G_CONSOLE]){ snd(0,SFX_wpnup); } g[G_GAVEW]=0; ret(); }
   else { if(m>=0){ msg(p,m); } if((g[it+O_FLAGS]&MF_counts_as_item)!=0){ g[p+PL_ITEMS]+=1; } g[p+PL_BONUSCNT]+=6; push(select(0,s,pl==g[G_CONSOLE])); call(P_REMOVE,P_TOUCH1); } } } }
case P_TOUCH1:{ let s=pop(); if(s!=0){ snd(0,s); } ret(); }
