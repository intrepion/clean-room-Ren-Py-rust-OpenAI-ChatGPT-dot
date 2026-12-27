//! Original layered 2D grid meshes with integer keyframe interpolation.
//! Presentation frames never enter the deterministic action journal.
use super::{Engine, Error, Slot, error, fields, identifier};
use std::collections::BTreeMap;
const MAX_RIGS: usize = 16;
const MAX_LAYERS: usize = 8;
const MAX_CLIPS: usize = 16;
const MAX_KEYS: usize = 512;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ease {
    Linear,
    Smooth,
}
impl Ease {
    fn parse(s: &str) -> Result<Self, Error> {
        match s {
            "linear" => Ok(Self::Linear),
            "smooth" => Ok(Self::Smooth),
            _ => Err(error("invalid rig easing")),
        }
    }
}
#[derive(Debug, Clone)]
struct Key {
    time: u32,
    value: [i32; 2],
}
#[derive(Debug, Clone)]
struct Layer {
    id: String,
    character: String,
    pose: String,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}
#[derive(Debug, Clone)]
struct Clip {
    duration: u32,
    cycles: u32,
    ease: Ease,
    keys: BTreeMap<(usize, usize), Vec<Key>>,
    opacity: BTreeMap<usize, Vec<Key>>,
    count: usize,
}
impl Clip {
    fn total(&self) -> u32 {
        self.duration * self.cycles
    }
    fn time(&self, elapsed: Option<u32>) -> u32 {
        match elapsed {
            Some(t) if t < self.total() => t % self.duration,
            _ => self.duration,
        }
    }
    fn add(
        &mut self,
        layer: usize,
        point: Option<usize>,
        time: u32,
        value: [i32; 2],
    ) -> Result<(), Error> {
        if self.count >= MAX_KEYS || time > self.duration {
            return Err(error("rig key budget or time exceeded"));
        }
        let keys = match point {
            Some(p) => self.keys.entry((layer, p)).or_default(),
            None => self.opacity.entry(layer).or_default(),
        };
        let i = keys
            .binary_search_by_key(&time, |k| k.time)
            .err()
            .ok_or_else(|| error("duplicate rig keyframe"))?;
        keys.insert(i, Key { time, value });
        self.count += 1;
        Ok(())
    }
}
#[derive(Debug, Clone)]
pub(super) struct Rig {
    cols: u8,
    rows: u8,
    layers: Vec<Layer>,
    clips: BTreeMap<String, Clip>,
}
#[derive(Debug, Clone, Default)]
pub(super) struct RigLibrary(BTreeMap<String, Rig>);
fn bounded(s: &str, min: i32, max: i32) -> Result<i32, Error> {
    let i = s.parse::<i32>().map_err(|_| error("invalid rig number"))?;
    if !(min..=max).contains(&i) {
        return Err(error("rig number outside bounds"));
    }
    Ok(i)
}
fn id(s: &str) -> Result<(), Error> {
    if identifier(s) {
        Ok(())
    } else {
        Err(error("invalid rig identifier"))
    }
}
impl RigLibrary {
    pub(super) fn layer_assets(&self) -> impl Iterator<Item = (&str, &str)> {
        self.0.values().flat_map(|rig| {
            rig.layers
                .iter()
                .map(|layer| (layer.character.as_str(), layer.pose.as_str()))
        })
    }
    pub(super) fn get(&self, name: &str) -> Result<&Rig, Error> {
        self.0.get(name).ok_or_else(|| error("unknown rig"))
    }
    fn get_mut(&mut self, name: &str) -> Result<&mut Rig, Error> {
        self.0.get_mut(name).ok_or_else(|| error("unknown rig"))
    }
    pub(super) fn define(&mut self, verb: &str, rest: &str) -> Result<(), Error> {
        match verb {
            "rig" => {
                let [name, cols, rows] = fields(rest)?;
                id(name)?;
                if self.0.len() >= MAX_RIGS || self.0.contains_key(name) {
                    return Err(error("duplicate or too many rigs"));
                }
                self.0.insert(
                    name.into(),
                    Rig {
                        cols: bounded(cols, 1, 4)? as u8,
                        rows: bounded(rows, 1, 4)? as u8,
                        layers: Vec::new(),
                        clips: BTreeMap::new(),
                    },
                );
            }
            "rig-layer" => {
                let [name, layer, character, pose, x, y, w, h] = fields(rest)?;
                for s in [layer, character, pose] {
                    id(s)?;
                }
                let rig = self.get_mut(name)?;
                if rig.layers.len() >= MAX_LAYERS || rig.layers.iter().any(|l| l.id == layer) {
                    return Err(error("duplicate or too many rig layers"));
                }
                let (x, y, w, h) = (
                    bounded(x, -500, 500)?,
                    bounded(y, 0, 1000)?,
                    bounded(w, 1, 1000)?,
                    bounded(h, 1, 1000)?,
                );
                if y + h > 1000 {
                    return Err(error("rig layer outside base stage"));
                }
                rig.layers.push(Layer {
                    id: layer.into(),
                    character: character.into(),
                    pose: pose.into(),
                    x,
                    y,
                    w,
                    h,
                });
            }
            "rig-clip" => {
                let [name, clip, duration, cycles, ease] = fields(rest)?;
                id(clip)?;
                let rig = self.get_mut(name)?;
                if rig.clips.len() >= MAX_CLIPS || rig.clips.contains_key(clip) {
                    return Err(error("duplicate or too many rig clips"));
                }
                rig.clips.insert(
                    clip.into(),
                    Clip {
                        duration: bounded(duration, 1, 10_000)? as u32,
                        cycles: bounded(cycles, 1, 4)? as u32,
                        ease: Ease::parse(ease)?,
                        keys: BTreeMap::new(),
                        opacity: BTreeMap::new(),
                        count: 0,
                    },
                );
            }
            "rig-key" => {
                let [name, clip, layer, time, point, dx, dy] = fields(rest)?;
                let rig = self.get_mut(name)?;
                let layer = rig.layer_index(layer)?;
                let max = (i32::from(rig.cols) + 1) * (i32::from(rig.rows) + 1) - 1;
                let point = bounded(point, 0, max)? as usize;
                rig.clip_mut(clip)?.add(
                    layer,
                    Some(point),
                    bounded(time, 0, 10_000)? as u32,
                    [bounded(dx, -250, 250)?, bounded(dy, -250, 250)?],
                )?;
            }
            "rig-opacity" => {
                let [name, clip, layer, time, value] = fields(rest)?;
                let rig = self.get_mut(name)?;
                let layer = rig.layer_index(layer)?;
                rig.clip_mut(clip)?.add(
                    layer,
                    None,
                    bounded(time, 0, 10_000)? as u32,
                    [bounded(value, 0, 1000)?, 0],
                )?;
            }
            _ => return Err(error("unknown rig definition")),
        }
        Ok(())
    }
}
impl Rig {
    fn layer_index(&self, id: &str) -> Result<usize, Error> {
        self.layers
            .iter()
            .position(|l| l.id == id)
            .ok_or_else(|| error("unknown rig layer"))
    }
    fn clip_mut(&mut self, id: &str) -> Result<&mut Clip, Error> {
        self.clips
            .get_mut(id)
            .ok_or_else(|| error("unknown rig clip"))
    }
    pub(super) fn validate_show(&self) -> Result<(), Error> {
        if self.layers.is_empty() {
            Err(error("rig requires layers"))
        } else {
            Ok(())
        }
    }
    pub(super) fn validate_clip(&self, name: &str) -> Result<(), Error> {
        if self.clips.contains_key(name) {
            Ok(())
        } else {
            Err(error("unknown rig clip"))
        }
    }
}
fn sample(keys: Option<&Vec<Key>>, time: u32, default: [i32; 2], ease: Ease) -> [i32; 2] {
    let Some(keys) = keys else {
        return default;
    };
    let mut prev = Key {
        time: 0,
        value: default,
    };
    for k in keys {
        if time == k.time {
            return k.value;
        }
        if time < k.time {
            let mut p = i64::from(time - prev.time) * 1000 / i64::from(k.time - prev.time);
            if ease == Ease::Smooth {
                p = p * p * (3000 - 2 * p) / 1_000_000;
            }
            return std::array::from_fn(|i| {
                prev.value[i] + ((i64::from(k.value[i] - prev.value[i]) * p) / 1000) as i32
            });
        }
        prev = Key {
            time: k.time,
            value: k.value,
        };
    }
    prev.value
}
#[derive(Debug, Clone)]
pub(super) struct RigInstance {
    pub name: String,
    pub clip: Option<String>,
    pub cue: bool,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RigMesh {
    pub slot: Slot,
    pub rig: String,
    pub layer: String,
    pub character: String,
    pub pose: String,
    pub cols: u8,
    pub rows: u8,
    pub opacity: u16,
    pub points: Vec<[i32; 2]>,
}
impl Engine {
    pub fn rig_duration_ms(&self) -> u32 {
        self.state
            .rigs
            .values()
            .filter(|r| r.cue)
            .filter_map(|r| {
                r.clip
                    .as_ref()
                    .map(|clip| self.story.rig_library.0[&r.name].clips[clip].total())
            })
            .max()
            .unwrap_or(0)
    }
    pub fn rig_frame(&self, elapsed: Option<u32>) -> Vec<RigMesh> {
        let mut meshes = Vec::new();
        for (&slot, active) in &self.state.rigs {
            let rig = &self.story.rig_library.0[&active.name];
            let center = match slot {
                Slot::Left => 220,
                Slot::Center => 500,
                Slot::Right => 780,
            };
            let clip = active.clip.as_ref().map(|id| &rig.clips[id]);
            let time = clip.map_or(0, |clip| clip.time(if active.cue { elapsed } else { None }));
            for (i, layer) in rig.layers.iter().enumerate() {
                let mut points =
                    Vec::with_capacity((usize::from(rig.cols) + 1) * (usize::from(rig.rows) + 1));
                for y in 0..=rig.rows {
                    for x in 0..=rig.cols {
                        let vertex = points.len();
                        let [dx, dy] = clip.map_or([0, 0], |c| {
                            sample(c.keys.get(&(i, vertex)), time, [0, 0], c.ease)
                        });
                        points.push([
                            center + layer.x + layer.w * i32::from(x) / i32::from(rig.cols) + dx,
                            layer.y + layer.h * i32::from(y) / i32::from(rig.rows) + dy,
                        ]);
                    }
                }
                let opacity = clip.map_or(1000, |c| {
                    sample(c.opacity.get(&i), time, [1000, 0], c.ease)[0]
                }) as u16;
                meshes.push(RigMesh {
                    slot,
                    rig: active.name.clone(),
                    layer: layer.id.clone(),
                    character: layer.character.clone(),
                    pose: layer.pose.clone(),
                    cols: rig.cols,
                    rows: rig.rows,
                    opacity,
                    points,
                });
            }
        }
        meshes
    }
    pub fn rig_wire(&self, elapsed: Option<u32>) -> String {
        let mut out = self.rig_duration_ms().to_string();
        for mesh in self.rig_frame(elapsed) {
            use std::fmt::Write;
            write!(
                out,
                "\n{}|{}|{}|{}|{}|{}|{}|{}",
                mesh.slot.as_str(),
                mesh.rig,
                mesh.layer,
                mesh.character,
                mesh.pose,
                mesh.cols,
                mesh.rows,
                mesh.opacity
            )
            .expect("string write");
            for p in mesh.points {
                write!(out, "|{},{}", p[0], p[1]).expect("string write");
            }
        }
        out
    }
}
