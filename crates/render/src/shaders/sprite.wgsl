struct Globals {
    view_proj: mat4x4<f32>,
};

@group(0) @binding(0) var<uniform> globals: Globals;
@group(1) @binding(0) var atlas: texture_2d<f32>;
@group(1) @binding(1) var atlas_sampler: sampler;

struct VertexOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) tint: vec3<f32>,
};

@vertex
fn vs_main(@location(0) pos: vec3<f32>, @location(1) uv: vec2<f32>, @location(2) tint: vec3<f32>) -> VertexOut {
    let p = globals.view_proj * vec4<f32>(pos.xy, 0.0, 1.0);
    var out: VertexOut;
    out.clip = vec4<f32>(p.xy, pos.z, 1.0);
    out.uv = uv;
    out.tint = tint;
    return out;
}

// Alpha 0: clear (discarded). Alpha ~0.5: a grey shade tinted with the owner's colour.
// Alpha 1: a fixed colour.
@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let t = textureSample(atlas, atlas_sampler, in.uv);
    if t.a < 0.25 {
        discard;
    }
    var rgb = t.rgb;
    if t.a < 0.75 {
        rgb = rgb * in.tint;
    }
    return vec4<f32>(rgb, 1.0);
}
