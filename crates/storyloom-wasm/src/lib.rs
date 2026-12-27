//! Small WebAssembly bridge. Browser code never implements story logic.
use std::cell::RefCell;
use storyloom_core::{Action, Engine, HistoryEntry, Story, View};

// Source plus the full bounded SL1 token and separator.
const MAX_INPUT: usize = storyloom_core::MAX_SOURCE + storyloom_core::MAX_SAVE + 1;

#[derive(Default)]
struct Bridge {
    engine: Option<Engine>,
    source: Option<Story>,
    input: Vec<u8>,
    output: Vec<u8>,
}
thread_local! { static BRIDGE: RefCell<Bridge> = RefCell::new(Bridge::default()); }
impl Bridge {
    fn render(&mut self) -> Result<(), String> {
        let engine = self.engine.as_ref().ok_or("no story loaded")?;
        let (kind, details) = match engine.view() {
            View::Dialogue { speaker, text } => ("dialogue", format!("{speaker}\n{text}")),
            View::Choices(items) => (
                "choices",
                items
                    .iter()
                    .map(|c| engine.translated(&c.text))
                    .collect::<Vec<_>>()
                    .join("\n"),
            ),
            View::End => ("end", String::new()),
        };
        self.output = format!(
            "{kind}\n{}\n{}\n{details}",
            engine.background(),
            u8::from(engine.can_rollback())
        )
        .into_bytes();
        Ok(())
    }
    fn execute(&mut self, op: u32, arg: u32) -> Result<(), String> {
        match op {
            0 => {
                let source = std::str::from_utf8(&self.input).map_err(|e| e.to_string())?;
                let story = Story::parse(source).map_err(|e| e.to_string())?;
                let engine = Engine::new(story.clone()).map_err(|e| e.to_string())?;
                self.source = Some(story);
                self.engine = Some(engine);
            }
            1 | 2 => {
                let engine = self.engine.as_mut().ok_or("no story loaded")?;
                engine
                    .apply(if op == 1 {
                        Action::Advance
                    } else {
                        Action::Choose(arg as usize)
                    })
                    .map_err(|e| e.to_string())?;
            }
            3 => self
                .engine
                .as_mut()
                .ok_or("no story loaded")?
                .rollback()
                .map_err(|e| e.to_string())?,
            4 => {
                self.output = self
                    .engine
                    .as_ref()
                    .ok_or("no story loaded")?
                    .save()
                    .into_bytes();
                return Ok(());
            }
            5 => {
                let saved = std::str::from_utf8(&self.input).map_err(|e| e.to_string())?;
                self.engine
                    .as_mut()
                    .ok_or("no story loaded")?
                    .restore(saved)
                    .map_err(|e| e.to_string())?;
            }
            6 => self
                .engine
                .as_mut()
                .ok_or("no story loaded")?
                .restart()
                .map_err(|e| e.to_string())?,
            7 => {}
            8 => {
                let source = std::str::from_utf8(&self.input).map_err(|e| e.to_string())?;
                Engine::new(Story::parse(source).map_err(|e| e.to_string())?)
                    .map_err(|e| e.to_string())?;
                self.output = b"Story valid".to_vec();
                return Ok(());
            }
            9 => {
                // The final NUL separates arbitrary UTF-8 story text from its ASCII save.
                let input = std::str::from_utf8(&self.input).map_err(|e| e.to_string())?;
                let (source, saved) = input
                    .rsplit_once('\0')
                    .ok_or("missing checkpoint separator")?;
                let story = Story::parse(source).map_err(|e| e.to_string())?;
                let mut engine = Engine::load(story.clone(), saved).map_err(|e| e.to_string())?;
                if let Some(old) = &self.engine {
                    let _ = engine.set_locale(old.locale());
                }
                self.source = Some(story);
                self.engine = Some(engine);
            }
            10 => {
                let story = self.source.as_ref().ok_or("no story loaded")?;
                let engine = self.engine.as_ref().ok_or("no story loaded")?;
                let mut output = String::new();
                for name in story.speakers() {
                    output.push_str(&format!("S\t{name}\n"));
                }
                for name in story.backgrounds() {
                    output.push_str(&format!("B\t{name}\n"));
                }
                for (key, value) in engine.variables() {
                    output.push_str(&format!("V\t{key}\t{value}\n"));
                }
                self.output = output.into_bytes();
                return Ok(());
            }
            11 => {
                let engine = self.engine.as_ref().ok_or("no story loaded")?;
                let mut output = engine.transition().as_str().to_owned();
                for (slot, sprite) in engine.sprites() {
                    output.push_str(&format!(
                        "\n{}|{}|{}",
                        slot.as_str(),
                        sprite.character,
                        sprite.pose
                    ));
                }
                self.output = output.into_bytes();
                return Ok(());
            }
            12 => {
                let engine = self.engine.as_ref().ok_or("no story loaded")?;
                let mut output = String::new();
                for entry in engine.history((arg as usize).min(32)) {
                    match entry {
                        HistoryEntry::Dialogue { speaker, text } => {
                            output.push_str(&format!("dialogue\n{speaker}\n{text}\n"))
                        }
                        HistoryEntry::Choice { text } => {
                            output.push_str(&format!("choice\n\n{text}\n"))
                        }
                    }
                }
                self.output = output.into_bytes();
                return Ok(());
            }
            13 => {
                let audio = self.engine.as_ref().ok_or("no story loaded")?.audio();
                self.output = format!(
                    "{}\n{}\n{}",
                    audio.music.as_deref().unwrap_or(""),
                    audio.sound.as_deref().unwrap_or(""),
                    audio.voice.as_deref().unwrap_or("")
                )
                .into_bytes();
                return Ok(());
            }
            14 => {
                let engine = self.engine.as_ref().ok_or("no story loaded")?;
                let mut output = engine.transition_duration_ms().to_string();
                for (slot, sprite) in engine.sprites() {
                    let t = sprite.transform;
                    output.push_str(&format!(
                        "\n{}|{}|{}|{}|{}",
                        slot.as_str(),
                        t.x,
                        t.y,
                        t.scale,
                        t.opacity
                    ));
                }
                self.output = output.into_bytes();
                return Ok(());
            }
            15 => {
                let engine = self.engine.as_ref().ok_or("no story loaded")?;
                let (title, prompt) = engine.screen().unwrap_or(("", ""));
                self.output = format!(
                    "{}\n{title}\n{prompt}\n{}",
                    engine.theme().as_str(),
                    engine.panel().as_str()
                )
                .into_bytes();
                return Ok(());
            }
            16 => {
                let engine = self.engine.as_ref().ok_or("no story loaded")?;
                self.output =
                    format!("{}\n{}", engine.locale(), engine.locales().join("\n")).into_bytes();
                return Ok(());
            }
            17 => {
                let locale = std::str::from_utf8(&self.input).map_err(|e| e.to_string())?;
                self.engine
                    .as_mut()
                    .ok_or("no story loaded")?
                    .set_locale(locale)
                    .map_err(|e| e.to_string())?;
            }
            18 => {
                self.output = self
                    .engine
                    .as_ref()
                    .ok_or("no story loaded")?
                    .ui_wire()
                    .into_bytes();
                return Ok(());
            }
            19 => {
                self.output = self
                    .engine
                    .as_ref()
                    .ok_or("no story loaded")?
                    .rig_wire((arg != u32::MAX).then_some(arg))
                    .into_bytes();
                return Ok(());
            }
            21 => {
                self.output = self
                    .engine
                    .as_ref()
                    .ok_or("no story loaded")?
                    .typography_wire()
                    .into_bytes();
                return Ok(());
            }
            20 => {
                self.output = self
                    .engine
                    .as_ref()
                    .ok_or("no story loaded")?
                    .video_wire()
                    .into_bytes();
                return Ok(());
            }
            24 => {
                let source = std::str::from_utf8(&self.input).map_err(|e| e.to_string())?;
                let story = Story::parse(source).map_err(|e| e.to_string())?;
                self.output = story.authoring_wire().into_bytes();
                return Ok(());
            }
            25 => {
                let (scene, pc) = self
                    .engine
                    .as_ref()
                    .ok_or("no story loaded")?
                    .interaction_position();
                self.output = format!("{scene}\t{pc}").into_bytes();
                return Ok(());
            }
            26 => {
                let engine = self.engine.as_ref().ok_or("no story loaded")?;
                let (scene, _) = engine.interaction_position();
                let (header, line) = engine.interaction_source_lines();
                self.output = format!("{scene}\t{header}\t{line}").into_bytes();
                return Ok(());
            }
            27 => {
                let source = std::str::from_utf8(&self.input).map_err(|e| e.to_string())?;
                let story = Story::parse(source).map_err(|e| e.to_string())?;
                self.output = story.author_asset_wire().into_bytes();
                return Ok(());
            }
            28 | 29 => {
                let engine = self.engine.as_ref().ok_or("no story loaded")?;
                self.output = if op == 28 {
                    engine.dialogue_wire()
                } else {
                    engine.ui_interactions_wire()
                }
                .into_bytes();
                return Ok(());
            }
            _ => return Err("unknown operation".into()),
        }
        self.render()
    }
}
// A host copies bytes into this allocation before execute. No references to it
// survive between calls; lengths are bounded and the engine checks UTF-8.
#[unsafe(no_mangle)]
pub extern "C" fn input_buffer(len: usize) -> *mut u8 {
    BRIDGE.with(|b| {
        let mut b = b.borrow_mut();
        if len > MAX_INPUT {
            return std::ptr::null_mut();
        }
        b.input.resize(len, 0);
        b.input.as_mut_ptr()
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn execute(op: u32, arg: u32) -> u32 {
    BRIDGE.with(|b| {
        let mut b = b.borrow_mut();
        match b.execute(op, arg) {
            Ok(()) => 0,
            Err(error) => {
                b.output = error.into_bytes();
                1
            }
        }
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn output_ptr() -> *const u8 {
    BRIDGE.with(|b| b.borrow().output.as_ptr())
}
#[unsafe(no_mangle)]
pub extern "C" fn output_len() -> usize {
    BRIDGE.with(|b| b.borrow().output.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dialogue_and_interaction_wires_are_read_only() {
        let mut b = Bridge::default();
        assert!(b.execute(28, 0).is_err());
        assert!(b.execute(29, 0).is_err());
        b.input = b"scene start|room\ndialogue-mode novel\nsay-rich A|Hello [em]there[/em]\nui anchor\nwidget hotspot|door|1|Exit\nplace door|0|0|1000|1000\nchoice Exit|next\nscene next|room\nend".to_vec();
        b.execute(0, 0).unwrap();
        b.execute(28, 0).unwrap();
        assert_eq!(b.output, b"novel\n6,11,em");
        b.execute(1, 0).unwrap();
        b.execute(4, 0).unwrap();
        let saved = b.output.clone();
        b.execute(29, 0).unwrap();
        assert_eq!(b.output, b"door|hotspot");
        b.execute(28, 0).unwrap();
        assert_eq!(b.output, b"novel\n\nA\nHello there");
        b.execute(4, 0).unwrap();
        assert_eq!(b.output, saved);
    }
    #[test]
    fn rig_wire_is_read_only_and_replayable() {
        let mut b = Bridge::default();
        assert!(b.execute(19, 0).is_err());
        b.input = include_bytes!("../../../examples/rig-fixture.loom").to_vec();
        b.execute(0, 0).unwrap();
        b.execute(19, u32::MAX).unwrap();
        assert_eq!(b.output, b"0");
        b.execute(1, 0).unwrap();
        b.execute(4, 0).unwrap();
        let saved = b.output.clone();
        b.execute(19, 250).unwrap();
        let animated = b.output.clone();
        b.execute(19, 1250).unwrap();
        assert_eq!(animated, b.output);
        b.execute(19, u32::MAX).unwrap();
        assert_ne!(animated, b.output);
        b.execute(4, 0).unwrap();
        assert_eq!(saved, b.output);
    }
    #[test]
    fn custom_ui_wire_roundtrips() {
        let mut b = Bridge::default();
        assert!(b.execute(18, 0).is_err());
        b.input = include_bytes!("../../../examples/custom-ui.loom").to_vec();
        b.execute(0, 0).unwrap();
        b.execute(18, 0).unwrap();
        assert!(b.output.is_empty());
        b.execute(1, 0).unwrap();
        b.execute(18, 0).unwrap();
        let ui = b.output.clone();
        assert!(String::from_utf8_lossy(&ui).contains("Tide notebook"));
        b.execute(2, 2).unwrap();
        b.execute(3, 0).unwrap();
        b.execute(18, 0).unwrap();
        assert_eq!(b.output, ui);
    }
    #[test]
    fn bridge_operations_are_transactional() {
        let mut b = Bridge::default();
        assert!(b.execute(1, 0).is_err());
        b.input =
            b"scene start|harbor\nsay Mira|Hi\nchoice Go|finish\nscene finish|tower\nend".to_vec();
        b.execute(0, 0).unwrap();
        assert!(b.output.starts_with(b"dialogue"));
        b.execute(1, 0).unwrap();
        assert!(b.output.starts_with(b"choices"));
        b.execute(4, 0).unwrap();
        let save = b.output.clone();
        assert!(b.execute(2, 5).is_err());
        b.execute(2, 0).unwrap();
        assert!(b.output.starts_with(b"end"));
        b.execute(3, 0).unwrap();
        assert!(b.output.starts_with(b"choices"));
        b.execute(6, 0).unwrap();
        b.input = save;
        b.execute(5, 0).unwrap();
        assert!(b.output.starts_with(b"choices"));
        b.input = b"garbage".to_vec();
        assert!(b.execute(0, 0).is_err());
        b.execute(7, 0).unwrap();
        assert!(b.output.starts_with(b"choices"));
        assert!(b.execute(5, 0).is_err());
        assert!(b.execute(100, 0).is_err());
    }

    #[test]
    fn exported_buffer_and_errors() {
        assert!(input_buffer(MAX_INPUT + 1).is_null());
        assert_eq!(execute(7, 0), 1);
        assert!(output_len() > 0);
        assert!(!output_ptr().is_null());
        for op in [2, 3, 4, 5, 6] {
            assert_eq!(execute(op, 0), 1);
        }
        assert!(!input_buffer(1).is_null());
        BRIDGE.with(|b| b.borrow_mut().input[0] = 0xff);
        assert_eq!(execute(0, 0), 1);
        assert_eq!(execute(5, 0), 1);
        let cycling = b"scene start|room\ngo start";
        input_buffer(cycling.len());
        BRIDGE.with(|b| b.borrow_mut().input.copy_from_slice(cycling));
        assert_eq!(execute(0, 0), 1);
        let story = b"scene start|room\nsay A|B\nend";
        input_buffer(story.len());
        BRIDGE.with(|b| b.borrow_mut().input.copy_from_slice(story));
        assert_eq!(execute(0, 0), 0);
        assert_eq!(execute(3, 0), 1);
        assert_eq!(execute(1, 0), 0);
        assert_eq!(execute(4, 0), 0);
        assert!(!output_ptr().is_null());
        assert!(output_len() > 20);
    }

    #[test]
    fn validating_and_restoring_are_nonmutating_on_error() {
        let original = "scene start|room\nsay A|Hi\nend";
        let altered = "scene start|room\nsay A|New\nend";
        let mut b = Bridge {
            input: original.as_bytes().to_vec(),
            ..Default::default()
        };
        b.execute(0, 0).unwrap();
        b.execute(1, 0).unwrap();
        b.execute(4, 0).unwrap();
        let saved = String::from_utf8(b.output.clone()).unwrap();
        b.input = altered.as_bytes().to_vec();
        b.execute(8, 0).unwrap();
        b.execute(7, 0).unwrap();
        assert!(b.output.starts_with(b"end"));
        b.input = format!("{altered}\0{saved}").into_bytes();
        assert!(b.execute(9, 0).is_err());
        b.execute(7, 0).unwrap();
        assert!(b.output.starts_with(b"end"));
        b.input = format!("{original}\0{saved}").into_bytes();
        b.execute(9, 0).unwrap();
        assert!(b.output.starts_with(b"end"));
        b.input = b"bad".to_vec();
        assert!(b.execute(9, 0).is_err());
        assert!(b.execute(8, 0).is_err());
        b.input = vec![0xff];
        assert!(b.execute(8, 0).is_err());
        assert!(b.execute(9, 0).is_err());
        b.input = b"scene start|bg\ngo start".to_vec();
        assert!(b.execute(8, 0).is_err());
        b.input = b"bad\0SL1:bad:".to_vec();
        assert!(b.execute(9, 0).is_err());
    }

    #[test]
    fn read_only_inspection_follows_rollback() {
        let source = "scene start|harbor\nsay Mira|Hi\nchoice Go|finish\nscene finish|tower\nset visited|yes\nend";
        let mut b = Bridge {
            input: source.as_bytes().to_vec(),
            ..Default::default()
        };
        assert!(b.execute(10, 0).is_err());
        b.execute(0, 0).unwrap();
        b.execute(1, 0).unwrap();
        b.execute(2, 0).unwrap();
        b.execute(10, 0).unwrap();
        assert_eq!(
            String::from_utf8_lossy(&b.output),
            "S\tMira\nB\tharbor\nB\ttower\nV\tvisited\tyes\n"
        );
        b.execute(3, 0).unwrap();
        b.execute(10, 0).unwrap();
        assert_eq!(
            String::from_utf8_lossy(&b.output),
            "S\tMira\nB\tharbor\nB\ttower\n"
        );
    }

    #[test]
    fn stage_view_is_deterministic() {
        let source = "scene start|harbor\nshow mira|neutral|left\ntransition fade\nsay Mira|Hi\nshow mira|smile|right\nsay Mira|Again\nend";
        let mut b = Bridge {
            input: source.as_bytes().to_vec(),
            ..Default::default()
        };
        assert!(b.execute(11, 0).is_err());
        b.execute(0, 0).unwrap();
        b.execute(11, 0).unwrap();
        assert_eq!(
            String::from_utf8_lossy(&b.output),
            "fade\nleft|mira|neutral"
        );
        b.execute(1, 0).unwrap();
        b.execute(11, 0).unwrap();
        assert_eq!(String::from_utf8_lossy(&b.output), "cut\nright|mira|smile");
        b.execute(3, 0).unwrap();
        b.execute(11, 0).unwrap();
        assert_eq!(
            String::from_utf8_lossy(&b.output),
            "fade\nleft|mira|neutral"
        );
    }

    #[test]
    fn history_view_is_bounded_and_tracks_accepted_actions() {
        let source = "scene start|bg\nsay Mira|Hi\nchoice Go|end\nscene end|bg\nend";
        let mut b = Bridge {
            input: source.as_bytes().to_vec(),
            ..Default::default()
        };
        assert!(b.execute(12, 32).is_err());
        b.execute(0, 0).unwrap();
        b.execute(1, 0).unwrap();
        b.execute(2, 0).unwrap();
        b.execute(12, 32).unwrap();
        assert_eq!(
            String::from_utf8_lossy(&b.output),
            "dialogue\nMira\nHi\nchoice\n\nGo\n"
        );
        b.execute(12, 1).unwrap();
        assert_eq!(String::from_utf8_lossy(&b.output), "choice\n\nGo\n");
        b.execute(3, 0).unwrap();
        b.execute(12, 32).unwrap();
        assert_eq!(String::from_utf8_lossy(&b.output), "dialogue\nMira\nHi\n");
    }
    #[test]
    fn typography_wire_replays() {
        let mut b = Bridge::default();
        assert!(b.execute(21, 0).is_err());
        b.input = b"scene start|room\ntypography serif|center|110\nsay A|Hi\nend".to_vec();
        b.execute(0, 0).unwrap();
        b.execute(21, 0).unwrap();
        assert_eq!(b.output, b"serif|center|110");
    }
    #[test]
    fn video_wire_does_not_advance_the_story() {
        let mut b = Bridge::default();
        assert!(b.execute(20, 0).is_err());
        b.input = b"scene start|room\nvideo tide|chart|Caption|once\nsay A|Film\nend".to_vec();
        b.execute(0, 0).unwrap();
        b.execute(20, 0).unwrap();
        assert_eq!(b.output, b"tide|chart|Caption|once");
        b.execute(1, 0).unwrap();
        b.execute(20, 0).unwrap();
        assert!(b.output.is_empty());
    }
    #[test]
    fn audio_cues_use_shared_state() {
        let mut b = Bridge::default();
        assert!(b.execute(13, 0).is_err());
        b.input = b"scene start|room\nplay music|theme\nplay voice|intro\nsay A|First\nplay sound|bell\nsay A|Second\nend".to_vec();
        b.execute(0, 0).unwrap();
        b.execute(13, 0).unwrap();
        assert_eq!(b.output, b"theme\n\nintro");
        b.execute(1, 0).unwrap();
        b.execute(13, 0).unwrap();
        assert_eq!(b.output, b"theme\nbell\n");
        b.execute(3, 0).unwrap();
        b.execute(13, 0).unwrap();
        assert_eq!(b.output, b"theme\n\nintro");
    }
    #[test]
    fn transform_wire_fields_roundtrip() {
        let mut b = Bridge::default();
        assert!(b.execute(14, 0).is_err());
        b.input=b"scene start|room\nshow mira|neutral|left\ntransform mira|10|-20|150|75\ntransition slide|500\nsay A|Hi\nend".to_vec();
        b.execute(0, 0).unwrap();
        b.execute(14, 0).unwrap();
        assert_eq!(b.output, b"500\nleft|10|-20|150|75");
        b.execute(1, 0).unwrap();
        b.execute(14, 0).unwrap();
        assert_eq!(b.output, b"0\nleft|10|-20|150|75");
    }
    #[test]
    fn screen_wire_state_replays() {
        let mut b = Bridge::default();
        assert!(b.execute(15, 0).is_err());
        b.input = b"scene start|room\ntheme midnight\nscreen Title|Prompt\nchoice Play|story\nscene story|room\ntheme rose\nend".to_vec();
        b.execute(0, 0).unwrap();
        b.execute(15, 0).unwrap();
        assert_eq!(b.output, b"midnight\nTitle\nPrompt\nbottom");
        b.execute(2, 0).unwrap();
        b.execute(15, 0).unwrap();
        assert_eq!(b.output, b"rose\n\n\nbottom");
        b.execute(3, 0).unwrap();
        b.execute(15, 0).unwrap();
        assert_eq!(b.output, b"midnight\nTitle\nPrompt\nbottom");
    }
    #[test]
    fn locale_wire_is_presentation_only() {
        let mut b = Bridge::default();
        assert!(b.execute(16, 0).is_err());
        assert!(b.execute(17, 0).is_err());
        b.input = b"translate es|Hello|Hola\ntranslate es|Play|Jugar\nscene start|room\nsay A|Hello\nchoice Play|done\nscene done|room\nend".to_vec();
        b.execute(0, 0).unwrap();
        b.execute(4, 0).unwrap();
        let saved = b.output.clone();
        b.input = vec![255];
        assert!(b.execute(17, 0).is_err());
        b.input = b"missing".to_vec();
        assert!(b.execute(17, 0).is_err());
        b.input = b"es".to_vec();
        b.execute(17, 0).unwrap();
        assert!(b.output.ends_with(b"Hola"));
        b.execute(16, 0).unwrap();
        assert_eq!(b.output, b"es\ndefault\nes");
        b.execute(4, 0).unwrap();
        assert_eq!(b.output, saved);
        b.execute(1, 0).unwrap();
        assert!(b.output.ends_with(b"Jugar"));
        let mut fresh = Bridge::default();
        let source = b"translate es|Hello|Hola\ntranslate es|Play|Jugar\nscene start|room\nsay A|Hello\nchoice Play|done\nscene done|room\nend";
        fresh.input = [source.as_slice(), b"\0", saved.as_slice()].concat();
        fresh.execute(9, 0).unwrap();
        assert!(fresh.output.ends_with(b"Hello"));
        b.input = [source.as_slice(), b"\0", saved.as_slice()].concat();
        b.execute(9, 0).unwrap();
        assert!(b.output.ends_with(b"Hola"));
        b.input = saved;
        b.execute(5, 0).unwrap();
        assert!(b.output.ends_with(b"Hola"));
        b.execute(6, 0).unwrap();
        assert!(b.output.ends_with(b"Hola"));
    }
}

#[cfg(test)]
mod authoring_tests {
    use super::*;
    #[test]
    fn validated_authoring_summary_does_not_replace_active_story() {
        let mut bridge = Bridge {
            input: b"scene start|harbor\nsay A|Original\nend".to_vec(),
            ..Bridge::default()
        };
        bridge.execute(0, 0).unwrap();
        bridge.execute(4, 0).unwrap();
        let previous = bridge.output.clone();
        bridge.input = b"scene start|room\ngo ending\nscene ending|room\nend".to_vec();
        bridge.execute(24, 0).unwrap();
        assert!(String::from_utf8_lossy(&bridge.output).contains("S\tending\troom\t3\t1\t1"));
        bridge.input = b"scene start|room\ngo missing".to_vec();
        assert!(bridge.execute(24, 0).is_err());
        bridge.input = vec![255];
        assert!(bridge.execute(24, 0).is_err());
        bridge.execute(4, 0).unwrap();
        assert_eq!(bridge.output, previous);
    }
}

#[cfg(test)]
#[test]
fn stable_interaction_position_distinguishes_identical_text_and_backgrounds() {
    let mut b = Bridge::default();
    assert!(b.execute(25, 0).is_err());
    b.input =
        b"scene start|room\nsay A|Hello\nsay A|Hello\ngo next\nscene next|room\nsay A|Hello\nend"
            .to_vec();
    b.execute(0, 0).unwrap();
    b.execute(25, 0).unwrap();
    assert_eq!(b.output, b"start\t0");
    b.execute(1, 0).unwrap();
    b.execute(25, 0).unwrap();
    assert_eq!(b.output, b"start\t1");
    b.execute(1, 0).unwrap();
    b.execute(25, 0).unwrap();
    assert_eq!(b.output, b"next\t0");
    b.execute(3, 0).unwrap();
    b.execute(25, 0).unwrap();
    assert_eq!(b.output, b"start\t1");
}

#[cfg(test)]
mod author_ide_tests {
    use super::*;
    #[test]
    fn debug_lines_and_asset_report_are_read_only() {
        let mut b = Bridge::default();
        assert!(b.execute(26, 0).is_err());
        b.input = b"scene start|room\nsay A|Hi\nend".to_vec();
        b.execute(0, 0).unwrap();
        b.execute(4, 0).unwrap();
        let save = b.output.clone();
        b.execute(26, 0).unwrap();
        assert_eq!(b.output, b"start\t1\t2");
        b.execute(27, 0).unwrap();
        assert_eq!(b.output, b"background\troom\t\n");
        b.input = b"bad source".to_vec();
        assert!(b.execute(27, 0).is_err());
        b.input = vec![255];
        assert!(b.execute(27, 0).is_err());
        b.execute(4, 0).unwrap();
        assert_eq!(b.output, save);
    }
}
