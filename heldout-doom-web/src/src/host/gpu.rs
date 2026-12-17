// The little that is needed of wgpu: one buffer with all state, one with the game file, a list of pipelines.
use crate::gen::*;
pub struct Gpu { dev: wgpu::Device, q: wgpu::Queue, pipes: Vec<wgpu::ComputePipeline>, bg: wgpu::BindGroup, g: wgpu::Buffer }
impl Gpu {
    pub fn new(wad: &[u8], verbose: bool) -> Gpu {
        pollster::block_on(async {
            let inst = wgpu::Instance::new(&wgpu::InstanceDescriptor { backends: wgpu::Backends::PRIMARY, ..Default::default() });
            let ad = inst.request_adapter(&wgpu::RequestAdapterOptions { power_preference: wgpu::PowerPreference::HighPerformance, ..Default::default() }).await.unwrap_or_else(|e| crate::die(&format!("no GPU adapter: {e}")));
            if verbose { eprintln!("adapter: {:?}", ad.get_info().name); }
            let mut lim = wgpu::Limits::default();
            let need = (G_WORDS * 4).max(wad.len()) as u64;
            lim.max_storage_buffer_binding_size = lim.max_storage_buffer_binding_size.max(need as u32);
            lim.max_buffer_size = lim.max_buffer_size.max(need);
            let (dev, q) = ad.request_device(&wgpu::DeviceDescriptor { required_limits: lim, ..Default::default() }).await.unwrap_or_else(|e| crate::die(&format!("no GPU device: {e}")));
            let st = wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC;
            let buf = |size: u64, usage| dev.create_buffer(&wgpu::BufferDescriptor { label: None, size, usage, mapped_at_creation: false });
            let g = buf(G_WORDS as u64 * 4, st);
            let w = buf(wad.len() as u64, st);
            q.write_buffer(&g, 0, include_bytes!("../gen/tables.bin"));
            q.write_buffer(&w, 0, wad);
            let ent = |i, ro| wgpu::BindGroupLayoutEntry { binding: i, visibility: wgpu::ShaderStages::COMPUTE, ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Storage { read_only: ro }, has_dynamic_offset: false, min_binding_size: None }, count: None };
            let bl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: None, entries: &[ent(0, false), ent(1, true)] });
            let pl = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[&bl], push_constant_ranges: &[] });
            let bg = dev.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &bl, entries: &[wgpu::BindGroupEntry { binding: 0, resource: g.as_entire_binding() }, wgpu::BindGroupEntry { binding: 1, resource: w.as_entire_binding() }] });
            // the pipelines are independent of each other, so they are made at the same time
            let pipes = std::thread::scope(|s| {
                let hs: Vec<_> = PIPES.iter().map(|(name, src, _)| { let (dev, pl) = (&dev, &pl); s.spawn(move || {
                    let t = std::time::Instant::now();
                    let m = dev.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some(name), source: wgpu::ShaderSource::Wgsl((*src).into()) });
                    let p = dev.create_compute_pipeline(&wgpu::ComputePipelineDescriptor { label: Some(name), layout: Some(pl), module: &m, entry_point: Some("main"), compilation_options: Default::default(), cache: None });
                    if verbose { eprintln!("pipeline {name}: {:?}", t.elapsed()); }
                    p }) }).collect();
                hs.into_iter().map(|h| h.join().unwrap_or_else(|_| crate::die("shader error"))).collect()
            });
            Gpu { dev, q, pipes, bg, g }
        })
    }
    pub fn write(&self, word: usize, v: &[i32]) { self.q.write_buffer(&self.g, word as u64 * 4, bytemuck::cast_slice(v)); }
    /// Runs the chain n times in one submission, then reads parts of the state (word, count).
    pub fn run(&self, chain: &[usize], n: usize, read: &[(usize, usize)]) -> Vec<Vec<i32>> {
        let mut e = self.dev.create_command_encoder(&Default::default());
        if n > 0 {
            let mut c = e.begin_compute_pass(&Default::default());
            c.set_bind_group(0, &self.bg, &[]);
            for _ in 0..n { for &p in chain { c.set_pipeline(&self.pipes[p]); let w = PIPES[p].2; c.dispatch_workgroups(w[0], w[1], w[2]); } }
        }
        let total: usize = read.iter().map(|r| r.1).sum();
        let rb = self.dev.create_buffer(&wgpu::BufferDescriptor { label: None, size: total as u64 * 4, usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let mut o = 0;
        for &(w, c) in read { e.copy_buffer_to_buffer(&self.g, w as u64 * 4, &rb, o, c as u64 * 4); o += c as u64 * 4; }
        self.q.submit([e.finish()]);
        rb.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("reading back"));
        self.dev.poll(wgpu::PollType::Wait).expect("waiting for the GPU");
        let d = rb.slice(..).get_mapped_range();
        let v: &[i32] = bytemuck::cast_slice(&d);
        let mut out = vec![]; let mut o = 0;
        for &(_, c) in read { out.push(v[o..o + c].to_vec()); o += c; }
        out
    }
}
