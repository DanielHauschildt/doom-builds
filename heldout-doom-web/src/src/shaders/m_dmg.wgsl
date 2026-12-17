// Damage, death, blasts (chapter 07 sections 6 and 7, chapter 05 section 11).
case P_DAMAGE:{ // a0 victim, a1 cause, a2 attacker, a3 amount
 let o=a0; let f=g[o+O_FLAGS]; let hp=g[o+O_HEALTH]; var d=a3;
 if((f&MF_shootable)==0||hp<=0){ ret(); }
 else {
  if((f&MF_charging)!=0){ g[o+O_MX]=0; g[o+O_MY]=0; g[o+O_MZ]=0; }
  let pl=g[o+O_PLAYER]; if(pl>=0&&g[G_SKILL]==0){ d=d>>1u; }
  let sp1=g[a2+O_PLAYER]; let saw=a2!=0&&sp1>=0&&g[PLR+max(sp1,0)*PLSZ+PL_READY]==7;
  if(a1!=0&&(f&MF_no_clipping)==0&&!saw){
   var an=p2a(g[o+O_X]-g[a1+O_X],g[o+O_Y]-g[a1+O_Y]); var th=(d*819200)/info(o,I_MASS);
   if(d<40&&d>hp&&g[o+O_Z]-g[a1+O_Z]>64*FU){ if((rnd()&1)!=0){ an+=MINI; th*=4; } }
   g[o+O_MX]+=fmul(th,fcos(an)); g[o+O_MY]+=fmul(th,fsin(an)); }
  var go=true;
  if(pl>=0){ let p=PLR+pl*PLSZ;
   if(g[g[o+O_SECTOR]+S_SPECIAL]==11&&d>=hp){ d=hp-1; }
   if(d<1000&&((g[p+PL_CHEATS]&2)!=0||g[p+PL_POWER]!=0)){ go=false; }
   else {
    let ac=g[p+PL_ARMCLASS]; if(ac!=0){ var sv=select(d/2,d/3,ac==1); let ap=g[p+PL_ARMOR]; if(ap<=sv){ sv=ap; g[p+PL_ARMCLASS]=0; } g[p+PL_ARMOR]=ap-sv; d-=sv; }
    g[p+PL_HEALTH]=max(0,g[p+PL_HEALTH]-d); g[p+PL_ATTACKER]=a2; g[p+PL_DMGCNT]=min(100,g[p+PL_DMGCNT]+d); } }
  if(!go){ ret(); }
  else { g[o+O_HEALTH]=hp-d;
   if(hp-d<=0){ a1=a2; pc=P_KILL; }
   else { push(o); push(a2); pc=P_DMG1; if(rnd()<info(o,I_PAINCH)&&(f&MF_charging)==0){ g[o+O_FLAGS]|=MF_just_hurt; a1=info(o,I_PAINST); call(P_SETST,P_DMG1); } } } } }
case P_DMG1:{ let s=pop(); let o=pop(); let vile=g[o+O_TYPE]==MT_arch_vile; g[o+O_REACT]=0; ret();
 if((g[o+O_THRESH]==0||vile)&&s!=0&&s!=o&&g[s+O_TYPE]!=MT_arch_vile){ g[o+O_TARGET]=s; g[o+O_THRESH]=100;
  if(g[o+O_STATE]==info(o,I_SPAWNST)&&info(o,I_SEEST)!=0){ sp+=1; a0=o; a1=info(o,I_SEEST); pc=P_SETST; } } }
case P_KILL:{ // a0 victim, a1 attacker
 let o=a0; let s=a1; var f=g[o+O_FLAGS]&~(MF_shootable|MF_floats|MF_charging); if(g[o+O_TYPE]!=MT_lost_soul){ f&=~MF_no_gravity; }
 f|=MF_corpse|MF_crosses_ledges; g[o+O_HEIGHT]=g[o+O_HEIGHT]>>2u; let tp=g[o+O_PLAYER]; let ck=(f&MF_counts_as_kill)!=0;
 if(s!=0&&g[s+O_PLAYER]>=0){ let p=PLR+g[s+O_PLAYER]*PLSZ; if(ck){ g[p+PL_KILLS]+=1; } if(tp>=0){ g[p+PL_FRAGS+tp]+=1; } }
 else if(g[G_NETGAME]==0&&ck){ g[PLR+PL_KILLS]+=1; }
 push(o); pc=P_KILL1;
 if(tp>=0){ let p=PLR+tp*PLSZ; if(s==0){ g[p+PL_FRAGS+tp]+=1; } f&=~MF_solid; g[p+PL_LIFE]=1;
  if(tp==g[G_CONSOLE]&&g[G_AMACTIVE]!=0){ g[G_AMSTOP]=1; }
  a0=p; a1=0; a2=g[WPT+g[p+PL_READY]*8+2]; call(P_SETPSP,P_KILL1); }
 g[o+O_FLAGS]=f; }
case P_KILL1:{ let o=g[STK+sp-1]; a0=o; a1=info(o,I_DEATHST); if(g[o+O_HEALTH]< -info(o,I_HEALTH)&&info(o,I_XDEATHST)!=0){ a1=info(o,I_XDEATHST); } call(P_SETST,P_KILL2); }
case P_KILL2:{ let o=pop(); let t=g[o+O_TYPE]; g[o+O_TICS]=max(1,g[o+O_TICS]-(rnd()&3)); var i=0;
 if(t==MT_SS_soldier||t==MT_zombieman){ i=MT_clip; } if(t==MT_shotgun_guy){ i=MT_shotgun_pickup; } if(t==MT_chaingunner){ i=MT_chaingun_pickup; }
 if(i==0){ ret(); } else { a0=g[o+O_X]; a1=g[o+O_Y]; a2=ONFLOOR; a3=i; call(P_SPAWN,P_KILL3); } }
case P_KILL3:{ g[rv+O_FLAGS]|=MF_dropped; ret(); }
// ---- blast: a0 exploding object, a1 who is to blame, a2 strength.  Frame: spot, source, strength, x, y, object
case P_BLAST:{ push(a0); push(a1); push(a2); let r=a2<<16u; push((g[a0+O_X]-r-g[G_BMX])>>23u); push((g[a0+O_Y]-r-g[G_BMY])>>23u); push(-1); pc=P_BLAST1; }
case P_BLAST1:{ let f=STK+sp-6; let o=g[f]; let d=g[f+2]; let r=d<<16u; let ox=g[o+O_X]; let oy=g[o+O_Y];
 let xl=(ox-r-g[G_BMX])>>23u; let xh=(ox+r-g[G_BMX])>>23u; let yh=(oy+r-g[G_BMY])>>23u; let w=g[G_BMW]; let h=g[G_BMH];
 var bx=g[f+3]; var by=g[f+4]; var t=g[f+5]; var hit=0; var n=0;
 loop{ if(n>200){ break; } n+=1;
  if(t==-1){ if(by>yh){ break; } t=0; if(bx>=0&&by>=0&&bx<w&&by<h){ t=g[BLINK+by*w+bx]; } }
  if(t==0){ t=-1; bx+=1; if(bx>xh){ bx=xl; by+=1; } continue; }
  let ty=g[t+O_TYPE];
  if((g[t+O_FLAGS]&MF_shootable)!=0&&ty!=MT_cyberdemon&&ty!=MT_spider_mastermind){
   let q=max(0,(max(abs(g[t+O_X]-ox),abs(g[t+O_Y]-oy))-g[t+O_RADIUS])>>16u); if(q<d){ hit=d-q; break; } }
  t=g[t+O_BNEXT]; }
 g[f+3]=bx; g[f+4]=by; g[f+5]=t;
 if(hit!=0){ push(hit); a0=t; a1=o; call(P_SIGHT,P_BLAST2); } else if(t==-1&&by>yh){ sp-=6; ret(); } }
case P_BLAST2:{ let d=pop(); let f=STK+sp-6; if(rv!=0){ a0=g[f+5]; a1=g[f]; a2=g[f+1]; a3=d; call(P_DAMAGE,P_BLAST3); } else { pc=P_BLAST3; } }
case P_BLAST3:{ let f=STK+sp-1; g[f]=g[g[f]+O_BNEXT]; pc=P_BLAST1; }
case P_A_explode:{ a1=g[a0+O_TARGET]; a2=128; pc=P_BLAST; }
