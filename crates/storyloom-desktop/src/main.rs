mod renderer;
use renderer::Renderer;
use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};
use storyloom_desktop::{Canvas, Command, Host, Layout};
use wgpu::*;
use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::{ElementState, MouseButton, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{Key, NamedKey},
    window::{Window, WindowId},
};

const DEMO: &str = include_str!("../../../examples/glass-lantern-stage.loom");
struct GpuWindow {
    window: Arc<Window>,
    instance: Instance,
    surface: Surface<'static>,
    config: SurfaceConfiguration,
    renderer: Renderer,
}
impl GpuWindow {
    fn new(event_loop: &ActiveEventLoop) -> Result<Self, String> {
        let window = Arc::new(
            event_loop
                .create_window(
                    Window::default_attributes()
                        .with_title("Storyloom | The Glass Lantern")
                        .with_inner_size(LogicalSize::new(960., 540.))
                        .with_min_inner_size(LogicalSize::new(640., 360.)),
                )
                .map_err(|e| e.to_string())?,
        );
        let instance = Instance::new(InstanceDescriptor::new_with_display_handle_from_env(
            Box::new(event_loop.owned_display_handle()),
        ));
        let surface = instance
            .create_surface(window.clone())
            .map_err(|e| e.to_string())?;
        let adapter = pollster::block_on(instance.request_adapter(&RequestAdapterOptions {
            power_preference: PowerPreference::LowPower,
            compatible_surface: Some(&surface),
            force_fallback_adapter: false,
            apply_limit_buckets: false,
        }))
        .map_err(|e| e.to_string())?;
        let (device, queue) = pollster::block_on(adapter.request_device(&DeviceDescriptor {
            label: Some("Storyloom"),
            required_limits: Limits::downlevel_defaults(),
            ..Default::default()
        }))
        .map_err(|e| e.to_string())?;
        let size = window.inner_size();
        let mut config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .ok_or("surface configuration unavailable")?;
        config.present_mode = PresentMode::Fifo;
        surface.configure(&device, &config);
        let renderer = Renderer::new(device, queue, config.format)?;
        println!(
            "adapter: {} {:?}",
            adapter.get_info().name,
            adapter.get_info().backend
        );
        Ok(Self {
            window,
            instance,
            surface,
            config,
            renderer,
        })
    }
    fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        self.config.width = width;
        self.config.height = height;
        self.surface.configure(&self.renderer.device, &self.config);
    }
    fn draw(&mut self, host: &Host, notice: &str) -> Result<bool, String> {
        let size = self.window.inner_size();
        if size.width == 0 || size.height == 0 {
            return Ok(false);
        }
        let (frame, suboptimal) = match self.surface.get_current_texture() {
            CurrentSurfaceTexture::Success(f) => (f, false),
            CurrentSurfaceTexture::Suboptimal(f) => (f, true),
            CurrentSurfaceTexture::Timeout => {
                self.window.request_redraw();
                return Ok(false);
            }
            CurrentSurfaceTexture::Occluded => return Ok(false),
            CurrentSurfaceTexture::Outdated => {
                self.resize(size.width, size.height);
                self.window.request_redraw();
                return Ok(false);
            }
            CurrentSurfaceTexture::Lost => {
                self.surface = self
                    .instance
                    .create_surface(self.window.clone())
                    .map_err(|e| e.to_string())?;
                self.resize(size.width, size.height);
                self.window.request_redraw();
                return Ok(false);
            }
            CurrentSurfaceTexture::Validation => return Err("surface validation failed".into()),
        };
        let view = frame.texture.create_view(&TextureViewDescriptor::default());
        self.renderer
            .render(&view, size.width, size.height, host, notice);
        self.renderer.queue.present(frame);
        if suboptimal {
            self.resize(size.width, size.height);
        }
        Ok(true)
    }
}
struct App {
    host: Host,
    save: PathBuf,
    gpu: Option<GpuWindow>,
    cursor: (f32, f32),
    notice: String,
    smoke: bool,
    frames: u32,
    error: Option<String>,
}
impl App {
    fn command(&mut self, command: Command) {
        self.notice = match self.host.dispatch(command, &self.save) {
            Ok(()) => match command {
                Command::Save => "Saved".into(),
                Command::Load => "Loaded".into(),
                _ => String::new(),
            },
            Err(e) => e,
        };
        if let Some(gpu) = &self.gpu {
            gpu.window.request_redraw();
        }
    }
    fn fail(&mut self, event_loop: &ActiveEventLoop, error: String) {
        self.error = Some(error);
        event_loop.exit();
    }
}
fn key_command(key: &Key) -> Option<Command> {
    match key {
        Key::Named(NamedKey::Enter | NamedKey::Space) => Some(Command::Advance),
        Key::Named(NamedKey::Backspace) => Some(Command::Back),
        Key::Named(NamedKey::F5) => Some(Command::Save),
        Key::Named(NamedKey::F9) => Some(Command::Load),
        Key::Named(NamedKey::PageUp) => Some(Command::PageUp),
        Key::Named(NamedKey::PageDown) => Some(Command::PageDown),
        Key::Character(s) if s.eq_ignore_ascii_case("r") => Some(Command::Restart),
        Key::Character(s) if s.len() == 1 => s
            .chars()
            .next()?
            .to_digit(10)
            .map(|n| Command::Choose(if n == 0 { 9 } else { n as usize - 1 })),
        _ => None,
    }
}
impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.gpu.is_some() {
            return;
        }
        match GpuWindow::new(event_loop) {
            Ok(gpu) => {
                gpu.window.request_redraw();
                self.gpu = Some(gpu);
            }
            Err(e) => self.fail(event_loop, e),
        }
    }
    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        if self.gpu.as_ref().is_none_or(|gpu| gpu.window.id() != id) {
            return;
        }
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                let gpu = self.gpu.as_mut().unwrap();
                gpu.resize(size.width, size.height);
                gpu.window.request_redraw();
            }
            WindowEvent::Occluded(false) => self.gpu.as_ref().unwrap().window.request_redraw(),
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor = (position.x as f32, position.y as f32)
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => {
                let size = self.gpu.as_ref().unwrap().window.inner_size();
                if let Some((x, y)) = Canvas::new(size.width, size.height)
                    .and_then(|c| c.to_logical(self.cursor.0, self.cursor.1))
                    && let Some(cmd) = Layout::for_view(self.host.engine().view()).hit(x, y)
                {
                    self.command(cmd);
                }
            }
            WindowEvent::KeyboardInput { event, .. }
                if event.state == ElementState::Pressed && !event.repeat =>
            {
                if event.logical_key == Key::Named(NamedKey::Escape) {
                    event_loop.exit();
                } else if let Some(cmd) = key_command(&event.logical_key) {
                    self.command(cmd);
                }
            }
            WindowEvent::RedrawRequested => {
                match self.gpu.as_mut().unwrap().draw(&self.host, &self.notice) {
                    Ok(true) => {
                        self.frames += 1;
                        if self.smoke {
                            match self.frames {
                                1 | 2 => self.command(Command::Advance),
                                3 => self.command(Command::Choose(0)),
                                4 => {
                                    println!("WINDOW SMOKE PASS: four rendered frames");
                                    event_loop.exit();
                                }
                                _ => {}
                            }
                        }
                    }
                    Ok(false) => {}
                    Err(e) => self.fail(event_loop, e),
                }
            }
            _ => {}
        }
    }
}
fn offscreen_hash(
    renderer: &mut Renderer,
    host: &Host,
    width: u32,
    height: u32,
) -> Result<(u64, usize), String> {
    let format = TextureFormat::Rgba8UnormSrgb;
    let texture = renderer.device.create_texture(&TextureDescriptor {
        label: None,
        size: Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format,
        usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = texture.create_view(&TextureViewDescriptor::default());
    renderer.render(&view, width, height, host, "");
    let stride = (width * 4).div_ceil(256) * 256;
    let output = renderer.device.create_buffer(&BufferDescriptor {
        label: None,
        size: u64::from(stride) * u64::from(height),
        usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = renderer
        .device
        .create_command_encoder(&CommandEncoderDescriptor::default());
    encoder.copy_texture_to_buffer(
        TexelCopyTextureInfo {
            texture: &texture,
            mip_level: 0,
            origin: Origin3d::ZERO,
            aspect: TextureAspect::All,
        },
        TexelCopyBufferInfo {
            buffer: &output,
            layout: TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(stride),
                rows_per_image: Some(height),
            },
        },
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
    );
    renderer.queue.submit([encoder.finish()]);
    let slice = output.slice(..);
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(MapMode::Read, move |result| {
        let _ = tx.send(result);
    });
    renderer
        .device
        .poll(PollType::Wait {
            submission_index: None,
            timeout: Some(Duration::from_secs(10)),
        })
        .map_err(|e| e.to_string())?;
    rx.recv_timeout(Duration::from_secs(1))
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())?;
    let data = slice.get_mapped_range().map_err(|e| e.to_string())?;
    let mut hash = 0xcbf29ce484222325_u64;
    let mut colored = 0;
    for row in data.chunks_exact(stride as usize) {
        for px in row[..width as usize * 4].as_chunks::<4>().0 {
            if px[0] > 80 || px[1] > 80 || px[2] > 80 {
                colored += 1;
            }
            for b in px {
                hash = (hash ^ u64::from(*b)).wrapping_mul(0x100000001b3);
            }
        }
    }
    drop(data);
    output.unmap();
    Ok((hash, colored))
}
fn render_smoke(source: &str) -> Result<(), String> {
    let instance = Instance::new(InstanceDescriptor::new_without_display_handle_from_env());
    let adapter = pollster::block_on(instance.request_adapter(&RequestAdapterOptions {
        power_preference: PowerPreference::LowPower,
        compatible_surface: None,
        force_fallback_adapter: false,
        apply_limit_buckets: false,
    }))
    .map_err(|e| e.to_string())?;
    let (device, queue) = pollster::block_on(adapter.request_device(&DeviceDescriptor {
        required_limits: Limits::downlevel_defaults(),
        ..Default::default()
    }))
    .map_err(|e| e.to_string())?;
    let mut renderer = Renderer::new(device, queue, TextureFormat::Rgba8UnormSrgb)?;
    let mut host = Host::new(source)?;
    let first = offscreen_hash(&mut renderer, &host, 960, 540)?;
    host.dispatch(Command::Advance, Path::new("unused"))?;
    let second = offscreen_hash(&mut renderer, &host, 960, 540)?;
    host.dispatch(Command::Back, Path::new("unused"))?;
    let back = offscreen_hash(&mut renderer, &host, 960, 540)?;
    let resized = offscreen_hash(&mut renderer, &host, 640, 360)?;
    if first.0 == second.0 || first != back || first.1 < 10000 || resized.1 < 4000 {
        return Err("offscreen image regression".into());
    }
    println!(
        "RENDER SMOKE PASS: {:?} {:?}; initial {:016x}, advanced {:016x}, rollback {:016x}, resized {:016x}",
        adapter.get_info().name,
        adapter.get_info().backend,
        first.0,
        second.0,
        back.0,
        resized.0
    );
    Ok(())
}
fn run() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let mut source = DEMO.to_string();
    let mut save = PathBuf::from("storyloom.save");
    let mut smoke = false;
    let mut render = false;
    let mut replay = false;
    while let Some(arg) = args.next() {
        match arg.as_str(){
  "--story"=>{let path=args.next().ok_or("missing story path")?;source=std::fs::read_to_string(path).map_err(|e|e.to_string())?;},
  "--save"=>save=PathBuf::from(args.next().ok_or("missing save path")?),
  "--smoke-window"=>smoke=true,"--render-smoke"=>render=true,"--headless-replay"=>replay=true,
  _=>return Err("usage: storyloom-desktop [--story FILE] [--save FILE] [--headless-replay | --render-smoke | --smoke-window]".into()),
 }
    }
    if render {
        return render_smoke(&source);
    }
    let mut host = Host::new(&source)?;
    if replay {
        for cmd in [
            Command::Advance,
            Command::Advance,
            Command::Choose(0),
            Command::Back,
        ] {
            host.dispatch(cmd, &save)?;
        }
        println!("HEADLESS REPLAY PASS {}", host.engine().save());
        return Ok(());
    }
    let mut app = App {
        host,
        save,
        gpu: None,
        cursor: (0., 0.),
        notice: String::new(),
        smoke,
        frames: 0,
        error: None,
    };
    let event_loop = EventLoop::new().map_err(|e| e.to_string())?;
    event_loop.set_control_flow(ControlFlow::Wait);
    event_loop.run_app(&mut app).map_err(|e| e.to_string())?;
    if let Some(e) = app.error {
        return Err(e);
    }
    if smoke && app.frames < 4 {
        return Err("window smoke did not complete".into());
    }
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
