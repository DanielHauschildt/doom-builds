// Menus, notes and questions (chapter 10 section 4).  Menus: 0 main, 1 episode, 2 skill, 3 options, 4 sound, 5 load, 6 save, 7 and 8 help.
case P_MENUOPEN:{ if(g[G_MENUON]==0){ setmenu(0); g[G_MENUON]=1; } snd0(SFX_swtchn); rv=1; ret(); }
case P_MENUEV:{ // the report in G_EVT, G_EVK; rv 1 if the menu used it
  rv=0; let t=g[G_EVT]; var k=g[G_EVK]; let on=g[G_MENUON]!=0; pc=P_MENUKEY;
  if(t==0){ ret(); } else if(t==2){ if(!on){ ret(); } else { let now=g[G_LASTSTEP]; var r=-1; if(now>=g[G_MOUSEWAIT]){ g[G_MOUSEACCY]+=g[G_EVY]; g[G_MOUSEACCX]+=g[G_EVX]; let y=g[G_MOUSEACCY]; let x=g[G_MOUSEACCX]; if(y< -30){ r=K_DOWN; g[G_MOUSEACCY]=0; g[G_MOUSEWAIT]=now+5; } else if(y>30){ r=K_UP; g[G_MOUSEACCY]=0; g[G_MOUSEWAIT]=now+5; }
     if(x< -30){ r=K_LEFT; g[G_MOUSEACCX]=0; g[G_MOUSEWAIT]=now+5; } else if(x>30){ r=K_RIGHT; g[G_MOUSEACCX]=0; g[G_MOUSEWAIT]=now+5; } if((k&1)!=0){ r=13; g[G_MOUSEWAIT]=now+15; } if((k&2)!=0){ r=127; g[G_MOUSEWAIT]=now+15; } } if(r<0){ ret(); } else { a0=r; } } }
  else { a0=k; } }
case P_MENUKEY:{ // a0 the key
  let k=a0; let on=g[G_MENUON]!=0; let mn=g[G_MENU]; let sel=g[G_MSEL]; let d2=g[G_MODE]==MODE_DOOM2; rv=1; ret();
  if(g[G_TYPING]!=0){ let q=SLOTD+(g[G_TYPING]-1)*8; var n=g[G_TYPEN]; if(k==13){ if(n>0){ g[G_TYPING]=0; g[q]=1; g[G_MENUON]=0; g[G_SENDSAVE]=sel+1; for(var i=0;i<7;i++){ g[SAVDESC+i]=g[q+1+i]; } if(g[G_QPICK]!=0){ g[G_QSLOT]=sel+1; g[G_QPICK]=0; } } else { g[G_TYPING]=0; } }
    else if(k==27){ g[G_TYPING]=0; for(var i=0;i<8;i++){ g[q+i]=g[SAVOLD+i]; } } else if(k==127){ if(n>0){ n-=1; gbset((q+1)*4+n,0); g[G_TYPEN]=n; } } else { let c=upper(k); if(c>=32&&c<=95&&n<23&&textwidth((q+1)*4,n)<176){ gbset((q+1)*4+n,c); g[G_TYPEN]=n+1; } } }
  else if(g[G_NOTE]!=0){ if(g[G_NOTE]==2&&k!=121&&k!=110&&k!=32&&k!=27){ rv=0; } else { let yes=g[G_NOTE]==2&&k==121; g[G_NOTE]=0; g[G_MENUON]=0; a0=select(0,g[G_NOTEACT],yes); sp+=1; pc=P_NOTEACT; } }
  else if(!on){ rv=0; let am=g[G_AMACTIVE]!=0; var a=-1; var pre=true; switch(k){
    case 45,61:{ if(!am&&g[G_CHATON]==0){ viewsize(select(1,-1,k==45)); snd0(SFX_stnmov); rv=1; } }
    case K_F1:{ rv=1; g[G_MENUON]=1; setmenu(7); g[G_HELPF1]=1; snd0(SFX_swtchn); } case K_F4:{ rv=1; g[G_MENUON]=1; setmenu(4); g[G_MSEL]=0; snd0(SFX_swtchn); }
    case K_F2:{ a=3; setmenu(0); g[G_MENUON]=1; } case K_F3:{ a=2; setmenu(0); g[G_MENUON]=1; } case K_F5:{ a=24+2; } case K_F6:{ a=100; } case K_F7:{ a=24; } case K_F8:{ a=24+1; } case K_F9:{ a=101; } case K_F10:{ a=5; }
    case K_F11:{ rv=1; g[G_GAMMA]=(g[G_GAMMA]+1)%5; g[PLR+g[G_CONSOLE]*PLSZ+PL_MSG]=1+TX_gamma_0+g[G_GAMMA]; g[G_PALSHOWN]=0; } case 27:{ sp+=1; pc=P_MENUOPEN; } default:{ } }
    if(a>=0){ rv=1; snd0(SFX_swtchn); a0=a; sp+=1; pc=P_MENUACT; } }
  else { let n=mcount(mn); switch(k){
    case K_DOWN,K_UP:{ var i=sel; loop{ i=(i+select(n-1,1,k==K_DOWN))%n; if(g[T_MLETTER+mitem(mn,i)]!=0){ break; } } g[G_MSEL]=i; snd0(SFX_pstop); }
    case K_LEFT,K_RIGHT:{ if(slide(mn,sel,select(1,-1,k==K_LEFT))){ snd0(SFX_stnmov); } }
    case 13:{ g[MSAVE+mn]=sel; if(slide(mn,sel,1)){ snd0(SFX_stnmov); } else if(!(mn==5&&g[SLOTD+sel*8]==0)){ snd0(SFX_pistol); a0=mitem(mn,sel); sp+=1; pc=P_MENUACT; } }
    case 27:{ g[MSAVE+mn]=sel; g[G_MENUON]=0; snd0(SFX_swtchx); }
    case 127:{ g[MSAVE+mn]=sel; let pv=mprev(mn); if(pv>=0){ setmenu(pv); snd0(SFX_swtchn); } }
    default:{ rv=0; for(var j=1;j<=n;j++){ let i=(sel+j)%n; if(g[T_MLETTER+mitem(mn,i)]==k&&k!=0){ g[G_MSEL]=i; snd0(SFX_pstop); rv=1; break; } } } } } }
case P_MENUACT:{ // a0 menu * 8 + item (section 4.3)
  let a=a0; let net=g[G_NETGAME]!=0; let demo=g[G_DEMOPLAY]!=0; let d2=g[G_MODE]==MODE_DOOM2; let pl=PLR+g[G_CONSOLE]*PLSZ; let own=g[G_USERGAME]!=0; rv=1; ret(); switch(a){
   case 0:{ if(net&&!demo){ note(TX_note_new_game_in_network_game,-1,1,0); } else { setmenu(select(1,2,d2)); } } case 1:{ setmenu(3); }
   case 2:{ if(net){ note(TX_note_load_in_network_game,-1,1,0); } else { setmenu(5); } } case 3:{ if(!own){ note(TX_note_save_without_game,-1,1,0); } else if(g[G_PHASE]==0){ setmenu(6); } }
   case 4:{ setmenu(7); g[G_HELPF1]=0; } case 5:{ note(select(TX_quit_Doom_I_0,TX_quit_Doom_II_0,d2)+(g[G_GAMETIC]&7),TX_quit_ending,2,1); }
   case 8,9,10,11:{ if(g[G_MODE]==MODE_SHAREWARE&&a!=8){ note(TX_note_shareware,-1,1,0); } else { g[G_PICKEP]=a-7; setmenu(2); } }
   case 16,17,18,19:{ startnew(a-16); } case 20:{ note(TX_ask_nightmare,-1,2,2); }
   case 24:{ if(!own){ snd0(SFX_oof); } else if(net){ note(TX_note_end_network_game,-1,1,0); } else { note(TX_ask_end_game,-1,2,3); } }
   case 25:{ g[G_OPTMSGS]^=1; g[pl+PL_MSG]=1+select(TX_messages_off,TX_messages_on,g[G_OPTMSGS]!=0); g[G_MSGPRIO]=1; } case 26:{ g[G_SETDETAIL]^=1; g[G_VSIZENEW]=1; g[pl+PL_MSG]=1+select(TX_high_detail,TX_low_detail,g[G_SETDETAIL]!=0); }
   case 31:{ setmenu(4); } case 40,41,42,43,44,45:{ g[G_LOADSLOT]=a-40; g[G_ACTION]=GA_LOADGAME; g[G_MENUON]=0; }
   case 48,49,50,51,52,53:{ let s=a-48; let q=SLOTD+s*8; for(var i=0;i<8;i++){ g[SAVOLD+i]=g[q+i]; } if(g[q]==0){ for(var i=1;i<8;i++){ g[q+i]=0; } } var n=0; loop{ if(n>=23||gb((q+1)*4+n)==0){ break; } n+=1; } g[G_TYPEN]=n; g[G_TYPING]=s+1; }
   case 56:{ if(g[G_VERSION]<VER_ULTIMATE&&!d2){ setmenu(8); } else { setmenu(0); } } case 64:{ setmenu(0); }
   case 100:{ if(!own){ snd0(SFX_oof); } else if(g[G_PHASE]==0){ if(g[G_QSLOT]==0){ g[G_MENUON]=1; setmenu(6); g[G_QPICK]=1; } else { note(TX_ask_quicksave,-1,2,4); } } }
   case 101:{ if(net){ note(TX_note_quickload_in_network_game,-1,1,0); } else if(g[G_QSLOT]==0){ note(TX_note_no_quicksave_slot,-1,1,0); } else { note(TX_ask_quickload,-1,2,5); } } default:{ } } }
case P_NOTEACT:{ rv=1; ret(); switch(a0){ case 1:{ let n=(g[G_GAMETIC]>>2u)&7; if(g[G_NETGAME]==0){ snd0(g[select(T_QUITS1,T_QUITS2,g[G_MODE]==MODE_DOOM2)+n]); } g[G_QUIT]=1; } case 2:{ startnew(4); } case 3:{ g[G_ADVANCE]=1; g[G_TITLESEQ]=-1; g[G_DEMOPLAY]=0; g[G_USERGAME]=0; }
   case 4:{ let s=g[G_QSLOT]-1; for(var i=0;i<7;i++){ g[SAVDESC+i]=g[SLOTD+s*8+1+i]; } g[G_SENDSAVE]=s+1; } case 5:{ g[G_LOADSLOT]=g[G_QSLOT]-1; g[G_ACTION]=GA_LOADGAME; } default:{ } } g[G_MENUON]=0; if(a0!=1){ snd0(SFX_swtchx); } }
case P_MENUDRAW:{ ret(); var help=false; if(g[G_NOTE]!=0){ let n=g[G_NOTELEN]; var ln=1; for(var i=0;i<n;i++){ if(gb(NOTEB*4+i)==10){ ln+=1; } } let h=fh(); var y=100-(ln*h)/2; var s=0; for(var i=0;i<=n;i++){ if(i==n||gb(NOTEB*4+i)==10){ let x=text(NOTEB*4+s,i-s,160-textwidth(NOTEB*4+s,i-s)/2,y); y+=h; s=i+1; } } cost+=8; }
  else if(g[G_MENUON]!=0){ let m=g[G_MENU]; let d2=g[G_MODE]==MODE_DOOM2; let x=g[T_MENUX+m]; var y=g[T_MENUY+m]; if(m==0&&d2){ y+=8; } let n=mcount(m); cost+=8;
   switch(m){ case 0:{ pic(g[LN_M_DOOM],94,2); } case 1:{ pic(g[LN_M_EPISOD],54,38); } case 2:{ pic(g[LN_M_NEWG],96,14); pic(g[LN_M_SKILL],54,38); } case 3:{ pic(g[LN_M_OPTTTL],108,15); pic(g[select(LN_M_GDHIGH,LN_M_GDLOW,g[G_SETDETAIL]!=0)],235,69); pic(g[select(LN_M_MSGOFF,LN_M_MSGON,g[G_OPTMSGS]!=0)],180,53); slider(60,133,10,g[G_MSENS]); slider(60,101,9,g[G_SETBLOCKS]-3); }
    case 4:{ pic(g[LN_M_SVOL],60,38); slider(80,80,16,g[G_SFXVOL]); slider(80,112,16,g[G_MUSVOL]); }
    case 5,6:{ pic(g[select(LN_M_LOADG,LN_M_SAVEG,m==6)],72,28); for(var i=0;i<6;i++){ let yy=54+16*i; pic(g[LN_M_LSLEFT],72,yy+7); for(var k=0;k<24;k++){ pic(g[LN_M_LSCNTR],80+8*k,yy+7); } pic(g[LN_M_LSRGHT],272,yy+7); let q=SLOTD+i*8; var ex=80; if(g[q]!=0||g[G_TYPING]==i+1){ var len=0; loop{ if(len>=24||gb((q+1)*4+len)==0){ break; } len+=1; } ex=text((q+1)*4,len,80,yy); } else { ex=text(ta(TX_empty_slot),tn(TX_empty_slot),80,yy); } if(g[G_TYPING]==i+1){ pic(g[LN_STCFN+62],ex,yy); } } }
    case 7,8:{ help=true; let ult=g[G_VERSION]>=VER_ULTIMATE; var l=LN_HELP1; var sx=298; var sy=170; if(d2){ l=LN_HELP; if(!(g[G_VERSION]==VER_FINAL&&g[G_HELPF1]!=0)){ sy=160; } } else if(m==7&&!ult){ l=LN_HELP2; sx=248; sy=180; } pic(g[l],0,0); pic(g[select(LN_M_SKULL1,LN_M_SKULL2,g[G_SKULL]!=0)],sx,sy); } default:{ } }
   if(m<7){ for(var i=0;i<n;i++){ let l=g[LN_MI+mitem(m,i)]; if(l>=0){ pic(l,x,y+16*i); } } pic(g[select(LN_M_SKULL1,LN_M_SKULL2,g[G_SKULL]!=0)],x-32,y-5+16*g[G_MSEL]); } }
  if(help){ g[G_HELPON]=1; } else if(g[G_HELPON]!=0){ g[G_HELPON]=0; g[G_HELPGONE]=1; } }
