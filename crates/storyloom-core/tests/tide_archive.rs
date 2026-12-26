#![cfg(feature = "scripting")]
use storyloom_core::{Action, Engine, Story, View};

const SOURCE: &str = concat!(
    include_str!("../../../examples/tide-archive/01-archive.loom"),
    "\n",
    include_str!("../../../examples/tide-archive/02-ledger.loom"),
    "\n",
    include_str!("../../../examples/tide-archive/03-ending.loom"),
    "\n",
    include_str!("../../../examples/tide-archive/04-es-MX.loom")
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
    assert!(matches!(engine.view(),View::Choices(choices) if choices.len()==2));
    engine.apply(Action::Choose(0)).unwrap(); // sleeve
    reach_decision(&mut engine);
    assert!(matches!(engine.view(),View::Choices(choices) if choices.len()==2));
    let condition = engine.variable("condition").unwrap().to_owned();
    assert!(["1", "2"].contains(&condition.as_str()));
    let inventory_save = engine.save();
    engine.apply(Action::Choose(0)).unwrap(); // protect strip
    assert_eq!(engine.variable("sleeves"), Some("0"));
    assert_eq!(engine.variable("protected"), Some("1"));
    let mut repeat = Engine::load(story.clone(), &inventory_save).unwrap();
    repeat.apply(Action::Choose(0)).unwrap();
    assert_eq!(repeat.save(), engine.save());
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

#[test]
fn spare_seal_and_locale_are_real_story_choices() {
    let story = Story::parse(SOURCE).unwrap();
    let mut engine = Engine::new(story.clone()).unwrap();
    let initial = engine.save();
    assert!(engine.locales().contains(&"es-MX"));
    engine.set_locale("es-MX").unwrap();
    assert!(
        matches!(engine.view(), View::Dialogue{speaker, text, ..} if speaker == "Narradora" && text.starts_with("Al final"))
    );
    assert_eq!(engine.save(), initial);
    engine.set_locale("default").unwrap();
    assert!(
        matches!(engine.view(), View::Dialogue { speaker, text, .. } if speaker == "Narrator" && text.starts_with("At the end of the breakwater"))
    );
    reach_decision(&mut engine);
    engine.apply(Action::Choose(1)).unwrap();
    assert_eq!(engine.variable("seals"), Some("1"));
    reach_decision(&mut engine);
    assert_eq!(engine.variable("clues"), Some("3"));
    engine.apply(Action::Choose(0)).unwrap();
    reach_decision(&mut engine);
    engine.apply(Action::Choose(0)).unwrap();
    assert_eq!(engine.variable("seals"), Some("0"));
    assert_eq!(engine.variable("duplicate"), Some("1"));
    reach_end(&mut engine);
    assert_eq!(engine.variable("complete"), Some("true"));
}

#[test]
fn every_tide_dialogue_line_has_a_current_spanish_translation() {
    let engine = Engine::new(Story::parse(SOURCE).unwrap()).unwrap();
    // Check source rather than only the most common path: both chance outcomes,
    // inventory decisions, and the deferred ending must be localized too.
    let mut count = 0;
    for line in SOURCE.lines().filter_map(|line| line.strip_prefix("say ")) {
        let (_, text) = line.split_once('|').unwrap();
        let spanish = engine.translate("es-MX", text);
        assert!(
            text == "Fold." || spanish != text,
            "missing translation for {text}"
        );
        assert!(!spanish.trim().is_empty());
        count += 1;
    }
    assert!(count >= 80);
}
