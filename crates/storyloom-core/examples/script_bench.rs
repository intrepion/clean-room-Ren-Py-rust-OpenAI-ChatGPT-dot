use std::{hint::black_box, time::Instant};
use storyloom_core::{Action, Engine, Story};
fn main() {
    let source = include_str!("../../../examples/scripted-logic.loom");
    let count = 1000;
    let start = Instant::now();
    for _ in 0..count {
        let story = Story::parse(black_box(source)).unwrap();
        let mut e = Engine::new(story.clone()).unwrap();
        e.apply(Action::Advance).unwrap();
        e.apply(Action::Choose(0)).unwrap();
        assert_eq!(e.variable("credits"), Some("10"));
        let save = e.save();
        e.rollback().unwrap();
        e.apply(Action::Choose(0)).unwrap();
        assert_eq!(e.save(), save);
        black_box(Engine::load(story, &save).unwrap());
    }
    println!(
        "{count} scripted puzzle parse/replay/rollback/load workloads: {:.3} ms total",
        start.elapsed().as_secs_f64() * 1000.
    );
}
