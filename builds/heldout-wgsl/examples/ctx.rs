// usage: ctx file.wgsl entry ngroups : runs an entry point against zeroed buffers and prints out[0..n]
fn main(){
 let a:Vec<String>=std::env::args().collect(); let s=std::fs::read_to_string(&a[1]).unwrap(); let n:u64=a[3].parse().unwrap();
 let inst=wgpu::Instance::new(&wgpu::InstanceDescriptor{backends:wgpu::Backends::VULKAN,..Default::default()});
 let ad=pollster::block_on(inst.request_adapter(&Default::default())).unwrap();
 let mut lim=wgpu::Limits::default(); lim.max_storage_buffer_binding_size=1<<27; lim.max_buffer_size=1<<28; lim.max_storage_buffers_per_shader_stage=12;
 let (d,q)=pollster::block_on(ad.request_device(&wgpu::DeviceDescriptor{required_limits:lim,..Default::default()})).unwrap();
 let bs:Vec<_>=(0..9).map(|_|d.create_buffer(&wgpu::BufferDescriptor{label:None,size:1<<24,usage:wgpu::BufferUsages::STORAGE|wgpu::BufferUsages::COPY_SRC,mapped_at_creation:false})).collect();
 let en:Vec<_>=(0..9).map(|i|wgpu::BindGroupLayoutEntry{binding:i,visibility:wgpu::ShaderStages::COMPUTE,count:None,ty:wgpu::BindingType::Buffer{ty:wgpu::BufferBindingType::Storage{read_only:i==7},has_dynamic_offset:false,min_binding_size:None}}).collect();
 let l=d.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor{label:None,entries:&en});
 let pl=d.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor{label:None,bind_group_layouts:&[&l],push_constant_ranges:&[]});
 let m=unsafe{d.create_shader_module_trusted(wgpu::ShaderModuleDescriptor{label:None,source:wgpu::ShaderSource::Wgsl(s.into())},wgpu::ShaderRuntimeChecks::unchecked())};
 let p=d.create_compute_pipeline(&wgpu::ComputePipelineDescriptor{label:None,layout:Some(&pl),module:&m,entry_point:Some(&a[2]),compilation_options:Default::default(),cache:None});
 let be:Vec<_>=bs.iter().enumerate().map(|(i,b)|wgpu::BindGroupEntry{binding:i as u32,resource:b.as_entire_binding()}).collect();
 let g=d.create_bind_group(&wgpu::BindGroupDescriptor{label:None,layout:&l,entries:&be});
 let r=d.create_buffer(&wgpu::BufferDescriptor{label:None,size:n*4,usage:wgpu::BufferUsages::MAP_READ|wgpu::BufferUsages::COPY_DST,mapped_at_creation:false});
 let mut e=d.create_command_encoder(&Default::default());
 {let mut c=e.begin_compute_pass(&Default::default());c.set_pipeline(&p);c.set_bind_group(0,&g,&[]);c.dispatch_workgroups(1,1,1);}
 e.copy_buffer_to_buffer(&bs[8],0,&r,0,n*4);q.submit([e.finish()]);
 r.slice(..).map_async(wgpu::MapMode::Read,|_|{});d.poll(wgpu::PollType::Wait).unwrap();
 let x=r.slice(..).get_mapped_range();let x:&[i32]=bytemuck::cast_slice(&x); println!("{:?}",x);
}
