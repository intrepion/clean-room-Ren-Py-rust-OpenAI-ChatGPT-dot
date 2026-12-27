mod audio;
mod renderer;
mod typography;
use audio::DesktopAudio;
use renderer::{FrameMotion, Renderer};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, Instant},
};
use storyloom_desktop::{Canvas, Command, Host, Layout, Playback};
use storyloom_project::{Checkpoint, FILE_LIMIT, MediaBundle, Project, SOURCE_LIMIT, read_text};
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
    fn draw(
        &mut self,
        host: &Host,
        notice: &str,
        effect: Option<(storyloom_core::Transition, f32)>,
        rig_time: Option<u32>,
        video_ms: Option<u32>,
    ) -> Result<bool, String> {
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
        self.renderer.render_effect(
            &view,
            size.width,
            size.height,
            host,
            notice,
            FrameMotion {
                transition: effect,
                rig_ms: rig_time,
                video_ms,
            },
        )?;
        self.renderer.queue.present(frame);
        if suboptimal {
            self.resize(size.width, size.height);
        }
        Ok(true)
    }
}
#[derive(Default)]
struct VideoClock {
    duration: u32,
    interval: u32,
    looping: bool,
    position: u32,
    started: Option<Instant>,
    visible: bool,
    next_frame: Option<Instant>,
}
impl VideoClock {
    fn reset(&mut self, host: &Host) {
        *self = Self::default();
        if let Some(cue) = host.engine().video()
            && let Some(index) = host
                .assets()
                .iter()
                .find(|a| a.kind == "video" && a.id == cue.asset)
                .and_then(|a| a.video_info().ok())
        {
            self.duration = index.duration_ms();
            self.interval = index.interval_ms();
            self.looping = cue.looping;
        }
    }
    fn tick(&mut self, now: Instant) {
        if let Some(start) = self.started {
            let elapsed = now.saturating_duration_since(start).as_millis();
            if elapsed >= u128::from(self.duration) {
                if self.looping {
                    self.position = (elapsed % u128::from(self.duration)) as u32;
                    self.started = now.checked_sub(Duration::from_millis(u64::from(self.position)));
                } else {
                    self.position = self.duration;
                    self.started = None;
                    self.next_frame = None;
                }
            } else {
                self.position = elapsed as u32;
            }
        }
    }
    fn pause(&mut self, now: Instant) {
        self.tick(now);
        self.started = None;
        self.next_frame = None;
    }
    fn toggle(&mut self, now: Instant) {
        if self.duration == 0 {
            return;
        }
        if self.started.is_some() {
            self.pause(now);
        } else {
            if self.position >= self.duration {
                self.position = 0;
            }
            self.visible = true;
            self.started = now.checked_sub(Duration::from_millis(u64::from(self.position)));
            self.next_frame = Some(now);
        }
    }
    fn seek(&mut self, delta: i32, now: Instant) {
        if self.duration == 0 {
            return;
        }
        let resume = self.started.is_some();
        self.pause(now);
        self.position = self
            .position
            .saturating_add_signed(delta)
            .min(self.duration);
        self.visible = true;
        if resume && self.position < self.duration {
            self.started = now.checked_sub(Duration::from_millis(u64::from(self.position)));
            self.next_frame = Some(now);
        }
    }
    fn skip(&mut self) {
        self.started = None;
        self.next_frame = None;
        self.visible = false;
        self.position = 0;
    }
    fn frame(&self) -> Option<u32> {
        self.visible.then_some(self.position)
    }
}
struct App {
    host: Host,
    save: PathBuf,
    gpu: Option<GpuWindow>,
    cursor: (f32, f32),
    notice: String,
    audio: DesktopAudio,
    video: VideoClock,
    animations: bool,
    animation_start: Option<Instant>,
    reading_started: Option<Instant>,
    reading_count: usize,
    playback_deadline: Option<Instant>,
    focused: bool,
    smoke: bool,
    idle_smoke: bool,
    idle_deadline: Option<Instant>,
    idle_frames: Option<u32>,
    idle_passed: bool,
    frames: u32,
    error: Option<String>,
}
impl App {
    fn schedule_reading(&mut self) {
        self.reading_started = None;
        self.reading_count = 0;
        self.playback_deadline = None;
        self.host.set_revealed(None);
        if self.host.gallery_open() || !self.focused {
            return;
        }
        let storyloom_core::View::Dialogue { text, .. } = self.host.engine().view() else {
            self.host.stop_playback();
            return;
        };
        let count = text.chars().count() as u64;
        let pace = if self.animations {
            self.host.pacing().interval_ms()
        } else {
            0
        };
        let now = Instant::now();
        if pace > 0 {
            self.reading_started = Some(now);
            self.host.set_revealed(Some(0));
        }
        if self.host.engine().video().is_some() {
            self.host.stop_playback();
        }
        self.playback_deadline = match self.host.playback() {
            Playback::Auto => Some(
                now + Duration::from_millis(
                    (900 + count * 55).clamp(1200, 20000).max(count * pace),
                ),
            ),
            Playback::Skip if self.host.progress().seen(self.host.engine()) => {
                Some(now + Duration::from_millis(130))
            }
            _ => None,
        };
        if self.playback_deadline.is_none() && self.host.playback() == Playback::Skip {
            self.host.stop_playback();
        }
    }
    fn command(&mut self, command: Command) {
        if command == Command::Advance && self.reading_started.take().is_some() {
            self.host.set_revealed(None);
            self.playback_deadline = None;
            self.host.stop_playback();
            if let Some(gpu) = &self.gpu {
                gpu.window.request_redraw();
            }
            return;
        }
        let was_replay = self.host.progress().replaying();
        let result = self.host.dispatch(command, &self.save);
        let accepted = result.is_ok();
        self.notice = match result {
            Ok(()) => {
                let auto_error = if self.host.autosave_enabled()
                    && !was_replay
                    && !self.host.progress().replaying()
                    && matches!(command, Command::Advance | Command::Choose(_))
                {
                    self.host.dispatch(Command::SaveAuto, &self.save).err()
                } else {
                    None
                };
                if matches!(
                    command,
                    Command::Advance
                        | Command::Choose(_)
                        | Command::Back
                        | Command::Load
                        | Command::QuickLoad
                        | Command::Restart
                        | Command::ReplayMemory
                        | Command::ReturnReplay
                ) {
                    self.video.reset(&self.host);
                    let forward = matches!(
                        command,
                        Command::Advance | Command::Choose(_) | Command::Restart
                    ) && !(was_replay && !self.host.progress().replaying());
                    self.animation_start = if forward
                        && self.animations
                        && !self.smoke
                        && !self.idle_smoke
                        && (self.host.engine().transition_duration_ms() > 0
                            || self.host.engine().rig_duration_ms() > 0)
                    {
                        Some(Instant::now())
                    } else {
                        None
                    };
                    if let Err(e) =
                        self.audio
                            .sync(self.host.engine().audio(), self.host.assets(), forward)
                    {
                        format!("Audio: {e}")
                    } else if let Some(e) = auto_error {
                        format!("Autosave: {e}")
                    } else if matches!(command, Command::Load | Command::QuickLoad) {
                        if command == Command::QuickLoad {
                            "Quick loaded".into()
                        } else {
                            format!("{} loaded", self.host.slot_label())
                        }
                    } else {
                        String::new()
                    }
                } else if matches!(command, Command::Save | Command::QuickSave) {
                    if command == Command::QuickSave {
                        "Quick saved".into()
                    } else {
                        format!("{} saved", self.host.slot_label())
                    }
                } else if command == Command::CycleSlot {
                    self.host.slot_label()
                } else if command == Command::ToggleAutosave {
                    if self.host.autosave_enabled() {
                        "Autosave on".into()
                    } else {
                        "Autosave off".into()
                    }
                } else {
                    String::new()
                }
            }
            Err(e) => e,
        };
        if matches!(
            command,
            Command::Advance
                | Command::Choose(_)
                | Command::Back
                | Command::Restart
                | Command::Load
                | Command::QuickLoad
                | Command::ReplayMemory
                | Command::ReturnReplay
                | Command::CyclePlayback
                | Command::CyclePacing
                | Command::ToggleGallery
        ) {
            self.schedule_reading();
        }
        if accepted
            && !was_replay
            && !self.host.progress().replaying()
            && matches!(command, Command::Advance | Command::Choose(_))
            && !self.smoke
            && !self.idle_smoke
            && let Err(e) = self.host.persist_progress(&self.save)
        {
            self.notice = format!("Progress: {e}");
        }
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
        Key::Named(NamedKey::F2) => Some(Command::QuickSave),
        Key::Named(NamedKey::F3) => Some(Command::QuickLoad),
        Key::Named(NamedKey::F5) => Some(Command::Save),
        Key::Named(NamedKey::F6) => Some(Command::CycleSlot),
        Key::Named(NamedKey::F8) => Some(Command::ToggleAutosave),
        Key::Named(NamedKey::F9) => Some(Command::Load),
        Key::Named(NamedKey::PageUp) => Some(Command::PageUp),
        Key::Named(NamedKey::PageDown) => Some(Command::PageDown),
        Key::Named(NamedKey::ArrowDown | NamedKey::ArrowRight) => Some(Command::FocusNext),
        Key::Named(NamedKey::ArrowUp | NamedKey::ArrowLeft) => Some(Command::FocusPrevious),
        Key::Character(s) if s.eq_ignore_ascii_case("r") => Some(Command::Restart),
        Key::Character(s) if s.eq_ignore_ascii_case("g") => Some(Command::ToggleGallery),
        Key::Character(s) if s.eq_ignore_ascii_case("a") => Some(Command::CyclePlayback),
        Key::Character(s) if s.eq_ignore_ascii_case("p") => Some(Command::CyclePacing),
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
                if self.animations
                    && !self.smoke
                    && !self.idle_smoke
                    && self.host.engine().rig_duration_ms() > 0
                {
                    self.animation_start = Some(Instant::now());
                }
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
            WindowEvent::CloseRequested => {
                self.audio.clear();
                event_loop.exit();
            }
            WindowEvent::Focused(false) => {
                self.focused = false;
                self.host.stop_playback();
                self.schedule_reading();
                self.audio.clear();
                self.video.pause(Instant::now());
                self.gpu.as_ref().unwrap().window.request_redraw();
                if self.animation_start.take().is_some() {
                    self.gpu.as_ref().unwrap().window.request_redraw();
                }
            }
            WindowEvent::Focused(true) => {
                self.focused = true;
                if let Err(e) =
                    self.audio
                        .sync(self.host.engine().audio(), self.host.assets(), false)
                {
                    self.notice = format!("Audio: {e}");
                    self.gpu.as_ref().unwrap().window.request_redraw();
                }
            }
            WindowEvent::Resized(size) => {
                let gpu = self.gpu.as_mut().unwrap();
                gpu.resize(size.width, size.height);
                gpu.window.request_redraw();
            }
            WindowEvent::Occluded(true) => {
                self.video.pause(Instant::now());
                self.host.stop_playback();
                self.reading_started = None;
                self.host.set_revealed(None);
                self.playback_deadline = None;
            }
            WindowEvent::Occluded(false) => self.gpu.as_ref().unwrap().window.request_redraw(),
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor = (position.x as f32, position.y as f32);
                let gpu = self.gpu.as_ref().unwrap();
                let size = gpu.window.inner_size();
                if let Some((x, y)) = Canvas::new(size.width, size.height)
                    .and_then(|c| c.to_logical(self.cursor.0, self.cursor.1))
                    && let Some(Command::Choose(i)) = Layout::for_host(&self.host).hit(x, y)
                    && self.host.focus_choice(i)
                {
                    gpu.window.request_redraw();
                }
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => {
                let size = self.gpu.as_ref().unwrap().window.inner_size();
                if let Some((x, y)) = Canvas::new(size.width, size.height)
                    .and_then(|c| c.to_logical(self.cursor.0, self.cursor.1))
                    && let Some(cmd) = Layout::for_host(&self.host).hit(x, y)
                {
                    self.command(cmd);
                }
            }
            WindowEvent::KeyboardInput { event, .. }
                if event.state == ElementState::Pressed && !event.repeat =>
            {
                if event.logical_key == Key::Named(NamedKey::Escape) {
                    if self.host.progress().replaying() {
                        self.command(Command::ReturnReplay);
                    } else if self.host.gallery_open() {
                        self.command(Command::ToggleGallery);
                    } else {
                        event_loop.exit();
                    }
                } else if matches!(&event.logical_key, Key::Character(s) if ["v",",",".","x"].contains(&s.to_ascii_lowercase().as_str()))
                {
                    if self.host.engine().video().is_some() {
                        self.host.stop_playback();
                        self.schedule_reading();
                        let now = Instant::now();
                        let key = if let Key::Character(s) = &event.logical_key {
                            s.to_ascii_lowercase()
                        } else {
                            String::new()
                        };
                        match key.as_str() {
                            "v" if self.animations => self.video.toggle(now),
                            "," if self.animations => self.video.seek(-500, now),
                            "." if self.animations => self.video.seek(500, now),
                            "x" => self.video.skip(),
                            _ => {}
                        }
                        self.notice = if !self.animations {
                            "Reduced motion".into()
                        } else if self.video.duration == 0 {
                            "Clip unavailable; read caption".into()
                        } else {
                            format!("Video {} / {} ms", self.video.position, self.video.duration)
                        };
                        self.gpu.as_ref().unwrap().window.request_redraw();
                    }
                } else if matches!(&event.logical_key, Key::Character(s) if s.eq_ignore_ascii_case("m"))
                {
                    let enabled = self.audio.toggle();
                    self.notice = if enabled {
                        match self
                            .audio
                            .sync(self.host.engine().audio(), self.host.assets(), false)
                        {
                            Ok(()) => "Audio enabled".into(),
                            Err(e) => format!("Audio: {e}"),
                        }
                    } else {
                        "Audio off".into()
                    };
                    self.gpu.as_ref().unwrap().window.request_redraw();
                } else if matches!(&event.logical_key, Key::Character(s) if s.eq_ignore_ascii_case("t"))
                {
                    self.animations = !self.animations;
                    if !self.animations {
                        self.video.skip();
                    }
                    self.animation_start = None;
                    self.schedule_reading();
                    self.notice = if self.animations {
                        "Animations enabled"
                    } else {
                        "Reduced motion"
                    }
                    .into();
                    self.gpu.as_ref().unwrap().window.request_redraw();
                } else if matches!(&event.logical_key, Key::Character(s) if s.eq_ignore_ascii_case("l"))
                {
                    self.notice = format!("Language: {}", self.host.cycle_locale());
                    self.host.stop_playback();
                    self.schedule_reading();
                    self.gpu.as_ref().unwrap().window.request_redraw();
                } else if let Some(cmd) = key_command(&event.logical_key) {
                    let cmd = match cmd {
                        Command::ToggleGallery if self.host.progress().replaying() => {
                            Command::ReturnReplay
                        }
                        Command::FocusNext if self.host.gallery_open() => Command::GalleryNext,
                        Command::FocusPrevious if self.host.gallery_open() => {
                            Command::GalleryPrevious
                        }
                        Command::Advance => self.host.primary(),
                        Command::FocusNext if self.host.selected_choice().is_none() => {
                            Command::PageDown
                        }
                        Command::FocusPrevious if self.host.selected_choice().is_none() => {
                            Command::PageUp
                        }
                        other => other,
                    };
                    self.command(cmd);
                }
            }
            WindowEvent::RedrawRequested => {
                self.video.tick(Instant::now());
                let effect = self.animation_start.and_then(|start| {
                    let duration = f32::from(self.host.engine().transition_duration_ms()).max(1.);
                    let p = start.elapsed().as_secs_f32() * 1000. / duration;
                    (p < 1.).then_some((self.host.engine().transition(), p))
                });
                let rig_time = self.animation_start.and_then(|start| {
                    let duration = self.host.engine().rig_duration_ms();
                    let elapsed = start.elapsed().as_millis();
                    (elapsed < u128::from(duration)).then_some(elapsed as u32)
                });
                if effect.is_none() && rig_time.is_none() {
                    self.animation_start = None;
                }
                match self.gpu.as_mut().unwrap().draw(
                    &self.host,
                    &self.notice,
                    effect,
                    rig_time,
                    self.video.frame(),
                ) {
                    Ok(true) => {
                        self.frames += 1;
                        if effect.is_some() || rig_time.is_some() {
                            self.gpu.as_ref().unwrap().window.request_redraw();
                        }
                        if self.idle_smoke && self.idle_deadline.is_none() {
                            let deadline = Instant::now() + Duration::from_millis(200);
                            self.idle_deadline = Some(deadline);
                            event_loop.set_control_flow(ControlFlow::WaitUntil(deadline));
                        }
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
    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if !self.idle_smoke {
            let now = Instant::now();
            let mut read_next = None;
            if let Some(start) = self.reading_started {
                let pace = self.host.pacing().interval_ms().max(1);
                let n = (now.saturating_duration_since(start).as_millis() as u64 / pace) as usize;
                if let storyloom_core::View::Dialogue { text, .. } = self.host.engine().view() {
                    let count = text.chars().count();
                    let finished = n >= count;
                    if finished {
                        self.host.set_revealed(None);
                        self.reading_started = None;
                    } else {
                        self.host.set_revealed(Some(n));
                        read_next = Some(start + Duration::from_millis((n as u64 + 1) * pace));
                    }
                    if finished || n != self.reading_count {
                        self.reading_count = n;
                        if let Some(gpu) = &self.gpu {
                            gpu.window.request_redraw();
                        }
                    }
                }
            }
            if self.playback_deadline.is_some_and(|d| now >= d) {
                self.playback_deadline = None;
                self.reading_started = None;
                self.host.set_revealed(None);
                self.command(Command::Advance);
            }
            let mut next_deadline = read_next.into_iter().chain(self.playback_deadline).min();
            if let Some(deadline) = self.video.next_frame {
                let now = Instant::now();
                let next = if now >= deadline {
                    if let Some(gpu) = &self.gpu {
                        gpu.window.request_redraw();
                    }
                    now + Duration::from_millis(u64::from(self.video.interval.max(1)))
                } else {
                    deadline
                };
                self.video.next_frame = Some(next);
                next_deadline = Some(next_deadline.map_or(next, |d| d.min(next)));
            }
            event_loop
                .set_control_flow(next_deadline.map_or(ControlFlow::Wait, ControlFlow::WaitUntil));
        }
        if let Some(deadline) = self.idle_deadline
            && Instant::now() >= deadline
        {
            if let Some(before) = self.idle_frames {
                if before != self.frames {
                    self.fail(
                        event_loop,
                        format!("idle redraw: {} additional frames", self.frames - before),
                    );
                } else {
                    self.idle_passed = true;
                    println!("IDLE SMOKE PASS: zero additional redraws in one second");
                    event_loop.exit();
                }
            } else {
                self.idle_frames = Some(self.frames);
                let deadline = Instant::now() + Duration::from_secs(1);
                self.idle_deadline = Some(deadline);
                println!("IDLE_SAMPLE_READY");
                event_loop.set_control_flow(ControlFlow::WaitUntil(deadline));
            }
        }
    }
}
fn offscreen_hash(
    renderer: &mut Renderer,
    host: &Host,
    width: u32,
    height: u32,
) -> Result<(u64, usize, [u8; 4], [u8; 4]), String> {
    offscreen_hash_at(renderer, host, width, height, None)
}
fn offscreen_hash_at(
    renderer: &mut Renderer,
    host: &Host,
    width: u32,
    height: u32,
    rig_time: Option<u32>,
) -> Result<(u64, usize, [u8; 4], [u8; 4]), String> {
    offscreen_hash_media(renderer, host, width, height, rig_time, None)
}
fn offscreen_hash_media(
    renderer: &mut Renderer,
    host: &Host,
    width: u32,
    height: u32,
    rig_time: Option<u32>,
    video_ms: Option<u32>,
) -> Result<(u64, usize, [u8; 4], [u8; 4]), String> {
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
    if rig_time.is_some() || video_ms.is_some() {
        renderer.render_effect(
            &view,
            width,
            height,
            host,
            "",
            FrameMotion {
                transition: None,
                rig_ms: rig_time,
                video_ms,
            },
        )?;
    } else {
        renderer.render(&view, width, height, host, "")?;
    }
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
    let corner = data[..4]
        .try_into()
        .map_err(|_| "invalid render readback")?;
    let probe_offset =
        (height as usize * 250 / 540) * stride as usize + (width as usize * 195 / 960) * 4;
    let probe = data[probe_offset..probe_offset + 4]
        .try_into()
        .map_err(|_| "invalid render probe")?;
    drop(data);
    output.unmap();
    Ok((hash, colored, corner, probe))
}
fn render_smoke(mut host: Host, walk: bool) -> Result<(), String> {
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
    if walk {
        let mut rig_changes = 0;
        let mut video_changes = 0;
        let mut authored = 0;
        let mut last = None;
        // Longer authored adventures exceed the original 256-interaction smoke
        // fixture. Keep a finite bound while checking every rendered frame.
        const MAX_REPLAY_INTERACTIONS: usize = 320;
        for step in 0..MAX_REPLAY_INTERACTIONS {
            let frame = offscreen_hash(&mut renderer, &host, 960, 540)?;
            if frame.1 < 10000 {
                return Err("blank adventure frame".into());
            }
            if host.engine().ui().is_some() {
                authored += 1;
            }
            let duration = host.engine().rig_duration_ms();
            if duration > 0 {
                let animated =
                    offscreen_hash_at(&mut renderer, &host, 960, 540, Some(duration / 4))?;
                if animated.0 != frame.0 {
                    rig_changes += 1;
                }
            }
            if let Some(cue) = host.engine().video()
                && let Some(index) = host
                    .assets()
                    .iter()
                    .find(|a| a.kind == "video" && a.id == cue.asset)
                    .and_then(|a| a.video_info().ok())
            {
                let a = offscreen_hash_media(&mut renderer, &host, 960, 540, None, Some(0))?;
                let b = offscreen_hash_media(
                    &mut renderer,
                    &host,
                    960,
                    540,
                    None,
                    Some(index.duration_ms() / 2),
                )?;
                if a.0 != b.0 {
                    video_changes += 1;
                }
            }
            let command = match host.engine().view() {
                storyloom_core::View::Dialogue { .. } => Command::Advance,
                storyloom_core::View::Choices(_) => Command::Choose(0),
                storyloom_core::View::End => {
                    let saved = host.engine().save();
                    if let Some(last) = last {
                        host.dispatch(Command::Back, Path::new("unused"))?;
                        host.dispatch(last, Path::new("unused"))?;
                        let again = offscreen_hash(&mut renderer, &host, 960, 540)?;
                        if frame != again || saved != host.engine().save() {
                            return Err("adventure replay changed final frame or save".into());
                        }
                    }
                    if let Some(index) = host
                        .progress()
                        .gallery()
                        .iter()
                        .position(|e| host.progress().unlocked(&e.id))
                    {
                        let profile = host.progress().json();
                        host.dispatch(Command::ToggleGallery, Path::new("unused"))?;
                        for _ in 0..index {
                            host.dispatch(Command::GalleryNext, Path::new("unused"))?;
                        }
                        let gallery = offscreen_hash(&mut renderer, &host, 960, 540)?;
                        if gallery.0 == frame.0 || gallery.1 < 4000 {
                            return Err("blank or unchanged gallery frame".into());
                        }
                        host.dispatch(Command::ReplayMemory, Path::new("unused"))?;
                        let replay = offscreen_hash(&mut renderer, &host, 960, 540)?;
                        if replay.0 == frame.0 || !host.progress().replaying() {
                            return Err("memory replay did not render".into());
                        }
                        host.dispatch(Command::ReturnReplay, Path::new("unused"))?;
                        let returned = offscreen_hash(&mut renderer, &host, 960, 540)?;
                        if returned != frame
                            || host.engine().save() != saved
                            || host.progress().json() != profile
                        {
                            return Err("memory changed active game".into());
                        }
                        println!(
                            "GALLERY RENDER PASS: {:016x}, replay {:016x}, returned {:016x}",
                            gallery.0, replay.0, returned.0
                        );
                    }
                    println!(
                        "ADVENTURE RENDER PASS: interactions={step} rig_changes={rig_changes} video_changes={video_changes} authored={authored}; final {:016x}",
                        frame.0
                    );
                    return Ok(());
                }
            };
            host.dispatch(command, Path::new("unused"))?;
            last = Some(command);
        }
        return Err(format!(
            "adventure did not end in {MAX_REPLAY_INTERACTIONS} interactions"
        ));
    }
    let first = offscreen_hash(&mut renderer, &host, 960, 540)?;
    host.dispatch(Command::Advance, Path::new("unused"))?;
    let second = offscreen_hash(&mut renderer, &host, 960, 540)?;
    if host.engine().rig_duration_ms() > 0 {
        let frame = offscreen_hash_at(
            &mut renderer,
            &host,
            960,
            540,
            Some(host.engine().rig_duration_ms() / 4),
        )?;
        if frame.0 == second.0 {
            return Err("rig animation did not deform rendered pixels".into());
        }
        println!("RIG FRAME {:016x}, SETTLED {:016x}", frame.0, second.0);
    }
    if host.engine().video().is_some() {
        let a = offscreen_hash_media(&mut renderer, &host, 960, 540, None, Some(0))?;
        let b = offscreen_hash_media(&mut renderer, &host, 960, 540, None, Some(1500))?;
        let paused = offscreen_hash_media(&mut renderer, &host, 960, 540, None, Some(1500))?;
        if a.0 == b.0 || b != paused {
            return Err("video frames did not decode and settle".into());
        }
        println!("VIDEO FRAME {:016x}, SEEK {:016x}", a.0, b.0);
    }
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
    println!(
        "INITIAL CORNER {:?}; ADVANCED SPRITE PROBE {:?}",
        first.2, second.3
    );
    Ok(())
}
fn run() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let mut host = None;
    let mut save = PathBuf::from("storyloom-checkpoint.json");
    let mut smoke = false;
    let mut idle_smoke = false;
    let mut render = false;
    let mut render_replay = false;
    let mut replay = false;
    let mut validate = false;
    let mut explicit_save = false;
    while let Some(arg) = args.next() {
        match arg.as_str(){
        "--story"|"--project"|"--bundle"|"--checkpoint"=>{
            if host.is_some(){return Err("choose one story, project or checkpoint".into());}
            let path=PathBuf::from(args.next().ok_or("missing input path")?);
            host=Some(match arg.as_str(){
                "--story"=>Host::new(&read_text(&path,SOURCE_LIMIT)?)?,
                "--bundle"=>Host::from_bundle(MediaBundle::open(&path)?)?,
                "--project"=>Host::from_project(Project::parse(&read_text(&path,FILE_LIMIT)?)?)?,
                _=>Host::from_checkpoint(Checkpoint::parse(&read_text(&path,FILE_LIMIT)?)?)?,
            });
        }
        "--save"=>{save=PathBuf::from(args.next().ok_or("missing save path")?); explicit_save=true;},
        "--validate"=>validate=true,
        "--smoke-window"=>smoke=true,"--idle-smoke"=>idle_smoke=true,"--render-smoke"=>render=true,"--render-replay"=>render_replay=true,"--headless-replay"=>replay=true,
        _=>return Err("usage: storyloom-desktop [--story FILE | --project FILE | --bundle FILE | --checkpoint FILE] [--save FILE] [--headless-replay | --render-smoke | --render-replay | --smoke-window | --idle-smoke | --validate]".into()),
    }
    }
    if [smoke, idle_smoke, render, render_replay, replay, validate]
        .into_iter()
        .filter(|mode| *mode)
        .count()
        > 1
    {
        return Err("choose one diagnostic mode".into());
    }
    if host.is_none() {
        let executable = std::env::current_exe().map_err(|e| e.to_string())?;
        let bundled = executable.with_file_name("storyloom-game.json");
        let media = executable.with_file_name("storyloom-game.slb");
        if media.exists() && bundled.exists() {
            return Err("ambiguous bundled game".into());
        }
        if media.exists() {
            host = Some(Host::from_bundle(MediaBundle::open(&media)?)?);
        } else if bundled.exists() {
            host = Some(Host::from_project(Project::parse(&read_text(
                &bundled, FILE_LIMIT,
            )?)?)?);
        }
        if host.is_some() && !explicit_save {
            save = executable.with_file_name("storyloom-checkpoint.json");
        }
    }
    let mut host = host.map_or_else(|| Host::new(DEMO), Ok)?;
    if validate {
        println!("PROJECT VALID {}", host.engine().save());
        return Ok(());
    }
    if render || render_replay {
        return render_smoke(host, render_replay);
    }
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
    let profile_path = host.profile_path(&save);
    let mut profile_notice = String::new();
    if profile_path.exists()
        && !smoke
        && !idle_smoke
        && let Err(e) = read_text(&profile_path, storyloom_project::progress::PROFILE_LIMIT)
            .and_then(|s| host.restore_progress(&s))
    {
        profile_notice = format!("Profile could not be restored: {e}");
    }
    let mut video = VideoClock::default();
    video.reset(&host);
    let mut app = App {
        host,
        video,
        save,
        gpu: None,
        cursor: (0., 0.),
        notice: profile_notice,
        audio: DesktopAudio::default(),
        animations: true,
        animation_start: None,
        reading_started: None,
        reading_count: 0,
        playback_deadline: None,
        focused: true,
        smoke,
        idle_smoke,
        idle_deadline: None,
        idle_frames: None,
        idle_passed: false,
        frames: 0,
        error: None,
    };
    let event_loop = EventLoop::new().map_err(|e| e.to_string())?;
    event_loop.set_control_flow(ControlFlow::Wait);
    event_loop.run_app(&mut app).map_err(|e| e.to_string())?;
    if let Some(e) = app.error {
        return Err(e);
    }
    if idle_smoke && !app.idle_passed {
        return Err("idle smoke did not complete".into());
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

#[cfg(test)]
mod video_clock_tests {
    use super::*;
    #[test]
    fn native_read_timer_never_selects_branch_and_stops_on_unread() {
        let host = Host::new(
            "scene start|room\nsay A|First\nsay A|Second\nchoice Choose|done\nscene done|room\nend",
        )
        .unwrap();
        let mut app = App {
            host,
            save: PathBuf::from("unused"),
            gpu: None,
            cursor: (0., 0.),
            notice: String::new(),
            audio: DesktopAudio::default(),
            video: VideoClock::default(),
            animations: true,
            animation_start: None,
            reading_started: None,
            reading_count: 0,
            playback_deadline: None,
            focused: true,
            smoke: true,
            idle_smoke: false,
            idle_deadline: None,
            idle_frames: None,
            idle_passed: false,
            frames: 0,
            error: None,
        };
        app.command(Command::CyclePacing);
        assert!(app.reading_started.is_some());
        let initial = app.host.engine().save();
        app.command(Command::Advance);
        assert!(app.reading_started.is_none());
        assert_eq!(initial, app.host.engine().save());
        app.command(Command::Advance);
        assert_ne!(initial, app.host.engine().save());
        app.command(Command::Restart);
        app.command(Command::CyclePlayback);
        assert!(app.playback_deadline.is_some());
        app.command(Command::CyclePlayback);
        assert_eq!(app.host.playback(), Playback::Skip);
        assert!(app.playback_deadline.is_some());
        app.reading_started = None;
        app.command(Command::Advance);
        assert!(app.playback_deadline.is_none());
        assert_eq!(app.host.playback(), Playback::Off);
        app.reading_started = None;
        app.command(Command::CyclePlayback);
        app.reading_started = None;
        app.command(Command::Advance);
        assert!(app.host.selected_choice().is_some());
        assert_eq!(app.host.playback(), Playback::Off);
        assert!(app.playback_deadline.is_none());
        let save = app.host.engine().save();
        app.focused = false;
        app.schedule_reading();
        assert_eq!(app.host.engine().save(), save);
    }
    #[test]
    fn video_clock_pause_seek_and_loop() {
        let start = Instant::now();
        let later = |ms| start + Duration::from_millis(ms);
        let mut video = VideoClock {
            duration: 2000,
            interval: 83,
            ..Default::default()
        };
        assert_eq!(video.frame(), None);
        video.toggle(start);
        video.tick(later(400));
        assert_eq!(video.frame(), Some(400));
        video.pause(later(500));
        video.tick(later(1000));
        assert_eq!(video.frame(), Some(500));
        video.seek(500, later(1000));
        assert_eq!(video.frame(), Some(1000));
        video.toggle(later(1000));
        video.tick(later(2000));
        assert_eq!(video.frame(), Some(2000));
        assert!(video.started.is_none());
        video.looping = true;
        video.toggle(later(2000));
        video.tick(later(4300));
        assert_eq!(video.frame(), Some(300));
        video.skip();
        assert_eq!(video.frame(), None);
        assert!(video.next_frame.is_none());
    }
}
