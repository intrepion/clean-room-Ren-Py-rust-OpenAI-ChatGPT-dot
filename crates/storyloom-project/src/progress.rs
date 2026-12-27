//! Bounded per-title, per-revision native player profile. Not story state.
use super::{Asset, Result, string, valid_id};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use storyloom_core::{Engine, View};

pub const PROFILE_LIMIT: usize = 4 * 1024 * 1024;
const SEEN_LIMIT: usize = 8192;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GalleryEntry {
    pub id: String,
    pub title: String,
    pub description: String,
    pub background: String,
    pub unlock: String,
    pub scene: Option<String>,
}

impl GalleryEntry {
    pub fn parse(value: Option<&Value>) -> Result<Vec<Self>> {
        let Some(value) = value else {
            return Ok(Vec::new());
        };
        let list = value.as_array().ok_or("invalid gallery")?;
        if list.len() > 64 {
            return Err("gallery exceeds limit".into());
        }
        let mut names = BTreeSet::new();
        list.iter()
            .map(|item| {
                let id = string(item, "id")?;
                let title = string(item, "title")?;
                let description = string(item, "description")?;
                let background = string(item, "background")?;
                let unlock = string(item, "unlock")?;
                let scene = item
                    .get("scene")
                    .map(|v| v.as_str().ok_or("invalid scene"))
                    .transpose()?;
                if !valid_id(id)
                    || !names.insert(id)
                    || title.is_empty()
                    || title.encode_utf16().count() > 120
                    || description.encode_utf16().count() > 500
                    || !valid_id(background)
                    || unlock != format!("unlock_{id}")
                    || scene.is_some_and(|s| !valid_id(s))
                {
                    return Err("invalid gallery entry".into());
                }
                Ok(Self {
                    id: id.into(),
                    title: title.into(),
                    description: description.into(),
                    background: background.into(),
                    unlock: unlock.into(),
                    scene: scene.map(str::to_owned),
                })
            })
            .collect()
    }

    pub fn json(&self) -> Value {
        let mut item = json!({"id":self.id,"title":self.title,"description":self.description,"background":self.background,"unlock":self.unlock});
        if let Some(scene) = &self.scene {
            item["scene"] = json!(scene);
        }
        item
    }
}

fn digest(parts: impl IntoIterator<Item = impl AsRef<[u8]>>) -> String {
    let mut hash = Sha256::new();
    for part in parts {
        let part = part.as_ref();
        hash.update((part.len() as u64).to_le_bytes());
        hash.update(part);
    }
    hash.finalize().iter().map(|b| format!("{b:02x}")).collect()
}
fn valid_key(key: &str) -> bool {
    key.len() == 64
        && key
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

pub fn read_key(engine: &Engine) -> Option<String> {
    let View::Dialogue { speaker, text } = engine.view() else {
        return None;
    };
    let (scene, pc) = engine.interaction_position();
    Some(digest([scene, &pc.to_string(), speaker, text]))
}

pub struct Progress {
    scope: String,
    gallery: Vec<GalleryEntry>,
    seen: BTreeSet<String>,
    memories: BTreeMap<String, String>,
    replay: Option<(String, String, String)>, // return token, start token, scene
}

impl Progress {
    pub fn new(title: &str, source: &str, assets: &[Asset], gallery: Vec<GalleryEntry>) -> Self {
        let mut parts = vec![
            title.as_bytes().to_vec(),
            source.as_bytes().to_vec(),
            json!(gallery.iter().map(GalleryEntry::json).collect::<Vec<_>>())
                .to_string()
                .into_bytes(),
        ];
        // Hash content without cloning entire assets.
        for asset in assets {
            parts.push(digest([asset.key().as_bytes(), asset.bytes()]).into_bytes());
        }
        Self {
            scope: digest(parts),
            gallery,
            seen: BTreeSet::new(),
            memories: BTreeMap::new(),
            replay: None,
        }
    }
    pub fn scope(&self) -> &str {
        &self.scope
    }
    pub fn gallery(&self) -> &[GalleryEntry] {
        &self.gallery
    }
    pub fn unlocked(&self, id: &str) -> bool {
        self.memories.contains_key(id)
    }
    pub fn seen(&self, engine: &Engine) -> bool {
        read_key(engine).is_some_and(|key| self.seen.contains(&key))
    }
    pub fn replaying(&self) -> bool {
        self.replay.is_some()
    }
    pub fn can_rollback(&self, engine: &Engine) -> bool {
        self.replay
            .as_ref()
            .is_none_or(|(_, start, _)| start != &engine.save())
            && engine.can_rollback()
    }
    /// Record only successful forward interactions. Never mark a memory while replaying.
    pub fn record(&mut self, read: Option<String>, engine: &Engine) {
        if self.replaying() {
            return;
        }
        if let Some(key) = read.filter(|_| self.seen.len() < SEEN_LIMIT) {
            self.seen.insert(key);
        }
        for entry in &self.gallery {
            if engine.variable(&entry.unlock) == Some("yes")
                && entry
                    .scene
                    .as_deref()
                    .is_none_or(|scene| scene == engine.interaction_position().0)
            {
                self.memories
                    .entry(entry.id.clone())
                    .or_insert_with(|| engine.save());
            }
        }
    }
    pub fn json(&self) -> String {
        json!({"format":"storyloom-native-profile-v1","scope":self.scope,"seen":self.seen,"memories":self.memories}).to_string()
    }
    /// Invalid or mismatched profiles never replace current progress.
    pub fn restore(&mut self, text: &str, engine: &Engine) -> Result<()> {
        if text.len() > PROFILE_LIMIT || self.replaying() {
            return Err("profile unavailable".into());
        }
        let value: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
        if value["format"] != "storyloom-native-profile-v1" || value["scope"] != self.scope {
            return Err("profile revision mismatch".into());
        }
        let seen = value["seen"].as_array().ok_or("invalid read keys")?;
        let memories = value["memories"].as_object().ok_or("invalid memories")?;
        if seen.len() > SEEN_LIMIT || memories.len() > self.gallery.len() {
            return Err("profile limit exceeded".into());
        }
        let mut next_seen = BTreeSet::new();
        for key in seen {
            let key = key
                .as_str()
                .filter(|s| valid_key(s))
                .ok_or("invalid read key")?;
            next_seen.insert(key.to_owned());
        }
        let mut next_memories = BTreeMap::new();
        for (id, token) in memories {
            let entry = self
                .gallery
                .iter()
                .find(|e| &e.id == id)
                .ok_or("unknown memory")?;
            let token = token.as_str().ok_or("invalid memory token")?;
            let mut candidate = engine.clone();
            candidate.restore(token).map_err(|e| e.to_string())?;
            if candidate.variable(&entry.unlock) != Some("yes")
                || entry
                    .scene
                    .as_deref()
                    .is_some_and(|s| s != candidate.interaction_position().0)
            {
                return Err("memory is not unlocked at its scene".into());
            }
            next_memories.insert(id.clone(), token.into());
        }
        self.seen.extend(next_seen);
        if self.seen.len() > SEEN_LIMIT {
            // Merging two valid profiles cannot make stored progress unbounded.
            self.seen = self.seen.iter().take(SEEN_LIMIT).cloned().collect();
        }
        self.memories.extend(next_memories);
        Ok(())
    }
    pub fn start_replay(&mut self, index: usize, engine: &mut Engine) -> Result<()> {
        if self.replaying() {
            return Err("already replaying".into());
        }
        let entry = self.gallery.get(index).ok_or("unknown memory")?;
        let token = self.memories.get(&entry.id).ok_or("locked memory")?;
        let before = engine.save();
        engine.restore(token).map_err(|e| e.to_string())?;
        self.replay = Some((
            before,
            token.clone(),
            engine.interaction_position().0.to_owned(),
        ));
        Ok(())
    }
    pub fn return_replay(&mut self, engine: &mut Engine) -> Result<()> {
        let (before, _, _) = self.replay.as_ref().ok_or("not replaying")?;
        engine.restore(before).map_err(|e| e.to_string())?;
        self.replay = None;
        Ok(())
    }
    pub fn after_replay_action(&mut self, engine: &mut Engine) -> Result<()> {
        if self
            .replay
            .as_ref()
            .is_some_and(|(_, _, scene)| scene != engine.interaction_position().0)
        {
            self.return_replay(engine)?;
        }
        Ok(())
    }
    pub fn gallery_json(&self) -> Value {
        json!(
            self.gallery
                .iter()
                .map(|entry| {
                    if self.unlocked(&entry.id) {
                        let mut v = entry.json();
                        v["unlocked"] = json!(true);
                        v
                    } else {
                        json!({"unlocked":false})
                    }
                })
                .collect::<Vec<_>>()
        )
    }
}
