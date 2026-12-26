//! Versioned uncompressed content-addressed bundle. No archive paths or extraction.
use super::{Asset, Project, Result, string, valid_id, wave_info};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    io::{Cursor, Read},
    path::Path,
    sync::Arc,
};

const MANIFEST_LIMIT: usize = 1024 * 1024;
const BLOB_LIMIT: usize = 64 * 1024 * 1024;
const ENTRY_LIMIT: usize = 4096;
pub const BUNDLE_LIMIT: usize = 256 * 1024 * 1024;

fn digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
fn valid_digest(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
fn entries<'a>(value: &'a Value, key: &str) -> Result<&'a [Value]> {
    let list = value
        .get(key)
        .and_then(Value::as_array)
        .ok_or_else(|| format!("invalid {key}"))?;
    if list.len() > ENTRY_LIMIT {
        return Err(format!("too many {key}"));
    }
    Ok(list)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MediaBundle {
    revision: String,
    project: Project,
}
impl MediaBundle {
    pub fn open(path: &Path) -> Result<Self> {
        let mut bytes = Vec::new();
        std::fs::File::open(path)
            .map_err(|e| e.to_string())?
            .take((BUNDLE_LIMIT + 1) as u64)
            .read_to_end(&mut bytes)
            .map_err(|e| e.to_string())?;
        Self::parse(&bytes)
    }

    /// Verify the entire encoded bundle before returning a project. Unique binary blobs
    /// share storage across aliases; pixels/audio are decoded only by the renderer.
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        if bytes.len() > BUNDLE_LIMIT || bytes.get(..4) != Some(b"SLB1") {
            return Err("invalid bundle header or size".into());
        }
        let header = bytes.get(4..8).ok_or("truncated bundle header")?;
        let size = u32::from_be_bytes([header[0], header[1], header[2], header[3]]) as usize;
        if size == 0 || size > MANIFEST_LIMIT {
            return Err("invalid manifest size".into());
        }
        let raw = bytes.get(8..8 + size).ok_or("truncated manifest")?;
        let manifest: Value =
            serde_json::from_slice(raw).map_err(|e| format!("invalid manifest JSON: {e}"))?;
        if string(&manifest, "format")? != "storyloom-media-v1" {
            return Err("unsupported manifest format".into());
        }
        let project = manifest.get("project").ok_or("missing project")?;
        if string(project, "format")? != "storyloom-project-v2" {
            return Err("bundle requires v2 source project".into());
        }
        let mut project = Project::parse(&project.to_string())?;
        let mut cursor = 8 + size;
        let mut blobs = BTreeMap::new();
        for desc in entries(&manifest, "blobs")? {
            let hash = string(desc, "sha256")?;
            if !valid_digest(hash) || blobs.contains_key(hash) {
                return Err("invalid or duplicate blob digest".into());
            }
            let len = desc
                .get("size")
                .and_then(Value::as_u64)
                .ok_or("invalid blob size")?;
            if len == 0 || len > BLOB_LIMIT as u64 {
                return Err("blob exceeds size limit".into());
            }
            let end = cursor + len as usize;
            let blob = bytes.get(cursor..end).ok_or("truncated blob")?;
            if digest(blob) != hash {
                return Err("blob digest mismatch".into());
            }
            blobs.insert(hash, Arc::<[u8]>::from(blob));
            cursor = end;
        }
        if cursor != bytes.len() {
            return Err("trailing bundle bytes".into());
        }
        let mut used = BTreeSet::new();
        let mut keys = BTreeSet::new();
        for entry in entries(&manifest, "assets")? {
            let kind = string(entry, "kind")?;
            let id = string(entry, "id")?;
            let pose = string(entry, "pose")?;
            if !valid_id(id)
                || !matches!(kind, "audio" | "background" | "sprite" | "video")
                || (kind != "sprite" && !pose.is_empty())
                || (kind == "sprite" && !valid_id(pose))
            {
                return Err("invalid asset metadata".into());
            }
            let hash = string(entry, "sha256")?;
            let data = blobs.get(hash).ok_or("missing blob")?;
            used.insert(hash);
            let asset = Asset {
                kind: kind.into(),
                id: id.into(),
                pose: pose.into(),
                bytes: Arc::clone(data),
            };
            if !keys.insert(asset.key()) {
                return Err("duplicate asset mapping".into());
            }
            if kind == "audio" {
                wave_info(data)?;
            } else if kind == "video" {
                asset.video_info()?;
            } else {
                // Inspect dimensions without allocating the decoded image. The existing
                // bounded PNG decoder fully validates data when the asset is displayed.
                let mut decoder = png::Decoder::new(Cursor::new(data.as_ref()));
                decoder.set_limits(png::Limits {
                    bytes: 32 * 1024 * 1024,
                });
                let header = decoder.read_header_info().map_err(|e| e.to_string())?;
                if header.width > 2048 || header.height > 2048 {
                    return Err("PNG dimensions exceed limit".into());
                }
            }
            project.assets.push(asset);
        }
        if used.len() != blobs.len() {
            return Err("unreferenced blob".into());
        }
        project.assets.sort_by_key(Asset::key);
        Ok(Self {
            revision: digest(raw),
            project,
        })
    }
    pub fn revision(&self) -> &str {
        &self.revision
    }
    pub fn project(&self) -> &Project {
        &self.project
    }
    pub fn into_project(self) -> Project {
        self.project
    }
}

/// A small checkpoint referencing the exact verified bundle manifest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MediaCheckpoint {
    revision: String,
    save: String,
}
impl MediaCheckpoint {
    pub fn new(bundle: &MediaBundle, save: &str) -> Result<Self> {
        Self::for_revision(bundle.revision(), save)
    }
    pub fn for_revision(revision: &str, save: &str) -> Result<Self> {
        if !valid_digest(revision) || !super::valid_save(save) {
            return Err("invalid media checkpoint".into());
        }
        Ok(Self {
            revision: revision.into(),
            save: save.into(),
        })
    }
    pub fn parse(text: &str) -> Result<Self> {
        let value = super::parse(text)?;
        if string(&value, "format")? != "storyloom-media-checkpoint-v1" {
            return Err("unsupported media checkpoint".into());
        }
        Self::for_revision(string(&value, "revision")?, string(&value, "save")?)
    }
    pub fn json(&self) -> String {
        serde_json::json!({"format":"storyloom-media-checkpoint-v1","revision":self.revision,"save":self.save}).to_string()
    }
    pub fn save_for(&self, revision: &str) -> Result<&str> {
        if self.revision != revision {
            return Err("checkpoint does not match media bundle revision".into());
        }
        Ok(&self.save)
    }
}
