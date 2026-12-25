use storyloom_core::{Action, Engine, Slot, Story, Transition};

const SCRIPT: &str = "scene start|harbor\nshow mira|thoughtful|left\ntransition fade\nsay Mira|Hello.\nshow mira|smile|right\nsay Mira|Over here.\nshow rowan|neutral|right\nsay Rowan|My turn.\nhide rowan\ntransition dissolve\ngo tower\nscene tower|tower\nsay Narrator|Gone.\nend";

#[test]
fn sprite_layers_transition_and_exact_replay() {
    let story = Story::parse(SCRIPT).unwrap();
    let mut engine = Engine::new(story.clone()).unwrap();
    let (slot, sprite) = engine.sprites().next().unwrap();
    assert_eq!(slot, Slot::Left);
    assert_eq!(sprite.character, "mira");
    assert_eq!(sprite.pose, "thoughtful");
    assert_eq!(engine.transition(), Transition::Fade);
    engine.apply(Action::Advance).unwrap();
    let (slot, sprite) = engine.sprites().next().unwrap();
    assert_eq!(slot, Slot::Right);
    assert_eq!(sprite.pose, "smile");
    assert_eq!(engine.sprites().count(), 1);
    assert_eq!(engine.transition(), Transition::Cut);
    engine.apply(Action::Advance).unwrap();
    assert_eq!(engine.sprites().next().unwrap().1.character, "rowan");
    let saved = engine.save();
    let restored = Engine::load(story, &saved).unwrap();
    assert_eq!(
        restored.sprites().collect::<Vec<_>>(),
        engine.sprites().collect::<Vec<_>>()
    );
    engine.apply(Action::Advance).unwrap();
    assert_eq!(engine.background(), "tower");
    assert_eq!(engine.sprites().count(), 0);
    assert_eq!(engine.transition(), Transition::Dissolve);
    engine.rollback().unwrap();
    assert_eq!(engine.sprites().next().unwrap().1.character, "rowan");
    assert_eq!(engine.transition(), Transition::Cut);
}

#[test]
fn scene_background_change_clears_layers_and_same_background_preserves() {
    let source = "scene start|harbor\nshow mira|neutral|center\ngo another\nscene another|harbor\nsay Mira|Still here.\ngo tower\nscene tower|tower\nsay Narrator|New scene.\nend";
    let mut e = Engine::new(Story::parse(source).unwrap()).unwrap();
    assert_eq!(e.sprites().next().unwrap().0, Slot::Center);
    e.apply(Action::Advance).unwrap();
    assert_eq!(e.sprites().count(), 0);
}

#[test]
fn malformed_presentation_commands_rejected() {
    for command in [
        "show mira|neutral|up",
        "show bad name|neutral|left",
        "show mira|bad pose|left",
        "show mira|left",
        "hide bad name",
        "hide",
        "transition spin",
        "transition",
    ] {
        assert!(
            Story::parse(&format!("scene start|bg\n{command}\nend")).is_err(),
            "{command}"
        );
    }
}
