// Places, sides, openings (chapter 05).
fn lside(l:i32,x:i32,y:i32)->i32{
 let dx=g[l+L_DX]; let dy=g[l+L_DY]; let ox=x-g[l+L_V1X]; let oy=y-g[l+L_V1Y];
 if(dx==0){ return select(bi(dy<0),bi(dy>0),x<=g[l+L_V1X]); }
 if(dy==0){ return select(bi(dx>0),bi(dx<0),y<=g[l+L_V1Y]); }
 return bi(fmul(oy,dx>>16u)>=fmul(dy>>16u,ox)); }
fn dside(x:i32,y:i32,lx:i32,ly:i32,dx:i32,dy:i32)->i32{
 if(dx==0){ return select(bi(dy<0),bi(dy>0),x<=lx); }
 if(dy==0){ return select(bi(dx>0),bi(dx<0),y<=ly); }
 let ox=x-lx; let oy=y-ly;
 if((dx^dy^ox^oy)<0){ return bi((dy^ox)<0); }
 return bi(fmul(oy>>8u,dx>>8u)>=fmul(dy>>8u,ox>>8u)); }
fn nside(n:i32,x:i32,y:i32)->i32{
 let lx=g[n]; let ly=g[n+1]; let dx=g[n+2]; let dy=g[n+3];
 if(dx==0){ return select(bi(dy<0),bi(dy>0),x<=lx); }
 if(dy==0){ return select(bi(dx>0),bi(dx<0),y<=ly); }
 let ox=x-lx; let oy=y-ly;
 if((dx^dy^ox^oy)<0){ return bi((dy^ox)<0); }
 return bi(fmul(oy,dx>>16u)>=fmul(dy>>16u,ox)); }
fn point_sub(x:i32,y:i32)->i32{
 var n=g[G_ROOT]; loop{ if((n&0x8000)!=0){ break; } let q=NOD+n*NODSZ; n=g[q+12+nside(q,x,y)]; }
 return SUB+(n&0x7fff)*SUBSZ; }
// crossing fraction: trace (x,y,p,q), other line (u,v,r,s)
fn inter(x:i32,y:i32,p:i32,q:i32,u:i32,v:i32,r:i32,s:i32)->i32{
 let den=fmul(s>>8u,p)-fmul(r>>8u,q); if(den==0){return 0;}
 return fdiv(fmul((u-x)>>8u,s)+fmul((y-v)>>8u,r),den); }
fn opening(l:i32){
 let b=g[l+L_BACK]; if(b==0){ g[G_OPENRANGE]=0; return; }
 let f=g[l+L_FRONT];
 let t=min(g[f+S_CEILH],g[b+S_CEILH]); let o=max(g[f+S_FLOORH],g[b+S_FLOORH]);
 g[G_OPENTOP]=t; g[G_OPENBOT]=o; g[G_LOWFLOOR]=min(g[f+S_FLOORH],g[b+S_FLOORH]); g[G_OPENRANGE]=t-o; }
fn cellof(x:i32,y:i32)->i32{
 let bx=(x-g[G_BMX])>>23u; let by=(y-g[G_BMY])>>23u;
 if(bx>=0&&by>=0&&bx<g[G_BMW]&&by<g[G_BMH]){ return BLINK+by*g[G_BMW]+bx; } return 0; }
fn set_pos(o:i32){
 let x=g[o+O_X]; let y=g[o+O_Y]; let s=g[point_sub(x,y)]; g[o+O_SECTOR]=s; let f=g[o+O_FLAGS];
 if((f&MF_not_in_sector_list)==0){ let n=g[s+S_THLIST]; g[o+O_SPREV]=0; g[o+O_SNEXT]=n; if(n!=0){ g[n+O_SPREV]=o; } g[s+S_THLIST]=o; }
 if((f&MF_not_in_blockmap)==0){ let c=cellof(x,y); g[o+O_BPREV]=0; g[o+O_BNEXT]=0;
  if(c!=0){ let n=g[c]; g[o+O_BNEXT]=n; if(n!=0){ g[n+O_BPREV]=o; } g[c]=o; } } }
fn unset_pos(o:i32){
 let f=g[o+O_FLAGS];
 if((f&MF_not_in_sector_list)==0){ let n=g[o+O_SNEXT]; let p=g[o+O_SPREV]; if(n!=0){ g[n+O_SPREV]=p; }
  if(p!=0){ g[p+O_SNEXT]=n; } else { g[g[o+O_SECTOR]+S_THLIST]=n; } }
 if((f&MF_not_in_blockmap)==0){ let n=g[o+O_BNEXT]; let p=g[o+O_BPREV]; if(n!=0){ g[n+O_BPREV]=p; }
  if(p!=0){ g[p+O_BNEXT]=n; } else { let c=cellof(g[o+O_X],g[o+O_Y]); if(c!=0){ g[c]=n; } } } }
// a new object or mover at the end of the order of creation
fn new_thinker()->i32{
 var o=0; let t=g[G_THTOP];
 if(t<MAXTH){ o=THK+t*THSZ; g[G_THTOP]=t+1; } else { o=g[G_THFREE]; g[G_THFREE]=g[o+O_NUM]; if(o==0||g[G_THFREE]==0){ g[G_ERR]=90; } }
 for(var i=0;i<THSZ;i++){ g[o+i]=0; }
 let l=g[G_THLAST]; g[o+O_PREV]=l; if(l!=0){ g[l+O_NEXT]=o; } else { g[G_THFIRST]=o; } g[G_THLAST]=o; return o; }
fn new_mover(k:i32,m0:i32,m1:i32,m2:i32,m3:i32,m4:i32,m5:i32,m6:i32,m7:i32)->i32{
 let o=new_thinker(); g[o]=k; g[o+M_0]=m0; g[o+M_1]=m1; g[o+M_2]=m2; g[o+M_3]=m3; g[o+M_4]=m4; g[o+M_5]=m5; g[o+M_6]=m6; g[o+M_7]=m7; return o; }
fn sside(x:i32,y:i32,lx:i32,ly:i32,dx:i32,dy:i32)->i32{
 if(dx==0){ if(x==lx){return 2;} return select(bi(dy<0),bi(dy>0),x<=lx); }
 if(dy==0){ if(x==ly){return 2;} return select(bi(dx>0),bi(dx<0),y<=ly); }
 let a=(dy>>16u)*((x-lx)>>16u); let b=((y-ly)>>16u)*(dx>>16u);
 if(b<a){return 0;} return select(1,2,a==b); }
fn next_crossing()->i32{ var b=MAXI; var r=0; let n=g[G_INTN]; for(var i=0;i<n;i++){ let f=g[INTC+i*4]; if(f<b){ b=f; r=INTC+i*4; } } if(b>FU){ return 0; } return r; }
fn over(c:i32,kind:i32,fr:i32){ // more than 130 crossings (chapter 05 section 14.2)
 let lo=(fr<<16u)>>16u; let hi=fr>>16u;
 switch(c){
  case 131:{ g[G_OPENBOT]=kind; }
  case 143:{ g[G_BULSLOPE]=kind; }
  case 145:{ g[PSTART+2]=lo; g[PSTART+3]=hi; g[PSTART+4]=kind; g[PSTART+5]=0; }
  case 146:{ g[PSTART+8]=lo; g[PSTART+9]=hi; g[PSTART+10]=kind; g[PSTART+11]=0; }
  case 147:{ g[PSTART+14]=lo; g[PSTART+15]=hi; g[PSTART+16]=kind; g[PSTART+17]=0; }
  case 148:{ g[G_BMW]=kind; }
  case 149:{ g[G_BMX]=fr; g[G_BMY]=kind; }
  case 150:{ g[G_BMH]=fr; }
  default:{} } }
fn turn_shot(m:i32,d:i32){ let a=g[m+O_ANG]+(d<<26u); g[m+O_ANG]=a; let s=g[g[m+O_TI]+I_SPEED]; g[m+O_MX]=fmul(s,fcos(a)); g[m+O_MY]=fmul(s,fsin(a)); }
fn exit_level(secret:i32){ g[G_SECRETEXIT]=select(0,1,secret!=0&&!(g[G_MODE]==MODE_DOOM2&&g[G_HASMAP31]==0)); g[G_ACTION]=GA_COMPLETED; }
