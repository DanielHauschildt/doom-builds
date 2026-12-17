// Helpers of the sequential part of the 3D view (chapter 09 sections 3 to 5).
fn nsd(n:i32,x:i32,y:i32)->i32{ let lx=g[n]; let ly=g[n+1]; let dx=g[n+2]; let dy=g[n+3];
 if(dx==0){ return select(bi(dy<0),bi(dy>0),x<=lx); } if(dy==0){ return select(bi(dx>0),bi(dx<0),y<=ly); }
 let ox=x-lx; let oy=y-ly; if((dx^dy^ox^oy)<0){ return bi((dy^ox)<0); } return bi(fmul(oy,dx>>16u)>=fmul(dy>>16u,ox)); }
var<private> vc1:i32; var<private> vc2:i32;
// columns between two directions: 0 none, 1 vc1..vc2, 2 half a turn or more
fn cols(b:i32,c:i32)->i32{ let sp=u32(b-c); if(sp>=0x80000000u){ return 2; } let E=g[XVA]; var l=b-g[G_VIEWANG]; var r=c-g[G_VIEWANG]; let e2=u32(E)*2u;
 let tl=u32(l+E); if(tl>e2){ if(tl-e2>=sp){ return 0; } l=E; } let tr=u32(E-r); if(tr>e2){ if(tr-e2>=sp){ return 0; } r=-E; }
 vc1=g[VXA+i32(u32(l+0x40000000)>>19u)]; vc2=g[VXA+i32(u32(r+0x40000000)>>19u)]-1; return bi(vc1<=vc2); }
fn bits(w:i32,x1:i32,x2:i32)->u32{ let lo=max(x1-w*32,0); let hi=min(x2-w*32,31); if(lo>hi){ return 0u; } return (0xffffffffu>>u32(31-hi))&(0xffffffffu<<u32(lo)); }
fn closed(x:i32)->bool{ if(x<0||x>=g[G_COLS]){ return true; } return ((u32(g[CLO+(x>>5u)])>>u32(x&31))&1u)!=0u; }
fn pdist(dx:i32,dy:i32)->i32{ let a=abs(dx); let b=abs(dy); let h=max(a,b); let l=min(a,b); if(h==0){ return 0; } return fdiv(h,fsin(g[ATANT+(fdiv(l,h)>>5u)]+0x40000000)); }
var<private> sgD:i32; var<private> sgn:i32;
fn tscale(x:i32)->i32{ let a=g[XVA+x]; let p=fmul(FU*g[G_CX],fsin(0x40000000+g[G_VIEWANG]+a-sgn))*g[G_DD]; let w=fmul(sgD,fsin(0x40000000+a)); if(w>(p>>16u)){ return clamp(fdiv(p,w),256,64*FU); } return 64*FU; }
// surface with these properties (section 6.1)
fn surface(h0:i32,pic:i32,l0:i32)->i32{ var h=h0; var l=l0; let sky=pic==g[G_SKYFLAT]; if(sky){ h=0; l=0; } var k=(((h>>16u)*31+pic)*31+l)&255;
 loop{ let e=g[PHT+k]; if(e==0){ break; } let q=PLN+(e-1)*PLNSZ; if(g[q]==h&&g[q+1]==pic&&g[q+2]==l){ return e-1; } k=(k+1)&255; }
 let n=newsurf(h,pic,l); g[PHT+k]=n+1; return n; }
fn newsurf(h:i32,pic:i32,l:i32)->i32{ let n=g[G_NPLN]; if(n>=128){ fatal(40); return 0; } g[G_NPLN]=n+1; let q=PLN+n*PLNSZ; g[q]=h; g[q+1]=pic; g[q+2]=l; g[q+3]=bi(pic==g[G_SKYFLAT]); g[q+4]=g[LDIR+(g[G_FLATBASE]+g[FLATANIM+pic])*4]; g[q+5]=clamp((l>>4u)+g[G_XLIGHT],0,15); for(var i=0;i<10;i++){ g[PMSK+n*10+i]=0; } return n; }
// one object or weapon picture; sc column scale, i step, q side distance; false if outside
fn vis(v:i32,lump:i32,q:i32,a:i32,i:i32,top:i32)->bool{ let p=g[LDIR+(lump&0xffff)*4]; let w=ws(p); let t=q-ws(p+4)*FU; let mid=FU*g[G_CX]; let x1=(mid+fmul(t,a))>>16u; if(x1>g[G_COLS]){ return false; } let x2=((mid+fmul(t+w*FU,a))>>16u)-1; if(x2<0){ return false; }
 g[v]=x1; g[v+1]=x2; g[v+2]=a*g[G_DD]; g[v+3]=i; g[v+4]=top+ws(p+6)*FU; g[v+5]=g[v+4]-g[G_VIEWZ]; g[v+6]=i/g[G_DD]; g[v+7]=p; g[v+13]=lump>>16u; g[v+14]=w; g[v+15]=p+g[LDIR+(lump&0xffff)*4+1]; return true; }
fn obj_light(q:i32,j:i32)->i32{ return clamp(60-4*q-(160*j)/g[G_VW],0,31); }
fn ctz(v:u32)->i32{ return i32(countTrailingZeros(v)); }
