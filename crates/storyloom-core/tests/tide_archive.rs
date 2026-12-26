#![cfg(feature = "scripting")]
use storyloom_core::{Action, Engine, Story, View};

const SOURCE: &str = concat!(
    include_str!("../../../examples/tide-archive/01-archive.loom"),
    "\n",
    include_str!("../../../examples/tide-archive/02-ledger.loom"),
    "\n",
    include_str!("../../../examples/tide-archive/03-ending.loom")
);

fn reach_decision(engine: &mut Engine) {
    for _ in 0..100 {
        match engine.view() {
            View::Dialogue { .. } => engine.apply(Action::Advance).unwrap(),
            View::Choices(_) => return,
            View::End => panic!("unexpected ending"),
        }
    }
    panic!("story did not reach the expected decision");
}

fn reach_end(engine: &mut Engine) {
    for _ in 0..100 {
        match engine.view() {
            View::Dialogue { .. } => engine.apply(Action::Advance).unwrap(),
            View::End => return,
            View::Choices(_) => panic!("unexpected choice"),
        }
    }
    panic!("story did not reach the ending");
}

#[test]
fn archive_notebook_submission_replay_and_correction() {
    let story = Story::parse(SOURCE).unwrap();
    let mut engine = Engine::new(story.clone()).unwrap();
    reach_decision(&mut engine);
    assert_eq!(engine.variable("clues"), Some("3"));
    assert!(matches!(engine.view(),View::Choices(choices) if choices.len()==4));
    let before = engine.save();
    engine.apply(Action::Choose(1)).unwrap();
    assert_ne!(engine.variable("score"), Some("3"));
    reach_decision(&mut engine);
    engine.apply(Action::Choose(1)).unwrap();
    reach_end(&mut engine);
    assert_eq!(engine.variable("complete"), Some("false"));
    let deferred = engine.save();
    let mut restored = Engine::load(story.clone(), &before).unwrap();
    restored.apply(Action::Choose(0)).unwrap();
    assert_eq!(restored.variable("score"), Some("3"));
    assert_eq!(restored.variable("complete"), Some("true"));
    reach_end(&mut restored);
    let recovered = restored.save();
    assert_ne!(recovered, deferred);
    let mut replay = Engine::load(story, &recovered).unwrap();
    assert_eq!(replay.save(), recovered);
    replay.rollback().unwrap();
    replay.apply(Action::Advance).unwrap();
    assert_eq!(replay.save(), recovered);
}
