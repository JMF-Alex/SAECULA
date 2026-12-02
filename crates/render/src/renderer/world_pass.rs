//! The world pass: terrain chunks, buildings and atlas sprites with depth test, then outlines
//! on top.

use super::GpuChunk;
use crate::gpu::{DynamicBuffer, Pipelines, SpritePipeline};

/// Basalt, the clear colour behind the map.
const CLEAR: wgpu::Color = wgpu::Color {
    r: 0.016,
    g: 0.015,
    b: 0.013,
    a: 1.0,
};

pub(super) fn encode(
    encoder: &mut wgpu::CommandEncoder,
    target: &wgpu::TextureView,
    depth: &wgpu::TextureView,
    (pipelines, sprite_pipeline): (&Pipelines, &SpritePipeline),
    indices: &wgpu::Buffer,
    chunks: &[&GpuChunk],
    (objects, object_count): (&DynamicBuffer, u32),
    (sprites, sprite_count): (&DynamicBuffer, u32),
    (lines, line_count): (&DynamicBuffer, u32),
) {
    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("world"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: target,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(CLEAR),
                store: wgpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
            view: depth,
            depth_ops: Some(wgpu::Operations {
                load: wgpu::LoadOp::Clear(1.0),
                store: wgpu::StoreOp::Discard,
            }),
            stencil_ops: None,
        }),
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    pass.set_bind_group(0, &pipelines.globals_bind, &[]);
    pass.set_pipeline(&pipelines.triangles);
    pass.set_index_buffer(indices.slice(..), wgpu::IndexFormat::Uint16);
    for chunk in chunks {
        pass.set_vertex_buffer(0, chunk.vertices.slice(..));
        pass.draw_indexed(0..chunk.index_count, 0, 0..1);
    }
    if object_count > 0 {
        pass.set_vertex_buffer(0, objects.slice());
        pass.draw(0..object_count, 0..1);
    }
    if sprite_count > 0 {
        pass.set_pipeline(&sprite_pipeline.pipeline);
        pass.set_bind_group(1, &sprite_pipeline.atlas_bind, &[]);
        pass.set_vertex_buffer(0, sprites.slice());
        pass.draw(0..sprite_count, 0..1);
    }
    if line_count > 0 {
        pass.set_pipeline(&pipelines.lines);
        pass.set_vertex_buffer(0, lines.slice());
        pass.draw(0..line_count, 0..1);
    }
}
