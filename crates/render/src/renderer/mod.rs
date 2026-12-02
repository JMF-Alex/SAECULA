//! Frame orchestration: upload this frame's geometry, then the world pass and the egui pass.

mod egui_pass;
mod world_pass;

use std::sync::Arc;

use glam::Vec2;
use saecula_world::{CHUNK, TileMap};
use wgpu::util::DeviceExt;
use winit::window::Window;

use crate::buildings::{BuildingSprite, building_vertices};
use crate::gpu::{DynamicBuffer, Gpu, Pipelines, SpritePipeline, create_depth};
use crate::outline::{Outline, outline_vertices};
use crate::terrain::{build_chunk, quad_indices};
use crate::units::{SpriteVertex, sprite_vertices};
use crate::vertex::Vertex;
use crate::{Camera, RenderError, UnitSprite};

/// What to draw this frame.
pub struct Scene<'a> {
    pub camera: &'a Camera,
    pub map: &'a TileMap,
    /// Units, trees, bushes.
    pub sprites: &'a [UnitSprite],
    pub buildings: &'a [BuildingSprite],
    /// Drawn on top of everything in the world.
    pub outlines: &'a [Outline],
}

/// Everything egui produced this frame.
pub struct EguiFrame<'a> {
    pub primitives: &'a [egui::ClippedPrimitive],
    /// Owned: egui requires every delta to be applied or cleared, so the renderer drains it.
    pub textures: egui::TexturesDelta,
    pub pixels_per_point: f32,
}

struct GpuChunk {
    vertices: wgpu::Buffer,
    index_count: u32,
    min: Vec2,
    max: Vec2,
}

pub struct Renderer {
    gpu: Gpu,
    pipelines: Pipelines,
    sprites: SpritePipeline,
    depth: wgpu::TextureView,
    chunks: Vec<GpuChunk>,
    indices: wgpu::Buffer,
    /// Buildings and sprites, rebuilt every frame.
    objects: DynamicBuffer,
    sprite_vertices: DynamicBuffer,
    lines: DynamicBuffer,
    egui: egui_wgpu::Renderer,
}

impl Renderer {
    /// A renderer with no map yet: it draws only the UI until [`Self::set_map`].
    pub fn new(window: Arc<Window>, vsync: bool) -> Result<Self, RenderError> {
        let gpu = Gpu::new(window, vsync)?;
        let device = &gpu.device;
        let pipelines = Pipelines::new(device, gpu.world_format());
        let sprites = SpritePipeline::new(device, &gpu.queue, gpu.world_format(), &pipelines.globals_layout);
        let chunks = Vec::new();
        let indices = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("quad indices"),
            contents: bytemuck::cast_slice(&quad_indices(CHUNK * CHUNK)),
            usage: wgpu::BufferUsages::INDEX,
        });
        let vertex = size_of::<Vertex>() as u64;
        let objects = DynamicBuffer::new(device, "objects", 4096 * 6 * vertex);
        let lines = DynamicBuffer::new(device, "outlines", 64 * 8 * vertex);
        let sprite_vertices = DynamicBuffer::new(device, "sprites", 4096 * 6 * size_of::<SpriteVertex>() as u64);
        let egui = egui_wgpu::Renderer::new(device, gpu.config.format, egui_wgpu::RendererOptions::default());
        let depth = create_depth(device, &gpu.config);
        Ok(Self {
            gpu,
            pipelines,
            sprites,
            depth,
            chunks,
            indices,
            objects,
            sprite_vertices,
            lines,
            egui,
        })
    }

    /// Uploads the terrain of `map` (replacing any previous map).
    pub fn set_map(&mut self, map: &TileMap) {
        let device = &self.gpu.device;
        let (cw, ch) = (map.width().div_ceil(CHUNK), map.height().div_ceil(CHUNK));
        self.chunks = (0..ch)
            .flat_map(|cy| (0..cw).map(move |cx| (cx, cy)))
            .map(|(cx, cy)| {
                let mesh = build_chunk(map, cx, cy);
                GpuChunk {
                    vertices: device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                        label: Some("terrain chunk"),
                        contents: bytemuck::cast_slice(&mesh.vertices),
                        usage: wgpu::BufferUsages::VERTEX,
                    }),
                    index_count: (mesh.vertices.len() / 4 * 6) as u32,
                    min: mesh.min,
                    max: mesh.max,
                }
            })
            .collect();
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        if self.gpu.resize(width, height) {
            self.depth = create_depth(&self.gpu.device, &self.gpu.config);
        }
    }

    /// Draws one frame (just the UI over a plain background when `scene` is `None`) and returns
    /// how many terrain chunks were drawn. egui textures are uploaded and freed even when the
    /// frame is skipped, so none are lost.
    pub fn render(&mut self, scene: Option<&Scene>, mut ui: EguiFrame) -> Result<usize, RenderError> {
        for (id, deltas) in ui.textures.set.drain() {
            for delta in &deltas {
                self.egui.update_texture(&self.gpu.device, &self.gpu.queue, id, delta);
            }
        }
        let drawn = self.draw(scene, &ui);
        for id in ui.textures.free.drain() {
            self.egui.free_texture(&id);
        }
        drawn
    }

    fn draw(&mut self, scene: Option<&Scene>, ui: &EguiFrame) -> Result<usize, RenderError> {
        let Some(frame) = self.gpu.acquire()? else { return Ok(0) };
        let (device, queue) = (&self.gpu.device, &self.gpu.queue);
        let (mut objects, mut sprites, mut lines) = (Vec::new(), Vec::new(), Vec::new());
        let mut visible = Vec::<&GpuChunk>::new();
        if let Some(scene) = scene {
            queue.write_buffer(
                &self.pipelines.globals,
                0,
                bytemuck::bytes_of(&scene.camera.view_proj()),
            );
            sprite_vertices(scene.sprites, scene.map, &mut sprites);
            building_vertices(scene.buildings, scene.map, &mut objects);
            lines = outline_vertices(scene.outlines, scene.map);
            let (view_min, view_max) = scene.camera.visible_rect();
            visible = (self.chunks.iter())
                .filter(|c| c.min.cmple(view_max).all() && c.max.cmpge(view_min).all())
                .collect();
        }
        self.objects.write(device, queue, bytemuck::cast_slice(&objects));
        (self.sprite_vertices).write(device, queue, bytemuck::cast_slice(&sprites));
        self.lines.write(device, queue, bytemuck::cast_slice(&lines));

        let world_view = frame.texture.create_view(&wgpu::TextureViewDescriptor {
            format: Some(self.gpu.world_format()),
            ..Default::default()
        });
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        world_pass::encode(
            &mut encoder,
            &world_view,
            &self.depth,
            (&self.pipelines, &self.sprites),
            &self.indices,
            &visible,
            (&self.objects, objects.len() as u32),
            (&self.sprite_vertices, sprites.len() as u32),
            (&self.lines, lines.len() as u32),
        );
        let view = frame.texture.create_view(&wgpu::TextureViewDescriptor::default());
        let size = [self.gpu.config.width, self.gpu.config.height];
        let extra = egui_pass::encode(&mut self.egui, device, queue, &mut encoder, &view, size, ui);
        queue.submit(extra.into_iter().chain([encoder.finish()]));
        self.gpu.present(frame);
        Ok(visible.len())
    }
}
