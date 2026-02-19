use std::sync::Arc;

use soul_terminal_core::*;
use soul_terminal_render::{RenderBackend, WgpuBackend};
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::{Window, WindowId};

/// Configuration for the application window.
pub struct AppConfig {
    pub title: String,
    pub width: u32,
    pub height: u32,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            title: "Soul Terminal".into(),
            width: 1024,
            height: 768,
        }
    }
}

/// Callback trait for the application.
pub trait SoulAppHandler {
    fn setup(&mut self, _theme: &Theme) {}
    fn update(&mut self) -> Vec<Box<dyn Widget>> {
        Vec::new()
    }
    fn on_event(&mut self, _event: &Event) -> EventResponse {
        EventResponse::Ignored
    }
}

/// The main application struct — manages the window and render loop.
pub struct SoulApp {
    config: AppConfig,
    theme: Theme,
}

impl SoulApp {
    pub fn new(config: AppConfig) -> Self {
        Self {
            config,
            theme: Theme::dark(),
        }
    }

    pub fn with_theme(mut self, theme: Theme) -> Self {
        self.theme = theme;
        self
    }

    /// Run the application (blocks until window is closed).
    /// This is the native entry point.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn run(self, handler: impl SoulAppHandler + 'static) {
        let event_loop = EventLoop::new().expect("failed to create event loop");
        let mut app = AppState {
            config: self.config,
            theme: self.theme,
            handler: Box::new(handler),
            window: None,
            backend: None,
        };
        event_loop.run_app(&mut app).expect("event loop failed");
    }

    /// Run the application in WASM (non-blocking, uses requestAnimationFrame).
    #[cfg(target_arch = "wasm32")]
    pub fn run(self, handler: impl SoulAppHandler + 'static) {
        console_error_panic_hook::set_once();
        let _ = console_log::init_with_level(log::Level::Info);

        let event_loop = EventLoop::new().expect("failed to create event loop");
        let mut app = AppState {
            config: self.config,
            theme: self.theme,
            handler: Box::new(handler),
            window: None,
            backend: None,
        };
        event_loop.run_app(&mut app).expect("event loop failed");
    }
}

struct AppState {
    config: AppConfig,
    theme: Theme,
    handler: Box<dyn SoulAppHandler>,
    window: Option<Arc<Window>>,
    backend: Option<WgpuBackend>,
}

impl ApplicationHandler for AppState {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let attrs = Window::default_attributes()
            .with_title(&self.config.title)
            .with_inner_size(winit::dpi::LogicalSize::new(
                self.config.width,
                self.config.height,
            ));

        let window = Arc::new(event_loop.create_window(attrs).expect("failed to create window"));

        #[cfg(target_arch = "wasm32")]
        {
            use winit::platform::web::WindowExtWebSys;
            let canvas = window.canvas().expect("no canvas");
            let web_window = web_sys::window().expect("no web window");
            let document = web_window.document().expect("no document");
            let body = document.body().expect("no body");
            body.append_child(&canvas).expect("failed to append canvas");
        }

        let size = window.inner_size();
        let scale = window.scale_factor() as f32;

        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends: wgpu::Backends::all(),
            ..Default::default()
        });

        let surface = instance
            .create_surface(window.clone())
            .expect("failed to create surface");

        let window_clone = window.clone();

        // Initialize GPU asynchronously
        #[cfg(not(target_arch = "wasm32"))]
        {
            let backend = pollster::block_on(async {
                let adapter = instance
                    .request_adapter(&wgpu::RequestAdapterOptions {
                        power_preference: wgpu::PowerPreference::default(),
                        compatible_surface: Some(&surface),
                        force_fallback_adapter: false,
                    })
                    .await
                    .expect("no adapter");

                WgpuBackend::new(surface, &adapter, size.width, size.height, scale)
                    .await
                    .expect("backend init failed")
            });
            self.backend = Some(backend);
        }

        #[cfg(target_arch = "wasm32")]
        {
            // WASM: need to use wasm_bindgen_futures::spawn_local
            // For now store window, backend will be initialized on first render
        }

        self.window = Some(window_clone);
        self.handler.setup(&self.theme);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            WindowEvent::Resized(size) => {
                if let Some(backend) = &mut self.backend {
                    backend.resize(size.width, size.height);
                }
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            WindowEvent::RedrawRequested => {
                if let Some(backend) = &mut self.backend {
                    let widgets = self.handler.update();

                    if backend.begin_frame(self.theme.background).is_ok() {
                        let (w, h) = backend.size();
                        let viewport = Rect::from_size(w as f32, h as f32);

                        let mut commands = CommandBuffer::new();

                        // Measure and render each root widget
                        let constraint =
                            SizeConstraint::loose(viewport.width, viewport.height);
                        let sizes: Vec<MeasuredSize> = widgets
                            .iter()
                            .map(|w| w.measure(constraint, &self.theme))
                            .collect();

                        let layout_config = LayoutConfig {
                            direction: Direction::Column,
                            align: Align::Stretch,
                            gap: 0.0,
                            ..Default::default()
                        };
                        let layout = resolve_layout(&layout_config, viewport, &sizes);

                        for lc in &layout {
                            widgets[lc.index].render(lc.rect, &self.theme, &mut commands);
                        }

                        let _ = backend.submit(&commands.commands);
                        let _ = backend.present();
                    }
                }
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            _ => {}
        }
    }
}
