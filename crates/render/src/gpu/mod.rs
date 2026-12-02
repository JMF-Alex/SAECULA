//! Thin wgpu layer: device/surface lifecycle, pipelines, and growable buffers.

mod buffer;
mod context;
mod pipeline;
mod sprites;

pub(crate) use buffer::DynamicBuffer;
pub(crate) use context::Gpu;
pub(crate) use pipeline::{Pipelines, create_depth};
pub(crate) use sprites::SpritePipeline;
