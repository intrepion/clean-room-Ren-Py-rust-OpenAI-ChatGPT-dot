use crate::typography::{ATLAS_HEIGHT, ATLAS_WIDTH, Style, Typesetter};
use std::{cell::RefCell, collections::HashMap};
use storyloom_core::{RigMesh, Slot, Theme, Transform, Transition, UiKind, View};
use storyloom_desktop::{Canvas, HEIGHT, Host, Layout, WIDTH};
use storyloom_project::{Asset, Image, VideoIndex};
use zune_jpeg::{
    JpegDecoder,
    zune_core::{bytestream::ZCursor, colorspace::ColorSpace, options::DecoderOptions},
};
const VIDEO_IMAGE: usize = usize::MAX;
use wgpu::*;

#[derive(Default)]
pub struct FrameMotion {
    pub transition: Option<(Transition, f32)>,
    pub rig_ms: Option<u32>,
    pub video_ms: Option<u32>,
}

const ATLAS: u32 = 1024;
const FONT_SIZE: f32 = 28.;
type Color4 = [f32; 4];
const INK: Color4 = [0.94, 0.91, 0.82, 1.];
const GOLD: Color4 = [0.84, 0.56, 0.24, 1.];
const WHITE_UV: [f32; 2] = [0.5 / ATLAS_WIDTH as f32, 0.5 / ATLAS_HEIGHT as f32];

#[derive(Clone, Copy)]
struct Metrics {
    width: usize,
    height: usize,
    xmin: i32,
    ymin: i32,
    advance_width: f32,
}
#[derive(Clone, Copy)]
struct Glyph {
    metrics: Metrics,
    uv: [f32; 4],
}
struct GlyphRecord {
    code: u32,
    x: u32,
    y: u32,
    width: usize,
    height: usize,
    xmin: i32,
    ymin: i32,
    advance: f32,
}
include!("../assets/glyph-metrics.rs");
struct Atlas {
    texture: Texture,
    queue: Queue,
    shaped: RefCell<Option<Typesetter>>,
    style: Style,
}
impl Atlas {
    fn new(device: &Device, queue: &Queue) -> Result<Self, String> {
        let mut pixels = Vec::with_capacity((ATLAS * ATLAS) as usize);
        for &[lo, hi, value] in include_bytes!("../assets/glyph-atlas.rle")
            .as_chunks::<3>()
            .0
        {
            let count = usize::from(u16::from_le_bytes([lo, hi]));
            if pixels.len() + count > (ATLAS * ATLAS) as usize {
                return Err("invalid embedded glyph atlas".into());
            }
            pixels.resize(pixels.len() + count, value);
        }
        if pixels.len() != (ATLAS * ATLAS) as usize {
            return Err("invalid embedded glyph atlas size".into());
        }
        let texture = device.create_texture(&TextureDescriptor {
            label: Some("glyph atlas"),
            size: Extent3d {
                width: ATLAS_WIDTH,
                height: ATLAS_HEIGHT,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::R8Unorm,
            usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        queue.write_texture(
            TexelCopyTextureInfo {
                texture: &texture,
                mip_level: 0,
                origin: Origin3d::ZERO,
                aspect: TextureAspect::All,
            },
            &pixels,
            TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(ATLAS),
                rows_per_image: Some(ATLAS),
            },
            Extent3d {
                width: ATLAS,
                height: ATLAS,
                depth_or_array_layers: 1,
            },
        );
        Ok(Self {
            texture,
            queue: queue.clone(),
            shaped: RefCell::new(None),
            style: Style::default(),
        })
    }
    fn record(c: char) -> &'static GlyphRecord {
        let index = GLYPHS
            .binary_search_by_key(&(c as u32), |g| g.code)
            .unwrap_or_else(|_| {
                GLYPHS
                    .binary_search_by_key(&63, |g| g.code)
                    .expect("embedded fallback")
            });
        &GLYPHS[index]
    }
    fn glyph(&self, c: char) -> Glyph {
        let r = Self::record(c);
        Glyph {
            metrics: Metrics {
                width: r.width,
                height: r.height,
                xmin: r.xmin,
                ymin: r.ymin,
                advance_width: r.advance,
            },
            uv: [
                r.x as f32 / ATLAS_WIDTH as f32,
                r.y as f32 / ATLAS as f32,
                (r.x as f32 + r.width as f32) / ATLAS_WIDTH as f32,
                (r.y as f32 + r.height as f32) / ATLAS as f32,
            ],
        }
    }
    fn advance(&self, c: char, size: f32) -> f32 {
        Self::record(c).advance * size / FONT_SIZE
    }
}
#[derive(Clone, Copy)]
struct Batch {
    image: Option<usize>,
    start: u32,
    end: u32,
}
#[derive(Clone, Copy)]
struct ImageMeta {
    index: usize,
    width: u32,
    height: u32,
}
struct ImageGpu {
    texture: Texture,
    bind: BindGroup,
    width: u32,
    height: u32,
}
fn decode_video(index: &VideoIndex, bytes: &[u8]) -> Result<Image, String> {
    let options = DecoderOptions::default()
        .set_max_width(index.width as usize)
        .set_max_height(index.height as usize)
        .set_strict_mode(true)
        .jpeg_set_out_colorspace(ColorSpace::RGBA);
    let mut decoder = JpegDecoder::new_with_options(ZCursor::new(bytes), options);
    let rgba = decoder.decode().map_err(|e| e.to_string())?;
    if rgba.len() != (index.width * index.height * 4) as usize {
        return Err("unexpected video dimensions".into());
    }
    Ok(Image {
        width: index.width,
        height: index.height,
        rgba,
    })
}
fn image_index(host: &Host, kind: &str, id: &str, pose: &str) -> Option<usize> {
    host.assets()
        .iter()
        .position(|a| a.kind == kind && a.id == id && a.pose == pose)
}
#[derive(Default)]
struct Mesh {
    data: Vec<f32>,
    batches: Vec<Batch>,
    batched: u32,
}

impl Mesh {
    fn vertex(&mut self, x: f32, y: f32, uv: [f32; 2], color: Color4) {
        self.data.extend_from_slice(&[
            x / WIDTH * 2. - 1.,
            1. - y / HEIGHT * 2.,
            uv[0],
            uv[1],
            color[0],
            color[1],
            color[2],
            color[3],
        ]);
    }
    fn tri(&mut self, p: [[f32; 2]; 3], color: Color4) {
        for [x, y] in p {
            self.vertex(x, y, WHITE_UV, color);
        }
    }
    fn quad(&mut self, x: f32, y: f32, w: f32, h: f32, uv: [f32; 4], c: Color4) {
        let [a, b, d, e] = uv;
        for (x, y, u, v) in [
            (x, y, a, b),
            (x + w, y, d, b),
            (x + w, y + h, d, e),
            (x, y, a, b),
            (x + w, y + h, d, e),
            (x, y + h, a, e),
        ] {
            self.vertex(x, y, [u, v], c);
        }
    }
    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, c: Color4) {
        self.quad(
            x,
            y,
            w,
            h,
            [WHITE_UV[0], WHITE_UV[1], WHITE_UV[0], WHITE_UV[1]],
            c,
        );
    }
    fn circle(&mut self, x: f32, y: f32, rx: f32, ry: f32, c: Color4) {
        for i in 0..32 {
            let a = i as f32 * std::f32::consts::TAU / 32.;
            let b = (i + 1) as f32 * std::f32::consts::TAU / 32.;
            self.tri(
                [
                    [x, y],
                    [x + rx * a.cos(), y + ry * a.sin()],
                    [x + rx * b.cos(), y + ry * b.sin()],
                ],
                c,
            );
        }
    }
    fn text(&mut self, atlas: &Atlas, text: &str, position: [f32; 2], style: (f32, Color4, f32)) {
        let [x, y] = position;
        let (size, color, max) = style;
        if size <= 0. || max <= 0. {
            return;
        }
        if atlas.style.shaped(text) {
            let mut cache = atlas.shaped.borrow_mut();
            if let Some(tile) = cache.get_or_insert_with(Typesetter::new).tile(
                &atlas.queue,
                &atlas.texture,
                text,
                size,
                max,
                atlas.style,
            ) {
                self.quad(
                    x + tile.offset[0] as f32,
                    y + tile.offset[1] as f32,
                    tile.width as f32,
                    tile.height as f32,
                    tile.uv,
                    color,
                );
                return;
            }
        }
        let mut left = x;
        let scale = size / FONT_SIZE;
        for c in text.chars() {
            let g = atlas.glyph(c);
            let m = g.metrics;
            if left + m.advance_width * scale > x + max {
                break;
            }
            if m.width > 0 && m.height > 0 {
                self.quad(
                    left + m.xmin as f32 * scale,
                    y + size - (m.ymin + m.height as i32) as f32 * scale,
                    m.width as f32 * scale,
                    m.height as f32 * scale,
                    g.uv,
                    color,
                );
            }
            left += m.advance_width * scale;
        }
    }
    fn wrap(atlas: &Atlas, text: &str, size: f32, max: f32) -> Vec<String> {
        if size <= 0. || max <= 0. {
            return Vec::new();
        }
        if atlas.style.shaped(text) {
            return atlas
                .shaped
                .borrow_mut()
                .get_or_insert_with(Typesetter::new)
                .wrap(text, size, max, atlas.style);
        }
        let mut lines = Vec::new();
        let mut line = String::new();
        let mut width = 0.;
        for word in text.split_whitespace() {
            let word_width = word.chars().map(|c| atlas.advance(c, size)).sum::<f32>();
            if !line.is_empty() && width + atlas.advance(' ', size) + word_width > max {
                lines.push(std::mem::take(&mut line));
                width = 0.;
            }
            if !line.is_empty() {
                line.push(' ');
                width += atlas.advance(' ', size);
            }
            for c in word.chars() {
                let advance = atlas.advance(c, size);
                if !line.is_empty() && width + advance > max {
                    lines.push(std::mem::take(&mut line));
                    width = 0.;
                }
                line.push(c);
                width += advance;
            }
        }
        if !line.is_empty() {
            lines.push(line);
        }
        lines
    }
    fn finish_geometry(&mut self) {
        let end = (self.data.len() / 8) as u32;
        if end > self.batched {
            self.batches.push(Batch {
                image: None,
                start: self.batched,
                end,
            });
            self.batched = end;
        }
    }
    fn image(&mut self, index: usize, rect: [f32; 4], uv: [f32; 4]) {
        self.finish_geometry();
        let [x, y, w, h] = rect;
        self.quad(x, y, w, h, uv, [1., 1., 1., 1.]);
        let end = (self.data.len() / 8) as u32;
        self.batches.push(Batch {
            image: Some(index),
            start: self.batched,
            end,
        });
        self.batched = end;
    }
    fn transform_sprite(&mut self, start: usize, center: f32, t: Transform) {
        if t == Transform::default() {
            return;
        }
        let center_x = center / WIDTH * 2. - 1.;
        let bottom = 1. - 485. / HEIGHT * 2.;
        let scale = f32::from(t.scale) / 100.;
        for v in self.data[start..].as_chunks_mut::<8>().0 {
            v[0] = center_x + (v[0] - center_x) * scale + f32::from(t.x) / 50.;
            v[1] = bottom + (v[1] - bottom) * scale - f32::from(t.y) / 50.;
            v[7] *= f32::from(t.opacity) / 100.;
        }
    }
    fn rig_mesh(&mut self, mesh: &RigMesh, image: Option<usize>) {
        self.finish_geometry();
        let alpha = f32::from(mesh.opacity) / 1000.;
        let cols = usize::from(mesh.cols);
        let rows = usize::from(mesh.rows);
        let color = if image.is_some() {
            [1., 1., 1., alpha]
        } else if mesh.layer == "face" {
            [0.7, 0.48, 0.23, alpha]
        } else {
            [0.18, 0.36, 0.38, alpha]
        };
        for y in 0..rows {
            for x in 0..cols {
                let i = y * (cols + 1) + x;
                let j = i + cols + 1;
                for index in [i, i + 1, j + 1, i, j + 1, j] {
                    let p = mesh.points[index];
                    let uv = if image.is_some() {
                        [
                            (index % (cols + 1)) as f32 / cols as f32,
                            (index / (cols + 1)) as f32 / rows as f32,
                        ]
                    } else {
                        WHITE_UV
                    };
                    self.vertex(
                        p[0] as f32 * WIDTH / 1000.,
                        p[1] as f32 * HEIGHT / 1000.,
                        uv,
                        color,
                    );
                }
            }
        }
        let end = (self.data.len() / 8) as u32;
        self.batches.push(Batch {
            image,
            start: self.batched,
            end,
        });
        self.batched = end;
    }
    fn stage(&mut self, host: &Host, images: &[ImageMeta], rig_time: Option<u32>) {
        let background = host.engine().background();
        if let Some(image) = image_index(host, "background", background, "")
            .and_then(|i| images.iter().find(|m| m.index == i))
        {
            let src = image.width as f32 / image.height as f32;
            let dst = WIDTH / HEIGHT;
            let uv = if src > dst {
                let n = dst / src;
                [(1. - n) / 2., 0., (1. + n) / 2., 1.]
            } else {
                let n = src / dst;
                [0., (1. - n) / 2., 1., (1. + n) / 2.]
            };
            self.image(image.index, [0., 0., WIDTH, HEIGHT], uv);
        } else {
            let sky = if background == "morning" {
                [0.20, 0.43, 0.58, 1.]
            } else {
                [0.055, 0.17, 0.24, 1.]
            };
            self.rect(0., 0., WIDTH, HEIGHT, sky);
            self.circle(720., 110., 65., 65., [0.90, 0.66, 0.37, 1.]);
            self.tri(
                [[0., 260.], [160., 110.], [320., 260.]],
                [0.17, 0.27, 0.31, 1.],
            );
            self.tri(
                [[245., 260.], [480., 155.], [740., 260.]],
                [0.12, 0.23, 0.29, 1.],
            );
            self.tri(
                [[620., 260.], [840., 140.], [960., 260.]],
                [0.18, 0.29, 0.30, 1.],
            );
            self.rect(0., 260., WIDTH, HEIGHT - 260., [0.055, 0.24, 0.28, 1.]);
            for i in 0..9 {
                self.rect(
                    30. + (i * 103 % 850) as f32,
                    277. + (i * 29 % 190) as f32,
                    95.,
                    2.,
                    [0.22, 0.40, 0.40, 1.],
                );
            }
            if background == "tower" {
                for x in [20., 315., 630., 925.] {
                    self.rect(x, 0., 28., 330., [0.055, 0.08, 0.10, 1.]);
                }
                self.rect(0., 0., WIDTH, 35., [0.08, 0.10, 0.12, 1.]);
                self.rect(0., 230., WIDTH, 7., [0.34, 0.25, 0.17, 1.]);
            } else {
                self.tri(
                    [[0., 540.], [510., 275.], [720., 275.]],
                    [0.13, 0.12, 0.10, 1.],
                );
                self.tri(
                    [[0., 540.], [720., 275.], [390., 540.]],
                    [0.20, 0.16, 0.12, 1.],
                );
                self.rect(800., 145., 50., 165., [0.48, 0.42, 0.30, 1.]);
                self.rect(797., 125., 56., 27., GOLD);
                self.tri(
                    [[790., 125.], [825., 101.], [860., 125.]],
                    [0.10, 0.12, 0.13, 1.],
                );
            }
        }
        for (slot, sprite) in host.engine().sprites() {
            let start = self.data.len();
            let x = match slot {
                Slot::Left => 195.,
                Slot::Center => 480.,
                Slot::Right => 765.,
            };
            if let Some(image) = image_index(host, "sprite", &sprite.character, &sprite.pose)
                .and_then(|i| images.iter().find(|m| m.index == i))
            {
                let scale = (300. / image.width as f32).min(410. / image.height as f32);
                let (w, h) = (image.width as f32 * scale, image.height as f32 * scale);
                self.image(image.index, [x - w / 2., 485. - h, w, h], [0., 0., 1., 1.]);
                self.transform_sprite(start, x, sprite.transform);
                continue;
            }
            let coat = if sprite.character == "mira" {
                [0.10, 0.35, 0.38, 1.]
            } else {
                [0.28, 0.25, 0.44, 1.]
            };
            self.circle(x, 400., 104., 125., coat);
            self.rect(x - 75., 283., 150., 200., coat);
            self.rect(x - 20., 192., 40., 71., [0.51, 0.30, 0.17, 1.]);
            self.circle(x, 155., 70., 93., [0.035, 0.06, 0.09, 1.]);
            self.circle(x, 172., 53., 70., [0.78, 0.49, 0.30, 1.]);
            self.tri(
                [[x - 55., 145.], [x - 30., 93.], [x + 50., 124.]],
                [0.04, 0.065, 0.09, 1.],
            );
            for dx in [-19., 19.] {
                if sprite.pose == "blink" {
                    self.rect(x + dx - 5., 166., 10., 3., [0.05, 0.07, 0.09, 1.]);
                } else {
                    self.circle(x + dx, 166., 4., 6., [0.05, 0.07, 0.09, 1.]);
                }
            }
            if sprite.pose == "smile" {
                self.circle(x, 193., 13., 5., [0.34, 0.12, 0.11, 1.]);
            } else {
                self.rect(x - 10., 193., 20., 3., [0.34, 0.12, 0.11, 1.]);
            }
            self.tri(
                [[x - 30., 236.], [x + 28., 236.], [x + 10., 290.]],
                [0.60, 0.18, 0.10, 1.],
            );
            self.transform_sprite(start, x, sprite.transform);
        }
        for mesh in host.engine().rig_frame(rig_time) {
            let image = image_index(host, "sprite", &mesh.character, &mesh.pose)
                .filter(|i| images.iter().any(|m| m.index == *i));
            self.rig_mesh(&mesh, image);
        }
    }
    fn animate_stage(&mut self, effect: Option<(Transition, f32)>) {
        let Some((transition, p)) = effect else {
            return;
        };
        let p = p.clamp(0., 1.);
        if p >= 1. || transition == Transition::Cut {
            return;
        }
        let (alpha, slide) = match transition {
            Transition::Cut => (1., 0.),
            Transition::Fade => (0.2 + 0.8 * p, 0.),
            Transition::Dissolve => (0.05 + 0.95 * p, 0.),
            Transition::Slide => (0.2 + 0.8 * p, 0.2 * (1. - p)),
        };
        for v in self.data.as_chunks_mut::<8>().0 {
            v[0] += slide;
            v[7] *= alpha;
        }
    }
    fn draw(
        &mut self,
        host: &Host,
        atlas: &Atlas,
        notice: &str,
        images: &[ImageMeta],
        effect: Option<(Transition, f32)>,
        rig_time: Option<u32>,
    ) {
        self.data.clear();
        self.batches.clear();
        self.batched = 0;
        if host.gallery_open() {
            self.rect(0., 0., WIDTH, HEIGHT, [0.012, 0.032, 0.044, 1.]);
            let entries = host.progress().gallery();
            self.text(
                atlas,
                &format!(
                    "MEMORIES  {} / {} unlocked",
                    entries
                        .iter()
                        .filter(|e| host.progress().unlocked(&e.id))
                        .count(),
                    entries.len()
                ),
                [40., 36.],
                (26., GOLD, 880.),
            );
            if let Some(entry) = entries.get(host.gallery_index()) {
                if host.progress().unlocked(&entry.id) {
                    if let Some(image) = image_index(host, "background", &entry.background, "")
                        .and_then(|i| images.iter().find(|m| m.index == i))
                    {
                        let ratio = (440. / image.width as f32).min(250. / image.height as f32);
                        self.image(
                            image.index,
                            [
                                40.,
                                105.,
                                image.width as f32 * ratio,
                                image.height as f32 * ratio,
                            ],
                            [0., 0., 1., 1.],
                        );
                    }
                    self.text(atlas, &entry.title, [500., 110.], (25., GOLD, 410.));
                    for (i, line) in Self::wrap(atlas, &entry.description, 20., 410.)
                        .iter()
                        .take(10)
                        .enumerate()
                    {
                        self.text(atlas, line, [500., 155. + 24. * i as f32], (20., INK, 410.));
                    }
                } else {
                    self.text(
                        atlas,
                        &format!("Locked memory {}", host.gallery_index() + 1),
                        [40., 130.],
                        (26., INK, 880.),
                    );
                    self.text(
                        atlas,
                        "Explore different routes to discover this scene.",
                        [40., 184.],
                        (20., INK, 880.),
                    );
                }
            } else {
                self.text(
                    atlas,
                    "This story has no gallery.",
                    [40., 140.],
                    (25., INK, 880.),
                );
            }
            for b in Layout::for_host(host).buttons {
                let r = b.rect;
                self.rect(r.x, r.y, r.w, r.h, [0.07, 0.16, 0.19, 1.]);
                self.text(
                    atlas,
                    &b.label,
                    [r.x + 12., r.y + 10.],
                    (20., INK, r.w - 24.),
                );
            }
            self.text(atlas, notice, [40., 480.], (16., GOLD, 880.));
            self.finish_geometry();
            return;
        }
        self.stage(host, images, rig_time);
        self.animate_stage(effect);
        if let Some(cue) = host.engine().video() {
            let picture = images.iter().find(|m| m.index == VIDEO_IMAGE).or_else(|| {
                image_index(host, "background", &cue.poster, "")
                    .and_then(|i| images.iter().find(|m| m.index == i))
            });
            self.rect(270., 12., 420., 216., [0.012, 0.027, 0.036, 0.95]);
            if let Some(image) = picture {
                let ratio = (400. / image.width as f32).min(160. / image.height as f32);
                let w = image.width as f32 * ratio;
                let h = image.height as f32 * ratio;
                self.image(image.index, [(WIDTH - w) / 2., 18., w, h], [0., 0., 1., 1.]);
            }
            self.text(
                atlas,
                host.engine().translated(&cue.caption),
                [282., 183.],
                (14., INK, 396.),
            );
            self.text(
                atlas,
                "V play/pause   , . seek   X skip",
                [282., 204.],
                (14., GOLD, 396.),
            );
        }
        let layout = Layout::for_host(host);
        let p = layout.panel;
        let (mut panel, mut button, mut accent) = match host.engine().theme() {
            Theme::Classic => ([0.012, 0.032, 0.044, 0.96], [0.07, 0.16, 0.19, 1.], GOLD),
            Theme::Midnight => (
                [0.025, 0.045, 0.13, 0.96],
                [0.08, 0.14, 0.28, 1.],
                [0.57, 0.75, 1., 1.],
            ),
            Theme::Rose => (
                [0.14, 0.025, 0.065, 0.96],
                [0.28, 0.07, 0.15, 1.],
                [1., 0.63, 0.78, 1.],
            ),
        };
        let screen = host.engine().screen();
        let mut ink = INK;
        let mut scale = f32::from(host.engine().typography().scale) / 100.;
        if let Some(ui) = host.engine().ui() {
            let linear = |c: u8| {
                let v = f32::from(c) / 255.;
                if v <= 0.04045 {
                    v / 12.92
                } else {
                    ((v + 0.055) / 1.055).powf(2.4)
                }
            };
            let rgb = |c: [u8; 3]| [linear(c[0]), linear(c[1]), linear(c[2]), 1.];
            panel = rgb(ui.style.panel);
            ink = rgb(ui.style.ink);
            accent = rgb(ui.style.accent);
            button = [
                panel[0] * 0.8 + accent[0] * 0.2,
                panel[1] * 0.8 + accent[1] * 0.2,
                panel[2] * 0.8 + accent[2] * 0.2,
                1.,
            ];
            scale *= f32::from(ui.style.text_scale) / 100.;
        }
        self.rect(p.x, p.y, p.w, p.h, panel);
        if !layout.ui_cells.is_empty() {
            let (title, body) = match host.engine().view() {
                View::Dialogue { speaker, text } => (speaker, host.shown_text(text)),
                View::Choices(_) => screen.unwrap_or(("YOUR CHOICE", "")),
                View::End => ("THE END", ""),
            };
            self.text(atlas, title, [40., p.y + 6.], (21. * scale, accent, 880.));
            for (i, line) in Self::wrap(atlas, body, 17. * scale, 880.)
                .iter()
                .take(2)
                .enumerate()
            {
                self.text(
                    atlas,
                    line,
                    [40., p.y + 30. + i as f32 * 20. * scale],
                    (17. * scale, ink, 880.),
                );
            }
            for cell in &layout.ui_cells {
                let r = cell.rect;
                let size = (17. * scale).min((r.h - 6.).max(10.));
                match &cell.item.kind {
                    UiKind::Label => {
                        for (i, line) in Self::wrap(atlas, &cell.item.text, size, r.w - 12.)
                            .iter()
                            .take(((r.h - 8.) / (size + 2.)).max(1.) as usize)
                            .enumerate()
                        {
                            self.text(
                                atlas,
                                line,
                                [r.x + 6., r.y + 4. + (size + 2.) * i as f32],
                                (size, ink, r.w - 12.),
                            );
                        }
                    }
                    UiKind::Progress(_, max) => {
                        let bar_h = (r.h / 5.).clamp(4., 16.);
                        self.text(
                            atlas,
                            &format!("{}: {}/{}", cell.item.text, cell.item.value, max),
                            [r.x + 6., r.y + 4.],
                            (size.min(r.h - bar_h - 8.), ink, r.w - 12.),
                        );
                        self.rect(r.x + 6., r.y + r.h - bar_h - 4., r.w - 12., bar_h, button);
                        self.rect(
                            r.x + 6.,
                            r.y + r.h - bar_h - 4.,
                            (r.w - 12.) * cell.item.value as f32 / (*max as f32),
                            bar_h,
                            accent,
                        );
                    }
                    UiKind::Image(asset) => {
                        if let Some(image) = image_index(host, "background", asset, "")
                            .and_then(|i| images.iter().find(|m| m.index == i))
                        {
                            let ratio = (r.w / image.width as f32)
                                .min((r.h - 20.).max(1.) / image.height as f32);
                            let w = image.width as f32 * ratio;
                            let h = image.height as f32 * ratio;
                            self.image(
                                image.index,
                                [r.x + (r.w - w) / 2., r.y, w, h],
                                [0., 0., 1., 1.],
                            );
                        }
                        self.text(
                            atlas,
                            &cell.item.text,
                            [r.x + 6., r.y + r.h - 20.],
                            (14. * scale, ink, r.w - 12.),
                        );
                    }
                    UiKind::Slider(..) if r.h >= 56. => self.text(
                        atlas,
                        &cell.item.text,
                        [r.x + 6., r.y],
                        (16. * scale, ink, r.w - 12.),
                    ),
                    _ => {}
                }
            }
        } else {
            match host.engine().view() {
                View::Dialogue { speaker, text } => {
                    self.text(atlas, speaker, [40., p.y + 4.], (21., accent, 880.));
                    let size = 23. * scale;
                    let spacing = 27. * scale;
                    let visible = (81. / spacing + 0.0001).floor().max(1.) as usize;
                    let lines = Self::wrap(atlas, host.shown_text(text), size, 735.);
                    let offset = host.scroll().min(lines.len().saturating_sub(visible));
                    for (i, line) in lines.iter().skip(offset).take(visible).enumerate() {
                        self.text(
                            atlas,
                            line,
                            [40., p.y + 35. + i as f32 * spacing],
                            (size, INK, 735.),
                        );
                    }
                    if lines.len() > visible {
                        self.text(
                            atlas,
                            "PgUp / PgDn: read more",
                            [40., p.y + 121.],
                            (14., accent, 730.),
                        );
                    }
                }
                View::Choices(items) => {
                    self.text(
                        atlas,
                        screen.map_or("YOUR CHOICE — arrows + Enter or click", |(title, _)| {
                            title
                        }),
                        [40., p.y + 3.],
                        (20., accent, 880.),
                    );
                    if let Some(i) = host.selected_choice() {
                        self.rect(20., 12., 920., 83., panel);
                        if let Some((_, prompt)) = screen {
                            let lines = Self::wrap(atlas, prompt, 14., 890.);
                            for (j, line) in lines.iter().take(3).enumerate() {
                                self.text(
                                    atlas,
                                    line,
                                    [32., 14. + j as f32 * 15.],
                                    (14., accent, 890.),
                                );
                            }
                        }
                        let lines =
                            Self::wrap(atlas, host.engine().translated(&items[i].text), 18., 890.);
                        let rows = if screen.is_some() { 1 } else { 3 };
                        let offset = host.scroll().min(lines.len().saturating_sub(rows));
                        for (j, line) in lines.iter().skip(offset).take(rows).enumerate() {
                            let y = if screen.is_some() {
                                66.
                            } else {
                                15. + j as f32 * 23.
                            };
                            self.text(atlas, line, [32., y], (18., INK, 890.));
                        }
                    }
                }
                View::End => self.text(
                    atlas,
                    "THE END - Back or restart to explore another path.",
                    [40., p.y + 25.],
                    (24., accent, 880.),
                ),
            }
        }
        for b in layout.buttons {
            let r = b.rect;
            let selected = matches!(b.command,storyloom_desktop::Command::Choose(i) if Some(i)==host.selected_choice());
            if selected {
                self.rect(r.x, r.y, r.w, r.h, accent);
                self.rect(r.x + 2., r.y + 2., r.w - 4., r.h - 4., button);
            } else {
                self.rect(r.x, r.y, r.w, r.h, button);
            }
            self.text(
                atlas,
                &b.label,
                [r.x + 9., r.y + 6.],
                (
                    (18. * scale).min((r.h - 10.).max(9.)).min(
                        ((r.w - 18.) / (b.label.chars().count().max(1) as f32 * 0.58)).max(10.),
                    ),
                    ink,
                    r.w - 18.,
                ),
            );
        }
        if !notice.is_empty() || host.progress().replaying() {
            self.rect(20., 5., 920., 28., panel);
            self.text(
                atlas,
                if host.progress().replaying() {
                    "Replaying memory — saves and progress unchanged"
                } else {
                    notice
                },
                [30., 9.],
                (14., accent, 900.),
            );
        }
        self.finish_geometry();
    }
}
pub struct Renderer {
    pub device: Device,
    pub queue: Queue,
    pipeline: RenderPipeline,
    image_pipeline: RenderPipeline,
    bind_layout: BindGroupLayout,
    image_sampler: Sampler,
    images: HashMap<usize, ImageGpu>,
    video_index: Option<(usize, VideoIndex)>,
    video_frame: Option<(usize, usize)>,
    bind: BindGroup,
    vertex: Buffer,
    capacity: u64,
    atlas: Atlas,
    mesh: Mesh,
}
impl Renderer {
    pub fn new(device: Device, queue: Queue, format: TextureFormat) -> Result<Self, String> {
        let atlas = Atlas::new(&device, &queue)?;
        let shader = device.create_shader_module(ShaderModuleDescriptor {
            label: Some("storyloom quad shader"),
            source: ShaderSource::Wgsl(include_str!("stage.wgsl").into()),
        });
        let bind_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                BindGroupLayoutEntry {
                    binding: 0,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Texture {
                        sample_type: TextureSampleType::Float { filterable: true },
                        view_dimension: TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                BindGroupLayoutEntry {
                    binding: 1,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Sampler(SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let view = atlas.texture.create_view(&TextureViewDescriptor::default());
        let sampler = device.create_sampler(&SamplerDescriptor::default());
        let bind = device.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &bind_layout,
            entries: &[
                BindGroupEntry {
                    binding: 0,
                    resource: BindingResource::TextureView(&view),
                },
                BindGroupEntry {
                    binding: 1,
                    resource: BindingResource::Sampler(&sampler),
                },
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&bind_layout)],
            immediate_size: 0,
        });
        let make_pipeline = |entry| {
            device.create_render_pipeline(&RenderPipelineDescriptor {
                label: None,
                layout: Some(&pipeline_layout),
                vertex: VertexState {
                    module: &shader,
                    entry_point: Some("vs"),
                    compilation_options: Default::default(),
                    buffers: &[Some(VertexBufferLayout {
                        array_stride: 32,
                        step_mode: VertexStepMode::Vertex,
                        attributes: &vertex_attr_array![0=>Float32x2,1=>Float32x2,2=>Float32x4],
                    })],
                },
                primitive: PrimitiveState::default(),
                depth_stencil: None,
                multisample: MultisampleState::default(),
                fragment: Some(FragmentState {
                    module: &shader,
                    entry_point: Some(entry),
                    compilation_options: Default::default(),
                    targets: &[Some(ColorTargetState {
                        format,
                        blend: Some(BlendState::ALPHA_BLENDING),
                        write_mask: ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let pipeline = make_pipeline("fs");
        let image_pipeline = make_pipeline("fs_image");
        let image_sampler = device.create_sampler(&SamplerDescriptor {
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            ..Default::default()
        });
        let capacity = 128 * 1024;
        let vertex = device.create_buffer(&BufferDescriptor {
            label: Some("stage vertices"),
            size: capacity,
            usage: BufferUsages::VERTEX | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Ok(Self {
            device,
            queue,
            pipeline,
            image_pipeline,
            bind_layout,
            image_sampler,
            images: HashMap::new(),
            video_index: None,
            video_frame: None,
            bind,
            vertex,
            capacity,
            atlas,
            mesh: Mesh::default(),
        })
    }
    fn upload_image(&self, asset: &Asset) -> Result<ImageGpu, String> {
        let image = asset.decode()?;
        self.upload_rgba(&image)
    }
    fn upload_rgba(&self, image: &Image) -> Result<ImageGpu, String> {
        let size = Extent3d {
            width: image.width,
            height: image.height,
            depth_or_array_layers: 1,
        };
        let texture = self.device.create_texture(&TextureDescriptor {
            label: Some("project PNG"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::Rgba8UnormSrgb,
            usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        self.queue.write_texture(
            TexelCopyTextureInfo {
                texture: &texture,
                mip_level: 0,
                origin: Origin3d::ZERO,
                aspect: TextureAspect::All,
            },
            &image.rgba,
            TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(image.width * 4),
                rows_per_image: Some(image.height),
            },
            size,
        );
        let view = texture.create_view(&TextureViewDescriptor::default());
        let bind = self.device.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &self.bind_layout,
            entries: &[
                BindGroupEntry {
                    binding: 0,
                    resource: BindingResource::TextureView(&view),
                },
                BindGroupEntry {
                    binding: 1,
                    resource: BindingResource::Sampler(&self.image_sampler),
                },
            ],
        });
        Ok(ImageGpu {
            texture,
            bind,
            width: image.width,
            height: image.height,
        })
    }
    fn prepare_images(
        &mut self,
        host: &Host,
        video_ms: Option<u32>,
    ) -> Result<Vec<ImageMeta>, String> {
        let mut needed = Vec::with_capacity(4);
        if host.gallery_open()
            && let Some(entry) = host.progress().gallery().get(host.gallery_index())
            && host.progress().unlocked(&entry.id)
            && let Some(i) = image_index(host, "background", &entry.background, "")
        {
            needed.push(i);
        }
        if let Some(i) = image_index(host, "background", host.engine().background(), "") {
            needed.push(i);
        }
        for (_, sprite) in host.engine().sprites() {
            if let Some(i) = image_index(host, "sprite", &sprite.character, &sprite.pose) {
                needed.push(i);
            }
        }
        for mesh in host.engine().rig_frame(None) {
            if let Some(i) = image_index(host, "sprite", &mesh.character, &mesh.pose)
                && !needed.contains(&i)
            {
                needed.push(i);
            }
        }
        for item in host.engine().ui_items() {
            if let UiKind::Image(id) = item.kind
                && let Some(i) = image_index(host, "background", &id, "")
                && !needed.contains(&i)
            {
                needed.push(i);
            }
        }
        if let Some(cue) = host.engine().video()
            && let Some(i) = image_index(host, "background", &cue.poster, "")
            && !needed.contains(&i)
        {
            needed.push(i);
        }
        let video_asset = host
            .engine()
            .video()
            .and_then(|cue| image_index(host, "video", &cue.asset, ""));
        let show_video = video_ms.is_some() && video_asset.is_some();
        self.images
            .retain(|i, _| needed.contains(i) || (*i == VIDEO_IMAGE && show_video));
        if !show_video {
            self.video_frame = None;
        }
        if let (Some(ms), Some(i)) = (video_ms, video_asset) {
            if self.video_index.as_ref().is_none_or(|(j, _)| *j != i) {
                self.video_index = host.assets()[i].video_info().ok().map(|v| (i, v));
                self.video_frame = None;
            }
            if let Some((_, index)) = &self.video_index {
                let frame = index.frame_at(ms);
                if self.video_frame != Some((i, frame)) {
                    let decoded = index
                        .frame(host.assets()[i].bytes(), frame)
                        .and_then(|bytes| decode_video(index, bytes).ok());
                    if let Some(image) = decoded {
                        if let Some(old) = self
                            .images
                            .get(&VIDEO_IMAGE)
                            .filter(|old| old.width == image.width && old.height == image.height)
                        {
                            self.queue.write_texture(
                                TexelCopyTextureInfo {
                                    texture: &old.texture,
                                    mip_level: 0,
                                    origin: Origin3d::ZERO,
                                    aspect: TextureAspect::All,
                                },
                                &image.rgba,
                                TexelCopyBufferLayout {
                                    offset: 0,
                                    bytes_per_row: Some(image.width * 4),
                                    rows_per_image: Some(image.height),
                                },
                                Extent3d {
                                    width: image.width,
                                    height: image.height,
                                    depth_or_array_layers: 1,
                                },
                            );
                        } else {
                            let gpu = self.upload_rgba(&image)?;
                            self.images.insert(VIDEO_IMAGE, gpu);
                        }
                        self.video_frame = Some((i, frame));
                    } else {
                        self.images.remove(&VIDEO_IMAGE);
                        self.video_frame = None;
                    }
                }
                if self.images.contains_key(&VIDEO_IMAGE) {
                    needed.push(VIDEO_IMAGE);
                }
            }
        }
        let mut result = Vec::with_capacity(needed.len());
        for i in needed {
            if !self.images.contains_key(&i) {
                let image = self.upload_image(&host.assets()[i])?;
                self.images.insert(i, image);
            }
            let image = &self.images[&i];
            result.push(ImageMeta {
                index: i,
                width: image.width,
                height: image.height,
            });
        }
        Ok(result)
    }
    pub fn render(
        &mut self,
        view: &TextureView,
        width: u32,
        height: u32,
        host: &Host,
        notice: &str,
    ) -> Result<(), String> {
        self.render_effect(view, width, height, host, notice, FrameMotion::default())
    }
    pub fn render_effect(
        &mut self,
        view: &TextureView,
        width: u32,
        height: u32,
        host: &Host,
        notice: &str,
        motion: FrameMotion,
    ) -> Result<(), String> {
        let Some(canvas) = Canvas::new(width, height) else {
            return Ok(());
        };
        let images = self.prepare_images(host, motion.video_ms)?;
        self.atlas.style = Style::from_story(host.engine().typography());
        if let Some(shaped) = self.atlas.shaped.get_mut().as_mut() {
            shaped.begin_frame();
        }
        self.mesh.draw(
            host,
            &self.atlas,
            notice,
            &images,
            motion.transition,
            motion.rig_ms,
        );
        // The previous interactions may have filled the atlas. Retry the current
        // frame once after clearing stale tiles, before any geometry is submitted.
        if self
            .atlas
            .shaped
            .get_mut()
            .as_ref()
            .is_some_and(Typesetter::exhausted)
        {
            self.atlas
                .shaped
                .get_mut()
                .as_mut()
                .expect("initialized atlas")
                .begin_frame();
            self.mesh.draw(
                host,
                &self.atlas,
                notice,
                &images,
                motion.transition,
                motion.rig_ms,
            );
        }
        let data = bytemuck::cast_slice(&self.mesh.data);
        let required = data.len() as u64;
        if required > self.capacity {
            self.capacity = required.next_power_of_two();
            self.vertex = self.device.create_buffer(&BufferDescriptor {
                label: Some("stage vertices"),
                size: self.capacity,
                usage: BufferUsages::VERTEX | BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
        }
        self.queue.write_buffer(&self.vertex, 0, data);
        let mut encoder = self
            .device
            .create_command_encoder(&CommandEncoderDescriptor::default());
        {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                color_attachments: &[Some(RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Clear(Color {
                            r: 0.005,
                            g: 0.012,
                            b: 0.02,
                            a: 1.,
                        }),
                        store: StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_vertex_buffer(0, self.vertex.slice(..));
            pass.set_viewport(
                canvas.x,
                canvas.y,
                WIDTH * canvas.scale,
                HEIGHT * canvas.scale,
                0.,
                1.,
            );
            for batch in &self.mesh.batches {
                if let Some(index) = batch.image {
                    pass.set_pipeline(&self.image_pipeline);
                    pass.set_bind_group(0, &self.images[&index].bind, &[]);
                } else {
                    pass.set_pipeline(&self.pipeline);
                    pass.set_bind_group(0, &self.bind, &[]);
                }
                pass.draw(batch.start..batch.end, 0..1);
            }
        }
        self.queue.submit([encoder.finish()]);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn transition_and_transform_affect_stage_only_and_settle_exactly() {
        let mut mesh = Mesh::default();
        mesh.rect(0., 0., WIDTH, HEIGHT, [1., 1., 1., 1.]);
        let original = mesh.data.clone();
        mesh.animate_stage(Some((Transition::Slide, 0.)));
        assert!(mesh.data[0] > original[0]);
        assert_eq!(mesh.data[7], 0.2);
        mesh.data.clone_from(&original);
        mesh.animate_stage(Some((Transition::Fade, 1.)));
        assert_eq!(mesh.data, original);
        mesh.transform_sprite(
            0,
            WIDTH / 2.,
            Transform {
                x: 10,
                y: 0,
                scale: 100,
                opacity: 50,
            },
        );
        assert_eq!(mesh.data[0], original[0] + 0.2);
        assert_eq!(mesh.data[7], 0.5);
    }
}
