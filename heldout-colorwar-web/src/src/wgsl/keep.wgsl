// The old picture of a melt
@compute @workgroup_size(64) fn main(@builtin(global_invocation_id) id: vec3<u32>) { pic[OLDP + i32(id.x)] = pic[CURP + i32(id.x)]; }
