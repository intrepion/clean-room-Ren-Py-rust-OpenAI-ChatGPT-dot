//! Portable host-side project/checkpoint validation; no script execution or GPU.
use base64::prelude::*;
use serde_json::{Value, json};
use std::{
    collections::BTreeSet,
    io::{Cursor, Read},
    path::Path,
    sync::Arc,
};

mod media;
pub mod progress;
pub use progress::GalleryEntry;
mod video;
pub use media::{BUNDLE_LIMIT, MediaBundle, MediaCheckpoint};
pub use video::VideoIndex;

pub use storyloom_core::MAX_SOURCE as SOURCE_LIMIT;
pub const PROJECT_FILE_COUNT: usize = 128;
pub const FILE_LIMIT: usize = 4 * 1024 * 1024;
const ASSET_LIMIT: usize = 256 * 1024;
const TOTAL_ASSET_LIMIT: usize = 512 * 1024;
const AUDIO_LIMIT: usize = 1024 * 1024;
const TOTAL_AUDIO_LIMIT: usize = 2 * 1024 * 1024;
pub type Result<T> = std::result::Result<T, String>;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asset {
    pub kind: String,
    pub id: String,
    pub pose: String,
    bytes: Arc<[u8]>,
}
impl Asset {
    pub fn key(&self) -> String {
        format!("{}|{}|{}", self.kind, self.id, self.pose)
    }
    /// Original bounded, validated bytes for native host decoding.
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn wave_info(&self) -> Result<WaveInfo> {
        if self.kind != "audio" {
            return Err("not an audio asset".into());
        }
        wave_info(&self.bytes)
    }
    pub fn video_info(&self) -> Result<VideoIndex> {
        if self.kind != "video" {
            return Err("not a video asset".into());
        }
        VideoIndex::parse(&self.bytes)
    }
    pub fn decode(&self) -> Result<Image> {
        decode_png(&self.bytes)
    }
    fn json(&self) -> Value {
        json!({"kind":self.kind,"id":self.id,"pose":self.pose,"data":BASE64_STANDARD.encode(&self.bytes)})
    }
}
/// Canonical RIFF PCM16 WAV (44-byte header, mono or stereo).
/// Deliberately excludes metadata chunks, compressed formats and malformed/trailing data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WaveInfo {
    pub channels: u16,
    pub sample_rate: u32,
}
fn wave_info(bytes: &[u8]) -> Result<WaveInfo> {
    let header = bytes.get(..44).ok_or("truncated PCM WAV")?;
    let u16_at = |i: usize| u16::from_le_bytes([header[i], header[i + 1]]);
    let u32_at =
        |i: usize| u32::from_le_bytes([header[i], header[i + 1], header[i + 2], header[i + 3]]);
    if &header[..4] != b"RIFF"
        || &header[8..16] != b"WAVEfmt "
        || u32_at(4) as usize != bytes.len() - 8
        || u32_at(16) != 16
        || u16_at(20) != 1
        || u16_at(34) != 16
        || &header[36..40] != b"data"
    {
        return Err("unsupported PCM WAV header".into());
    }
    let channels = u16_at(22);
    let sample_rate = u32_at(24);
    if !(1..=2).contains(&channels) || !(8000..=48000).contains(&sample_rate) {
        return Err("unsupported WAV channels or sample rate".into());
    }
    let block = channels * 2;
    let payload = bytes.len() - 44;
    if u16_at(32) != block
        || u32_at(28) != sample_rate * u32::from(block)
        || u32_at(40) as usize != payload
        || payload == 0
        || !payload.is_multiple_of(block as usize)
    {
        return Err("invalid PCM WAV length or alignment".into());
    }
    Ok(WaveInfo {
        channels,
        sample_rate,
    })
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Image {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    pub title: String,
    pub gallery: Vec<GalleryEntry>,
    pub source: String,
    pub assets: Vec<Asset>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checkpoint {
    pub title: Option<String>,
    pub gallery: Vec<GalleryEntry>,
    pub source: String,
    pub save: String,
    pub assets: Vec<Asset>,
}

fn string<'a>(value: &'a Value, key: &str) -> Result<&'a str> {
    value
        .get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("missing or invalid {key}"))
}
fn valid_id(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}
fn valid_name(s: &str) -> bool {
    let Some(stem) = s.strip_suffix(".loom") else {
        return false;
    };
    !stem.is_empty()
        && s.len() <= 64
        && stem.as_bytes()[0].is_ascii_alphanumeric()
        && stem
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_.-".contains(&b))
}
fn parse(text: &str) -> Result<Value> {
    if text.len() > FILE_LIMIT {
        return Err("JSON file exceeds size limit".into());
    }
    serde_json::from_str(text).map_err(|e| format!("invalid JSON: {e}"))
}
pub fn read_text(path: &Path, limit: usize) -> Result<String> {
    let mut text = String::new();
    std::fs::File::open(path)
        .map_err(|e| e.to_string())?
        .take((limit + 1) as u64)
        .read_to_string(&mut text)
        .map_err(|e| e.to_string())?;
    if text.len() > limit {
        return Err("file exceeds size limit".into());
    }
    Ok(text)
}
fn decode_png(bytes: &[u8]) -> Result<Image> {
    let mut decoder = png::Decoder::new(Cursor::new(bytes));
    decoder.set_limits(png::Limits {
        bytes: 32 * 1024 * 1024,
    });
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    // Validate IHDR before allocation; the library rejects malformed headers and zero dimensions.
    let header = decoder.read_header_info().map_err(|e| e.to_string())?;
    let (w, h) = (header.width, header.height);
    if w > 2048 || h > 2048 {
        return Err("PNG dimensions exceed limit".into());
    }
    let mut reader = decoder.read_info().map_err(|e| e.to_string())?;
    if reader.info().animation_control.is_some() {
        return Err("animated PNG is not supported".into());
    }
    // RGBA8 maximum output under validated dimensions. The decoder checks the provided buffer.
    let pixels = w as usize * h as usize;
    let mut buffer = vec![0; pixels * 4];
    let info = reader.next_frame(&mut buffer).map_err(|e| e.to_string())?;
    let data = &buffer[..info.buffer_size()];
    let mut rgba = Vec::with_capacity(pixels * 4);
    match info.color_type {
        png::ColorType::Rgba => rgba.extend_from_slice(data),
        png::ColorType::Rgb => {
            for p in data.as_chunks::<3>().0 {
                rgba.extend_from_slice(&[p[0], p[1], p[2], 255]);
            }
        }
        png::ColorType::Grayscale => {
            for p in data {
                rgba.extend_from_slice(&[*p, *p, *p, 255]);
            }
        }
        png::ColorType::GrayscaleAlpha => {
            for p in data.as_chunks::<2>().0 {
                rgba.extend_from_slice(&[p[0], p[0], p[0], p[1]]);
            }
        }
        // EXPAND guarantees that valid indexed input produces RGB/RGBA.
        _ => return Err("unsupported PNG color type".into()),
    }
    Ok(Image {
        width: w,
        height: h,
        rgba,
    })
}
fn assets(value: Option<&Value>) -> Result<Vec<Asset>> {
    let Some(value) = value else {
        return Ok(Vec::new());
    };
    let list = value.as_array().ok_or("invalid asset collection")?;
    if list.len() > 128 {
        return Err("too many assets".into());
    }
    let mut out = Vec::new();
    let mut keys = BTreeSet::new();
    let mut total = 0;
    let mut audio_total = 0;
    let mut image_count = 0;
    for entry in list {
        let kind = string(entry, "kind")?;
        let id = string(entry, "id")?;
        let pose = string(entry, "pose")?;
        let data = string(entry, "data")?;
        if !valid_id(id)
            || !matches!(kind, "background" | "sprite" | "audio")
            || (matches!(kind, "background" | "audio") && !pose.is_empty())
            || (kind == "sprite" && !valid_id(pose))
        {
            return Err("invalid asset metadata".into());
        }
        let cap = if kind == "audio" {
            AUDIO_LIMIT
        } else {
            ASSET_LIMIT
        };
        if data.len() > cap.div_ceil(3) * 4 {
            return Err("asset exceeds size limit".into());
        }
        let bytes = BASE64_STANDARD.decode(data).map_err(|_| "invalid base64")?;
        // STANDARD checks padding and noncanonical trailing bits; cap the rounded decoded size.
        if bytes.len() > cap {
            return Err("invalid asset encoding".into());
        }
        if kind == "audio" {
            audio_total += bytes.len();
            if audio_total > TOTAL_AUDIO_LIMIT {
                return Err("project audio budget exceeded".into());
            }
            wave_info(&bytes)?;
        } else {
            image_count += 1;
            total += bytes.len();
            if image_count > 16 || total > TOTAL_ASSET_LIMIT {
                return Err("project PNG budget exceeded".into());
            }
        }
        let a = Asset {
            kind: kind.into(),
            id: id.into(),
            pose: pose.into(),
            bytes: bytes.into(),
        };
        if !keys.insert(a.key()) {
            return Err("duplicate asset mapping".into());
        }
        if kind != "audio" {
            a.decode()?;
        }
        out.push(a);
    }
    out.sort_by_key(Asset::key);
    Ok(out)
}
impl Project {
    pub fn parse(text: &str) -> Result<Self> {
        let data = parse(text)?;
        let format = string(&data, "format")?;
        let title = string(&data, "title")?;
        if title.encode_utf16().count() > 120 {
            return Err("project title too long".into());
        }
        let (source, assets) = match format {
            "storyloom-project-v1" => (string(&data, "source")?.into(), Vec::new()),
            "storyloom-project-v2" | "storyloom-project-v3" => {
                let files = data
                    .get("files")
                    .and_then(Value::as_array)
                    .ok_or("missing files")?;
                if files.is_empty() || files.len() > PROJECT_FILE_COUNT {
                    return Err("invalid file count".into());
                }
                let active = string(&data, "activeFile")?;
                let mut active_found = false;
                let mut names = BTreeSet::new();
                let mut source = String::new();
                for (i, file) in files.iter().enumerate() {
                    let name = string(file, "name")?;
                    let contents = string(file, "source")?;
                    if !valid_name(name) || !names.insert(name.to_ascii_lowercase()) {
                        return Err("invalid or duplicate file name".into());
                    }
                    if name == active {
                        active_found = true
                    }
                    if i > 0 {
                        source.push('\n');
                    }
                    source.push_str(contents);
                }
                if !active_found {
                    return Err("invalid active file".into());
                }
                (
                    source,
                    if format == "storyloom-project-v3" {
                        assets(data.get("assets"))?
                    } else {
                        Vec::new()
                    },
                )
            }
            _ => return Err("unsupported project format".into()),
        };
        if source.len() > SOURCE_LIMIT {
            return Err("project source exceeds size limit".into());
        }
        Ok(Self {
            title: title.into(),
            gallery: GalleryEntry::parse(data.get("gallery"))?,
            source,
            assets,
        })
    }
}
fn valid_save(save: &str) -> bool {
    let fields: Vec<_> = save.split(':').collect();
    save.len() <= storyloom_core::MAX_SAVE
        && fields.len() == 3
        && fields[0] == "SL1"
        && fields[1].len() == 16
        && fields[1]
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        && fields[2]
            .bytes()
            .all(|b| b == b'a' || (b'A'..=b'P').contains(&b))
}
impl Checkpoint {
    pub fn parse(text: &str) -> Result<Self> {
        let data = parse(text)?;
        if data.get("format").is_some() && string(&data, "format")? != "storyloom-checkpoint-v1" {
            return Err("unsupported checkpoint format".into());
        }
        let source = string(&data, "source")?;
        let save = string(&data, "save")?;
        if source.len() > SOURCE_LIMIT || !valid_save(save) {
            return Err("invalid checkpoint format".into());
        }
        let title = data
            .get("title")
            .map(|v| {
                v.as_str()
                    .filter(|t| t.encode_utf16().count() <= 120)
                    .ok_or("invalid title")
            })
            .transpose()?
            .map(str::to_owned);
        Ok(Self {
            title,
            gallery: GalleryEntry::parse(data.get("gallery"))?,
            source: source.into(),
            save: save.into(),
            assets: assets(data.get("assets"))?,
        })
    }
    pub fn json(&self) -> String {
        let mut value = json!({"format":"storyloom-checkpoint-v1","source":self.source,"save":self.save,"assets":self.assets.iter().map(Asset::json).collect::<Vec<_>>()});
        if let Some(title) = &self.title {
            value["title"] = json!(title);
        }
        if !self.gallery.is_empty() {
            value["gallery"] = json!(
                self.gallery
                    .iter()
                    .map(GalleryEntry::json)
                    .collect::<Vec<_>>()
            );
        }
        value.to_string()
    }
}
