//! Native mobile hosts exchange bounded copy-only messages with the Rust runtime.
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::cell::RefCell;
use storyloom_core::{Action, Engine, Story, View};
use storyloom_project::{
    Asset, BUNDLE_LIMIT, Checkpoint, FILE_LIMIT, GalleryEntry, MediaBundle, MediaCheckpoint,
    Project, VideoIndex,
    progress::{Progress, read_key},
};

pub const DEMO: &str = include_str!("../../../examples/glass-lantern-stage.loom");

struct Loaded {
    revision: Option<String>,
    title: Option<String>,
    progress: Progress,
    source: String,
    engine: Engine,
    assets: Vec<Asset>,
    video_index: Option<(usize, VideoIndex)>,
}
impl Loaded {
    fn new(
        source: String,
        assets: Vec<Asset>,
        saved: Option<&str>,
        title: Option<String>,
        gallery: Vec<GalleryEntry>,
    ) -> Result<Self, String> {
        let story = Story::parse(&source).map_err(|err| err.to_string())?;
        let engine = match saved {
            Some(save) => Engine::load(story, save),
            None => Engine::new(story),
        }
        .map_err(|err| err.to_string())?;
        let progress = Progress::new(
            title.as_deref().unwrap_or_default(),
            &source,
            &assets,
            gallery,
        );
        Ok(Self {
            revision: None,
            title,
            progress,
            source,
            engine,
            assets,
            video_index: None,
        })
    }
    fn forward(&mut self, action: Action) -> Result<(), String> {
        let read = if action == Action::Advance {
            read_key(&self.engine)
        } else {
            None
        };
        self.engine.apply(action).map_err(|e| e.to_string())?;
        self.progress.record(read, &self.engine);
        self.progress.after_replay_action(&mut self.engine)
    }
    fn video(&mut self) -> Result<(&Asset, &VideoIndex), String> {
        let cue = self.engine.video().ok_or("no active video cue")?;
        let i = self
            .assets
            .iter()
            .position(|a| a.kind == "video" && a.id == cue.asset)
            .ok_or("clip unavailable")?;
        if self.video_index.as_ref().is_none_or(|(old, _)| *old != i) {
            self.video_index = Some((i, self.assets[i].video_info()?));
        }
        Ok((
            &self.assets[i],
            &self.video_index.as_ref().expect("indexed video").1,
        ))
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
        json!({"typographyWire":self.engine.typography_wire(),"videoWire":self.engine.video_wire(),"rigWire":self.engine.rig_wire(None),"uiWire":self.engine.ui_wire(),"locale":self.engine.locale(),"locales":self.engine.locales(),"theme":self.engine.theme().as_str(),"panel":self.engine.panel().as_str(),"screenTitle":title,"screenPrompt":prompt,"audio":{"music":audio.music,"sound":audio.sound,"voice":audio.voice},"kind":kind,"speaker":speaker,"text":text,"choices":choices,
            "background":self.engine.background(),"canRollback":self.progress.can_rollback(&self.engine),
            "profileScope":self.progress.scope(),"gallery":self.progress.gallery_json(),"read":self.progress.seen(&self.engine),"replaying":self.progress.replaying(),
            "transition":self.engine.transition().as_str(),"transitionDurationMs":self.engine.transition_duration_ms(),"sprites":sprites,
            "assetKeys":self.assets.iter().map(Asset::key).collect::<Vec<_>>()})
        .to_string()
        .into_bytes()
    }
}
/// Packaged resources use fixed names and an exact content digest.
struct PackagedGame {
    name: String,
    digest: String,
}
impl PackagedGame {
    fn parse(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() > 4096 {
            return Err("packaged metadata exceeds size limit".into());
        }
        let value: Value = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
        if value["format"] != "storyloom-mobile-game-v1" {
            return Err("invalid packaged game format".into());
        }
        let name = value["game"].as_str().ok_or("missing packaged filename")?;
        if !matches!(name, "game.json" | "game.slb") {
            return Err("invalid packaged filename".into());
        }
        let digest = value["sha256"].as_str().ok_or("missing packaged digest")?;
        if digest.len() != 64
            || !digest
                .bytes()
                .all(|b| b.is_ascii_digit() || matches!(b, b'a'..=b'f'))
        {
            return Err("invalid packaged digest".into());
        }
        Ok(Self {
            name: name.into(),
            digest: digest.into(),
        })
    }
    fn verify(&self, name: &str, bytes: &[u8]) -> Result<(), String> {
        if self.name != name {
            return Err("packaged game format mismatch".into());
        }
        let actual: String = Sha256::digest(bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        if self.digest != actual {
            return Err("packaged game digest mismatch".into());
        }
        Ok(())
    }
}
#[derive(Default)]
pub struct Session {
    loaded: Option<Loaded>,
    pending_bytes: Option<Vec<u8>>,
    pending: Option<Loaded>,
    packaged: Option<PackagedGame>,
}
impl Session {
    fn loaded(&mut self) -> Result<&mut Loaded, String> {
        self.loaded.as_mut().ok_or_else(|| "no story loaded".into())
    }
    fn replace(&mut self, mut next: Loaded) {
        if let Some(current) = &mut self.loaded
            && current.progress.scope() == next.progress.scope()
        {
            std::mem::swap(&mut current.progress, &mut next.progress);
        }
        self.loaded = Some(next);
    }
    pub fn execute(&mut self, op: u32, arg: u32, input: &[u8]) -> Result<Vec<u8>, String> {
        if input.len() > FILE_LIMIT {
            return Err("input exceeds size limit".into());
        }
        let utf8 = || std::str::from_utf8(input).map_err(|e| e.to_string());
        if self.loaded.as_ref().is_some_and(|l| l.progress.replaying())
            && !matches!(op, 1 | 2 | 3 | 8 | 9 | 10 | 18 | 19 | 20 | 26)
        {
            return Err("Return to your story first".into());
        }
        match op {
            0 => self.replace(Loaded::new(
                DEMO.into(),
                Vec::new(),
                None,
                None,
                Vec::new(),
            )?),
            1 => self.loaded()?.forward(Action::Advance)?,
            2 => self.loaded()?.forward(Action::Choose(arg as usize))?,
            3 => {
                let loaded = self.loaded()?;
                if !loaded.progress.can_rollback(&loaded.engine) {
                    return Err("No earlier interaction".into());
                }
                loaded.engine.rollback().map_err(|e| e.to_string())?;
            }
            4 => {
                let l = self.loaded()?;
                if let Some(revision) = &l.revision {
                    return Ok(MediaCheckpoint::for_revision(revision, &l.engine.save())?
                        .json()
                        .into_bytes());
                }
                return Ok(Checkpoint {
                    title: l.title.clone(),
                    gallery: l.progress.gallery().to_vec(),
                    source: l.source.clone(),
                    save: l.engine.save(),
                    assets: l.assets.clone(),
                }
                .json()
                .into_bytes());
            }
            5 => {
                let c = Checkpoint::parse(utf8()?)?;
                let mut next = Loaded::new(c.source, c.assets, Some(&c.save), c.title, c.gallery)?;
                if let Some(old) = &self.loaded {
                    let _ = next.engine.set_locale(old.engine.locale());
                }
                self.replace(next);
            }
            6 => self.loaded()?.engine.restart().map_err(|e| e.to_string())?,
            7 => {
                let p = Project::parse(utf8()?)?;
                self.replace(Loaded::new(
                    p.source,
                    p.assets,
                    None,
                    Some(p.title),
                    p.gallery,
                )?);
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
            // Chunked media import, prepared independently of the visible playthrough.
            11 => {
                self.pending = None;
                self.pending_bytes = Some(Vec::new());
                return Ok(Vec::new());
            }
            12 => {
                let staged = self
                    .pending_bytes
                    .as_mut()
                    .ok_or("no pending media import")?;
                if input.is_empty() || staged.len() + input.len() > BUNDLE_LIMIT {
                    return Err("invalid media chunk or bundle exceeds size limit".into());
                }
                staged.extend_from_slice(input);
                return Ok(Vec::new());
            }
            13 => {
                let raw = self.pending_bytes.take().ok_or("no pending media import")?;
                if let Some(package) = &self.packaged {
                    package.verify("game.slb", &raw)?;
                }
                let bundle = MediaBundle::parse(&raw)?;
                let revision = bundle.revision().to_owned();
                let p = bundle.into_project();
                let mut next = Loaded::new(p.source, p.assets, None, Some(p.title), p.gallery)?;
                next.revision = Some(revision.clone());
                self.pending = Some(next);
                self.packaged = None;
                return Ok(revision.into_bytes());
            }
            14 => {
                let next = self.pending.take().ok_or("no verified media import")?;
                self.replace(next);
            }
            15 => {
                self.pending_bytes = None;
                self.pending = None;
                self.packaged = None;
                return Ok(Vec::new());
            }
            16 => {
                let checkpoint = MediaCheckpoint::parse(utf8()?)?;
                let l = self.loaded()?;
                let revision = l
                    .revision
                    .as_deref()
                    .ok_or("load the matching media bundle first")?;
                l.engine
                    .restore(checkpoint.save_for(revision)?)
                    .map_err(|e| e.to_string())?;
            }
            17 => {
                let checkpoint = MediaCheckpoint::parse(utf8()?)?;
                let next = self.pending.as_mut().ok_or("no verified media import")?;
                let revision = next
                    .revision
                    .as_deref()
                    .expect("verified media has revision");
                next.engine
                    .restore(checkpoint.save_for(revision)?)
                    .map_err(|e| e.to_string())?;
                return Ok(Vec::new());
            }
            18 => {
                return Ok(self
                    .loaded()?
                    .engine
                    .rig_wire((arg != u32::MAX).then_some(arg))
                    .into_bytes());
            }
            // Active clip only: return bounded metadata and a single compressed frame.
            19 => {
                let (_, index) = self.loaded()?.video()?;
                return Ok(json!({"width":index.width,"height":index.height,"duration":index.duration_ms(),"frames":index.frame_count()}).to_string().into_bytes());
            }
            20 => {
                let (asset, index) = self.loaded()?.video()?;
                return Ok(index
                    .frame(asset.bytes(), index.frame_at(arg))
                    .ok_or("video frame unavailable")?
                    .to_vec());
            }
            // First-launch standalone package; stage exact verified content before activation.
            21 => {
                let game = PackagedGame::parse(input)?;
                let name = game.name.as_bytes().to_vec();
                self.packaged = Some(game);
                return Ok(name);
            }
            22 => {
                let game = self.packaged.as_ref().ok_or("no packaged metadata")?;
                game.verify("game.json", input)?;
                let p = Project::parse(utf8()?)?;
                self.replace(Loaded::new(
                    p.source,
                    p.assets,
                    None,
                    Some(p.title),
                    p.gallery,
                )?);
                self.packaged = None;
            }
            23 => return Ok(self.loaded()?.progress.json().into_bytes()),
            24 => {
                let l = self.loaded()?;
                l.progress.restore(utf8()?, &l.engine)?;
            }
            25 => {
                let l = self.loaded()?;
                l.progress.start_replay(arg as usize, &mut l.engine)?;
            }
            26 => {
                let l = self.loaded()?;
                l.progress.return_replay(&mut l.engine)?;
            }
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
