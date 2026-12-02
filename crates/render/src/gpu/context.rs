//! Instance, adapter, device and surface, including recovery from lost/outdated surfaces.

use std::sync::Arc;

use winit::window::Window;

use crate::RenderError;

pub(crate) struct Gpu {
    window: Arc<Window>,
    instance: wgpu::Instance,
    surface: wgpu::Surface<'static>,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub config: wgpu::SurfaceConfiguration,
}

impl Gpu {
    pub fn new(window: Arc<Window>, vsync: bool) -> Result<Self, RenderError> {
        // The display handle is required for GLES/Wayland on Linux and ignored elsewhere.
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_with_display_handle_from_env(Box::new(
            window.clone(),
        )));
        let surface = instance.create_surface(window.clone())?;
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            ..Default::default()
        }))?;
        log::info!("GPU: {:?}", adapter.get_info());
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("saecula"),
            required_limits: wgpu::Limits::downlevel_defaults().using_resolution(adapter.limits()),
            ..Default::default()
        }))?;

        let caps = surface.get_capabilities(&adapter);
        // The surface is configured non-sRGB for egui; the world pass draws linear vertex
        // colours through an sRGB view of the same texture, which encodes on write.
        let format = caps
            .formats
            .first()
            .map(wgpu::TextureFormat::remove_srgb_suffix)
            .ok_or(RenderError::NoSurfaceFormat)?;
        let size = window.inner_size();
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            color_space: wgpu::SurfaceColorSpace::Auto,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode: if vsync {
                wgpu::PresentMode::AutoVsync
            } else {
                wgpu::PresentMode::AutoNoVsync
            },
            desired_maximum_frame_latency: 2,
            alpha_mode: caps.alpha_modes[0],
            view_formats: vec![format.add_srgb_suffix()],
        };
        surface.configure(&device, &config);
        Ok(Self {
            window,
            instance,
            surface,
            device,
            queue,
            config,
        })
    }

    /// Format of the sRGB view the world pass renders through.
    pub fn world_format(&self) -> wgpu::TextureFormat {
        self.config.format.add_srgb_suffix()
    }

    /// Returns false (and keeps the old size) for a zero-sized, i.e. minimised, window.
    pub fn resize(&mut self, width: u32, height: u32) -> bool {
        if width == 0 || height == 0 {
            return false;
        }
        self.config.width = width;
        self.config.height = height;
        self.surface.configure(&self.device, &self.config);
        true
    }

    /// The next frame to draw into, or `None` to skip this frame (recovering the surface if needed).
    pub fn acquire(&mut self) -> Result<Option<wgpu::SurfaceTexture>, RenderError> {
        use wgpu::CurrentSurfaceTexture as S;
        match self.surface.get_current_texture() {
            S::Success(f) | S::Suboptimal(f) => return Ok(Some(f)),
            S::Timeout | S::Occluded => {}
            S::Outdated => self.surface.configure(&self.device, &self.config),
            S::Lost => {
                log::warn!("surface lost; recreating");
                self.surface = self.instance.create_surface(self.window.clone())?;
                self.surface.configure(&self.device, &self.config);
            }
            S::Validation => log::error!("surface validation error; skipping frame"),
        }
        Ok(None)
    }

    pub fn present(&self, frame: wgpu::SurfaceTexture) {
        self.window.pre_present_notify();
        self.queue.present(frame);
    }
}
