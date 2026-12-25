//! Native mobile hosts exchange bounded copy-only messages with the Rust runtime.
use serde_json::json;
use std::cell::RefCell;
use storyloom_core::{Action, Engine, Story, View};
use storyloom_project::{Asset, Checkpoint, FILE_LIMIT, Project};

pub const DEMO: &str = include_str!("../../../examples/glass-lantern-stage.loom");

struct Loaded {
    source: String,
    engine: Engine,
    assets: Vec<Asset>,
}
impl Loaded {
    fn new(source: String, assets: Vec<Asset>, saved: Option<&str>) -> Result<Self, String> {
        let story = Story::parse(&source).map_err(|err| err.to_string())?;
        let engine = match saved {
            Some(save) => Engine::load(story, save),
            None => Engine::new(story),
        }
        .map_err(|err| err.to_string())?;
        Ok(Self {
            source,
            engine,
            assets,
        })
    }
    fn snapshot(&self) -> Vec<u8> {
        let (kind, speaker, text, choices) = match self.engine.view() {
            View::Dialogue { speaker, text } => ("dialogue", speaker, text, Vec::new()),
            View::Choices(items) => (
                "choices",
                "",
                "",
                items
                    .iter()
                    .map(|c| self.engine.translated(&c.text))
                    .collect(),
            ),
            View::End => ("end", "", "", Vec::new()),
        };
        let sprites = self
            .engine
            .sprites()
            .map(|(slot, s)| json!({"slot":slot.as_str(),"character":s.character,"pose":s.pose,"transform":{"x":s.transform.x,"y":s.transform.y,"scale":s.transform.scale,"opacity":s.transform.opacity}}))
            .collect::<Vec<_>>();
        let audio = self.engine.audio();
        let (title, prompt) = self.engine.screen().unwrap_or(("", ""));
        json!({"locale":self.engine.locale(),"locales":self.engine.locales(),"theme":self.engine.theme().as_str(),"panel":self.engine.panel().as_str(),"screenTitle":title,"screenPrompt":prompt,"audio":{"music":audio.music,"sound":audio.sound,"voice":audio.voice},"kind":kind,"speaker":speaker,"text":text,"choices":choices,
            "background":self.engine.background(),"canRollback":self.engine.can_rollback(),
            "transition":self.engine.transition().as_str(),"transitionDurationMs":self.engine.transition_duration_ms(),"sprites":sprites,
            "assetKeys":self.assets.iter().map(Asset::key).collect::<Vec<_>>()})
        .to_string()
        .into_bytes()
    }
}
#[derive(Default)]
pub struct Session {
    loaded: Option<Loaded>,
}
impl Session {
    fn loaded(&mut self) -> Result<&mut Loaded, String> {
        self.loaded.as_mut().ok_or_else(|| "no story loaded".into())
    }
    pub fn execute(&mut self, op: u32, arg: u32, input: &[u8]) -> Result<Vec<u8>, String> {
        if input.len() > FILE_LIMIT {
            return Err("input exceeds size limit".into());
        }
        let utf8 = || std::str::from_utf8(input).map_err(|e| e.to_string());
        match op {
            0 => self.loaded = Some(Loaded::new(DEMO.into(), Vec::new(), None)?),
            1 => self
                .loaded()?
                .engine
                .apply(Action::Advance)
                .map_err(|e| e.to_string())?,
            2 => self
                .loaded()?
                .engine
                .apply(Action::Choose(arg as usize))
                .map_err(|e| e.to_string())?,
            3 => self
                .loaded()?
                .engine
                .rollback()
                .map_err(|e| e.to_string())?,
            4 => {
                let l = self.loaded()?;
                return Ok(Checkpoint {
                    source: l.source.clone(),
                    save: l.engine.save(),
                    assets: l.assets.clone(),
                }
                .json()
                .into_bytes());
            }
            5 => {
                let c = Checkpoint::parse(utf8()?)?;
                let mut next = Loaded::new(c.source, c.assets, Some(&c.save))?;
                if let Some(old) = &self.loaded {
                    let _ = next.engine.set_locale(old.engine.locale());
                }
                self.loaded = Some(next);
            }
            6 => self.loaded()?.engine.restart().map_err(|e| e.to_string())?,
            7 => {
                let p = Project::parse(utf8()?)?;
                self.loaded = Some(Loaded::new(p.source, p.assets, None)?);
            }
            8 => {
                let key = utf8()?;
                let a = self
                    .loaded()?
                    .assets
                    .iter()
                    .find(|a| a.key() == key)
                    .ok_or("asset not found")?;
                return Ok(a.bytes().to_vec());
            }
            9 => {}
            10 => self
                .loaded()?
                .engine
                .set_locale(utf8()?)
                .map_err(|e| e.to_string())?,
            _ => return Err("unknown operation".into()),
        }
        Ok(self.loaded()?.snapshot())
    }
}
#[derive(Default)]
struct Bridge {
    session: Session,
    input: Vec<u8>,
    output: Vec<u8>,
}
thread_local! { static BRIDGE: RefCell<Bridge> = RefCell::new(Bridge::default()); }

/// A native host copies exactly len bytes on its serialized UI thread before execute.
#[unsafe(no_mangle)]
pub extern "C" fn sl_input_buffer(len: usize) -> *mut u8 {
    BRIDGE.with(|b| {
        let mut b = b.borrow_mut();
        if len > FILE_LIMIT {
            return std::ptr::null_mut();
        }
        b.input.resize(len, 0);
        b.input.as_mut_ptr()
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn sl_execute(op: u32, arg: u32) -> u32 {
    BRIDGE.with(|b| {
        let mut b = b.borrow_mut();
        let Bridge {
            session,
            input,
            output,
        } = &mut *b;
        match session.execute(op, arg, input) {
            Ok(bytes) => {
                *output = bytes;
                0
            }
            Err(e) => {
                *output = e.into_bytes();
                1
            }
        }
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn sl_output_ptr() -> *const u8 {
    BRIDGE.with(|b| b.borrow().output.as_ptr())
}
#[unsafe(no_mangle)]
pub extern "C" fn sl_output_len() -> usize {
    BRIDGE.with(|b| b.borrow().output.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ffi_copy_contract() {
        assert_eq!(sl_execute(9, 0), 1);
        assert!(sl_input_buffer(FILE_LIMIT + 1).is_null());
        assert!(!sl_input_buffer(0).is_null());
        assert_eq!(sl_execute(0, 0), 0);
        assert_eq!(sl_execute(4, 0), 0);
        let saved =
            unsafe { std::slice::from_raw_parts(sl_output_ptr(), sl_output_len()) }.to_vec();
        let p = sl_input_buffer(saved.len());
        assert!(!p.is_null());
        unsafe { std::ptr::copy_nonoverlapping(saved.as_ptr(), p, saved.len()) };
        assert_eq!(sl_execute(5, 0), 0);
        let snapshot = unsafe { std::slice::from_raw_parts(sl_output_ptr(), sl_output_len()) };
        assert!(snapshot.starts_with(b"{"));
    }
}
