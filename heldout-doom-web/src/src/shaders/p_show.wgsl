// The finished picture (page and script mode): copied to PRES with its real colors, so the host can show it at any time.
@compute @workgroup_size(64) fn main(@builtin(global_invocation_id) id:vec3<u32>){
 let i=i32(id.x); if(g[G_PC]!=P_WSHOW||i>=64000){ return; } if(i==0){ g[G_PARDONE]=1; } g[PRES+i]=g[PALRGB+g[g[G_SHOWADR]+i]]|i32(0xff000000u); }
