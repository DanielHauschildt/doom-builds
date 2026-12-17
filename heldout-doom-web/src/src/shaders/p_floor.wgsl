// One invocation per view row: floors and ceilings, run by run (chapter 09 section 6.2).
fn pack2(a:i32,b:i32)->u32{ return (u32(a>>6u)<<16u)+(u32(b>>6u)&0xffffu); }
@compute @workgroup_size(8) fn main(@builtin(global_invocation_id) id:vec3<u32>){
 if(g[G_PC]!=P_WFLOOR){ return; } let y=i32(id.x); if(y==0){ g[G_PARDONE]=1; } if(y>=g[G_VH]){ return; }
 let W=g[G_COLS]; let d=g[G_DD]; let fb=FB+(g[G_VT]+y)*320+g[G_VL]; let pm=PMAP+y*320; let va=g[G_VIEWANG]; let ex=g[G_VIEWX]; let ey=g[G_VIEWY]; let ysl=g[YSL+y]; let fx=g[G_FIXMAP];
 let bc=fdiv(fcos(va-0x40000000),FU*g[G_CX]); let bs=-fdiv(fsin(va-0x40000000),FU*g[G_CX]);
 var prev=0; var N=0u; var st=0u; var src=0; var cb=0;
 for(var x=0;x<W;x++){ let p=g[pm+x]; if(p==0){ prev=0; continue; } g[pm+x]=0;
  if(p!=prev){ prev=p; let q=PLN+(p-1)*PLNSZ; let t=fmul(abs(g[q]-g[G_VIEWZ]),ysl); let a=g[XVA+x]; let l=fmul(t,g[DSC+x]); let px=ex+fmul(fcos(va+a),l); let py=-ey-fmul(fsin(va+a),l);
   N=pack2(px,py); st=pack2(fmul(t,bc),fmul(t,bs)); src=g[q+4]; let j=i32(min(u32(t)>>20u,127u)); var li=clamp(60-4*g[q+5]-80/(j+1),0,31); if(fx!=0){ li=fx; } cb=g[G_CMAP]+li*256; }
  let c=wb(cb+wb(src+i32(((N>>4u)&4032u)+(N>>26u)))); let i=fb+x*d; g[i]=c; if(d==2){ g[i+1]=c; } N+=st; }
}
