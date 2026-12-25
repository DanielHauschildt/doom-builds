// wgpu: buffers, pipelines, rounds of dispatches, reading back
use crate::layout::*;
pub struct State { pub g: Vec<i32>, pub ring: Vec<i32> }
pub struct Gpu { pub dev: wgpu::Device, pub q: wgpu::Queue, pub state: wgpu::Buffer, bind: wgpu::BindGroup, args: wgpu::BindGroup, ind: wgpu::Buffer, pic: wgpu::Buffer, tic: Vec<wgpu::ComputePipeline>, draw: Vec<(wgpu::ComputePipeline, u64)>, gate: Option<wgpu::ComputePipeline>, back: wgpu::Buffer, pback: Option<wgpu::Buffer> }
macro_rules! sh { ($n:literal) => { ($n, include_str!(concat!("../../gen/", $n, ".wgsl"))) } }
// simb and simc have the rarer tasks; sima then goes on, so that most tics need only one round
const TIC: [(&str, &str); 8] = [sh!("input"), sh!("load"), sh!("sima"), sh!("simb"), sh!("simc"), sh!("uitic"), sh!("hash"), sh!("tail")];
// the drawing steps with their places in the indirect buffer (see gate.wgsl)
const DRAW: [((&str, &str), u64); 12] = [(sh!("keep"), 0), (sh!("vis"), 1), (sh!("known"), 2), (sh!("prep"), 3), (sh!("world"), 4), (sh!("lines"), 5), (sh!("sprites"), 6), (sh!("hud"), 7), (sh!("seen"), 11), (sh!("amap"), 8), (sh!("ui"), 9), (sh!("final"), 10)];
const TABLES: &[u8] = include_bytes!("../../gen/tables.bin");
const RB: u64 = 4096 + (RINGN as u64) * 64;
pub const SLOTS: usize = 16;
type U = wgpu::BufferUsages;
impl Gpu {
    pub fn new(wad: &[u8], pictures: bool) -> Gpu { pollster::block_on(Self::make(wad, pictures)) }
    async fn make(wad: &[u8], pictures: bool) -> Gpu {
        let inst = wgpu::Instance::default();
        let ad = match inst.request_adapter(&wgpu::RequestAdapterOptions { power_preference: wgpu::PowerPreference::HighPerformance, ..Default::default() }).await { Ok(a) => a, Err(e) => crate::fail(&format!("no GPU: {e}")) };
        let (dev, q) = match ad.request_device(&wgpu::DeviceDescriptor { label: None, required_features: wgpu::Features::empty(), required_limits: wgpu::Limits::default().using_resolution(ad.limits()), memory_hints: Default::default(), trace: wgpu::Trace::Off }).await { Ok(x) => x, Err(e) => crate::fail(&format!("GPU: {e}")) };
        let buf = |size: u64, u: U| dev.create_buffer(&wgpu::BufferDescriptor { label: None, size, usage: u | U::COPY_DST, mapped_at_creation: false });
        let state = buf(STATEINTS as u64 * 4, U::STORAGE | U::COPY_SRC); let wb = buf(wad.len() as u64, U::STORAGE); let ind = buf(256, U::STORAGE | U::INDIRECT);
        let pic = buf(if pictures { PICWORDS as u64 * 4 } else { 256 }, U::STORAGE | U::COPY_SRC); let atlas = buf(if pictures { ATLASWORDS as u64 * 4 } else { 256 }, U::STORAGE);
        q.write_buffer(&wb, 0, wad); q.write_buffer(&state, 16384 * 4, TABLES);
        let ent = |b: u32, ro: bool| wgpu::BindGroupLayoutEntry { binding: b, visibility: wgpu::ShaderStages::COMPUTE, ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Storage { read_only: ro }, has_dynamic_offset: false, min_binding_size: None }, count: None };
        let layout = |e: &[wgpu::BindGroupLayoutEntry]| dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: None, entries: e });
        let l0 = layout(&[ent(0, false), ent(1, true), ent(2, false), ent(3, false)]); let l1 = layout(&[ent(0, false)]);
        let group = |l: &wgpu::BindGroupLayout, b: &[&wgpu::Buffer]| dev.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: l, entries: &b.iter().enumerate().map(|(i, x)| wgpu::BindGroupEntry { binding: i as u32, resource: x.as_entire_binding() }).collect::<Vec<_>>() });
        let bind = group(&l0, &[&state, &wb, &pic, &atlas]); let args = group(&l1, &[&ind]);
        let pl = |l: &[&wgpu::BindGroupLayout]| dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: l, push_constant_ranges: &[] });
        let (p0, p1) = (pl(&[&l0]), pl(&[&l0, &l1]));
        let pipe = |(n, s): (&str, &str), l: &wgpu::PipelineLayout| { let m = dev.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some(n), source: wgpu::ShaderSource::Wgsl(s.into()) });
            dev.create_compute_pipeline(&wgpu::ComputePipelineDescriptor { label: Some(n), layout: Some(l), module: &m, entry_point: Some("main"), compilation_options: wgpu::PipelineCompilationOptions { zero_initialize_workgroup_memory: false, ..Default::default() }, cache: None }) };
        let init = pipe(sh!("init"), &p0); let mut tic: Vec<_> = TIC.iter().map(|s| pipe(*s, &p0)).collect();
        let draw: Vec<_> = if pictures { DRAW.iter().map(|(s, i)| (pipe(*s, &p0), *i)).collect() } else { vec![] };
        let gate = pictures.then(|| pipe(sh!("gate"), &p1));
        if pictures { let m = pipe(sh!("mix"), &p0); tic.insert(7, m); }
        let map = |size: u64| dev.create_buffer(&wgpu::BufferDescriptor { label: None, size, usage: U::MAP_READ | U::COPY_DST, mapped_at_creation: false });
        let (back, pback) = (map(RB), pictures.then(|| map((SLOTS * PSLOT * 4) as u64)));
        let gp = Gpu { dev, q, state, bind, args, ind, pic, tic, draw, gate, back, pback };
        gp.once(&init, 20);
        if pictures { let a = pipe_atlas(&gp, &p0); for i in 0..40 { gp.poke(U_ATBASE, i * 256); gp.once(&a, if i == 0 { 1 } else { 256 }); if i == 0 { gp.once(&a, 256); } } }
        gp
    }
    fn once(&self, p: &wgpu::ComputePipeline, n: u32) {
        let mut e = self.dev.create_command_encoder(&Default::default());
        { let mut c = e.begin_compute_pass(&Default::default()); c.set_bind_group(0, &self.bind, &[]); c.set_pipeline(p); if n == 20 { for _ in 0..20 { c.dispatch_workgroups(1, 1, 1); } } else { c.dispatch_workgroups(n, 1, 1); } }
        self.q.submit([e.finish()]);
    }
    pub fn poke(&self, at: usize, v: i32) { self.q.write_buffer(&self.state, at as u64 * 4, &v.to_le_bytes()); }
    pub fn rounds(&mut self, n: usize) {
        let mut e = self.dev.create_command_encoder(&Default::default());
        { let mut c = e.begin_compute_pass(&Default::default()); c.set_bind_group(0, &self.bind, &[]);
          for _ in 0..n { for (i, p) in self.tic.iter().enumerate() {
            if i == 7 { if let Some(g) = &self.gate { c.set_bind_group(1, &self.args, &[]); c.set_pipeline(g); c.dispatch_workgroups(1, 1, 1); for (d, at) in &self.draw { c.set_pipeline(d); c.dispatch_workgroups_indirect(&self.ind, at * 12); } } }
            c.set_pipeline(p); if i == 7 && self.gate.is_some() { c.dispatch_workgroups(5, 1, 1); } else { c.dispatch_workgroups(1, 1, 1); } if i == 4 { c.set_pipeline(&self.tic[2]); c.dispatch_workgroups(1, 1, 1); } } } }
        e.copy_buffer_to_buffer(&self.state, 0, &self.back, 0, 4096);
        e.copy_buffer_to_buffer(&self.state, RING as u64 * 4, &self.back, 4096, RB - 4096);
        if let Some(b) = &self.pback { e.copy_buffer_to_buffer(&self.pic, PRING as u64 * 4, b, 0, (SLOTS * PSLOT * 4) as u64); }
        self.q.submit([e.finish()]);
    }
    pub fn map(&self, b: &wgpu::Buffer) -> Vec<i32> {
        b.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("reading back")); self.dev.poll(wgpu::PollType::Wait).expect("waiting for the GPU");
        let v = bytemuck::cast_slice(&b.slice(..).get_mapped_range()).to_vec(); b.unmap(); v
    }
    pub fn read_state(&self) -> State { let v = self.map(&self.back); State { g: v[..1024].to_vec(), ring: v[1024..].to_vec() } }
    pub fn read_pictures(&self) -> Vec<i32> { self.pback.as_ref().map(|b| self.map(b)).unwrap_or_default() }
    pub fn read_all(&self) -> Vec<i32> {
        let size = STATEINTS as u64 * 4; let b = self.dev.create_buffer(&wgpu::BufferDescriptor { label: None, size, usage: U::MAP_READ | U::COPY_DST, mapped_at_creation: false });
        let mut e = self.dev.create_command_encoder(&Default::default()); e.copy_buffer_to_buffer(&self.state, 0, &b, 0, size); self.q.submit([e.finish()]); self.map(&b)
    }
}
fn pipe_atlas(gp: &Gpu, l: &wgpu::PipelineLayout) -> wgpu::ComputePipeline {
    let m = gp.dev.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("atlas"), source: wgpu::ShaderSource::Wgsl(include_str!("../../gen/atlas.wgsl").into()) });
    gp.dev.create_compute_pipeline(&wgpu::ComputePipelineDescriptor { label: Some("atlas"), layout: Some(l), module: &m, entry_point: Some("main"), compilation_options: wgpu::PipelineCompilationOptions { zero_initialize_workgroup_memory: false, ..Default::default() }, cache: None })
}
