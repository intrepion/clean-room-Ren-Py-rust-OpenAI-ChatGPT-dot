//! Portable, deterministic desktop input/layout and save handling.
//! Native window and GPU code is kept behind the opt-in native feature.
use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::Path,
};
use storyloom_core::{Action, Engine, Story, UiItem, UiKind, View};
use storyloom_project::{
    Asset, Checkpoint, FILE_LIMIT, GalleryEntry, MediaBundle, MediaCheckpoint, Project,
    progress::{Progress, read_key},
    read_text,
};

pub const WIDTH: f32 = 960.;
pub const HEIGHT: f32 = 540.;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    Advance,
    Choose(usize),
    Back,
    Save,
    Load,
    CycleSlot,
    QuickSave,
    QuickLoad,
    ToggleAutosave,
    SaveAuto,
    Restart,
    PageUp,
    PageDown,
    FocusNext,
    FocusPrevious,
    ToggleGallery,
    GalleryNext,
    GalleryPrevious,
    ReplayMemory,
    ReturnReplay,
    CyclePlayback,
    CyclePacing,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Playback {
    Off,
    Auto,
    Skip,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pacing {
    Instant,
    Readable,
    Slow,
}
impl Pacing {
    pub fn label(self) -> &'static str {
        match self {
            Self::Instant => "Instant",
            Self::Readable => "Readable",
            Self::Slow => "Slow",
        }
    }
    pub fn interval_ms(self) -> u64 {
        match self {
            Self::Instant => 0,
            Self::Readable => 28,
            Self::Slow => 65,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}
impl Rect {
    pub fn contains(self, x: f32, y: f32) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h
    }
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Canvas {
    pub scale: f32,
    pub x: f32,
    pub y: f32,
}
impl Canvas {
    pub fn new(w: u32, h: u32) -> Option<Self> {
        if w == 0 || h == 0 {
            return None;
        }
        let scale = (w as f32 / WIDTH).min(h as f32 / HEIGHT);
        Some(Self {
            scale,
            x: (w as f32 - WIDTH * scale) / 2.,
            y: (h as f32 - HEIGHT * scale) / 2.,
        })
    }
    pub fn to_logical(self, x: f32, y: f32) -> Option<(f32, f32)> {
        let (x, y) = ((x - self.x) / self.scale, (y - self.y) / self.scale);
        (0.0..WIDTH)
            .contains(&x)
            .then_some((x, y))
            .filter(|(_, y)| (0.0..HEIGHT).contains(y))
    }
    pub fn to_physical(self, x: f32, y: f32) -> (f32, f32) {
        (self.x + x * self.scale, self.y + y * self.scale)
    }
}
#[derive(Debug)]
pub struct Button {
    pub command: Command,
    pub rect: Rect,
    pub label: String,
}
#[derive(Debug)]
pub struct UiCell {
    pub item: UiItem,
    pub rect: Rect,
}
#[derive(Debug)]
pub struct Layout {
    pub panel: Rect,
    pub ui_cells: Vec<UiCell>,
    pub buttons: Vec<Button>,
}
impl Layout {
    pub fn for_view(view: View<'_>) -> Self {
        let mut buttons = Vec::new();
        let mut push = |command, rect, label: String| {
            buttons.push(Button {
                command,
                rect,
                label,
            })
        };
        for (i, (command, label)) in [
            (Command::Back, "Back"),
            (Command::Save, "Save F5"),
            (Command::Load, "Load F9"),
            (Command::Restart, "Restart R"),
        ]
        .into_iter()
        .enumerate()
        {
            push(
                command,
                Rect {
                    x: 20. + i as f32 * 145.,
                    y: 493.,
                    w: 135.,
                    h: 36.,
                },
                label.into(),
            );
        }
        let panel = match view {
            View::Dialogue { .. } => {
                push(
                    Command::Advance,
                    Rect {
                        x: 805.,
                        y: 438.,
                        w: 132.,
                        h: 40.,
                    },
                    "Continue".into(),
                );
                Rect {
                    x: 20.,
                    y: 330.,
                    w: 920.,
                    h: 155.,
                }
            }
            View::Choices(items) => {
                let columns = if items.len() > 5 { 2 } else { 1 };
                let rows = items.len().div_ceil(columns);
                let top = (435. - rows as f32 * 40.).max(95.);
                let width = if columns == 1 { 880. } else { 430. };
                for (i, item) in items.iter().enumerate() {
                    push(
                        Command::Choose(i),
                        Rect {
                            x: 40. + (i % columns) as f32 * 450.,
                            y: top + 34. + (i / columns) as f32 * 40.,
                            w: width,
                            h: 36.,
                        },
                        format!("{}. {}", i + 1, item.text),
                    );
                }
                Rect {
                    x: 20.,
                    y: top,
                    w: 920.,
                    h: 485. - top,
                }
            }
            View::End => Rect {
                x: 20.,
                y: 330.,
                w: 920.,
                h: 155.,
            },
        };
        Self {
            panel,
            buttons,
            ui_cells: Vec::new(),
        }
    }
    pub fn for_engine(engine: &Engine) -> Self {
        let mut layout = Self::for_view(engine.view());
        if engine.ui().is_some() {
            layout
                .buttons
                .retain(|b| !matches!(b.command, Command::Advance | Command::Choose(_)));
            layout.panel = Rect {
                x: 20.,
                y: if engine.panel() == storyloom_core::PanelPlacement::Top {
                    16.
                } else {
                    95.
                },
                w: 920.,
                h: 390.,
            };
            let top = if matches!(engine.view(), View::Dialogue { .. }) {
                112.
            } else {
                75.
            };
            let area = Rect {
                x: 40.,
                y: layout.panel.y + top,
                w: 880.,
                h: layout.panel.h - top - 12.,
            };
            let choices = match engine.view() {
                View::Choices(items) => items,
                _ => &[],
            };
            for item in engine.ui_items() {
                let r = item.rect;
                let rect = Rect {
                    x: area.x + area.w * f32::from(r.x) / 1000.,
                    y: area.y + area.h * f32::from(r.y) / 1000.,
                    w: area.w * f32::from(r.w) / 1000.,
                    h: area.h * f32::from(r.h) / 1000.,
                };
                let mut add = |command, label, rect| {
                    layout.buttons.push(Button {
                        command,
                        label,
                        rect,
                    })
                };
                match item.kind {
                    UiKind::Choice(i) => add(Command::Choose(i), item.text.clone(), rect),
                    UiKind::Advance => add(Command::Advance, item.text.clone(), rect),
                    UiKind::Slider(first, count) => {
                        let header = if rect.h >= 56. { 22. } else { 0. };
                        let w = rect.w / count as f32;
                        for i in 0..count {
                            add(
                                Command::Choose(first + i),
                                engine.translated(&choices[first + i].text).into(),
                                Rect {
                                    x: rect.x + i as f32 * w,
                                    y: rect.y + header,
                                    w: w - 2.,
                                    h: rect.h - header,
                                },
                            );
                        }
                    }
                    _ => {}
                }
                layout.ui_cells.push(UiCell { item, rect });
            }
            return layout;
        }
        if let View::Choices(items) = engine.view() {
            for button in &mut layout.buttons {
                if let Command::Choose(i) = button.command {
                    button.label = format!("{}. {}", i + 1, engine.translated(&items[i].text));
                }
            }
        }
        if engine.panel() == storyloom_core::PanelPlacement::Top {
            let top = if matches!(engine.view(), View::Choices(_)) {
                95.
            } else {
                16.
            };
            let dy = top - layout.panel.y;
            layout.panel.y = top;
            for button in &mut layout.buttons {
                if matches!(button.command, Command::Advance | Command::Choose(_)) {
                    button.rect.y += dy;
                }
            }
        }
        layout
    }
    /// Native controls use the same hit-test rectangles as the raw-wgpu renderer.
    pub fn for_host(host: &Host) -> Self {
        if host.gallery_open {
            let panel = Rect {
                x: 20.,
                y: 20.,
                w: 920.,
                h: 460.,
            };
            let mut buttons = Vec::new();
            for (i, (command, label)) in [
                (Command::GalleryPrevious, "Previous"),
                (Command::GalleryNext, "Next"),
                (Command::ReplayMemory, "Replay"),
                (Command::ToggleGallery, "Close"),
            ]
            .into_iter()
            .enumerate()
            {
                buttons.push(Button {
                    command,
                    label: label.into(),
                    rect: Rect {
                        x: 40. + i as f32 * 220.,
                        y: 420.,
                        w: 208.,
                        h: 44.,
                    },
                });
            }
            return Self {
                panel,
                buttons,
                ui_cells: Vec::new(),
            };
        }
        let mut layout = Self::for_engine(host.engine());
        if host.progress.replaying() {
            layout.buttons.retain(|b| {
                matches!(
                    b.command,
                    Command::Advance | Command::Choose(_) | Command::Back
                )
            });
            layout.buttons.push(Button {
                command: Command::ReturnReplay,
                label: "Return to story (G)".into(),
                rect: Rect {
                    x: 185.,
                    y: 493.,
                    w: 260.,
                    h: 36.,
                },
            });
            return layout;
        }
        for (i, button) in layout
            .buttons
            .iter_mut()
            .filter(|b| {
                matches!(
                    b.command,
                    Command::Back | Command::Save | Command::Load | Command::Restart
                )
            })
            .enumerate()
        {
            button.rect.x = 20. + i as f32 * 90.;
            button.rect.w = 85.;
        }
        for (i, (command, label)) in [
            (Command::CycleSlot, format!("{} F6", host.slot_label())),
            (
                Command::ToggleAutosave,
                if host.autosave {
                    "Auto on F8".into()
                } else {
                    "Auto off F8".into()
                },
            ),
        ]
        .into_iter()
        .enumerate()
        {
            layout.buttons.push(Button {
                command,
                label,
                rect: Rect {
                    x: 380. + i as f32 * 95.,
                    y: 493.,
                    w: 90.,
                    h: 36.,
                },
            });
        }
        for (i, (command, label)) in [
            (Command::ToggleGallery, "Gallery G".into()),
            (
                Command::CyclePlayback,
                format!(
                    "{} A",
                    match host.playback {
                        Playback::Off => "Manual",
                        Playback::Auto => "Auto",
                        Playback::Skip => "Skip-read",
                    }
                ),
            ),
            (Command::CyclePacing, format!("{} P", host.pacing.label())),
        ]
        .into_iter()
        .enumerate()
        {
            layout.buttons.push(Button {
                command,
                label,
                rect: Rect {
                    x: 570. + i as f32 * 122.,
                    y: 493.,
                    w: 117.,
                    h: 36.,
                },
            });
        }
        layout
    }
    pub fn hit(&self, x: f32, y: f32) -> Option<Command> {
        self.buttons
            .iter()
            .find(|b| b.rect.contains(x, y))
            .map(|b| b.command)
    }
}
pub struct Host {
    bundle_revision: Option<String>,
    title: Option<String>,
    progress: Progress,
    gallery_open: bool,
    gallery_index: usize,
    playback: Playback,
    pacing: Pacing,
    revealed: Option<usize>,
    source: String,
    assets: Vec<Asset>,
    engine: Engine,
    scroll: usize,
    selected: usize,
    slot: u8,
    autosave: bool,
}
impl Host {
    pub fn new(source: &str) -> Result<Self, String> {
        Self::with_content(source, Vec::new(), None, Vec::new())
    }
    pub fn from_project(project: Project) -> Result<Self, String> {
        Self::with_content(
            &project.source,
            project.assets,
            Some(project.title),
            project.gallery,
        )
    }
    pub fn from_bundle(bundle: MediaBundle) -> Result<Self, String> {
        let revision = bundle.revision().to_owned();
        let mut host = Self::from_project(bundle.into_project())?;
        host.bundle_revision = Some(revision);
        Ok(host)
    }
    pub fn from_checkpoint(checkpoint: Checkpoint) -> Result<Self, String> {
        let mut host = Self::with_content(
            &checkpoint.source,
            checkpoint.assets,
            checkpoint.title,
            checkpoint.gallery,
        )?;
        host.engine
            .restore(&checkpoint.save)
            .map_err(|e| e.to_string())?;
        Ok(host)
    }
    fn with_content(
        source: &str,
        assets: Vec<Asset>,
        title: Option<String>,
        gallery: Vec<GalleryEntry>,
    ) -> Result<Self, String> {
        let story = Story::parse(source).map_err(|e| e.to_string())?;
        let engine = Engine::new(story).map_err(|e| e.to_string())?;
        let progress = Progress::new(
            title.as_deref().unwrap_or_default(),
            source,
            &assets,
            gallery,
        );
        Ok(Self {
            bundle_revision: None,
            title,
            progress,
            gallery_open: false,
            gallery_index: 0,
            playback: Playback::Off,
            pacing: Pacing::Instant,
            revealed: None,
            source: source.into(),
            assets,
            engine,
            scroll: 0,
            selected: 0,
            slot: 0,
            autosave: false,
        })
    }
    pub fn progress(&self) -> &Progress {
        &self.progress
    }
    pub fn gallery_open(&self) -> bool {
        self.gallery_open
    }
    pub fn gallery_index(&self) -> usize {
        self.gallery_index
    }
    pub fn playback(&self) -> Playback {
        self.playback
    }
    pub fn pacing(&self) -> Pacing {
        self.pacing
    }
    pub fn stop_playback(&mut self) {
        self.playback = Playback::Off;
    }
    pub fn set_revealed(&mut self, value: Option<usize>) {
        self.revealed = value;
    }
    pub fn shown_text<'a>(&self, text: &'a str) -> &'a str {
        self.revealed
            .and_then(|n| text.char_indices().nth(n).map(|(i, _)| &text[..i]))
            .unwrap_or(text)
    }
    pub fn restore_progress(&mut self, text: &str) -> Result<(), String> {
        self.progress.restore(text, &self.engine)
    }
    /// Use exact content scope as a suffix to keep unrelated titles isolated.
    #[cfg(feature = "native")]
    pub fn profile_path(&self, base: &Path) -> std::path::PathBuf {
        base.with_file_name(format!("storyloom-profile-{}.json", self.progress.scope()))
    }
    #[cfg(feature = "native")]
    pub fn persist_progress(&self, base: &Path) -> Result<(), String> {
        write_save(&self.profile_path(base), &self.progress.json()).map_err(|e| e.to_string())
    }
    pub fn assets(&self) -> &[Asset] {
        &self.assets
    }
    pub fn checkpoint(&self) -> Checkpoint {
        Checkpoint {
            title: self.title.clone(),
            gallery: self.progress.gallery().to_vec(),
            source: self.source.clone(),
            save: self.engine.save(),
            assets: self.assets.clone(),
        }
    }
    pub fn engine(&self) -> &Engine {
        &self.engine
    }
    pub fn scroll(&self) -> usize {
        self.scroll
    }
    pub fn selected_choice(&self) -> Option<usize> {
        match self.engine.view() {
            View::Choices(items) => Some(self.selected.min(items.len() - 1)),
            _ => None,
        }
    }
    pub fn primary(&self) -> Command {
        if self.gallery_open {
            return Command::ReplayMemory;
        }
        self.selected_choice()
            .map_or(Command::Advance, Command::Choose)
    }
    pub fn focus_choice(&mut self, index: usize) -> bool {
        if let View::Choices(items) = self.engine.view()
            && index < items.len()
            && index != self.selected
        {
            self.selected = index;
            self.scroll = 0;
            return true;
        }
        false
    }
    pub fn cycle_locale(&mut self) -> &str {
        let locales = self.engine.locales();
        let i = locales
            .iter()
            .position(|locale| *locale == self.engine.locale())
            .unwrap_or(0);
        let next = locales[(i + 1) % locales.len()].to_owned();
        self.engine.set_locale(&next).expect("listed locale");
        self.scroll = 0;
        self.engine.locale()
    }
    pub fn slot_label(&self) -> String {
        match self.slot {
            0 => "Default".into(),
            7 => "Quick".into(),
            8 => "Auto".into(),
            n => format!("Slot {n}"),
        }
    }
    pub fn autosave_enabled(&self) -> bool {
        self.autosave
    }
    fn save_path(&self, base: &Path, command: Command) -> std::path::PathBuf {
        let slot = match command {
            Command::QuickSave | Command::QuickLoad => 7,
            Command::SaveAuto => 8,
            _ => self.slot,
        };
        if slot == 0 {
            return base.to_owned();
        }
        let suffix = match slot {
            7 => "quick".into(),
            8 => "auto".into(),
            n => format!("slot-{n}"),
        };
        let mut name = base.as_os_str().to_os_string();
        // Retain JSON checkpoint format for bundled games even with a suffix.
        name.push(format!(
            ".{suffix}.{}",
            if base.extension().is_some_and(|ext| ext == "json") {
                "json"
            } else {
                "save"
            }
        ));
        name.into()
    }
    pub fn dispatch(&mut self, command: Command, save: &Path) -> Result<(), String> {
        if self.progress.replaying()
            && !matches!(
                command,
                Command::Advance
                    | Command::Choose(_)
                    | Command::Back
                    | Command::ReturnReplay
                    | Command::FocusNext
                    | Command::FocusPrevious
                    | Command::PageUp
                    | Command::PageDown
            )
        {
            return Err("Return to your story first".into());
        }
        if self.gallery_open
            && !matches!(
                command,
                Command::ToggleGallery
                    | Command::GalleryNext
                    | Command::GalleryPrevious
                    | Command::ReplayMemory
            )
        {
            return Err("Close the gallery first".into());
        }
        let read = matches!(command, Command::Advance)
            .then(|| read_key(&self.engine))
            .flatten();
        match command {
            Command::ToggleGallery => {
                self.gallery_open = !self.gallery_open;
                self.stop_playback();
                return Ok(());
            }
            Command::GalleryNext | Command::GalleryPrevious => {
                let count = self.progress.gallery().len().max(1);
                self.gallery_index = if command == Command::GalleryNext {
                    (self.gallery_index + 1) % count
                } else {
                    (self.gallery_index + count - 1) % count
                };
                return Ok(());
            }
            Command::ReplayMemory => {
                self.progress
                    .start_replay(self.gallery_index, &mut self.engine)?;
                self.gallery_open = false;
                self.stop_playback();
            }
            Command::ReturnReplay => {
                self.progress.return_replay(&mut self.engine)?;
                self.stop_playback();
            }
            Command::CyclePlayback => {
                self.playback = match self.playback {
                    Playback::Off => Playback::Auto,
                    Playback::Auto => Playback::Skip,
                    Playback::Skip => Playback::Off,
                };
                return Ok(());
            }
            Command::CyclePacing => {
                self.pacing = match self.pacing {
                    Pacing::Instant => Pacing::Readable,
                    Pacing::Readable => Pacing::Slow,
                    Pacing::Slow => Pacing::Instant,
                };
                return Ok(());
            }
            Command::FocusNext | Command::FocusPrevious => {
                let View::Choices(items) = self.engine.view() else {
                    return Err("no choices to focus".into());
                };
                let index = if command == Command::FocusNext {
                    (self.selected + 1) % items.len()
                } else {
                    (self.selected + items.len() - 1) % items.len()
                };
                self.focus_choice(index);
                return Ok(());
            }
            Command::Advance => self
                .engine
                .apply(Action::Advance)
                .map_err(|e| e.to_string())?,
            Command::Choose(i) => self
                .engine
                .apply(Action::Choose(i))
                .map_err(|e| e.to_string())?,
            Command::Back => {
                if !self.progress.can_rollback(&self.engine) {
                    return Err("No earlier interaction".into());
                }
                self.engine.rollback().map_err(|e| e.to_string())?;
            }
            Command::CycleSlot => {
                self.slot = (self.slot + 1) % 9;
                return Ok(());
            }
            Command::ToggleAutosave => {
                self.autosave = !self.autosave;
                return Ok(());
            }
            Command::Save | Command::QuickSave | Command::SaveAuto => {
                if command == Command::Save && self.slot == 8 {
                    return Err("Autosave is reserved; select a manual slot".into());
                }
                let path = self.save_path(save, command);
                let save = path.as_path();
                let token = if let Some(revision) = &self.bundle_revision {
                    MediaCheckpoint::for_revision(revision, &self.engine.save())?.json()
                } else if save.extension().is_some_and(|ext| ext == "json") {
                    self.checkpoint().json()
                } else {
                    self.engine.save()
                };
                write_save(save, &token).map_err(|e| e.to_string())?;
                return Ok(());
            }
            Command::Load | Command::QuickLoad => {
                let path = self.save_path(save, command);
                let token = read_text(&path, FILE_LIMIT)?;
                if let Some(revision) = &self.bundle_revision {
                    let checkpoint = MediaCheckpoint::parse(&token)?;
                    self.engine
                        .restore(checkpoint.save_for(revision)?)
                        .map_err(|e| e.to_string())?;
                } else if token.trim_start().starts_with('{') {
                    let checkpoint = Checkpoint::parse(&token)?;
                    if checkpoint.source != self.source || checkpoint.assets != self.assets {
                        return Err(
                            "checkpoint does not match current story revision or assets".into()
                        );
                    }
                    self.engine
                        .restore(&checkpoint.save)
                        .map_err(|e| e.to_string())?;
                } else {
                    if token.len() > storyloom_core::MAX_SAVE {
                        return Err("save exceeds size limit".into());
                    }
                    self.engine.restore(&token).map_err(|e| e.to_string())?;
                }
            }
            Command::Restart => self.engine.restart().map_err(|e| e.to_string())?,
            Command::PageUp => {
                self.scroll = self.scroll.saturating_sub(1);
                return Ok(());
            }
            Command::PageDown => {
                self.scroll = self.scroll.saturating_add(1).min(65536);
                return Ok(());
            }
        }
        if matches!(command, Command::Advance | Command::Choose(_)) {
            self.progress.record(read, &self.engine);
            self.progress.after_replay_action(&mut self.engine)?;
        } else if !matches!(command, Command::ReplayMemory) {
            self.stop_playback();
        }
        self.scroll = 0;
        self.selected = 0;
        self.revealed = None;
        Ok(())
    }
}
fn write_save(path: &Path, token: &str) -> std::io::Result<()> {
    let mut temp = path.as_os_str().to_os_string();
    temp.push(format!(".{}.tmp", std::process::id()));
    let temp = std::path::PathBuf::from(temp);
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temp)?;
    let result = (|| {
        file.write_all(token.as_bytes())?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temp, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}
