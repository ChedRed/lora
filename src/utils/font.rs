use glyphon::{Cache, FontSystem, SwashCache, TextArea, TextAtlas, TextRenderer, Viewport};
use wgpu::{RenderPass, TextureFormat};

pub struct FontGod {
    pub cache: Cache,
    pub fonts: FontSystem,
    pub atlas: TextAtlas,
    pub swash: SwashCache,
    pub viewport: Viewport,
    pub renderer: TextRenderer,
}

impl FontGod {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, format: TextureFormat) -> Self {
        let cache = Cache::new(device);
        let fonts = FontSystem::new();
        let swash = SwashCache::new();
        let mut atlas = TextAtlas::new(device, queue, &cache, format);
        let viewport = Viewport::new(device, &cache);
        let multisample = wgpu::MultisampleState {
            count: 4,
            mask: !0,
            alpha_to_coverage_enabled: false,
        };
        let renderer = TextRenderer::new(&mut atlas, &device, multisample, None);

        Self {
            cache,
            fonts,
            swash,
            atlas,
            viewport,
            renderer,
        }
    }

    pub fn render(
        &mut self,
        renderpass: &mut RenderPass,
        items: Vec<TextArea>,
        ctx: &mut crate::Parameters,
    ) {
        self.viewport.update(
            &ctx.queue,
            glyphon::Resolution {
                width: ctx.size.width,
                height: ctx.size.height,
            },
        );
        self.renderer
            .prepare(
                &ctx.device,
                &ctx.queue,
                &mut self.fonts,
                &mut self.atlas,
                &self.viewport,
                items.into_boxed_slice(),
                &mut self.swash,
            )
            .expect("FontGod preparing failed!");
        self.renderer
            .render(&self.atlas, &self.viewport, renderpass)
            .expect("FontGod rendering failed!");
    }
}
