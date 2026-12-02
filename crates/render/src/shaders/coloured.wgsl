struct Globals {
    view_proj: mat4x4<f32>,
};

@group(0) @binding(0) var<uniform> globals: Globals;

struct VertexOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) color: vec3<f32>,
};

// `pos.xy` is in world-screen pixels; `pos.z` is a precomputed depth in [0, 1].
@vertex
fn vs_main(@location(0) pos: vec3<f32>, @location(1) color: vec3<f32>) -> VertexOut {
    let p = globals.view_proj * vec4<f32>(pos.xy, 0.0, 1.0);
    var out: VertexOut;
    out.clip = vec4<f32>(p.xy, pos.z, 1.0);
    out.color = color;
    return out;
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    return vec4<f32>(in.color, 1.0);
}
