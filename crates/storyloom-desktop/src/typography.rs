//! Native Unicode shaping and bounded raster-line cache, independent of game state.
use cosmic_text::{
    Align, Attrs, Buffer, Color, Family, FontSystem, Metrics, Shaping, SwashCache, Wrap, fontdb,
};
use std::collections::HashMap;
use wgpu::*;

pub const ATLAS_WIDTH: u32 = 2048;
pub const ATLAS_HEIGHT: u32 = 1024;
pub const STATIC_WIDTH: u32 = 1024;

#[derive(Clone, Copy, Debug, Default, Hash, PartialEq, Eq)]
pub struct Style {
    pub family: u8,
    pub align: u8,
}
impl Style {
    fn family(self) -> Family<'static> {
        match self.family {
            1 => Family::Serif,
            2 => Family::Monospace,
            _ => Family::SansSerif,
        }
    }
    fn align(self) -> Option<Align> {
        match self.align {
            1 => Some(Align::Center),
            2 => Some(Align::End),
            _ => None,
        }
    }
    pub fn from_story(t: storyloom_core::Typography) -> Self {
        Self {
            family: match t.family {
                "serif" => 1,
                "mono" => 2,
                "sans" => 3,
                _ => 0,
            },
            align: match t.align {
                "center" => 1,
                "end" => 2,
                _ => 0,
            },
        }
    }
    pub fn shaped(self, text: &str) -> bool {
        self != Self::default() || !text.is_ascii()
    }
}
#[derive(Clone, Hash, PartialEq, Eq)]
struct Key {
    text: String,
    size: u32,
    width: u32,
    style: Style,
}
impl Key {
    fn new(text: &str, size: f32, width: f32, style: Style) -> Self {
        Self {
            text: text.into(),
            size: size.to_bits(),
            width: width.to_bits(),
            style,
        }
    }
}
#[derive(Clone, Copy)]
pub struct Tile {
    pub offset: [u32; 2],
    pub width: u32,
    pub height: u32,
    pub uv: [f32; 4],
}
pub struct Typesetter {
    fonts: FontSystem,
    swash: SwashCache,
    tiles: HashMap<Key, Option<Tile>>,
    wraps: HashMap<Key, Vec<String>>,
    x: u32,
    y: u32,
    row: u32,
    exhausted: bool,
}
impl Typesetter {
    pub fn new() -> Self {
        let mut db = fontdb::Database::new();
        for bytes in [
            include_bytes!("../assets/LiberationSans-Regular.ttf").as_slice(),
            include_bytes!("../assets/LiberationSerif-Regular.ttf").as_slice(),
            include_bytes!("../assets/LiberationMono-Regular.ttf").as_slice(),
            include_bytes!("../assets/NotoSansArabic-Regular.ttf").as_slice(),
            include_bytes!("../assets/NotoSansHebrew-Regular.ttf").as_slice(),
            include_bytes!("../assets/StoryloomJP-Regular.otf").as_slice(),
        ] {
            db.load_font_data(bytes.to_vec());
        }
        db.set_sans_serif_family("Liberation Sans");
        db.set_serif_family("Liberation Serif");
        db.set_monospace_family("Liberation Mono");
        Self {
            fonts: FontSystem::new_with_locale_and_db("en-US".into(), db),
            swash: SwashCache::new(),
            tiles: HashMap::new(),
            wraps: HashMap::new(),
            x: STATIC_WIDTH,
            y: 0,
            row: 0,
            exhausted: false,
        }
    }
    pub fn exhausted(&self) -> bool {
        self.exhausted
    }
    pub fn begin_frame(&mut self) {
        if self.exhausted || self.tiles.len() >= 128 || self.swash.image_cache.len() > 2048 {
            self.tiles.clear();
            self.swash = SwashCache::new();
            self.x = STATIC_WIDTH;
            self.y = 0;
            self.row = 0;
            self.exhausted = false;
        }
    }
    fn buffer(&mut self, text: &str, size: f32, width: f32, style: Style, wrap: Wrap) -> Buffer {
        let mut b = Buffer::new(&mut self.fonts, Metrics::new(size, size * 1.3));
        b.set_size(Some(width), None);
        b.set_wrap(wrap);
        b.set_text(
            text,
            &Attrs::new().family(style.family()),
            Shaping::Advanced,
            style.align(),
        );
        b.shape_until_scroll(&mut self.fonts, false);
        b
    }
    pub fn wrap(&mut self, text: &str, size: f32, width: f32, style: Style) -> Vec<String> {
        let key = Key::new(text, size, width, style);
        if let Some(lines) = self.wraps.get(&key) {
            return lines.clone();
        }
        let b = self.buffer(text, size, width, style, Wrap::WordOrGlyph);
        let mut lines = Vec::new();
        for run in b.layout_runs() {
            let start = run.glyphs.iter().map(|g| g.start).min();
            let end = run.glyphs.iter().map(|g| g.end).max();
            if let (Some(start), Some(end)) = (start, end)
                && let Some(s) = run.text.get(start..end)
            {
                lines.push(s.to_owned());
            }
        }
        if self.wraps.len() >= 32 {
            self.wraps.clear();
        }
        self.wraps.insert(key, lines.clone());
        lines
    }
    pub fn tile(
        &mut self,
        queue: &Queue,
        texture: &Texture,
        text: &str,
        size: f32,
        width: f32,
        style: Style,
    ) -> Option<Tile> {
        let key = Key::new(text, size, width, style);
        if let Some(tile) = self.tiles.get(&key) {
            return *tile;
        }
        let w = width.ceil().clamp(1., 1022.) as u32;
        let h = (size * 1.65).ceil().clamp(1., 96.) as u32;
        let mut buffer = self.buffer(text, size, w as f32, style, Wrap::None);
        buffer.set_size(Some(w as f32), Some(h as f32));
        let mut alpha = vec![0u8; (w * h) as usize];
        buffer.draw(
            &mut self.fonts,
            &mut self.swash,
            Color::rgb(255, 255, 255),
            |x, y, rw, rh, color| {
                for yy in y.max(0)..(y + rh as i32).min(h as i32) {
                    for xx in x.max(0)..(x + rw as i32).min(w as i32) {
                        let index = (yy as u32 * w + xx as u32) as usize;
                        alpha[index] = alpha[index].max(color.a());
                    }
                }
            },
        );
        // Pack actual ink bounds, not the full line width (alignment offset retained).
        let (mut minx, mut miny, mut maxx, mut maxy) = (w, h, 0, 0);
        for (i, v) in alpha.iter().enumerate() {
            if *v != 0 {
                let x = i as u32 % w;
                let y = i as u32 / w;
                minx = minx.min(x);
                miny = miny.min(y);
                maxx = maxx.max(x + 1);
                maxy = maxy.max(y + 1);
            }
        }
        if minx >= maxx || miny >= maxy {
            let tile = Tile {
                offset: [0, 0],
                width: 0,
                height: 0,
                uv: [0.; 4],
            };
            self.tiles.insert(key, Some(tile));
            return Some(tile);
        }
        let mut cropped = Vec::with_capacity(((maxx - minx) * (maxy - miny)) as usize);
        for y in miny..maxy {
            cropped.extend_from_slice(&alpha[(y * w + minx) as usize..(y * w + maxx) as usize]);
        }
        let w = maxx - minx;
        let h = maxy - miny;
        if self.x + w + 1 > ATLAS_WIDTH {
            self.x = STATIC_WIDTH;
            self.y += self.row + 1;
            self.row = 0;
        }
        if self.y + h + 1 > ATLAS_HEIGHT {
            self.exhausted = true;
            return None;
        }
        let x = self.x;
        let y = self.y;
        queue.write_texture(
            TexelCopyTextureInfo {
                texture,
                mip_level: 0,
                origin: Origin3d { x, y, z: 0 },
                aspect: TextureAspect::All,
            },
            &cropped,
            TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(w),
                rows_per_image: Some(h),
            },
            Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
        );
        let tile = Tile {
            offset: [minx, miny],
            width: w,
            height: h,
            uv: [
                x as f32 / ATLAS_WIDTH as f32,
                y as f32 / ATLAS_HEIGHT as f32,
                (x + w) as f32 / ATLAS_WIDTH as f32,
                (y + h) as f32 / ATLAS_HEIGHT as f32,
            ],
        };
        self.x += w + 1;
        self.row = self.row.max(h);
        self.tiles.insert(key, Some(tile));
        Some(tile)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mixed_scripts_shape_with_actual_embedded_glyphs() {
        let mut t = Typesetter::new();
        let text = "office café e\u{301} — العربية שלום 海潮記録";
        let b = t.buffer(text, 28., 750., Style::default(), Wrap::WordOrGlyph);
        let glyphs = b.layout_runs().flat_map(|r| r.glyphs).collect::<Vec<_>>();
        assert!(!glyphs.is_empty());
        assert!(
            glyphs.iter().all(|g| g.glyph_id != 0),
            "unmapped glyphs: {glyphs:?}"
        );
        assert!(glyphs.iter().any(|g| g.level.is_rtl()));
        assert!(glyphs.iter().any(|g| g.level.is_ltr()));
        let wrapped = t.wrap(text, 28., 150., Style::default());
        assert!(wrapped.len() > 1);
        assert!(wrapped.join(" ").contains("海潮"));
        let rtl = t.buffer("العربية", 28., 750., Style::default(), Wrap::WordOrGlyph);
        assert!(rtl.layout_runs().all(|r| r.rtl));
        let isolated = t.buffer("ب", 28., 750., Style::default(), Wrap::None);
        let joined = t.buffer("بب", 28., 750., Style::default(), Wrap::None);
        let single = isolated.layout_runs().next().unwrap().glyphs[0].glyph_id;
        assert!(
            joined
                .layout_runs()
                .next()
                .unwrap()
                .glyphs
                .iter()
                .all(|g| g.glyph_id != single)
        );
        // Actual rasterized ink, independently of the GPU presenter.
        let mut mixed = t.buffer(
            "海潮記録 — العربية",
            28.,
            750.,
            Style {
                family: 1,
                align: 1,
            },
            Wrap::None,
        );
        let mut count = 0;
        mixed.draw(
            &mut t.fonts,
            &mut t.swash,
            Color::rgb(255, 255, 255),
            |_, _, w, h, c| {
                if c.a() > 0 {
                    count += w * h;
                }
            },
        );
        assert!(count > 100);
    }
}
