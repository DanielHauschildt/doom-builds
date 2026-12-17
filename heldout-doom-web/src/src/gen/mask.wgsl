const ATANT:i32=i32(14464);
const COLL:i32=i32(2367730);
const COLN:i32=i32(2531570);
const FB:i32=i32(2024607);
const FZC:i32=i32(2531890);
const G_CMAP:i32=i32(58506);
const G_COLS:i32=i32(58509);
const G_CYM:i32=i32(58522);
const G_DD:i32=i32(58524);
const G_NPSP:i32=i32(58652);
const G_NVIS:i32=i32(58665);
const G_PARDONE:i32=i32(58683);
const G_PC:i32=i32(58685);
const G_RMODE:i32=i32(58700);
const G_VH:i32=i32(58792);
const G_VL:i32=i32(58800);
const G_VT:i32=i32(58803);
const G_VW:i32=i32(58804);
const P_WMASK:i32=i32(395);
const RST:i32=i32(2352114);
const RSTSZ:i32=i32(32);
const SG_V1X:i32=i32(0);
const SG_V1Y:i32=i32(1);
const SG_V2X:i32=i32(2);
const SG_V2Y:i32=i32(3);
const SINT:i32=i32(4224);
const TANT:i32=i32(128);
const TCOL:i32=i32(158092);
const TCOMP:i32=i32(478092);
const TEXD:i32=i32(117132);
const TEXSZ:i32=i32(12);
const T_FUZZ:i32=i32(56971);
const VIS:i32=i32(2365426);
const VISSZ:i32=i32(16);
const VORD:i32=i32(2367602);
const XVA:i32=i32(2348703);

@group(0) @binding(0) var<storage,read_write> g:array<i32>;
@group(0) @binding(1) var<storage,read> wad:array<u32>;
const FU=65536; const MAXI=2147483647; const MINI=i32(-2147483648);
fn fmul(a:i32,b:i32)->i32{
 let ah=a>>16u; let bh=b>>16u; let al=a&0xffff; let bl=b&0xffff;
 return ((ah*bh)<<16u)+ah*bl+bh*al+i32((u32(al)*u32(bl))>>16u); }
fn fdiv(a:i32,b:i32)->i32{
 if((abs(a)>>14u)>=abs(b)){ return select(MAXI,MINI,(a^b)<0); }
 let ua=u32(abs(a)); let ub=u32(abs(b));
 let q1=ua/ub; let s=countLeadingZeros(ub); let d=ub<<s; let n=(ua-q1*ub)<<s;
 let d1=d>>16u; let d0=d&0xffffu; var q=n/d1; var r=n-q*d1;
 if(q>=65536u||q*d0>(r<<16u)){ q-=1u; r+=d1; if(r<65536u&&(q>=65536u||q*d0>(r<<16u))){ q-=1u; } }
 let v=i32((q1<<16u)+q); return select(v,-v,(a^b)<0); }
fn wb(p:i32)->i32{ return i32((wad[u32(p)>>2u]>>((u32(p)&3u)*8u))&255u); }
fn ws(p:i32)->i32{ return wb(p)|((wb(p+1)<<24u)>>16u); }
fn wi(p:i32)->i32{ let s=(u32(p)&3u)*8u; let a=wad[u32(p)>>2u]; if(s==0u){return i32(a);} return i32((a>>s)|(wad[(u32(p)>>2u)+1u]<<(32u-s))); }
fn gb(p:i32)->i32{ return (g[p>>2u]>>(u32(p&3)*8u))&255; }
fn gbset(p:i32,v:i32){ let s=u32(p&3)*8u; g[p>>2u]=(g[p>>2u]&~(255<<s))|((v&255)<<s); }
fn fsin(a:i32)->i32{ return g[SINT+i32(u32(a)>>19u)]; }
fn fcos(a:i32)->i32{ return g[SINT+2048+i32(u32(a)>>19u)]; }
fn adist(dx:i32,dy:i32)->i32{ let a=abs(dx); let b=abs(dy); return a+b-(min(a,b)>>1u); }
fn p2a(dx:i32,dy:i32)->i32{
 if(dx==0&&dy==0){return 0;}
 let ax=abs(dx); let ay=abs(dy); let xl=ax>ay;
 let num=u32(select(ax,ay,xl)); let den=u32(select(ay,ax,xl));
 var i=2048u; if(den>=512u){ i=min((num<<3u)/(den>>8u),2048u); }
 let p=g[ATANT+i32(i)];
 if(dx>=0){ if(dy>=0){ return select(0x3fffffff-p,p,xl); } return select(i32(0xc0000000u)+p,-p,xl); }
 if(dy>=0){ return select(0x40000000+p,0x7fffffff-p,xl); }
 return select(i32(0xbfffffffu)-p,MINI+p,xl); }
fn bi(c:bool)->i32{ return select(0,1,c); }
fn swapcase2(a:i32)->i32{ var r=0; for(var i=0u;i<32u;i+=8u){ var c=(a>>i)&255; if(c>=97&&c<=122){c-=32;} r|=c<<i; } return r; }
fn cm(light:i32,c:i32)->i32{ return wb(g[G_CMAP]+light*256+c); }
fn colb(p:i32,comp:bool,e:i32)->i32{ if(comp){ return gb(p); } if(p>=e){ return 0; } return wb(p); }
fn wall_light(s:i32,q:i32)->i32{ if(q<0){ return -1-q; } let j=min(i32(u32(s)>>12u),47); return clamp(60-4*q-(160*j)/g[G_VW],0,31); }
var<private> fzn:i32; var<private> fb:i32; var<private> D:i32; var<private> H:i32; var<private> my:i32; var<private> counting:bool;
fn posts(src:i32,comp:bool,e:i32,S:i32,T:i32,v:i32,U:i32,L:i32,light:i32,tr:i32){
 var p=src; var gd=0; let t0=FU*my-fmul(T,S); let cb=g[G_CMAP]+light*256; let sh=light<0; let cb6=g[G_CMAP]+6*256;
 loop{ if(gd>255||p>=e){ break; } gd+=1; let top=colb(p,comp,e); if(top==255){ break; } let n=colb(p+1,comp,e); let b=t0+S*top; var y0=max((b+65535)>>16u,U+1); var y1=min((b+S*n-1)>>16u,L-1);
  if(y0<=y1){ if(sh){ y0=max(y0,1); y1=min(y1,H-2); if(y0<=y1){ if(counting){ fzn+=y1-y0+1; } else { for(var y=y0;y<=y1;y++){ let dl=select(-320,320,g[T_FUZZ+fzn%50]!=0); fzn+=1; for(var k=0;k<D;k++){ let i=fb+y*320+k; g[i]=wb(cb6+g[i+dl]); } } } } }
   else if(!counting){ y0=max(y0,0); y1=min(y1,H-1); var f=T-FU*top+(y0-my)*v; for(var y=y0;y<=y1;y++){ var k=f>>16u; if(tr==0){ k&=127; } var c=colb(p+3+k,comp,e); if(tr!=0&&c>=112&&c<128){ c+=tr; } c=wb(cb+c); let i=fb+y*320; g[i]=c; if(D==2){ g[i+1]=c; } f+=v; } } }
  p+=n+4; } }
fn masked(r:i32,k:i32,x:i32,lim:i32){ if(counting){ return; } let S=g[r+1]+k*g[r+2]; let tc=(((g[r+15]-fmul(g[TANT+i32(u32(g[r+17]+g[XVA+x])>>19u)],g[r+16]))>>16u)<<16u)>>16u; if(tc==32767){ return; }
 let q=TEXD+g[r+25]*TEXSZ; let c=TCOL+(g[q+6]+(tc&g[q+7]))*2; let a=g[c]; let p=(a&MAXI)-3; if(a<0&&p<(TCOMP+g[q+8])*4){ return; }
 posts(p,(a<0),g[c+1],S,g[r+26],i32(0xffffffffu/u32(S)),(lim<<16u)>>16u,lim>>16u,wall_light(S,g[r+18]),0); }
fn sprite(v:i32,x:i32,U:i32,L:i32){ let i=g[v+3]; let dx=x-g[v]; var f=dx*i; if(g[v+13]!=0){ f=g[v+14]*FU-1-dx*i; } let c=clamp(f>>16u,0,g[v+14]-1); let l=g[v+7];
 posts(l+wi(l+8+c*4),false,g[v+15],g[v+2],g[v+5],g[v+6],U,L,g[v+8],g[v+9]); }
@compute @workgroup_size(8) fn main(@builtin(global_invocation_id) id:vec3<u32>){
 if(g[G_PC]!=P_WMASK){ return; } let x=i32(id.x); if(x==0){ g[G_PARDONE]=1; } if(x>=g[G_COLS]){ return; }
 D=g[G_DD]; H=g[G_VH]; my=g[G_CYM]; fb=FB+g[G_VT]*320+g[G_VL]+x*D; counting=g[G_RMODE]==1; let n=g[COLN+x]; let nv=g[G_NVIS]; let np=g[G_NPSP]; let cl=COLL+x*512;
 var done:array<u32,8>; var fz=0;
 for(var i=0;i<nv;i++){ let s=g[VORD+i]; let v=VIS+s*VISSZ; if(x<g[v]||x>g[v+1]){ continue; } let sh=g[v+8]<0; if(counting&&!sh){ continue; }
  var U=-2; var L=-2; let sc=g[v+2];
  for(var k=n-1;k>=0;k--){ let si=g[cl+k*2]; let r=RST+si*RSTSZ; let f=g[r+3]; if((f&(128|256|512))==0){ continue; } let lim=g[cl+k*2+1];
   if(g[r+27]<sc||(g[r+28]<sc&&front(r,g[v+10],g[v+11]))){ if((f&128)!=0&&(done[k>>5u]&(1u<<u32(k&31)))==0u){ done[k>>5u]|=1u<<u32(k&31); masked(r,x-(g[r]&0xffff),x,lim); } continue; }
   if((f&256)!=0&&L==-2&&g[v+12]<g[r+23]){ L=lim>>16u; } if((f&512)!=0&&U==-2&&g[v+4]>g[r+24]){ U=(lim<<16u)>>16u; } }
  if(U==-2){ U=-1; } if(L==-2){ L=H; } if(sh){ fzn=select(g[FZC+s*320+x],0,counting); } sprite(v,x,U,L); if(sh&&counting){ g[FZC+s*320+x]=fzn; } }
 for(var k=n-1;k>=0;k--){ let r=RST+g[cl+k*2]*RSTSZ; if((g[r+3]&128)!=0&&(done[k>>5u]&(1u<<u32(k&31)))==0u){ masked(r,x-(g[r]&0xffff),x,g[cl+k*2+1]); } }
 for(var i=0;i<np;i++){ let s=128+i; let v=VIS+s*VISSZ; let sh=g[v+8]<0; if(x<g[v]||x>g[v+1]||(counting&&!sh)){ if(counting&&sh){ g[FZC+s*320+x]=0; } continue; } if(sh){ fzn=select(g[FZC+s*320+x],0,counting); } sprite(v,x,-1,H); if(sh&&counting){ g[FZC+s*320+x]=fzn; } }
}
fn front(r:i32,x:i32,y:i32)->bool{ let s=g[r+14]; let lx=g[s+SG_V1X]; let ly=g[s+SG_V1Y]; let dx=g[s+SG_V2X]-lx; let dy=g[s+SG_V2Y]-ly;
 if(dx==0){ return !select((dy<0),(dy>0),x<=lx); } if(dy==0){ return !select((dx>0),(dx<0),y<=ly); } let ox=x-lx; let oy=y-ly; if((dx^dy^ox^oy)<0){ return !((dy^ox)<0); } return !(fmul(oy,dx>>16u)>=fmul(dy>>16u,ox)); }
