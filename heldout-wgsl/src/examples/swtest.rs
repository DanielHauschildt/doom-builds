// Regression test: does the driver evaluate evwalk()/evuse() exactly as written?
use wgpu::util::DeviceExt;
fn main(){
 let src=std::fs::read_to_string("wgsl/14_spec.wgsl").unwrap();
 let mut s=String::from("@group(0) @binding(0) var<storage,read_write> o: array<i32>;\n");
 for l in src.lines(){ if l.starts_with("const "){s+=l;s+="\n";} }
 for f in ["fn evwalk","fn evuse"]{ let a=src.find(f).unwrap(); let b=a+src[a..].find("\n}\n").unwrap()+3; s+=&src[a..b]; }
 s+="@compute @workgroup_size(1) fn m(){ for(var i=0;i<142;i++){ let s=o[i*8]; let a=evwalk(s); let b=evuse(s); o[i*8+1]=a.x;o[i*8+2]=a.y;o[i*8+3]=a.z;o[i*8+4]=b.x;o[i*8+5]=b.y;o[i*8+6]=b.z; } }";
 let inst=wgpu::Instance::new(&wgpu::InstanceDescriptor{backends:wgpu::Backends::VULKAN,..Default::default()});
 let ad=pollster::block_on(inst.request_adapter(&Default::default())).unwrap();
 let (d,q)=pollster::block_on(ad.request_device(&Default::default())).unwrap();
 let mut v=vec![0i32;142*8]; for i in 0..142{v[i*8]=i as i32;}
 let b=d.create_buffer_init(&wgpu::util::BufferInitDescriptor{label:None,contents:bytemuck::cast_slice(&v),usage:wgpu::BufferUsages::STORAGE|wgpu::BufferUsages::COPY_SRC});
 let r=d.create_buffer(&wgpu::BufferDescriptor{label:None,size:142*32,usage:wgpu::BufferUsages::MAP_READ|wgpu::BufferUsages::COPY_DST,mapped_at_creation:false});
 let m=d.create_shader_module(wgpu::ShaderModuleDescriptor{label:None,source:wgpu::ShaderSource::Wgsl(s.into())});
 let p=d.create_compute_pipeline(&wgpu::ComputePipelineDescriptor{label:None,layout:None,module:&m,entry_point:Some("m"),compilation_options:Default::default(),cache:None});
 let g=d.create_bind_group(&wgpu::BindGroupDescriptor{label:None,layout:&p.get_bind_group_layout(0),entries:&[wgpu::BindGroupEntry{binding:0,resource:b.as_entire_binding()}]});
 let mut e=d.create_command_encoder(&Default::default());
 {let mut c=e.begin_compute_pass(&Default::default());c.set_pipeline(&p);c.set_bind_group(0,&g,&[]);c.dispatch_workgroups(1,1,1);}
 e.copy_buffer_to_buffer(&b,0,&r,0,142*32);q.submit([e.finish()]);
 r.slice(..).map_async(wgpu::MapMode::Read,|_|{});d.poll(wgpu::PollType::Wait).unwrap();
 let x=r.slice(..).get_mapped_range();let x:&[i32]=bytemuck::cast_slice(&x);
 for i in 0..142{ println!("{} {:?} {:?}",x[i*8],&x[i*8+1..i*8+4],&x[i*8+4..i*8+7]); }
}
