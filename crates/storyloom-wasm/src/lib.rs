//! Small WebAssembly bridge. Browser code never implements story logic.
use std::cell::RefCell;
use storyloom_core::{Action, Engine, Story, View};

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
                    .map(|c| c.text.as_str())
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
                let story = self.source.clone().ok_or("no story loaded")?;
                self.engine = Some(Engine::load(story, saved).map_err(|e| e.to_string())?);
            }
            6 => {
                self.engine = Some(
                    Engine::new(self.source.clone().ok_or("no story loaded")?)
                        .map_err(|e| e.to_string())?,
                );
            }
            7 => {}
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
        if len > 128 * 1024 {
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
        assert!(input_buffer(128 * 1024 + 1).is_null());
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
}
