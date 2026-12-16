//! Device, buffers and kernels. All game state lives in storage buffers.
use crate::layout::Layout;
use wgpu::util::DeviceExt;

pub const OUTBYTES: u64 = 32 << 20;
pub struct Gpu {
    pub dev: wgpu::Device, pub q: wgpu::Queue, pub lay: Layout,
    pub bufs: Vec<wgpu::Buffer>, pub sizes: Vec<u64>,
    layout: wgpu::PipelineLayout, bg: wgpu::BindGroup, read: wgpu::Buffer,
}
pub struct Pass<'a> { pub pipe: &'a wgpu::ComputePipeline, pub n: u32 }

pub const G: usize = 0; pub const MO: usize = 1; pub const TH: usize = 2; pub const SP: usize = 3; pub const WORLD: usize = 4;
pub const PL: usize = 6; pub const REN: usize = 9; pub const OUT: usize = 8;

impl Gpu {
    pub fn new(wad: &[u8], tables: &[u32]) -> Result<Gpu, String> {
        let lay = Layout::parse(include_str!("../wgsl/00_types.wgsl"));
        let inst = wgpu::Instance::new(&wgpu::InstanceDescriptor { backends: wgpu::Backends::VULKAN, flags: wgpu::InstanceFlags::empty(), ..Default::default() });
        let ad = pollster::block_on(inst.request_adapter(&Default::default())).map_err(|e| format!("no Vulkan adapter: {e}"))?;
        let mut lim = wgpu::Limits::default();
        lim.max_storage_buffer_binding_size = 1 << 27; lim.max_buffer_size = 1 << 28; lim.max_storage_buffers_per_shader_stage = 12;
        let (dev, q) = pollster::block_on(ad.request_device(&wgpu::DeviceDescriptor { required_limits: lim, ..Default::default() })).map_err(|e| e.to_string())?;
        let w = |s: &str| lay.words(s) as u64 * 4;
        let sizes = vec![w("Globals"), 8192 * w("Mobj"), 12288 * w("Thinker"), 4096 * w("Special"), w("World"), w("Tables"), 4 * w("Player"), wad.len() as u64,
            OUTBYTES, w("Render")];
        let use_ = wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC | wgpu::BufferUsages::COPY_DST;
        let bufs: Vec<wgpu::Buffer> = sizes.iter().enumerate().map(|(i, &size)| match i {
            5 => dev.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: bytemuck::cast_slice(tables), usage: use_ }),
            7 => dev.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: wad, usage: use_ }),
            _ => dev.create_buffer(&wgpu::BufferDescriptor { label: None, size, usage: use_, mapped_at_creation: false }),
        }).collect();
        let entries: Vec<_> = (0..bufs.len()).map(|i| wgpu::BindGroupLayoutEntry {
            binding: i as u32, visibility: wgpu::ShaderStages::COMPUTE, count: None,
            ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Storage { read_only: i == 7 }, has_dynamic_offset: false, min_binding_size: None },
        }).collect();
        let bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: None, entries: &entries });
        let layout = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[&bgl], push_constant_ranges: &[] });
        let be: Vec<_> = bufs.iter().enumerate().map(|(i, b)| wgpu::BindGroupEntry { binding: i as u32, resource: b.as_entire_binding() }).collect();
        let bg = dev.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &bgl, entries: &be });
        let read = dev.create_buffer(&wgpu::BufferDescriptor { label: None, size: OUTBYTES.max(w("World")), usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        Ok(Gpu { dev, q, lay, bufs, sizes, layout, bg, read })
    }
    pub fn module(&self, src: &str) -> wgpu::ShaderModule {
        // indices are validated by construction, so bounds checks are disabled for speed
        unsafe { self.dev.create_shader_module_trusted(wgpu::ShaderModuleDescriptor { label: None, source: wgpu::ShaderSource::Wgsl(src.into()) }, wgpu::ShaderRuntimeChecks::unchecked()) }
    }
    pub fn pipe(&self, m: &wgpu::ShaderModule, entry: &str) -> wgpu::ComputePipeline {
        self.dev.create_compute_pipeline(&wgpu::ComputePipelineDescriptor { label: Some(entry), layout: Some(&self.layout), module: m, entry_point: Some(entry),
            compilation_options: wgpu::PipelineCompilationOptions { zero_initialize_workgroup_memory: false, ..Default::default() }, cache: None })
    }
    /// One batch: the pass list is executed `tics` times in one submission; then the
    /// Globals head and `outbytes` (buffer, byte offset, length) are read back.
    pub fn run(&self, tic: &[Pass], tics: u32, outbytes: &[(usize, u64, u64)]) -> Vec<Vec<u32>> {
        let mut e = self.dev.create_command_encoder(&Default::default());
        if tics > 0 && !tic.is_empty() {
            let mut c = e.begin_compute_pass(&Default::default());
            c.set_bind_group(0, &self.bg, &[]);
            for _ in 0..tics { for p in tic { c.set_pipeline(p.pipe); c.dispatch_workgroups(p.n, 1, 1); } }
        }
        let mut o = 0;
        for &(b, s, n) in outbytes { e.copy_buffer_to_buffer(&self.bufs[b], s, &self.read, o, n); o += n; }
        self.q.submit([e.finish()]);
        if o == 0 { return vec![]; }
        self.read.slice(..o).map_async(wgpu::MapMode::Read, |_| {});
        self.dev.poll(wgpu::PollType::Wait).unwrap();
        let mut r = vec![];
        { let v = self.read.slice(..o).get_mapped_range(); let mut a = 0; for &(_, _, n) in outbytes { r.push(bytemuck::cast_slice(&v[a as usize..(a + n) as usize]).to_vec()); a += n; } }
        self.read.unmap();
        r
    }
    pub fn poke(&self, name: &str, vals: &[i32]) {
        self.q.write_buffer(&self.bufs[G], self.lay.ofs("Globals", name) as u64 * 4, bytemuck::cast_slice(vals));
    }
}
