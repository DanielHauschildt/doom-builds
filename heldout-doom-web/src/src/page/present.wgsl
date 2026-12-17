// Shows PRES on the canvas: 320 x 200 stretched to the canvas, with soft edges only where a picture element doesn't end at a pixel.
@group(0) @binding(0) var<storage,read> g:array<i32>;
struct V{ @builtin(position) p:vec4f, @location(0) uv:vec2f }
@vertex fn vs(@builtin(vertex_index) i:u32)->V{ let q=vec2f(f32((i<<1u)&2u),f32(i&2u)); return V(vec4f(q.x*2.-1.,1.-q.y*2.,0.,1.),q); }
fn px(x:i32,y:i32)->vec3f{ return unpack4x8unorm(bitcast<u32>(g[PRES+clamp(y,0,199)*320+clamp(x,0,319)])).rgb; }
@fragment fn fs(v:V)->@location(0) vec4f{ let s=v.uv*vec2f(320.,200.); let w=max(fwidth(s),vec2f(1e-4)); let k=floor(s-.5); let c=k+.5; let f=clamp((s-c-.5)/w+.5,vec2f(0.),vec2f(1.)); let i=vec2i(k);
 return vec4f(mix(mix(px(i.x,i.y),px(i.x+1,i.y),f.x),mix(px(i.x,i.y+1),px(i.x+1,i.y+1),f.x),f.y),1.); }
