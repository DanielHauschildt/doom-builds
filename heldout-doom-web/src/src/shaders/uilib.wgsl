// Drawing of flat pictures (chapter 09 section 1.2, chapter 10 section 0): the sequential part only makes a list of
// commands; p_ui.wgsl carries it out, one invocation per column of the screen.
fn cmd(cx0:i32,cx1:i32,cy0:i32,cy1:i32,ty:i32,src:i32,x:i32,y:i32,w:i32){ let n=g[G_NCMD]; if(n>=CMDMAX||cx0>cx1||cy0>cy1){ return; } g[G_NCMD]=n+1; let q=UCMD+n*8; g[q]=cx0|(cx1<<16u); g[q+1]=cy0|(cy1<<16u); g[q+2]=ty; g[q+3]=src; g[q+4]=x; g[q+5]=y; g[q+6]=w; }
fn fill(x0:i32,x1:i32,y0:i32,y1:i32,c:i32){ cmd(x0,x1,y0,y1,1,c,0,0,0); }
fn lumpadr(l:i32)->i32{ return g[LDIR+l*4]; }
fn lw(l:i32)->i32{ if(l<0){ return 0; } return ws(lumpadr(l)); }
fn lh(l:i32)->i32{ if(l<0){ return 0; } return ws(lumpadr(l)+2); }
fn picc(l:i32,x:i32,y:i32,x0:i32,x1:i32,y0:i32,y1:i32,ty:i32){ // clipped to a rectangle
 if(l<0){ g[G_ERRARG]=l; fatal(50); return; } let a=lumpadr(l); let w=ws(a); let h=ws(a+2); let px=x-ws(a+4); let py=y-ws(a+6);
 if(px<0||py<0||px+w>320||py+h>200){ g[G_ERRARG]=l*1000+px; fatal(51); return; } cmd(max(px,x0),min(px+w-1,x1),max(py,y0),min(py+h-1,y1),ty,a,px,py,w); }
fn pic(l:i32,x:i32,y:i32){ picc(l,x,y,0,319,0,199,0); }
fn fh()->i32{ return lh(g[LN_STCFN]); }
fn upper(c:i32)->i32{ return select(c,c-32,c>=97&&c<=122); }
// texts: bytes at byte address a of g
fn textwidth(a:i32,n:i32)->i32{ var w=0; for(var i=0;i<n;i++){ let c=upper(gb(a+i))-33; if(c>=0&&c<63){ w+=lw(g[LN_STCFN+c]); } else { w+=4; } } return w; }
fn text(a:i32,n:i32,x0:i32,y:i32)->i32{ var x=x0; for(var i=0;i<n;i++){ let c=upper(gb(a+i))-33; if(c>=0&&c<63){ let l=g[LN_STCFN+c]; let w=lw(l); if(x+w>320){ break; } pic(l,x,y); x+=w; } else { x+=4; if(x>=320){ break; } } } return x; }
// menu text with line breaks
fn mtext(a:i32,n:i32,x0:i32,y0:i32,dy:i32)->i32{ var x=x0; var y=y0; for(var i=0;i<n;i++){ let r=gb(a+i); if(r==10){ x=x0; y+=dy; continue; } let c=upper(r)-33; if(c>=0&&c<63){ let l=g[LN_STCFN+c]; let w=lw(l); if(x+w>320){ break; } pic(l,x,y); x+=w; } else { x+=4; } } return x; }
fn ta(t:i32)->i32{ return g[TXTT+t*4]; }
fn tn(t:i32)->i32{ return g[TXTT+t*4+1]; }
// the pattern around a small view, as far as it lies in this rectangle (chapter 09 section 14.1)
fn border(x0:i32,x1:i32,y0:i32,y1:i32){ if(x0>x1||y0>y1){ return; } cmd(x0,x1,y0,y1,2,lumpadr(g[select(LN_FLOOR7_2,LN_GRNROCK,g[G_MODE]==MODE_DOOM2)]),0,0,0);
 let l=g[G_VL]; let t=g[G_VT]; let r=l+g[G_VW]-1; let b=t+g[G_VH]-1;
 if(y1>=t-8&&y0<t+8){ for(var x=l;x<=r;x+=8){ picc(g[LN_BRDR_T],x,t-8,x0,x1,y0,y1,0); } } if(y1>b-8){ for(var x=l;x<=r;x+=8){ picc(g[LN_BRDR_B],x,b+1,x0,x1,y0,y1,0); } }
 if(x0<l+8){ for(var y=t;y<=b;y+=8){ if(y<=y1&&y+8>=y0){ picc(g[LN_BRDR_L],l-8,y,x0,x1,y0,y1,0); } } } if(x1>r-8){ for(var y=t;y<=b;y+=8){ if(y<=y1&&y+8>=y0){ picc(g[LN_BRDR_R],r+1,y,x0,x1,y0,y1,0); } } }
 picc(g[LN_BRDR_TL],l-8,t-8,x0,x1,y0,y1,0); picc(g[LN_BRDR_TR],r+1,t-8,x0,x1,y0,y1,0); picc(g[LN_BRDR_BL],l-8,b+1,x0,x1,y0,y1,0); picc(g[LN_BRDR_BR],r+1,b+1,x0,x1,y0,y1,0); }
fn snd0(id:i32){ snd(0,id); }
