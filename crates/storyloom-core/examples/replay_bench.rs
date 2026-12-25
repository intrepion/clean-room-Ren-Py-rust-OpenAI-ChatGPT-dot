use std::hint::black_box;
use std::time::Instant;
use storyloom_core::{Action, Engine, Story};
fn main() {
    let source = include_str!("../../../examples/glass-lantern.loom");
    let count = 10_000;
    let start = Instant::now();
    for i in 0..count {
        let story = Story::parse(black_box(source)).unwrap();
        let mut game = Engine::new(story.clone()).unwrap();
        for action in [
            Action::Advance,
            Action::Advance,
            Action::Choose(i % 2),
            Action::Advance,
            Action::Advance,
            Action::Advance,
            Action::Choose(i % 2),
            Action::Advance,
            Action::Advance,
        ] {
            game.apply(action).unwrap();
        }
        let save = game.save();
        black_box(Engine::load(story, &save).unwrap());
    }
    println!(
        "{count} parse/replay/save/load workloads: {:.3} ms total",
        start.elapsed().as_secs_f64() * 1000.0
    );
}
