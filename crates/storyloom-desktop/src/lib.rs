//! Portable, deterministic desktop input/layout and save handling.
//! Native window and GPU code is kept behind the opt-in native feature.
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::Path,
};
use storyloom_core::{Action, Engine, Story, View};

pub const WIDTH: f32 = 960.;
pub const HEIGHT: f32 = 540.;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    Advance,
    Choose(usize),
    Back,
    Save,
    Load,
    Restart,
    PageUp,
    PageDown,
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
pub struct Layout {
    pub panel: Rect,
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
        Self { panel, buttons }
    }
    pub fn hit(&self, x: f32, y: f32) -> Option<Command> {
        self.buttons
            .iter()
            .find(|b| b.rect.contains(x, y))
            .map(|b| b.command)
    }
}
pub struct Host {
    story: Story,
    engine: Engine,
    scroll: usize,
}
impl Host {
    pub fn new(source: &str) -> Result<Self, String> {
        let story = Story::parse(source).map_err(|e| e.to_string())?;
        let engine = Engine::new(story.clone()).map_err(|e| e.to_string())?;
        Ok(Self {
            story,
            engine,
            scroll: 0,
        })
    }
    pub fn engine(&self) -> &Engine {
        &self.engine
    }
    pub fn scroll(&self) -> usize {
        self.scroll
    }
    pub fn dispatch(&mut self, command: Command, save: &Path) -> Result<(), String> {
        match command {
            Command::Advance => self
                .engine
                .apply(Action::Advance)
                .map_err(|e| e.to_string())?,
            Command::Choose(i) => self
                .engine
                .apply(Action::Choose(i))
                .map_err(|e| e.to_string())?,
            Command::Back => self.engine.rollback().map_err(|e| e.to_string())?,
            Command::Save => {
                write_save(save, &self.engine.save()).map_err(|e| e.to_string())?;
                return Ok(());
            }
            Command::Load => {
                let mut token = String::new();
                File::open(save)
                    .map_err(|e| e.to_string())?
                    .take(1101)
                    .read_to_string(&mut token)
                    .map_err(|e| e.to_string())?;
                if token.len() > 1100 {
                    return Err("save exceeds size limit".into());
                }
                self.engine =
                    Engine::load(self.story.clone(), &token).map_err(|e| e.to_string())?;
            }
            Command::Restart => {
                self.engine = Engine::new(self.story.clone()).map_err(|e| e.to_string())?
            }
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
