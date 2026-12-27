//! Compact authoring affordances. Presentation never adds journal actions.
use super::{Error, error, identifier};
use std::collections::BTreeMap;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum DialogueMode {
    #[default]
    Standard,
    Novel,
    Bubble,
}
impl DialogueMode {
    pub(super) fn parse(s: &str) -> Result<Self, Error> {
        match s {
            "standard" => Ok(Self::Standard),
            "novel" => Ok(Self::Novel),
            "bubble" => Ok(Self::Bubble),
            _ => Err(error("invalid dialogue mode")),
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::Novel => "novel",
            Self::Bubble => "bubble",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextEffect {
    pub start: usize,
    pub end: usize,
    pub style: &'static str,
}

/// Explicit templates only. The rest of the language interprets no substitution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct FormatText(Vec<(String, bool)>);
impl FormatText {
    pub fn parse(mut text: &str) -> Result<Self, Error> {
        let mut parts = Vec::new();
        while let Some((prefix, rest)) = text.split_once("${") {
            if !prefix.is_empty() {
                parts.push((prefix.into(), false));
            }
            let (name, remaining) = rest
                .split_once('}')
                .ok_or_else(|| error("unterminated text variable"))?;
            if !identifier(name) {
                return Err(error("invalid text variable"));
            }
            parts.push((name.into(), true));
            if parts.len() > 64 {
                return Err(error("too many text variables"));
            }
            text = remaining;
        }
        if !text.is_empty() {
            parts.push((text.into(), false));
        }
        Ok(Self(parts))
    }
    pub fn render(&self, vars: &BTreeMap<String, String>) -> Result<String, Error> {
        let mut result = String::new();
        for (part, var) in &self.0 {
            let value = if *var {
                vars.get(part)
                    .ok_or_else(|| error(format!("uninitialized text variable {part}")))?
            } else {
                part
            };
            if value.contains(['\n', '\r', '|']) || result.len() + value.len() > 1024 {
                return Err(error(
                    "formatted text exceeds bounds or contains a delimiter",
                ));
            }
            result.push_str(value);
        }
        Ok(result)
    }
}

/// Rich lines accept only two non-nesting inline effects. Return plain narrative
/// for all hosts and scalar-indexed spans for hosts supporting rich presentation.
pub(super) fn rich_text(text: &str) -> Result<(String, Vec<TextEffect>), Error> {
    let mut rest = text;
    let mut plain = String::new();
    let mut spans = Vec::new();
    while let Some((prefix, after)) = rest.split_once('[') {
        plain.push_str(prefix);
        let Some((tag, content)) = after.split_once(']') else {
            return Err(error("unterminated text effect"));
        };
        let (close, style) = match tag {
            "em" => ("[/em]", "em"),
            "strong" => ("[/strong]", "strong"),
            _ => return Err(error("unknown text effect")),
        };
        let (inside, remaining) = content
            .split_once(close)
            .ok_or_else(|| error("unclosed text effect"))?;
        if inside.is_empty() || inside.contains('[') || spans.len() >= 32 {
            return Err(error("empty, nested or too many text effects"));
        }
        let start = plain.chars().count();
        plain.push_str(inside);
        spans.push(TextEffect {
            start,
            end: start + inside.chars().count(),
            style,
        });
        rest = remaining;
    }
    plain.push_str(rest);
    Ok((plain, spans))
}
