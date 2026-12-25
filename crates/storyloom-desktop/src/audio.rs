//! Native output is lazy, opt-in, and independent of story timing.
use rodio::{DeviceSinkBuilder, MixerDeviceSink, Player, Source, buffer::SamplesBuffer};
use std::num::{NonZeroU16, NonZeroU32};
use storyloom_core::AudioState;
use storyloom_project::Asset;

#[derive(Default)]
pub struct DesktopAudio {
    enabled: bool,
    stream: Option<MixerDeviceSink>,
    tracks: [Option<Player>; 3],
    current_music: Option<String>,
}
fn samples(asset: &Asset) -> Result<SamplesBuffer, String> {
    let info = asset.wave_info()?;
    let channels = NonZeroU16::new(info.channels).ok_or("invalid channel count")?;
    let rate = NonZeroU32::new(info.sample_rate).ok_or("invalid sample rate")?;
    let data = asset.bytes()[44..]
        .as_chunks::<2>()
        .0
        .iter()
        .map(|v| f32::from(i16::from_le_bytes(*v)) / 32768.)
        .collect::<Vec<_>>();
    Ok(SamplesBuffer::new(channels, rate, data))
}
impl DesktopAudio {
    pub fn toggle(&mut self) -> bool {
        self.enabled = !self.enabled;
        if !self.enabled {
            self.clear();
        }
        self.enabled
    }
    pub fn clear(&mut self) {
        self.tracks = [None, None, None];
        self.current_music = None;
        self.stream = None;
    }
    pub fn sync(
        &mut self,
        state: &AudioState,
        assets: &[Asset],
        forward: bool,
    ) -> Result<(), String> {
        if !self.enabled {
            return Ok(());
        }
        let ids = [
            state.music.as_deref(),
            if forward {
                state.sound.as_deref()
            } else {
                None
            },
            if forward {
                state.voice.as_deref()
            } else {
                None
            },
        ];
        let mut missing = Vec::new();
        for (i, id) in ids.into_iter().enumerate() {
            if i == 0 && id == self.current_music.as_deref() {
                continue;
            }
            self.tracks[i] = None;
            if i == 0 {
                self.current_music = None;
            }
            let Some(id) = id else { continue };
            let Some(asset) = assets.iter().find(|a| a.kind == "audio" && a.id == id) else {
                missing.push(id);
                continue;
            };
            if self.stream.is_none() {
                let mut stream =
                    DeviceSinkBuilder::open_default_sink().map_err(|e| e.to_string())?;
                stream.log_on_drop(false);
                self.stream = Some(stream);
            }
            let track = Player::connect_new(self.stream.as_ref().unwrap().mixer());
            track.set_volume(if i == 2 { 1. } else { 0.7 });
            let decoded = samples(asset)?;
            if i == 0 {
                track.append(decoded.repeat_infinite());
                self.current_music = Some(id.into());
            } else {
                track.append(decoded);
            }
            self.tracks[i] = Some(track);
        }
        if missing.is_empty() {
            Ok(())
        } else {
            Err(format!("Missing audio: {}", missing.join(", ")))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validated_pcm_reaches_device_independent_mixer() {
        let project=storyloom_project::Project::parse(r#"{"format":"storyloom-project-v3","title":"PCM","activeFile":"scene.loom","files":[{"name":"scene.loom","source":"scene start|room\nend"}],"assets":[{"kind":"audio","id":"fixture","pose":"","data":"UklGRigAAABXQVZFZm10IBAAAAABAAEAIlYAAESsAAACABAAZGF0YQQAAAAAQADA"}]}"#).unwrap();
        let source = samples(&project.assets[0]).unwrap();
        let (mixer, mut output) =
            rodio::mixer::mixer(NonZeroU16::new(1).unwrap(), NonZeroU32::new(22050).unwrap());
        mixer.add(source);
        assert_eq!(output.next(), Some(0.5));
        assert_eq!(output.next(), Some(-0.5));
    }
}
