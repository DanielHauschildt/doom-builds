const FB:i32=i32(2024607);
const G_AMCHEAT:i32=i32(58438);
const G_AMGNX:i32=i32(58443);
const G_AMGNY:i32=i32(58444);
const G_AMGX:i32=i32(58446);
const G_AMGY:i32=i32(58447);
const G_AMH:i32=i32(58448);
const G_AMMODE:i32=i32(58458);
const G_AMPL:i32=i32(58465);
const G_AMPOW:i32=i32(58466);
const G_AMSCALE:i32=i32(58467);
const G_AMW:i32=i32(58469);
const G_AMX:i32=i32(58470);
const G_AMY:i32=i32(58473);
const G_CONSOLE:i32=i32(58510);
const G_DEATHMATCH:i32=i32(58525);
const G_DEMOPLAY:i32=i32(58539);
const G_NETGAME:i32=i32(58635);
const G_NLINE:i32=i32(58639);
const G_PARDONE:i32=i32(58683);
const G_PC:i32=i32(58685);
const G_THTOP:i32=i32(58757);
const K_OBJ:i32=i32(1);
const LIN:i32=i32(3452612);
const LSZ:i32=i32(24);
const L_BACK:i32=i32(17);
const L_FLAGS:i32=i32(6);
const L_FRONT:i32=i32(16);
const L_SPECIAL:i32=i32(7);
const L_V1X:i32=i32(0);
const L_V1Y:i32=i32(1);
const L_V2X:i32=i32(2);
const L_V2Y:i32=i32(3);
const MF_not_in_sector_list:i32=i32(8);
const O_ANG:i32=i32(6);
const O_FLAGS:i32=i32(19);
const O_X:i32=i32(3);
const O_Y:i32=i32(4);
const PLR:i32=i32(87948);
const PLSZ:i32=i32(128);
const PL_IN:i32=i32(72);
const PL_MO:i32=i32(0);
const PL_POWER:i32=i32(14);
const PMAP:i32=i32(2280607);
const P_WAM:i32=i32(40);
const SINT:i32=i32(4224);
const S_CEILH:i32=i32(1);
const S_FLOORH:i32=i32(0);
const THK:i32=i32(4153156);
const THSZ:i32=i32(48);
const T_AMOBJ:i32=i32(56459);
const T_AMPCOL:i32=i32(56471);
const T_ARROW:i32=i32(56367);
const T_ARROW2:i32=i32(56395);

@group(0) @binding(0) var<storage,read_write> h:array<atomic<i32>>;
fn G(i:i32)->i32{ return atomicLoad(&h[i]); }
fn mul(a:i32,b:i32)->i32{ let ah=a>>16u; let bh=b>>16u; let al=a&0xffff; let bl=b&0xffff; return ((ah*bh)<<16u)+ah*bl+bh*al+i32((u32(al)*u32(bl))>>16u); }
fn sn(a:i32)->i32{ return G(SINT+i32(u32(a)>>19u)); } fn cs(a:i32)->i32{ return G(SINT+2048+i32(u32(a)>>19u)); }
fn col(x:i32,s:i32)->i32{ return mul(x-G(G_AMX),s)>>16u; }
fn plot(x:i32,y:i32,v:i32){ if(x>=0&&x<320&&y>=0&&y<168){ let o=atomicMax(&h[PMAP+y*320+x],v); } }
fn line(x1:i32,y1:i32,x2:i32,y2:i32,v:i32){ let l=G(G_AMX); let b=G(G_AMY); let r=l+G(G_AMW); let t=b+G(G_AMH);
 if((y1>t&&y2>t)||(y1<b&&y2<b)||(x1<l&&x2<l)||(x1>r&&x2>r)){ return; } let s=G(G_AMSCALE); var ax=mul(x1-l,s)>>16u; var ay=168-(mul(y1-b,s)>>16u); var bx=mul(x2-l,s)>>16u; var by=168-(mul(y2-b,s)>>16u);
 for(var n=0;n<20;n++){ if((ay<0&&by<0)||(ay>=168&&by>=168)||(ax<0&&bx<0)||(ax>=320&&bx>=320)){ return; } let oa=ay<0||ay>=168||ax<0||ax>=320; let ob=by<0||by>=168||bx<0||bx>=320; if(!oa&&!ob){ break; }
  var px=bx; var py=by; if(oa){ px=ax; py=ay; } var nx=0; var ny=0;
  if(py<0){ nx=ax+((bx-ax)*ay)/(ay-by); ny=0; } else if(py>=168){ nx=ax+((bx-ax)*(ay-168))/(ay-by); ny=167; } else if(px>=320){ ny=ay+((by-ay)*(319-ax))/(bx-ax); nx=319; } else { ny=ay+((by-ay)*(0-ax))/(bx-ax); nx=0; }
  if(oa){ ax=nx; ay=ny; } else { bx=nx; by=ny; } }
 let a=2*abs(bx-ax); let c=2*abs(by-ay); let dx=select(1,-1,bx<ax); let dy=select(1,-1,by<ay); var x=ax; var y=ay;
 if(a>c){ var d=c-a/2; for(var n=0;n<400;n++){ plot(x,y,v); if(x==bx){ return; } if(d>=0){ y+=dy; d-=a; } x+=dx; d+=c; } } else { var d=a-c/2; for(var n=0;n<400;n++){ plot(x,y,v); if(y==by){ return; } if(d>=0){ x+=dx; d-=c; } y+=dy; d+=a; } } }
fn shape(base:i32,n:i32,scale:i32,ang:i32,x:i32,y:i32,v:i32){ let s=sn(ang); let c=cs(ang); for(var i=0;i<n;i++){ var p:array<i32,4>; for(var k=0;k<4;k+=2){ var a=G(base+i*4+k); var b=G(base+i*4+k+1); if(ang!=0){ let t=mul(a,c)-mul(b,s); b=mul(a,s)+mul(b,c); a=t; } p[k]=a+x; p[k+1]=b+y; } line(p[0],p[1],p[2],p[3],v); } }
@compute @workgroup_size(32) fn main(@builtin(global_invocation_id) id:vec3<u32>){
 if(G(G_PC)!=P_WAM){ return; } let i=i32(id.x); let mode=G(G_AMMODE); if(i==0){ atomicStore(&h[G_PARDONE],1); }
 if(mode==0){ for(var k=i;k<53760;k+=8192){ atomicStore(&h[PMAP+k],0); } return; }
 if(mode==2){ for(var k=i;k<53760;k+=8192){ atomicStore(&h[FB+k],G(PMAP+k)&255); atomicStore(&h[PMAP+k],0); } return; }
 if(i<400){ let gx=G(G_AMGNX); let gy=G(G_AMGNY); let y0=G(G_AMY); let x0=G(G_AMX); if(i<min(gx,200)){ let x=G(G_AMGX)+i*(128*65536); line(x,y0,x,y0+G(G_AMH),(1+i)*256+104); } if(i>=200&&i-200<gy){ let y=G(G_AMGY)+(i-200)*(128*65536); line(x0,y,x0+G(G_AMW),y,(1+i)*256+104); } }
 let ch=G(G_AMCHEAT);
 if(i<G(G_NLINE)){ let l=LIN+i*LSZ; let f=G(l+L_FLAGS); var c=0; let fr=G(l+L_FRONT); let bk=G(l+L_BACK); let seen=ch!=0||(f&256)!=0;
  if(ch==0&&(f&128)!=0){ } else if(!seen){ if(G(G_AMPOW)!=0){ c=99; } } else if(bk==0){ c=176; } else if(G(l+L_SPECIAL)==39){ c=184; } else if((f&32)!=0){ c=176; } else if(G(fr+S_FLOORH)!=G(bk+S_FLOORH)){ c=64; } else if(G(fr+S_CEILH)!=G(bk+S_CEILH)){ c=231; } else if(ch!=0){ c=96; }
  if(c!=0){ line(G(l+L_V1X),G(l+L_V1Y),G(l+L_V2X),G(l+L_V2Y),(1000+i)*256+c); } }
 if(i<4){ var p=PLR+i*PLSZ; let net=G(G_NETGAME)!=0; if(net&&G(p+PL_IN)!=0&&!(G(G_DEATHMATCH)!=0&&G(G_DEMOPLAY)==0&&i!=G(G_CONSOLE))){ let m=G(p+PL_MO); let c=select(G(T_AMPCOL+i),246,G(p+PL_POWER+2)!=0); shape(T_ARROW,7,0,G(m+O_ANG),G(m+O_X),G(m+O_Y),(20000+i)*256+c); }
  if(!net&&i==0){ p=G(G_AMPL); let m=G(p+PL_MO); shape(select(T_ARROW,T_ARROW2,ch!=0),select(7,16,ch!=0),0,G(m+O_ANG),G(m+O_X),G(m+O_Y),20000*256+209); } }
 if(ch==2){ let top=G(G_THTOP); for(var k=i;k<top;k+=8192){ let o=THK+k*THSZ; if(G(o)==K_OBJ&&(G(o+O_FLAGS)&MF_not_in_sector_list)==0){ shape(T_AMOBJ,3,0,G(o+O_ANG),G(o+O_X),G(o+O_Y),30000*256+112); } } }
}
