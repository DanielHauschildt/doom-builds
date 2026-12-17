fn wi_end(){ g[G_WIST]=2; g[G_WICNT]=10; g[G_WIHURRY]=0; g[G_WIPTR]=1; }
fn wi_next(){ g[G_WIHURRY]=0; if(g[G_MODE]==MODE_DOOM2){ wi_end(); } else { g[G_WIST]=1; g[G_WICNT]=140; wi_anims(); } }
fn levelname(m:i32)->i32{ if(g[G_MODE]==MODE_DOOM2){ return find_lump(0x4c495743,86|((48+m/10)<<8u)|((48+m%10)<<16u)); } return find_lump(0x564c4957,(47+g[G_EPISODE])|((48+m)<<8u)); }
fn wnum(x0:i32,y:i32,n0:i32,d0:i32)->i32{ let w=lw(g[LN_WINUM]); var x=x0; var n=n0; var d=d0; if(n==1994){ return 0; } let neg=n<0; n=abs(n); if(d<0){ d=1; var q=n/10; loop{ if(q==0){ break; } d+=1; q/=10; } } loop{ if(d==0){ break; } x-=w; pic(g[LN_WINUM+n%10],x,y); n/=10; d-=1; } if(neg&&g[LN_WIMINUS]>=0){ pic(g[LN_WIMINUS],x-8,y); x-=8; } return x; }
fn wpct(x:i32,y:i32,v:i32){ if(v<0){ return; } pic(g[LN_WIPCNT],x,y); let z=wnum(x,y,v,-1); }
fn wtime(x0:i32,y:i32,t:i32){ if(t<0){ return; } if(t>3599){ pic(g[LN_WISUCKS],x0-lw(g[LN_WISUCKS]),y); return; } var x=wnum(x0,y,t%60,2)-lw(g[LN_WICOLON]); pic(g[LN_WICOLON],x,y); if(t>=60){ x=wnum(x,y,t/60,2); } }
fn fits(l:i32,i:i32)->bool{ let a=lumpadr(l); let x=g[T_WIPOS+i*2]-ws(a+4); let y=g[T_WIPOS+i*2+1]-ws(a+6); return x>=0&&y>=0&&x+ws(a)<320&&y+ws(a+2)<200; }
fn splat(l:i32,i:i32){ if(fits(l,i)){ pic(l,g[T_WIPOS+i*2],g[T_WIPOS+i*2+1]); } }
