fn setmenu(m:i32){ g[G_MENU]=m; g[G_MSEL]=g[MSAVE+m]; if(m!=6){ g[G_QPICK]=0; } }
fn mcount(m:i32)->i32{ if(m==0&&g[G_MODE]==MODE_DOOM2){ return 5; } if(m==1&&g[G_VERSION]<VER_ULTIMATE){ return 3; } return g[T_MENUN+m]; }
fn mitem(m:i32,i:i32)->i32{ if(m==0&&i==4&&g[G_MODE]==MODE_DOOM2){ return 5; } return m*8+i; }
fn mprev(m:i32)->i32{ if(m==2&&g[G_MODE]==MODE_DOOM2){ return 0; } if(m==7&&g[G_VERSION]>=VER_ULTIMATE&&!(g[G_MODE]==MODE_DOOM2&&g[G_HELPF1]==0)){ return -1; } return g[T_MENUP+m]; }
fn viewsize(d:i32){ g[G_SETBLOCKS]=clamp(g[G_SETBLOCKS]+d,3,11); g[G_VSIZENEW]=1; }
fn slide(m:i32,i:i32,d:i32)->bool{ if(m==3&&i==3){ viewsize(d); return true; } if(m==3&&i==5){ g[G_MSENS]=clamp(g[G_MSENS]+d,0,9); return true; } if(m==4&&i==0){ g[G_SFXVOL]=clamp(g[G_SFXVOL]+d,0,15); return true; } if(m==4&&i==2){ g[G_MUSVOL]=clamp(g[G_MUSVOL]+d,0,15); return true; } return false; }
fn startnew(sk:i32){ g[G_NEWSKILL]=sk; g[G_NEWEP]=select(g[G_PICKEP],1,g[G_MODE]==MODE_DOOM2); g[G_NEWMAP]=1; g[G_ACTION]=GA_NEWGAME; g[G_MENUON]=0; }
fn nap(c:i32){ let n=g[G_NOTELEN]; if(n<508){ gbset(NOTEB*4+n,c); g[G_NOTELEN]=n+1; } }
fn note(t:i32,t2:i32,kind:i32,act:i32){ g[G_NOTELEN]=0; for(var i=0;i<tn(t);i++){ let c=gb(ta(t)+i); if(c==37&&i+1<tn(t)&&(t==TX_ask_quicksave||t==TX_ask_quickload)){ i+=1; if(gb(ta(t)+i)==115){ let q=(SLOTD+(g[G_QSLOT]-1)*8+1)*4; for(var j=0;j<24;j++){ if(gb(q+j)==0){ break; } nap(gb(q+j)); } } else { nap(37); } } else { nap(c); } }
 if(t2>=0){ nap(10); nap(10); for(var i=0;i<tn(t2);i++){ nap(gb(ta(t2)+i)); } } g[G_NOTE]=kind; g[G_NOTEACT]=act; g[G_MENUON]=1; }
fn slider(x:i32,y:i32,n:i32,v:i32){ pic(g[LN_M_THERML],x,y); for(var k=0;k<n;k++){ pic(g[LN_M_THERMM],x+8+8*k,y); } pic(g[LN_M_THERMR],x+8+8*n,y); pic(g[LN_M_THERMO],x+8+8*v,y); }
