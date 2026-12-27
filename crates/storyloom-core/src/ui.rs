//! Bounded declarative screen composition. Coordinates are integer thousandths.
use super::{Engine, Error, error, fields, identifier};
use crate::dialogue::FormatText;
use std::collections::BTreeMap;
const MAX_WIDGETS: usize = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiLayout {
    Column,
    Row,
    Grid(u8),
    Anchor,
}
impl UiLayout {
    pub(super) fn parse(s: &str) -> Result<Self, Error> {
        match s {
            "column" => Ok(Self::Column),
            "row" => Ok(Self::Row),
            "anchor" => Ok(Self::Anchor),
            _ => {
                let [kind, cols] = fields::<2>(s)?;
                if kind != "grid" {
                    return Err(error("invalid UI layout"));
                }
                let cols: u8 = cols.parse().map_err(|_| error("invalid UI columns"))?;
                if !(2..=4).contains(&cols) {
                    return Err(error("UI grid supports two to four columns"));
                }
                Ok(Self::Grid(cols))
            }
        }
    }
    fn columns(self, count: usize) -> usize {
        match self {
            Self::Column | Self::Anchor => 1,
            Self::Row => count,
            Self::Grid(n) => n as usize,
        }
    }
    fn name(self) -> &'static str {
        match self {
            Self::Column => "column",
            Self::Row => "row",
            Self::Grid(_) => "grid",
            Self::Anchor => "anchor",
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UiRect {
    pub x: u16,
    pub y: u16,
    pub w: u16,
    pub h: u16,
}
impl UiRect {
    pub(super) fn parse(x: &str, y: &str, w: &str, h: &str) -> Result<Self, Error> {
        let number = |s: &str| s.parse::<u16>().map_err(|_| error("invalid UI coordinate"));
        let r = Self {
            x: number(x)?,
            y: number(y)?,
            w: number(w)?,
            h: number(h)?,
        };
        if r.w < 80
            || r.h < 80
            || u32::from(r.x) + u32::from(r.w) > 1000
            || u32::from(r.y) + u32::from(r.h) > 1000
        {
            return Err(error("UI rectangle outside screen"));
        }
        Ok(r)
    }
    fn overlaps(self, b: Self) -> bool {
        self.x < b.x + b.w && b.x < self.x + self.w && self.y < b.y + b.h && b.y < self.y + self.h
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UiStyle {
    pub panel: [u8; 3],
    pub ink: [u8; 3],
    pub accent: [u8; 3],
    pub text_scale: u8,
}
impl Default for UiStyle {
    fn default() -> Self {
        Self {
            panel: [16, 36, 45],
            ink: [244, 237, 224],
            accent: [234, 203, 144],
            text_scale: 100,
        }
    }
}
pub fn ui_hex(c: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}
fn color(s: &str) -> Result<[u8; 3], Error> {
    let x = s
        .strip_prefix('#')
        .ok_or_else(|| error("UI color must be #rrggbb"))?;
    if x.len() != 6 || !x.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(error("UI color must be #rrggbb"));
    }
    let n = u32::from_str_radix(x, 16).expect("six validated ASCII hex digits");
    Ok([(n >> 16) as u8, (n >> 8) as u8, n as u8])
}
impl UiStyle {
    pub(super) fn parse(s: &str) -> Result<Self, Error> {
        let [panel, ink, accent, scale] = fields(s)?;
        let text_scale: u8 = scale.parse().map_err(|_| error("invalid UI text scale"))?;
        if !(75..=150).contains(&text_scale) {
            return Err(error("UI text scale must be 75–150"));
        }
        Ok(Self {
            panel: color(panel)?,
            ink: color(ink)?,
            accent: color(accent)?,
            text_scale,
        })
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UiKind {
    Label,
    Image(String),
    Progress(String, u32),
    Choice(usize),
    Slider(usize, usize),
    Advance,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UiWidget {
    pub id: String,
    pub text: String,
    pub kind: UiKind,
    rect: Option<UiRect>,
    interaction: Option<&'static str>,
    formatted: Option<FormatText>,
}
fn choice_index(s: &str) -> Result<usize, Error> {
    let n: usize = s.parse().map_err(|_| error("invalid UI choice number"))?;
    if !(1..=16).contains(&n) {
        return Err(error("UI choice number must be 1–16"));
    }
    Ok(n - 1)
}
impl UiWidget {
    pub(super) fn translatable_label(&self) -> Option<&str> {
        self.formatted.is_none().then_some(self.text.as_str())
    }
    pub(super) fn parse(s: &str) -> Result<Self, Error> {
        let (kind, rest) = s
            .split_once('|')
            .ok_or_else(|| error("missing widget fields"))?;
        let interaction = match kind {
            "hotspot" => Some("hotspot"),
            "entry" => Some("entry"),
            "match" => Some("match"),
            _ => None,
        };
        let format = kind == "label-format";
        let (id, text, kind) = match kind {
            "label" | "label-format" | "advance" => {
                let [id, text] = fields(rest)?;
                (
                    id,
                    text,
                    if kind != "advance" {
                        UiKind::Label
                    } else {
                        UiKind::Advance
                    },
                )
            }
            "image" => {
                let [id, asset, text] = fields(rest)?;
                if !identifier(asset) {
                    return Err(error("invalid UI image reference"));
                }
                (id, text, UiKind::Image(asset.into()))
            }
            "progress" => {
                let [id, var, max, text] = fields(rest)?;
                let max: u32 = max
                    .parse()
                    .map_err(|_| error("invalid UI progress maximum"))?;
                if !identifier(var) || !(1..=1_000_000).contains(&max) {
                    return Err(error("invalid UI progress"));
                }
                (id, text, UiKind::Progress(var.into(), max))
            }
            "choice" | "hotspot" => {
                let [id, n, text] = fields(rest)?;
                (id, text, UiKind::Choice(choice_index(n)?))
            }
            "slider" | "entry" | "match" => {
                let [id, first, count, text] = fields(rest)?;
                let first = choice_index(first)?;
                let count: usize = count
                    .parse()
                    .map_err(|_| error("invalid UI slider count"))?;
                if !(2..=4).contains(&count) || first + count > 16 {
                    return Err(error("UI slider must cover two to four choices"));
                }
                (id, text, UiKind::Slider(first, count))
            }
            _ => return Err(error("unknown UI widget")),
        };
        if !identifier(id) || text.len() > 256 {
            return Err(error("invalid UI widget identifier or text"));
        }
        Ok(Self {
            id: id.into(),
            text: text.into(),
            kind,
            rect: None,
            interaction,
            formatted: if format {
                Some(FormatText::parse(text)?)
            } else {
                None
            },
        })
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UiScreen {
    pub layout: UiLayout,
    pub style: UiStyle,
    widgets: Vec<UiWidget>,
}
impl UiScreen {
    pub(super) fn new(layout: UiLayout) -> Self {
        Self {
            layout,
            style: UiStyle::default(),
            widgets: Vec::new(),
        }
    }
    pub(super) fn add(&mut self, widget: UiWidget) -> Result<(), Error> {
        if self.widgets.len() >= MAX_WIDGETS || self.widgets.iter().any(|w| w.id == widget.id) {
            return Err(error("duplicate or too many UI widgets"));
        }
        self.widgets.push(widget);
        Ok(())
    }
    pub(super) fn place(&mut self, id: &str, rect: UiRect) -> Result<(), Error> {
        if self.layout != UiLayout::Anchor {
            return Err(error("UI place requires anchor layout"));
        }
        let w = self
            .widgets
            .iter_mut()
            .find(|w| w.id == id)
            .ok_or_else(|| error("unknown UI widget to place"))?;
        if w.rect.is_some() {
            return Err(error("UI widget already placed"));
        }
        w.rect = Some(rect);
        Ok(())
    }
    fn validate_structure(&self) -> Result<(), Error> {
        let n = self.widgets.len();
        if n == 0
            || (self.layout == UiLayout::Row && n > 4)
            || (self.layout == UiLayout::Column && n > 8)
        {
            return Err(error("invalid widget count for UI layout"));
        }
        if self.layout == UiLayout::Anchor {
            for (i, w) in self.widgets.iter().enumerate() {
                let r = w
                    .rect
                    .ok_or_else(|| error("UI anchor widget needs placement"))?;
                for other in &self.widgets[..i] {
                    if r.overlaps(other.rect.expect("previous widget validated")) {
                        return Err(error("UI anchor widgets overlap"));
                    }
                }
            }
        }
        Ok(())
    }
    pub(super) fn resolve_text(&mut self, vars: &BTreeMap<String, String>) -> Result<(), Error> {
        for widget in &mut self.widgets {
            if let Some(template) = &widget.formatted {
                widget.text = template.render(vars)?;
                if widget.text.len() > 256 {
                    return Err(error("formatted UI text exceeds bounds"));
                }
            }
        }
        Ok(())
    }
    pub(super) fn validate(&self, choices: usize, advance: bool) -> Result<(), Error> {
        self.validate_structure()?;
        let mut actions = vec![false; choices + usize::from(advance)];
        let mut mark = |i: usize| -> Result<(), Error> {
            let done = actions
                .get_mut(i)
                .ok_or_else(|| error("UI action is not in the current view"))?;
            if *done {
                return Err(error("UI action is duplicated"));
            }
            *done = true;
            Ok(())
        };
        for (index, w) in self.widgets.iter().enumerate() {
            let r = self.rect(index);
            if matches!(w.kind, UiKind::Slider(..)) && (r.w < 400 || r.h < 120) {
                return Err(error("UI slider needs a wide cell"));
            }
            match w.kind {
                UiKind::Choice(i) => {
                    if choices == 0 {
                        return Err(error("UI choice requires a choice view"));
                    }
                    mark(i)?;
                }
                UiKind::Slider(first, count) => {
                    if choices == 0 {
                        return Err(error("UI slider requires a choice view"));
                    }
                    for i in first..first + count {
                        mark(i)?;
                    }
                }
                UiKind::Advance => {
                    if !advance {
                        return Err(error("UI advance requires dialogue"));
                    }
                    mark(0)?;
                }
                _ => {}
            }
        }
        if actions.contains(&false) {
            return Err(error("UI must display every available action"));
        }
        Ok(())
    }
    fn embed(&mut self, child: &Self, prefix: &str, region: UiRect) -> Result<(), Error> {
        if self.layout != UiLayout::Anchor || !identifier(prefix) {
            return Err(error(
                "template embedding needs an anchor parent and prefix",
            ));
        }
        child.validate_structure()?;
        for (i, widget) in child.widgets.iter().enumerate() {
            let mut item = widget.clone();
            item.id = format!("{prefix}-{}", item.id);
            if !identifier(&item.id) {
                return Err(error("embedded widget ID exceeds bounds"));
            }
            let r = child.rect(i);
            let scale = |n: u16, span: u16| ((u32::from(n) * u32::from(span)) / 1000) as u16;
            let rect = UiRect {
                x: region.x + scale(r.x, region.w),
                y: region.y + scale(r.y, region.h),
                w: scale(r.w, region.w),
                h: scale(r.h, region.h),
            };
            if rect.w < 80 || rect.h < 80 {
                return Err(error("embedded widget is too small"));
            }
            item.rect = Some(rect);
            self.add(item)?;
        }
        Ok(())
    }
    pub(super) fn translatable_labels(&self) -> impl Iterator<Item = &str> {
        self.widgets.iter().filter_map(UiWidget::translatable_label)
    }
    pub fn image_assets(&self) -> impl Iterator<Item = &str> {
        self.widgets.iter().filter_map(|widget| match &widget.kind {
            UiKind::Image(asset) => Some(asset.as_str()),
            _ => None,
        })
    }
    fn rect(&self, i: usize) -> UiRect {
        if self.layout == UiLayout::Anchor {
            return self.widgets[i].rect.expect("validated anchor");
        }
        let cols = self.layout.columns(self.widgets.len());
        let rows = self.widgets.len().div_ceil(cols);
        let x = (i % cols) * 1000 / cols;
        let y = (i / cols) * 1000 / rows;
        let w = (i % cols + 1) * 1000 / cols - x;
        let h = (i / cols + 1) * 1000 / rows - y;
        UiRect {
            x: (x + 6) as u16,
            y: (y + 6) as u16,
            w: (w - 12) as u16,
            h: (h - 12) as u16,
        }
    }
}
/// Definitions are resolved in source order, so nested components can never cycle.
pub(super) fn define_template(
    templates: &mut BTreeMap<String, UiScreen>,
    verb: &str,
    rest: &str,
) -> Result<(), Error> {
    let (name, rest) = rest
        .split_once('|')
        .ok_or_else(|| error("missing UI template fields"))?;
    if !identifier(name) {
        return Err(error("invalid UI template ID"));
    }
    if verb == "ui-template" {
        if templates.len() >= 64 || templates.contains_key(name) {
            return Err(error("duplicate or too many UI templates"));
        }
        templates.insert(name.into(), UiScreen::new(UiLayout::parse(rest)?));
        return Ok(());
    }
    if verb == "template-embed" {
        let [child, prefix, x, y, w, h] = fields(rest)?;
        if child == name {
            return Err(error("template cannot embed itself"));
        }
        let child = templates
            .get(child)
            .ok_or_else(|| error("unknown child template"))?
            .clone();
        let parent = templates
            .get_mut(name)
            .ok_or_else(|| error("unknown UI template"))?;
        return parent.embed(&child, prefix, UiRect::parse(x, y, w, h)?);
    }
    let template = templates
        .get_mut(name)
        .ok_or_else(|| error("unknown UI template"))?;
    match verb {
        "template-style" => {
            template.style = UiStyle::parse(rest)?;
            Ok(())
        }
        "template-widget" => template.add(UiWidget::parse(rest)?),
        "template-place" => {
            let [id, x, y, w, h] = fields(rest)?;
            template.place(id, UiRect::parse(x, y, w, h)?)
        }
        _ => Err(error("invalid template definition")),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UiItem {
    pub id: String,
    pub kind: UiKind,
    pub text: String,
    pub rect: UiRect,
    pub value: u32,
}
impl Engine {
    pub fn ui(&self) -> Option<&UiScreen> {
        self.state.ui.as_ref()
    }
    pub fn ui_items(&self) -> Vec<UiItem> {
        let Some(ui) = self.ui() else {
            return Vec::new();
        };
        ui.widgets
            .iter()
            .enumerate()
            .map(|(i, w)| {
                let value = match &w.kind {
                    UiKind::Progress(var, max) => {
                        self.variable(var)
                            .and_then(|s| s.parse::<i64>().ok())
                            .unwrap_or(0)
                            .clamp(0, i64::from(*max)) as u32
                    }
                    _ => 0,
                };
                UiItem {
                    id: w.id.clone(),
                    kind: w.kind.clone(),
                    text: self.translated(&w.text).into(),
                    rect: ui.rect(i),
                    value,
                }
            })
            .collect()
    }
    /// Optional browser affordances; all hosts still have portable choice controls.
    pub fn ui_interactions_wire(&self) -> String {
        self.ui()
            .map(|ui| {
                ui.widgets
                    .iter()
                    .filter_map(|widget| {
                        widget
                            .interaction
                            .map(|kind| format!("{}|{kind}", widget.id))
                    })
                    .collect::<Vec<_>>()
                    .join("\n")
            })
            .unwrap_or_default()
    }
    /// Ordered bounded wire records; text uses existing pipe-free authored fields.
    pub fn ui_wire(&self) -> String {
        let Some(ui) = self.ui() else {
            return String::new();
        };
        let style = ui.style;
        let mut s = format!(
            "{}|{}|{}|{}|{}",
            ui.layout.name(),
            ui_hex(style.panel),
            ui_hex(style.ink),
            ui_hex(style.accent),
            style.text_scale
        );
        for item in self.ui_items() {
            let (kind, arg, count, max, asset) = match &item.kind {
                UiKind::Label => ("label", 0, 0, 0, ""),
                UiKind::Image(asset) => ("image", 0, 0, 0, asset.as_str()),
                UiKind::Progress(_, max) => ("progress", 0, 0, *max, ""),
                UiKind::Choice(i) => ("choice", *i, 1, 0, ""),
                UiKind::Slider(i, n) => ("slider", *i, *n, 0, ""),
                UiKind::Advance => ("advance", 0, 1, 0, ""),
            };
            let r = item.rect;
            use std::fmt::Write;
            write!(
                s,
                "\n{kind}|{}|{}|{}|{}|{}|{}|{arg}|{count}|{}|{max}|{asset}",
                item.id, r.x, r.y, r.w, r.h, item.text, item.value
            )
            .expect("string write");
        }
        s
    }
}

#[cfg(test)]
mod template_tests {
    use super::*;
    #[test]
    fn all_template_definition_verbs_are_checked() {
        let mut templates = BTreeMap::new();
        define_template(&mut templates, "ui-template", "palette|column").unwrap();
        assert!(
            define_template(&mut templates, "unknown", "palette|anything")
                .unwrap_err()
                .to_string()
                .contains("invalid template definition")
        );
    }
}
