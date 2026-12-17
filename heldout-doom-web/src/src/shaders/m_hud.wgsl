// Once per tic of a level: face, automap, messages (chapter 10 sections 1.4, 2.2, 3.4).
case P_UITIC:{ call(P_SOUNDS,P_UIT1); }
case P_UIT1:{ let p=PLR+g[G_CONSOLE]*PLSZ; let m=g[p+PL_MO]; pc=P_UIT2;
  if(g[G_HUDNEW]!=0){ g[G_HUDNEW]=0; g[G_STFACE]=0; g[G_STOLDH]=-1; g[G_SBFULL]=1; for(var i=0;i<10;i++){ g[SBOLD+i]=-1; } for(var i=0;i<3;i++){ g[STKEY+i]=-1; } g[G_STPAL]=-1; g[G_PALSHOWN]=0; g[G_MSGON]=0; g[G_MSGLEN]=0; g[G_MSGPRIO]=0; g[G_MSGPROT]=0; g[G_CHATON]=0; g[G_CHATLEN]=0; }
  let d=mrnd(); let h=g[p+PL_HEALTH]; let pn=((100-min(h,100))*5)/101*8; let dmg=g[p+PL_DMGCNT]; let ouch=h-g[G_STOLDH]>20;
  if(g[G_STRANK]<10&&h==0){ g[G_STFACE]=41; g[G_STRANK]=9; g[G_STTIME]=1; }
  if(g[G_STRANK]<9&&g[p+PL_BONUSCNT]!=0){ var o=0; for(var i=0;i<9;i++){ o|=bi(g[p+PL_OWNED+i]!=0)<<u32(i); } if(o!=g[G_STOWN]){ g[G_STOWN]=o; g[G_STFACE]=pn+6; g[G_STRANK]=8; g[G_STTIME]=70; } }
  let at=g[p+PL_ATTACKER]; if(g[G_STRANK]<8&&dmg!=0&&at!=0&&at!=m){ g[G_STRANK]=7; g[G_STTIME]=35; if(ouch){ g[G_STFACE]=pn+5; } else { let a=p2a(g[at+O_X]-g[m+O_X],g[at+O_Y]-g[m+O_Y]); let b=g[m+O_ANG]; let gt=u32(a)>u32(b); let df=select(u32(b-a),u32(a-b),gt); var ta1=df<=0x80000000u; if(gt){ ta1=df>0x80000000u; } g[G_STFACE]=pn+select(select(4,3,ta1),7,df<0x20000000u); } }
  if(g[G_STRANK]<7&&dmg!=0){ if(ouch){ g[G_STRANK]=7; g[G_STFACE]=pn+5; } else { g[G_STRANK]=6; g[G_STFACE]=pn+7; } g[G_STTIME]=35; }
  if(g[G_STRANK]<6){ if(g[p+PL_ATKDOWN]!=0){ if(g[G_STFIRE]==-1){ g[G_STFIRE]=70; } else { g[G_STFIRE]-=1; if(g[G_STFIRE]==0){ g[G_STRANK]=5; g[G_STFACE]=pn+7; g[G_STTIME]=1; g[G_STFIRE]=1; } } } else { g[G_STFIRE]=-1; } }
  if(g[G_STRANK]<5&&((g[p+PL_CHEATS]&2)!=0||g[p+PL_POWER]!=0)){ g[G_STRANK]=4; g[G_STFACE]=40; g[G_STTIME]=1; }
  if(g[G_STTIME]==0){ g[G_STFACE]=pn+d%3; g[G_STTIME]=17; g[G_STRANK]=0; } g[G_STTIME]-=1; g[G_STOLDH]=h;
  for(var i=0;i<3;i++){ var k=-1; if(g[p+PL_CARDS+i]!=0){ k=i; } if(g[p+PL_CARDS+3+i]!=0){ k=i+3; } g[STKEY+i]=k; }
  var fr=0; for(var i=0;i<4;i++){ let f=g[p+PL_FRAGS+i]; if(i==g[G_CONSOLE]){ fr-=f; } else { fr+=f; } } g[G_STFRAGS]=fr; }
case P_UIT2:{ if(g[G_AMSTOP]!=0){ if(g[G_AMACTIVE]!=0){ g[G_AMACTIVE]=0; g[G_AMCLOSED]=1; } g[G_AMSTOP]=0; } if(g[G_AMACTIVE]!=0){ call(P_AMTIC,P_UIT3); } else { pc=P_UIT3; } }
case P_UIT3:{ pc=P_TICEND; let p=PLR+g[G_CONSOLE]*PLSZ; if(g[G_MSGCNT]!=0){ g[G_MSGCNT]-=1; if(g[G_MSGCNT]==0){ g[G_MSGON]=0; g[G_MSGPROT]=0; } }
  let t=g[p+PL_MSG]; if((g[G_OPTMSGS]!=0||g[G_MSGPRIO]!=0)&&t!=0&&(g[G_MSGPROT]==0||g[G_MSGPRIO]!=0)){ putmsg(t-1); g[p+PL_MSG]=0; g[G_MSGON]=1; g[G_MSGCNT]=140; g[G_MSGPROT]=g[G_MSGPRIO]; g[G_MSGPRIO]=0; } }
