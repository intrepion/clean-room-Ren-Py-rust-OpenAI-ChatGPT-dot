//! Deterministic story interpreter; optional bounded author scripting.
#[cfg(feature = "scripting")]
mod scripting;
use std::collections::BTreeMap;
use std::fmt;
mod authoring;
mod dialogue;
use dialogue::FormatText;
pub use dialogue::{DialogueMode, TextEffect};
mod rig;
mod ui;
pub use rig::RigMesh;
use rig::{RigInstance, RigLibrary};
use ui::UiWidget;
pub use ui::{UiItem, UiKind, UiLayout, UiRect, UiScreen, UiStyle, ui_hex};

pub const MAX_SOURCE: usize = 512 * 1024;
pub const MAX_ACTIONS: usize = 32 * 1024;
/// Maximum ASCII SL1 token, including its 21-byte version/fingerprint header.
pub const MAX_SAVE: usize = 21 + MAX_ACTIONS;
const MAX_AUTO: usize = 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error(String);
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for Error {}
fn error(message: impl Into<String>) -> Error {
    Error(message.into())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice {
    pub text: String,
    target: String,
}
/// Ordered, bounded stage positions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Slot {
    Left,
    Center,
    Right,
}
impl Slot {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Center => "center",
            Self::Right => "right",
        }
    }
    fn parse(s: &str) -> Result<Self, Error> {
        match s {
            "left" => Ok(Self::Left),
            "center" => Ok(Self::Center),
            "right" => Ok(Self::Right),
            _ => Err(error("invalid sprite slot")),
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sprite {
    pub character: String,
    pub pose: String,
    pub transform: Transform,
}
/// Integer stage-percent offsets, scale and opacity. Host interpolation is visual only.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Transform {
    pub x: i16,
    pub y: i16,
    pub scale: i16,
    pub opacity: i16,
}
impl Default for Transform {
    fn default() -> Self {
        Self {
            x: 0,
            y: 0,
            scale: 100,
            opacity: 100,
        }
    }
}
impl Transform {
    fn parse(x: &str, y: &str, scale: &str, opacity: &str) -> Result<Self, Error> {
        let number = |s: &str| {
            s.parse::<i16>()
                .map_err(|_| error("invalid transform integer"))
        };
        let t = Self {
            x: number(x)?,
            y: number(y)?,
            scale: number(scale)?,
            opacity: number(opacity)?,
        };
        if !(-100..=100).contains(&t.x)
            || !(-100..=100).contains(&t.y)
            || !(25..=200).contains(&t.scale)
            || !(0..=100).contains(&t.opacity)
        {
            return Err(error("transform outside bounds"));
        }
        Ok(t)
    }
}
/// Host animation hint only; simulation never depends on wall-clock time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Transition {
    Cut,
    Fade,
    Dissolve,
    Slide,
}
impl Transition {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Cut => "cut",
            Self::Fade => "fade",
            Self::Dissolve => "dissolve",
            Self::Slide => "slide",
        }
    }
    pub fn duration_ms(self) -> u16 {
        match self {
            Self::Cut => 0,
            Self::Fade => 220,
            Self::Dissolve => 350,
            Self::Slide => 300,
        }
    }
    fn parse(s: &str) -> Result<Self, Error> {
        match s {
            "cut" => Ok(Self::Cut),
            "fade" => Ok(Self::Fade),
            "dissolve" => Ok(Self::Dissolve),
            "slide" => Ok(Self::Slide),
            _ => Err(error("invalid transition")),
        }
    }
}
#[derive(Debug, Clone, Copy)]
enum Comparison {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}
impl Comparison {
    fn parse(value: &str) -> Result<Self, Error> {
        match value {
            "eq" => Ok(Self::Eq),
            "ne" => Ok(Self::Ne),
            "lt" => Ok(Self::Lt),
            "le" => Ok(Self::Le),
            "gt" => Ok(Self::Gt),
            "ge" => Ok(Self::Ge),
            _ => Err(error("invalid numeric comparison")),
        }
    }
    fn test(self, left: i64, right: i64) -> bool {
        match self {
            Self::Eq => left == right,
            Self::Ne => left != right,
            Self::Lt => left < right,
            Self::Le => left <= right,
            Self::Gt => left > right,
            Self::Ge => left >= right,
        }
    }
}
fn integer(value: &str) -> Result<i64, Error> {
    value.parse().map_err(|_| error("invalid signed integer"))
}
/// Music persists until changed; sound and voice are cues for one interaction.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AudioState {
    pub music: Option<String>,
    pub sound: Option<String>,
    pub voice: Option<String>,
}
#[derive(Debug, Clone, Copy)]
enum AudioChannel {
    Music,
    Sound,
    Voice,
}
impl AudioChannel {
    fn parse(channel: &str) -> Result<Self, Error> {
        match channel {
            "music" => Ok(Self::Music),
            "sound" => Ok(Self::Sound),
            "voice" => Ok(Self::Voice),
            _ => Err(error("invalid audio channel")),
        }
    }
    fn slot(self, audio: &mut AudioState) -> &mut Option<String> {
        match self {
            Self::Music => &mut audio.music,
            Self::Sound => &mut audio.sound,
            Self::Voice => &mut audio.voice,
        }
    }
}
/// Portable high-contrast dialogue and menu palettes, independent of player settings.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Theme {
    #[default]
    Classic,
    Midnight,
    Rose,
}
impl Theme {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Classic => "classic",
            Self::Midnight => "midnight",
            Self::Rose => "rose",
        }
    }
    fn parse(name: &str) -> Result<Self, Error> {
        match name {
            "classic" => Ok(Self::Classic),
            "midnight" => Ok(Self::Midnight),
            "rose" => Ok(Self::Rose),
            _ => Err(error("invalid theme")),
        }
    }
}
/// Author-selected position for the interactive dialogue/choice panel.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum PanelPlacement {
    #[default]
    Bottom,
    Top,
}
impl PanelPlacement {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Bottom => "bottom",
            Self::Top => "top",
        }
    }
    fn parse(value: &str) -> Result<Self, Error> {
        match value {
            "bottom" => Ok(Self::Bottom),
            "top" => Ok(Self::Top),
            _ => Err(error("invalid panel placement")),
        }
    }
}
/// Bounded author-selected typography; host layout cannot mutate the journal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Typography {
    pub family: &'static str,
    pub align: &'static str,
    pub scale: u8,
}
impl Default for Typography {
    fn default() -> Self {
        Self {
            family: "classic",
            align: "auto",
            scale: 100,
        }
    }
}
impl Typography {
    fn parse(value: &str) -> Result<Self, Error> {
        let [family, align, scale] = fields(value)?;
        let family = match family {
            "classic" => "classic",
            "sans" => "sans",
            "serif" => "serif",
            "mono" => "mono",
            _ => return Err(error("invalid typography family")),
        };
        let align = match align {
            "auto" => "auto",
            "center" => "center",
            "end" => "end",
            _ => return Err(error("invalid typography alignment")),
        };
        let scale = scale
            .parse::<u8>()
            .map_err(|_| error("invalid typography scale"))?;
        if !(80..=120).contains(&scale) {
            return Err(error("typography scale outside 80..120"));
        }
        Ok(Self {
            family,
            align,
            scale,
        })
    }
}
/// One-interaction video cue; host controls and playback time are presentation only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoCue {
    pub asset: String,
    pub poster: String,
    pub caption: String,
    pub looping: bool,
}
impl VideoCue {
    fn parse(s: &str) -> Result<Self, Error> {
        let [asset, poster, caption, mode] = fields(s)?;
        if !identifier(asset) || !identifier(poster) || caption.len() > 512 {
            return Err(error("invalid video asset, poster or caption"));
        }
        let looping = match mode {
            "once" => false,
            "loop" => true,
            _ => return Err(error("video mode must be once or loop")),
        };
        Ok(Self {
            asset: asset.into(),
            poster: poster.into(),
            caption: caption.into(),
            looping,
        })
    }
}
#[derive(Debug, Clone)]
enum Command {
    Say(String, String),
    SayFormat(String, FormatText),
    SayRich(String, String, Vec<TextEffect>),
    DialogueMode(DialogueMode),
    PageBreak,
    Call(String),
    Return,
    UseUi(String),
    Choices(Vec<Choice>),
    Set(String, String),
    Add(String, i64),
    WhenNum(String, Comparison, i64, String),
    Roll(String, u32),
    #[cfg(feature = "scripting")]
    Script(scripting::Script),
    Play(AudioChannel, String),
    Stop(AudioChannel),
    Show(Slot, Sprite),
    Hide(String),
    Transition(Transition, u16),
    Transform(String, Transform),
    Theme(Theme),
    Panel(PanelPlacement),
    Screen(String, String),
    Ui(UiLayout),
    UiStyle(UiStyle),
    Widget(UiWidget),
    WidgetIf(String, String, UiWidget),
    RigShow(String, Slot),
    RigPlay(String, String),
    RigHide(String),
    Typography(Typography),
    Video(VideoCue),
    StopVideo,
    Place(String, UiRect),
    When(String, String, String),
    Go(String),
    End,
}
#[derive(Debug, Clone)]
struct Scene {
    line: usize,
    bg: String,
    commands: Vec<Command>,
    command_lines: Vec<usize>,
}
#[derive(Debug, Clone)]
pub struct Story {
    scenes: BTreeMap<String, Scene>,
    fingerprint: u64,
    translations: BTreeMap<String, BTreeMap<String, String>>,
    rig_library: RigLibrary,
    ui_templates: BTreeMap<String, UiScreen>,
}
fn identifier(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-')
}
fn fields<const N: usize>(s: &str) -> Result<[&str; N], Error> {
    let invalid = || error(format!("expected {N} nonempty pipe-separated fields"));
    let mut parts = s.split('|').map(str::trim);
    let mut values = [""; N];
    for value in &mut values {
        *value = parts
            .next()
            .filter(|v| !v.is_empty())
            .ok_or_else(&invalid)?;
    }
    if parts.next().is_some() {
        return Err(invalid());
    }
    Ok(values)
}

fn terminal(command: &Command) -> bool {
    matches!(
        command,
        Command::Go(_) | Command::Choices(_) | Command::End | Command::Return
    )
}
impl Story {
    /// Sorted, unique dialogue speakers in the validated source.
    pub fn speakers(&self) -> Vec<&str> {
        let mut speakers = std::collections::BTreeSet::new();
        for scene in self.scenes.values() {
            for command in &scene.commands {
                if let Command::Say(speaker, _)
                | Command::SayFormat(speaker, _)
                | Command::SayRich(speaker, _, _) = command
                {
                    speakers.insert(speaker.as_str());
                }
            }
        }
        speakers.into_iter().collect()
    }
    /// Sorted, unique background identifiers.
    pub fn backgrounds(&self) -> Vec<&str> {
        self.scenes
            .values()
            .map(|scene| scene.bg.as_str())
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect()
    }
    /// Parses original Storyloom text. All references must resolve.
    pub fn parse(source: &str) -> Result<Self, Error> {
        if source.len() > MAX_SOURCE {
            return Err(error("story exceeds size limit"));
        }
        let mut scenes = BTreeMap::<String, Scene>::new();
        let mut current = None::<String>;
        let mut translations = BTreeMap::<String, BTreeMap<String, String>>::new();
        let mut rig_library = RigLibrary::default();
        let mut characters = BTreeMap::<String, String>::new();
        let mut ui_templates = BTreeMap::<String, UiScreen>::new();
        let mut lines = source.lines().enumerate();
        while let Some((index, line)) = lines.next() {
            let mut block = String::new();
            let line = if line.trim() == "script-begin" {
                block.push_str("script ");
                let mut closed = false;
                for (_, body) in lines.by_ref() {
                    if body.trim() == "script-end" {
                        closed = true;
                        break;
                    }
                    block.push_str(body);
                    block.push('\n');
                }
                if !closed {
                    return Err(error(format!(
                        "line {}: unterminated script block",
                        index + 1
                    )));
                }
                block.trim()
            } else {
                line.trim()
            };
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let result = (|| {
                let (verb, rest) = line.split_once(' ').unwrap_or((line, ""));
                if matches!(
                    verb,
                    "rig" | "rig-layer" | "rig-clip" | "rig-key" | "rig-opacity"
                ) {
                    return rig_library.define(verb, rest);
                }
                if verb == "character" {
                    let [id, display] = fields(rest)?;
                    if !identifier(id)
                        || display.len() > 80
                        || characters.len() >= 128
                        || characters.contains_key(id)
                    {
                        return Err(error("invalid or duplicate character"));
                    }
                    characters.insert(id.into(), display.into());
                    return Ok(());
                }
                if matches!(
                    verb,
                    "ui-template"
                        | "template-style"
                        | "template-widget"
                        | "template-place"
                        | "template-embed"
                ) {
                    return ui::define_template(&mut ui_templates, verb, rest);
                }
                if verb == "translate" {
                    let [locale, original, translated] = fields(rest)?;
                    if !identifier(locale) || locale == "default" {
                        return Err(error("invalid locale"));
                    }
                    if translations.len() >= 32 && !translations.contains_key(locale) {
                        return Err(error("too many locales"));
                    }
                    if translations
                        .entry(locale.into())
                        .or_default()
                        .insert(original.into(), translated.into())
                        .is_some()
                    {
                        return Err(error("duplicate translation"));
                    }
                    return Ok(());
                }
                if verb == "scene" {
                    let [id, bg] = fields(rest)?;
                    if !identifier(id) || !identifier(bg) || scenes.contains_key(id) {
                        return Err(error("invalid or duplicate scene"));
                    }
                    scenes.insert(
                        id.into(),
                        Scene {
                            line: index + 1,
                            bg: bg.into(),
                            commands: Vec::new(),
                            command_lines: Vec::new(),
                        },
                    );
                    current = Some(id.into());
                    return Ok(());
                }
                let scene = scenes
                    .get_mut(current.as_deref().unwrap_or(""))
                    .ok_or_else(|| error("command outside scene"))?;
                if verb == "choice" {
                    let [text, target] = fields(rest)?;
                    let choice = Choice {
                        text: text.into(),
                        target: target.into(),
                    };
                    if let Some(Command::Choices(choices)) = scene.commands.last_mut() {
                        if choices.len() >= 16 {
                            return Err(error("too many choices"));
                        }
                        choices.push(choice);
                        return Ok(());
                    }
                    if scene.commands.last().is_some_and(terminal) {
                        return Err(error("command after terminator"));
                    }
                    scene.commands.push(Command::Choices(vec![choice]));
                    scene.command_lines.push(index + 1);
                    return Ok(());
                }
                if scene.commands.last().is_some_and(terminal) {
                    return Err(error("command after terminator"));
                }
                let command = match verb {
                    "say" => {
                        let [speaker, text] = fields(rest)?;
                        Command::Say(speaker.into(), text.into())
                    }
                    "speak" => {
                        let [id, text] = fields(rest)?;
                        let display = characters
                            .get(id)
                            .ok_or_else(|| error("unknown character"))?;
                        Command::Say(display.clone(), text.into())
                    }
                    "say-format" => {
                        let [speaker, text] = fields(rest)?;
                        Command::SayFormat(speaker.into(), FormatText::parse(text)?)
                    }
                    "say-rich" => {
                        let [speaker, text] = fields(rest)?;
                        let (line, effects) = dialogue::rich_text(text)?;
                        Command::SayRich(speaker.into(), line, effects)
                    }
                    "dialogue-mode" => Command::DialogueMode(DialogueMode::parse(rest)?),
                    "page-break" if rest.is_empty() => Command::PageBreak,
                    "call" if identifier(rest) => Command::Call(rest.into()),
                    "return" if rest.is_empty() => Command::Return,
                    "ui-use" if ui_templates.contains_key(rest) => Command::UseUi(rest.into()),
                    "set" => {
                        let [key, value] = fields(rest)?;
                        if !identifier(key) {
                            return Err(error("invalid variable"));
                        }
                        Command::Set(key.into(), value.into())
                    }
                    "add" => {
                        let [key, amount] = fields(rest)?;
                        if !identifier(key) {
                            return Err(error("invalid variable"));
                        }
                        Command::Add(key.into(), integer(amount)?)
                    }
                    "when-num" => {
                        let [key, op, limit, target] = fields(rest)?;
                        if !identifier(key) {
                            return Err(error("invalid variable"));
                        }
                        Command::WhenNum(
                            key.into(),
                            Comparison::parse(op)?,
                            integer(limit)?,
                            target.into(),
                        )
                    }
                    "roll" => {
                        let [key, sides] = fields(rest)?;
                        if !identifier(key) {
                            return Err(error("invalid variable"));
                        }
                        let sides: u32 = sides.parse().map_err(|_| error("invalid roll sides"))?;
                        if !(2..=1_000_000).contains(&sides) {
                            return Err(error("roll sides must be between 2 and 1000000"));
                        }
                        Command::Roll(key.into(), sides)
                    }
                    #[cfg(feature = "scripting")]
                    "script" => Command::Script(scripting::Script::compile(rest)?),
                    "play" => {
                        let [channel, asset] = fields(rest)?;
                        if !identifier(asset) {
                            return Err(error("invalid audio asset"));
                        }
                        Command::Play(AudioChannel::parse(channel)?, asset.into())
                    }
                    "stop" => Command::Stop(AudioChannel::parse(rest)?),
                    "when" => {
                        let [key, value, target] = fields(rest)?;
                        if !identifier(key) {
                            return Err(error("invalid variable"));
                        }
                        Command::When(key.into(), value.into(), target.into())
                    }
                    "video" => Command::Video(VideoCue::parse(rest)?),
                    "stop-video" if rest.is_empty() => Command::StopVideo,
                    "rig-show" => {
                        let [id, slot] = fields(rest)?;
                        rig_library.get(id)?.validate_show()?;
                        Command::RigShow(id.into(), Slot::parse(slot)?)
                    }
                    "rig-play" => {
                        let [id, clip] = fields(rest)?;
                        rig_library.get(id)?.validate_clip(clip)?;
                        Command::RigPlay(id.into(), clip.into())
                    }
                    "rig-hide" => {
                        rig_library.get(rest)?;
                        Command::RigHide(rest.into())
                    }
                    "show" => {
                        let [id, pose, slot] = fields(rest)?;
                        if !identifier(id) || !identifier(pose) {
                            return Err(error("invalid sprite character or pose"));
                        }
                        Command::Show(
                            Slot::parse(slot)?,
                            Sprite {
                                character: id.into(),
                                pose: pose.into(),
                                transform: Transform::default(),
                            },
                        )
                    }
                    "hide" if identifier(rest) => Command::Hide(rest.into()),
                    "typography" => Command::Typography(Typography::parse(rest)?),
                    "theme" => Command::Theme(Theme::parse(rest)?),
                    "panel" => Command::Panel(PanelPlacement::parse(rest)?),
                    "ui" => Command::Ui(UiLayout::parse(rest)?),
                    "ui-style" => Command::UiStyle(UiStyle::parse(rest)?),
                    "widget" => Command::Widget(UiWidget::parse(rest)?),
                    "widget-if" => {
                        let mut parts = rest.splitn(3, '|').map(str::trim);
                        let key = parts
                            .next()
                            .ok_or_else(|| error("missing widget condition"))?;
                        let expected = parts
                            .next()
                            .ok_or_else(|| error("missing widget condition value"))?;
                        let widget = UiWidget::parse(
                            parts
                                .next()
                                .ok_or_else(|| error("missing conditional widget"))?,
                        )?;
                        if !identifier(key)
                            || expected.is_empty()
                            || matches!(
                                widget.kind,
                                UiKind::Choice(..) | UiKind::Slider(..) | UiKind::Advance
                            )
                        {
                            return Err(error(
                                "conditional widgets require a valid variable and passive widget",
                            ));
                        }
                        Command::WidgetIf(key.into(), expected.into(), widget)
                    }
                    "place" => {
                        let [id, x, y, w, h] = fields(rest)?;
                        Command::Place(id.into(), UiRect::parse(x, y, w, h)?)
                    }
                    "screen" => {
                        let [title, prompt] = fields(rest)?;
                        if title.len() > 80 || prompt.len() > 320 {
                            return Err(error("screen text exceeds bounds"));
                        }
                        Command::Screen(title.into(), prompt.into())
                    }
                    "transform" => {
                        let [character, x, y, scale, opacity] = fields(rest)?;
                        if !identifier(character) {
                            return Err(error("invalid sprite character"));
                        }
                        Command::Transform(
                            character.into(),
                            Transform::parse(x, y, scale, opacity)?,
                        )
                    }
                    "transition" => {
                        let (name, duration) = rest
                            .split_once('|')
                            .map_or((rest, None), |(a, b)| (a, Some(b)));
                        let transition = Transition::parse(name)?;
                        let ms = match duration {
                            Some(ms) => ms
                                .parse::<u16>()
                                .map_err(|_| error("invalid transition duration"))?,
                            None => transition.duration_ms(),
                        };
                        if ms > 2000 {
                            return Err(error("transition duration exceeds 2000 ms"));
                        }
                        Command::Transition(transition, ms)
                    }
                    "go" if identifier(rest) => Command::Go(rest.into()),
                    "end" if rest.is_empty() => Command::End,
                    _ => return Err(error("unknown or invalid command")),
                };
                scene.commands.push(command);
                scene.command_lines.push(index + 1);
                Ok(())
            })();
            result.map_err(|e| error(format!("line {}: {e}", index + 1)))?;
        }
        if !scenes.contains_key("start") {
            return Err(error("missing start scene"));
        }
        for (name, scene) in &scenes {
            if !scene.commands.last().is_some_and(terminal) {
                return Err(error(format!("scene {name} needs go, choices or end")));
            }
            let validate = |target: &str| {
                if scenes.contains_key(target) {
                    Ok(())
                } else {
                    Err(error(format!("unknown target {target} in {name}")))
                }
            };
            for command in &scene.commands {
                match command {
                    Command::Go(target)
                    | Command::Call(target)
                    | Command::When(_, _, target)
                    | Command::WhenNum(_, _, _, target) => validate(target)?,
                    Command::Choices(items) => {
                        for item in items {
                            validate(&item.target)?;
                        }
                    }
                    _ => {}
                }
            }
        }
        let fingerprint = source.bytes().fold(0xcbf29ce484222325_u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
        });
        Ok(Self {
            scenes,
            fingerprint,
            translations,
            rig_library,
            ui_templates,
        })
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Advance,
    Choose(usize),
}
#[derive(Debug, PartialEq, Eq)]
pub enum View<'a> {
    Dialogue { speaker: &'a str, text: &'a str },
    Choices(&'a [Choice]),
    End,
}
/// A past accepted interaction, borrowed from immutable story text.
#[derive(Debug, PartialEq, Eq)]
pub enum HistoryEntry<'a> {
    Dialogue { speaker: &'a str, text: &'a str },
    Choice { text: &'a str },
}
#[derive(Debug, Clone)]
struct RecordedAction {
    action: Action,
    formatted: Option<String>,
    scene: String,
    pc: usize,
}
#[derive(Clone, Debug)]
struct State {
    scene: String,
    pc: usize,
    variables: BTreeMap<String, String>,
    random: u64,
    #[cfg(feature = "scripting")]
    script_calls: usize,
    audio: AudioState,
    sprites: BTreeMap<Slot, Sprite>,
    transition: Transition,
    transition_ms: u16,
    theme: Theme,
    typography: Typography,
    panel: PanelPlacement,
    screen: Option<(String, String)>,
    ui: Option<UiScreen>,
    rigs: BTreeMap<Slot, RigInstance>,
    video: Option<VideoCue>,
    returns: Vec<(String, usize)>,
    dialogue_mode: DialogueMode,
    novel_page: Vec<(String, String)>,
    formatted: Option<String>,
}
// SplitMix64: shared deterministic random stream, never security or real gambling.
fn roll_seed(state: &mut u64, sides: u32) -> u64 {
    *state = state.wrapping_add(0x9e3779b97f4a7c15);
    let mut value = *state;
    value = (value ^ (value >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    value = (value ^ (value >> 27)).wrapping_mul(0x94d049bb133111eb);
    ((value ^ (value >> 31)) % u64::from(sides)) + 1
}
impl State {
    fn number(&self, key: &str) -> Result<i64, Error> {
        integer(
            self.variables
                .get(key)
                .ok_or_else(|| error("numeric variable not initialized"))?,
        )
    }
    fn roll(&mut self, sides: u32) -> u64 {
        roll_seed(&mut self.random, sides)
    }
    fn jump(&mut self, story: &Story, target: &str) {
        if story.scenes[&self.scene].bg != story.scenes[target].bg {
            self.sprites.clear();
            self.rigs.clear();
        }
        self.scene = target.into();
        self.pc = 0;
    }
    fn command<'a>(&self, story: &'a Story) -> &'a Command {
        &story.scenes[&self.scene].commands[self.pc]
    }
    fn settle(&mut self, story: &Story) -> Result<(), Error> {
        #[cfg(feature = "scripting")]
        let start_calls = self.script_calls;
        for _ in 0..MAX_AUTO {
            match self.command(story) {
                Command::Say(..)
                | Command::SayFormat(..)
                | Command::SayRich(..)
                | Command::Choices(_)
                | Command::End => {
                    if let Command::SayFormat(_, template) = self.command(story) {
                        self.formatted = Some(template.render(&self.variables)?);
                    }

                    let advance = matches!(
                        self.command(story),
                        Command::Say(..) | Command::SayFormat(..) | Command::SayRich(..)
                    );
                    let choices = match self.command(story) {
                        Command::Choices(c) => c.len(),
                        _ => 0,
                    };
                    if let Some(ui) = &mut self.ui {
                        ui.resolve_text(&self.variables)?;
                        ui.validate(choices, advance)?;
                    }
                    return Ok(());
                }
                Command::Go(target) => self.jump(story, target),
                Command::Call(target) => {
                    if self.returns.len() >= 32 {
                        return Err(error("scene call depth exceeded"));
                    }
                    self.returns.push((self.scene.clone(), self.pc + 1));
                    self.jump(story, target);
                }
                Command::Return => {
                    let (scene, pc) = self
                        .returns
                        .pop()
                        .ok_or_else(|| error("return without a caller"))?;
                    self.jump(story, &scene);
                    self.pc = pc;
                }
                Command::DialogueMode(mode) => {
                    self.dialogue_mode = *mode;
                    self.novel_page.clear();
                    self.pc += 1;
                }
                Command::PageBreak => {
                    self.novel_page.clear();
                    self.pc += 1;
                }
                Command::UseUi(name) => {
                    self.ui = Some(story.ui_templates[name].clone());
                    self.pc += 1;
                }

                Command::Show(slot, sprite) => {
                    self.sprites
                        .retain(|_, old| old.character != sprite.character);
                    self.sprites.insert(*slot, sprite.clone());
                    self.pc += 1;
                }
                Command::Video(cue) => {
                    self.video = Some(cue.clone());
                    self.pc += 1;
                }
                Command::StopVideo => {
                    self.video = None;
                    self.pc += 1;
                }
                Command::RigShow(name, slot) => {
                    self.rigs.retain(|_, r| r.name != *name);
                    self.rigs.insert(
                        *slot,
                        RigInstance {
                            name: name.clone(),
                            clip: None,
                            cue: false,
                        },
                    );
                    self.pc += 1;
                }
                Command::RigPlay(name, clip) => {
                    let r = self
                        .rigs
                        .values_mut()
                        .find(|r| r.name == *name)
                        .ok_or_else(|| error("cannot animate hidden rig"))?;
                    r.clip = Some(clip.clone());
                    r.cue = true;
                    self.pc += 1;
                }
                Command::RigHide(name) => {
                    self.rigs.retain(|_, r| r.name != *name);
                    self.pc += 1;
                }
                Command::Hide(character) => {
                    self.sprites.retain(|_, old| old.character != *character);
                    self.pc += 1;
                }
                Command::Transform(character, transform) => {
                    let sprite = self
                        .sprites
                        .values_mut()
                        .find(|sprite| sprite.character == *character)
                        .ok_or_else(|| error("cannot transform a hidden sprite"))?;
                    sprite.transform = *transform;
                    self.pc += 1;
                }
                Command::Panel(panel) => {
                    self.panel = *panel;
                    self.pc += 1;
                }
                Command::Typography(style) => {
                    self.typography = *style;
                    self.pc += 1;
                }
                Command::Theme(theme) => {
                    self.theme = *theme;
                    self.pc += 1;
                }
                Command::Ui(layout) => {
                    self.ui = Some(UiScreen::new(*layout));
                    self.pc += 1;
                }
                Command::UiStyle(style) => {
                    self.ui
                        .as_mut()
                        .ok_or_else(|| error("ui-style requires UI"))?
                        .style = *style;
                    self.pc += 1;
                }
                Command::Widget(widget) => {
                    self.ui
                        .as_mut()
                        .ok_or_else(|| error("widget requires UI"))?
                        .add(widget.clone())?;
                    self.pc += 1;
                }
                Command::WidgetIf(key, expected, widget) => {
                    let ui = self
                        .ui
                        .as_mut()
                        .ok_or_else(|| error("widget-if requires UI"))?;
                    if ui.layout == UiLayout::Anchor {
                        return Err(error("conditional widgets require flow layout"));
                    }
                    if self.variables.get(key) == Some(expected) {
                        ui.add(widget.clone())?;
                    }
                    self.pc += 1;
                }
                Command::Place(id, rect) => {
                    self.ui
                        .as_mut()
                        .ok_or_else(|| error("place requires UI"))?
                        .place(id, *rect)?;
                    self.pc += 1;
                }
                Command::Screen(title, prompt) => {
                    self.screen = Some((title.clone(), prompt.clone()));
                    self.pc += 1;
                }
                Command::Transition(transition, ms) => {
                    self.transition = *transition;
                    self.transition_ms = *ms;
                    self.pc += 1;
                }
                Command::Set(key, value) => {
                    self.variables.insert(key.clone(), value.clone());
                    self.pc += 1;
                }
                Command::Add(key, amount) => {
                    let updated = self
                        .number(key)?
                        .checked_add(*amount)
                        .ok_or_else(|| error("numeric addition overflow"))?;
                    self.variables.insert(key.clone(), updated.to_string());
                    self.pc += 1;
                }
                Command::WhenNum(key, op, limit, target) => {
                    if op.test(self.number(key)?, *limit) {
                        self.jump(story, target);
                    } else {
                        self.pc += 1;
                    }
                }
                Command::Roll(key, sides) => {
                    let value = self.roll(*sides);
                    self.variables.insert(key.clone(), value.to_string());
                    self.pc += 1;
                }
                #[cfg(feature = "scripting")]
                Command::Script(script) => {
                    if self.script_calls >= scripting::CALL_LIMIT
                        || self.script_calls - start_calls >= scripting::SETTLE_LIMIT
                    {
                        return Err(error("script execution budget exceeded"));
                    }
                    let (vars, random) = script.run(&self.variables, self.random)?;
                    self.variables = vars;
                    self.random = random;
                    self.script_calls += 1;
                    self.pc += 1;
                }
                Command::Play(channel, asset) => {
                    *channel.slot(&mut self.audio) = Some(asset.clone());
                    self.pc += 1;
                }
                Command::Stop(channel) => {
                    *channel.slot(&mut self.audio) = None;
                    self.pc += 1;
                }
                Command::When(key, value, target) => {
                    if self.variables.get(key) == Some(value) {
                        self.jump(story, target);
                    } else {
                        self.pc += 1;
                    }
                }
            }
        }
        Err(error("automatic instruction limit exceeded"))
    }
}
#[derive(Clone, Debug)]
pub struct Engine {
    story: Story,
    state: State,
    locale: String,
    // Replay journal is the single source of truth for portable saves.
    actions: Vec<RecordedAction>,
}
impl Engine {
    pub fn new(story: Story) -> Result<Self, Error> {
        let mut state = State {
            scene: "start".into(),
            pc: 0,
            variables: BTreeMap::new(),
            random: story.fingerprint,
            #[cfg(feature = "scripting")]
            script_calls: 0,
            audio: AudioState::default(),
            sprites: BTreeMap::new(),
            transition: Transition::Cut,
            transition_ms: 0,
            theme: Theme::default(),
            typography: Typography::default(),
            panel: PanelPlacement::default(),
            screen: None,
            ui: None,
            rigs: BTreeMap::new(),
            video: None,
            returns: Vec::new(),
            dialogue_mode: DialogueMode::default(),
            novel_page: Vec::new(),
            formatted: None,
        };
        state.settle(&story)?;
        Ok(Self {
            story,
            state,
            locale: "default".into(),
            actions: Vec::new(),
        })
    }
    /// Locale selection is presentation-only; it never enters the replay journal.
    pub fn locales(&self) -> Vec<&str> {
        std::iter::once("default")
            .chain(self.story.translations.keys().map(String::as_str))
            .collect()
    }
    pub fn locale(&self) -> &str {
        &self.locale
    }
    pub fn set_locale(&mut self, locale: &str) -> Result<(), Error> {
        if locale != "default" && !self.story.translations.contains_key(locale) {
            return Err(error("unknown locale"));
        }
        self.locale = locale.into();
        Ok(())
    }
    pub fn translate<'a>(&'a self, locale: &str, text: &'a str) -> &'a str {
        self.story
            .translations
            .get(locale)
            .and_then(|catalog| catalog.get(text))
            .map_or(text, String::as_str)
    }
    pub fn translated<'a>(&'a self, text: &'a str) -> &'a str {
        self.translate(&self.locale, text)
    }
    pub fn view(&self) -> View<'_> {
        match self.state.command(&self.story) {
            Command::Say(speaker, text) | Command::SayRich(speaker, text, _) => View::Dialogue {
                speaker: self.translated(speaker),
                text: self.translated(text),
            },
            Command::SayFormat(speaker, _) => View::Dialogue {
                speaker: self.translated(speaker),
                text: self.translated(
                    self.state
                        .formatted
                        .as_deref()
                        .expect("settled formatted line"),
                ),
            },
            Command::Choices(items) => View::Choices(items),
            Command::End => View::End,
            _ => unreachable!("settled state"),
        }
    }
    pub fn dialogue_mode(&self) -> DialogueMode {
        self.state.dialogue_mode
    }
    pub fn text_effects(&self) -> &[TextEffect] {
        match self.state.command(&self.story) {
            Command::SayRich(_, text, effects) if self.translated(text) == text => effects,
            _ => &[],
        }
    }
    /// Previous paragraphs on the current authored page (bounded, deterministic).
    pub fn novel_page(&self) -> impl Iterator<Item = (&str, &str)> {
        self.state
            .novel_page
            .iter()
            .map(|(s, t)| (self.translated(s), self.translated(t)))
    }
    /// Header (mode), effect spans, then alternating previous speaker/text fields.
    pub fn dialogue_wire(&self) -> String {
        let mut wire = self.dialogue_mode().as_str().to_owned();
        wire.push('\n');
        let mut spans = Vec::new();
        for effect in self.text_effects() {
            spans.push(format!("{},{},{}", effect.start, effect.end, effect.style));
        }
        wire.push_str(&spans.join(";"));
        for (speaker, text) in self.novel_page() {
            wire.push('\n');
            wire.push_str(speaker);
            wire.push('\n');
            wire.push_str(text);
        }
        wire
    }
    /// Exact settled interaction position, independent of locale and visual background.
    pub fn interaction_position(&self) -> (&str, usize) {
        (&self.state.scene, self.state.pc)
    }
    /// Parser line numbers for the current scene header and settled interaction.
    /// A grouped choice reports its first choice line. This is author metadata,
    /// never an instruction cursor for automatic commands or a saved identifier.
    pub fn interaction_source_lines(&self) -> (usize, usize) {
        let scene = &self.story.scenes[&self.state.scene];
        (scene.line, scene.command_lines[self.state.pc])
    }
    pub fn background(&self) -> &str {
        &self.story.scenes[&self.state.scene].bg
    }
    pub fn variable(&self, name: &str) -> Option<&str> {
        self.state.variables.get(name).map(String::as_str)
    }
    /// Read-only variables in stable lexical order for authoring diagnostics.
    pub fn variables(&self) -> impl Iterator<Item = (&str, &str)> {
        self.state
            .variables
            .iter()
            .map(|(key, value)| (key.as_str(), value.as_str()))
    }
    /// Sprites ordered left to right for deterministic rendering.
    pub fn sprites(&self) -> impl Iterator<Item = (Slot, &Sprite)> {
        self.state
            .sprites
            .iter()
            .map(|(slot, sprite)| (*slot, sprite))
    }
    pub fn panel(&self) -> PanelPlacement {
        self.state.panel
    }
    pub fn theme(&self) -> Theme {
        self.state.theme
    }
    pub fn screen(&self) -> Option<(&str, &str)> {
        self.state
            .screen
            .as_ref()
            .map(|(title, prompt)| (self.translated(title), self.translated(prompt)))
    }
    pub fn typography(&self) -> Typography {
        self.state.typography
    }
    pub fn typography_wire(&self) -> String {
        let t = self.typography();
        format!("{}|{}|{}", t.family, t.align, t.scale)
    }
    pub fn video(&self) -> Option<&VideoCue> {
        self.state.video.as_ref()
    }
    pub fn video_wire(&self) -> String {
        self.video().map_or_else(String::new, |v| {
            format!(
                "{}|{}|{}|{}",
                v.asset,
                v.poster,
                self.translated(&v.caption),
                if v.looping { "loop" } else { "once" }
            )
        })
    }
    pub fn audio(&self) -> &AudioState {
        &self.state.audio
    }
    pub fn transition_duration_ms(&self) -> u16 {
        self.state.transition_ms
    }
    pub fn transition(&self) -> Transition {
        self.state.transition
    }
    /// Bounded recent accepted interactions, oldest first. No text copies.
    pub fn history(&self, limit: usize) -> impl Iterator<Item = HistoryEntry<'_>> {
        self.actions[self.actions.len().saturating_sub(limit)..]
            .iter()
            .map(|record| {
                match (
                    &self.story.scenes[&record.scene].commands[record.pc],
                    record.action,
                ) {
                    (
                        Command::Say(speaker, text) | Command::SayRich(speaker, text, _),
                        Action::Advance,
                    ) => HistoryEntry::Dialogue {
                        speaker: self.translated(speaker),
                        text: self.translated(text),
                    },
                    (Command::SayFormat(speaker, _), Action::Advance) => HistoryEntry::Dialogue {
                        speaker: self.translated(speaker),
                        text: self.translated(
                            record
                                .formatted
                                .as_deref()
                                .expect("accepted formatted line"),
                        ),
                    },
                    (Command::Choices(items), Action::Choose(index)) => HistoryEntry::Choice {
                        text: self.translated(&items[index].text),
                    },
                    _ => unreachable!("accepted journal entry"),
                }
            })
    }
    pub fn can_rollback(&self) -> bool {
        !self.actions.is_empty()
    }
    pub fn apply(&mut self, action: Action) -> Result<(), Error> {
        if self.actions.len() >= MAX_ACTIONS {
            return Err(error("story interaction limit reached"));
        }
        let mut next = self.state.clone();
        next.transition = Transition::Cut;
        next.transition_ms = 0;
        next.screen = None;
        next.ui = None;
        next.video = None;
        next.formatted = None;
        for rig in next.rigs.values_mut() {
            rig.cue = false;
        }
        next.audio.sound = None;
        next.audio.voice = None;
        match (self.view(), action) {
            (View::Dialogue { .. }, Action::Advance) => {
                if next.dialogue_mode == DialogueMode::Novel {
                    let (speaker, text) = match self.state.command(&self.story) {
                        Command::Say(speaker, text) | Command::SayRich(speaker, text, _) => {
                            (speaker.as_str(), text.as_str())
                        }
                        Command::SayFormat(speaker, _) => (
                            speaker.as_str(),
                            self.state
                                .formatted
                                .as_deref()
                                .expect("settled formatted line"),
                        ),
                        _ => unreachable!("dialogue"),
                    };
                    if next.novel_page.len() == 6 {
                        next.novel_page.remove(0);
                    }
                    next.novel_page.push((speaker.into(), text.into()));
                }
                next.pc += 1;
            }
            (View::Choices(items), Action::Choose(index)) => {
                let item = items
                    .get(index)
                    .ok_or_else(|| error("choice out of range"))?;
                next.jump(&self.story, &item.target);
            }
            _ => return Err(error("action not available")),
        }
        next.settle(&self.story)?;
        self.actions.push(RecordedAction {
            action,
            formatted: self.state.formatted.clone(),
            scene: self.state.scene.clone(),
            pc: self.state.pc,
        });
        self.state = next;
        Ok(())
    }
    pub fn rollback(&mut self) -> Result<(), Error> {
        if self.actions.is_empty() {
            return Err(error("no previous interaction"));
        }
        let mut rebuilt = Self::new(self.story.clone())?;
        for action in &self.actions[..self.actions.len() - 1] {
            rebuilt.apply(action.action)?;
        }
        rebuilt.locale.clone_from(&self.locale);
        *self = rebuilt;
        Ok(())
    }
    pub fn restart(&mut self) -> Result<(), Error> {
        let mut next = Self::new(self.story.clone())?;
        next.locale.clone_from(&self.locale);
        *self = next;
        Ok(())
    }
    pub fn restore(&mut self, saved: &str) -> Result<(), Error> {
        let mut next = Self::load(self.story.clone(), saved)?;
        next.locale.clone_from(&self.locale);
        *self = next;
        Ok(())
    }
    /// Save contains only version, story identity and validated action history.
    pub fn save(&self) -> String {
        let mut result = format!("SL1:{:016x}:", self.story.fingerprint);
        for action in &self.actions {
            let encoded = match action.action {
                Action::Advance => 'a',
                Action::Choose(i) => char::from(b'A' + i as u8),
            };
            result.push(encoded);
        }
        result
    }
    pub fn load(story: Story, saved: &str) -> Result<Self, Error> {
        let header = format!("SL1:{:016x}:", story.fingerprint);
        let log = saved
            .strip_prefix(&header)
            .ok_or_else(|| error("save does not match story or version"))?;
        if log.len() > MAX_ACTIONS {
            return Err(error("save exceeds action limit"));
        }
        let mut engine = Self::new(story)?;
        for c in log.bytes() {
            let action = match c {
                b'a' => Action::Advance,
                b'A'..=b'P' => Action::Choose(usize::from(c - b'A')),
                _ => return Err(error("invalid saved action")),
            };
            engine.apply(action)?;
        }
        Ok(engine)
    }
}
