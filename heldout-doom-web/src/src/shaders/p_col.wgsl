// One invocation per view column: which rows every stretch leaves free (chapter 09 section 5.4), in which columns it adds
// floor and ceiling; also the order of the objects (section 9.2), one invocation per object.
var<workgroup> m:array<atomic<u32>,512>;
@compute @workgroup_size(32) fn main(@builtin(global_invocation_id) id:vec3<u32>,@builtin(local_invocation_id) li:vec3<u32>,@builtin(workgroup_id) wg:vec3<u32>){
 let on=g[G_PC]==P_WCOL; let x=i32(id.x); if(on&&x==0){ g[G_PARDONE]=1; } let n=select(0,g[G_NST],on);
 if(on&&x<g[G_COLS]){ var U=-1; let H=g[G_VH]; var L=H; var c=0;
  for(var s=0;s<n;s++){ let r=RST+s*RSTSZ; let xx=g[r]; let x1=xx&0xffff; if(x<x1||x>(xx>>16u)){ continue; } let o=rows(r,x-x1,U,L); U=o.u2; L=o.l2; let f=g[r+3];
   if(o.c0<=o.c1){ atomicOr(&m[s*2],1u<<li.x); } if(o.f0<=o.f1){ atomicOr(&m[s*2+1],1u<<li.x); }
   let q=COLL+x*512+c*2; g[q]=s; g[q+1]=(select(U,H,(f&2048)!=0)&0xffff)|(select(L,-1,(f&1024)!=0)<<16u); c+=1; }
  g[COLN+x]=c; }
 if(on&&x<g[G_NVIS]){ let me=g[VIS+x*VISSZ+2]; var k=0; for(var i=0;i<g[G_NVIS];i++){ let o=g[VIS+i*VISSZ+2]; if(o<me||(o==me&&i<x)){ k+=1; } } g[VORD+k]=x; }
 workgroupBarrier();
 for(var s=i32(li.x);s<n;s+=32){ g[SMSK+s*20+i32(wg.x)]=i32(atomicLoad(&m[s*2])); g[SMSK+s*20+10+i32(wg.x)]=i32(atomicLoad(&m[s*2+1])); }
}
