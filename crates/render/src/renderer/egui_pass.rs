//! The egui pass, drawn into the non-sRGB view of the surface (what egui expects).

use super::EguiFrame;

/// Records the egui pass; returns egui's own command buffers, to submit before `encoder`.
pub(super) fn encode(
    egui: &mut egui_wgpu::Renderer,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    encoder: &mut wgpu::CommandEncoder,
    target: &wgpu::TextureView,
    size_in_pixels: [u32; 2],
    ui: &EguiFrame,
) -> Vec<wgpu::CommandBuffer> {
    let screen = egui_wgpu::ScreenDescriptor {
        size_in_pixels,
        pixels_per_point: ui.pixels_per_point,
    };
    let cmds = egui.update_buffers(device, queue, encoder, ui.primitives, &screen);
    let mut pass = encoder
        .begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("egui"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        })
        .forget_lifetime();
    egui.render(&mut pass, ui.primitives, &screen);
    cmds
}
