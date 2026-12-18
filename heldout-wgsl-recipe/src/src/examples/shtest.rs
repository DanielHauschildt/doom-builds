// development experiment: compile a WGSL compute shader and time pipeline creation and one dispatch
use std::time::Instant;
fn main() {
    let src = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    let inst = wgpu::Instance::new(&wgpu::InstanceDescriptor { backends: wgpu::Backends::all(), ..Default::default() });
    let adapter = pollster::block_on(inst.request_adapter(&wgpu::RequestAdapterOptions::default())).unwrap();
    let (dev, queue) = pollster::block_on(adapter.request_device(&Default::default())).unwrap();
    let buf = dev.create_buffer(&wgpu::BufferDescriptor { label: None, size: 1 << 20, usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC, mapped_at_creation: false });
    let t = Instant::now();
    let m = unsafe { dev.create_shader_module_trusted(wgpu::ShaderModuleDescriptor { label: None, source: wgpu::ShaderSource::Wgsl(src.into()) }, wgpu::ShaderRuntimeChecks::unchecked()) };
    let p = dev.create_compute_pipeline(&wgpu::ComputePipelineDescriptor { label: None, layout: None, module: &m, entry_point: Some("main"), compilation_options: Default::default(), cache: None });
    println!("build {:?}", t.elapsed());
    let bg = dev.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &p.get_bind_group_layout(0), entries: &[wgpu::BindGroupEntry { binding: 0, resource: buf.as_entire_binding() }] });
    for k in 0..3 {
        let t = Instant::now();
        let mut e = dev.create_command_encoder(&Default::default());
        { let mut c = e.begin_compute_pass(&Default::default()); c.set_pipeline(&p); c.set_bind_group(0, &bg, &[]); c.dispatch_workgroups(1, 1, 1); }
        queue.submit([e.finish()]);
        loop { match dev.poll(wgpu::PollType::Wait) { Ok(_) => break, Err(_) => continue } }
        println!("run {} {:?}", k, t.elapsed());
    }
    let rb = dev.create_buffer(&wgpu::BufferDescriptor { label: None, size: 64, usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
    let mut e = dev.create_command_encoder(&Default::default()); e.copy_buffer_to_buffer(&buf, 0, &rb, 0, 64); queue.submit([e.finish()]);
    rb.slice(..).map_async(wgpu::MapMode::Read, |_| {});
    loop { match dev.poll(wgpu::PollType::Wait) { Ok(_) => break, Err(_) => continue } }
    let v: Vec<i32> = rb.slice(..).get_mapped_range().chunks(4).map(|c| i32::from_le_bytes([c[0],c[1],c[2],c[3]])).collect();
    println!("out {:?}", v);
}
