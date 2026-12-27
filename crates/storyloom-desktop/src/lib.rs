//! Portable, deterministic desktop input/layout and save handling.
//! Native window and GPU code is kept behind the opt-in native feature.
use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::Path,
};
use storyloom_core::{Action, Engine, Story, UiItem, UiKind, View};
use storyloom_project::{
    Asset, Checkpoint, FILE_LIMIT, MediaBundle, MediaCheckpoint, Project, read_text,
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
        let mut layout = Self::for_engine(host.engine());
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
            button.rect.x = 20. + i as f32 * 120.;
            button.rect.w = 110.;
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
                    x: 500. + i as f32 * 120.,
                    y: 493.,
                    w: 110.,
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
        Self::with_content(source, Vec::new())
    }
    pub fn from_project(project: Project) -> Result<Self, String> {
        Self::with_content(&project.source, project.assets)
    }
    pub fn from_bundle(bundle: MediaBundle) -> Result<Self, String> {
        let revision = bundle.revision().to_owned();
        let mut host = Self::from_project(bundle.into_project())?;
        host.bundle_revision = Some(revision);
        Ok(host)
    }
    pub fn from_checkpoint(checkpoint: Checkpoint) -> Result<Self, String> {
        let mut host = Self::with_content(&checkpoint.source, checkpoint.assets)?;
        host.engine
            .restore(&checkpoint.save)
            .map_err(|e| e.to_string())?;
        Ok(host)
    }
    fn with_content(source: &str, assets: Vec<Asset>) -> Result<Self, String> {
        let story = Story::parse(source).map_err(|e| e.to_string())?;
        let engine = Engine::new(story).map_err(|e| e.to_string())?;
        Ok(Self {
            bundle_revision: None,
            source: source.into(),
            assets,
            engine,
            scroll: 0,
            selected: 0,
            slot: 0,
            autosave: false,
        })
    }
    pub fn assets(&self) -> &[Asset] {
        &self.assets
    }
    pub fn checkpoint(&self) -> Checkpoint {
        Checkpoint {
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
        match command {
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
            Command::Back => self.engine.rollback().map_err(|e| e.to_string())?,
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
        self.scroll = 0;
        self.selected = 0;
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
