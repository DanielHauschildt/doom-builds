// Buffers, pipelines and dispatches.
use std::collections::HashMap;
use wgpu::util::DeviceExt;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum K { Init, Texcols, Load, Texcomp, Game, Play, Hash, Front, Cols, Rows, Mask, Fuzz, Ui, Uicols, Finish, Drawend, Snd, Mix, Save, Unsave }
const SRC: &[(K, &str, &str)] = &[
    (K::Init, "init", include_str!("../gen/init.wgsl")),
    (K::Texcols, "texcols", include_str!("../gen/texcols.wgsl")),
    (K::Load, "load", include_str!("../gen/load.wgsl")),
    (K::Texcomp, "texcomp", include_str!("../gen/texcomp.wgsl")),
    (K::Game, "game", include_str!("../gen/game.wgsl")),
    (K::Play, "play", include_str!("../gen/play.wgsl")),
    (K::Hash, "hash", include_str!("../gen/hash.wgsl")),
    (K::Front, "front", include_str!("../gen/front.wgsl")),
    (K::Cols, "cols", include_str!("../gen/cols.wgsl")),
    (K::Rows, "rows", include_str!("../gen/rows.wgsl")),
    (K::Mask, "mask", include_str!("../gen/mask.wgsl")),
    (K::Fuzz, "fuzz", include_str!("../gen/fuzz.wgsl")),
    (K::Ui, "ui", include_str!("../gen/ui.wgsl")),
    (K::Uicols, "uicols", include_str!("../gen/uicols.wgsl")),
    (K::Finish, "finish", include_str!("../gen/finish.wgsl")),
    (K::Drawend, "drawend", include_str!("../gen/drawend.wgsl")),
    (K::Snd, "snd", include_str!("../gen/snd.wgsl")),
    (K::Save, "save", include_str!("../gen/save.wgsl")),
    (K::Unsave, "unsave", include_str!("../gen/unsave.wgsl")),
    (K::Mix, "mix", include_str!("../gen/mix.wgsl")),
];
const TABLES: &[u8] = include_bytes!("../gen/tables.bin");

pub fn layout() -> HashMap<String, usize> {
    include_str!("../gen/layout.txt").lines().filter_map(|l| l.split_once(' ')).map(|(k, v)| (k.to_string(), v.parse().unwrap())).collect()
}

pub struct Gpu {
    dev: wgpu::Device, queue: wgpu::Queue, pipes: HashMap<K, wgpu::ComputePipeline>, bind: wgpu::BindGroup,
    p: wgpu::Buffer, o: wgpu::Buffer, g: wgpu::Buffer,
}
#[allow(dead_code)]
pub const OWORDS: usize = 64 + 65536 + 4 * 1024 * 1024;

impl Gpu {
    pub fn new(wad: &[u8], verbose: bool, drawing: bool, checked: bool) -> Gpu {
        let inst = wgpu::Instance::new(&wgpu::InstanceDescriptor { backends: wgpu::Backends::all(), ..Default::default() });
        let ad = pollster::block_on(inst.request_adapter(&wgpu::RequestAdapterOptions { power_preference: wgpu::PowerPreference::HighPerformance, ..Default::default() }))
            .unwrap_or_else(|e| { eprintln!("No graphics adapter: {e}"); std::process::exit(1) });
        if verbose { eprintln!("{:?}", ad.get_info()); }
        let l = layout();
        let al = ad.limits();
        let mut lim = wgpu::Limits::default();
        let need = (l["G"].max(wad.len()).max(OWORDS * 4)) as u64;
        lim.max_storage_buffer_binding_size = lim.max_storage_buffer_binding_size.max(need as u32).min(al.max_storage_buffer_binding_size);
        lim.max_buffer_size = lim.max_buffer_size.max(need).min(al.max_buffer_size);
        let (dev, queue) = pollster::block_on(ad.request_device(&wgpu::DeviceDescriptor { label: None, required_features: wgpu::Features::empty(), required_limits: lim, ..Default::default() }))
            .unwrap_or_else(|e| { eprintln!("No graphics device: {e}"); std::process::exit(1) });
        let sto = wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC;
        let mk = |n: usize| dev.create_buffer(&wgpu::BufferDescriptor { label: None, size: n as u64, usage: sto, mapped_at_creation: false });
        let g = mk(l["G"]); let p = mk(l["P"]); let o = mk(OWORDS * 4); let r = mk(l["R"]);
        let w = dev.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: wad, usage: sto });
        let t = dev.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: TABLES, usage: sto });
        let ent: Vec<_> = [false, true, true, true, false, false].iter().enumerate().map(|(i, ro)| wgpu::BindGroupLayoutEntry {
            binding: i as u32, visibility: wgpu::ShaderStages::COMPUTE, count: None,
            ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Storage { read_only: *ro }, has_dynamic_offset: false, min_binding_size: None } }).collect();
        let bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: None, entries: &ent });
        let bind = dev.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &bgl,
            entries: &[&g, &w, &t, &p, &o, &r].iter().enumerate().map(|(i, b)| wgpu::BindGroupEntry { binding: i as u32, resource: b.as_entire_binding() }).collect::<Vec<_>>() });
        let pl = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[&bgl], push_constant_ranges: &[] });
        let pipes = std::thread::scope(|s| {
            let hs: Vec<_> = SRC.iter().filter(|x| drawing || matches!(x.0, K::Init | K::Texcols | K::Load | K::Game | K::Play | K::Hash | K::Save | K::Unsave)).map(|(k, name, src)| { let (dev, pl) = (&dev, &pl); s.spawn(move || {
                let t0 = std::time::Instant::now();
                let d = wgpu::ShaderModuleDescriptor { label: Some(name), source: wgpu::ShaderSource::Wgsl((*src).into()) };
                let m = if checked { dev.create_shader_module(d) } else { unsafe { dev.create_shader_module_trusted(d, wgpu::ShaderRuntimeChecks::unchecked()) } };
                let pipe = dev.create_compute_pipeline(&wgpu::ComputePipelineDescriptor { label: Some(name), layout: Some(pl), module: &m, entry_point: Some("main"), compilation_options: Default::default(), cache: None });
                if verbose { eprintln!("{name}: {:?}", t0.elapsed()); }
                (*k, pipe)
            }) }).collect();
            hs.into_iter().map(|h| h.join().unwrap_or_else(|_| std::process::exit(1))).collect()
        });
        Gpu { dev, queue, pipes, bind, p, o, g }
    }
    pub fn params(&self, p: &[i32]) { self.queue.write_buffer(&self.p, 0, bytemuck::cast_slice(p)); }
    fn record(&self, enc: &mut wgpu::CommandEncoder, ks: &[K], n: usize) {
        let mut c = enc.begin_compute_pass(&Default::default());
        c.set_bind_group(0, &self.bind, &[]);
        for _ in 0..n { for k in ks {
            c.set_pipeline(&self.pipes[k]);
            c.dispatch_workgroups(match k { K::Texcols | K::Texcomp => 128, K::Cols | K::Mask | K::Uicols => 40, K::Rows | K::Finish => 25, K::Mix => 5, _ => 1 }, 1, 1);
        } }
    }
    pub fn run(&self, ks: &[K]) { for k in ks { let mut e = self.dev.create_command_encoder(&Default::default()); self.record(&mut e, &[*k], 1); self.queue.submit([e.finish()]); } }
    pub fn batch(&self, ks: &[K], n: usize) -> bool {
        let mut e = self.dev.create_command_encoder(&Default::default()); self.record(&mut e, ks, n); self.queue.submit([e.finish()]); true
    }
    pub fn state(&self, off: usize, n: usize) -> Vec<u32> { self.get(&self.g, off, n) }
    pub fn read(&self, off: usize, n: usize) -> Vec<u32> { self.get(&self.o, off, n) }
    fn get(&self, from: &wgpu::Buffer, off: usize, n: usize) -> Vec<u32> {
        if n == 0 { return vec![]; }
        let b = self.dev.create_buffer(&wgpu::BufferDescriptor { label: None, size: n as u64 * 4, usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let mut e = self.dev.create_command_encoder(&Default::default());
        e.copy_buffer_to_buffer(from, off as u64 * 4, &b, 0, n as u64 * 4);
        self.queue.submit([e.finish()]);
        b.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("reading results"));
        self.dev.poll(wgpu::PollType::Wait).expect("waiting for the graphics device");
        let v = bytemuck::cast_slice(&b.slice(..).get_mapped_range()).to_vec(); v
    }
}
