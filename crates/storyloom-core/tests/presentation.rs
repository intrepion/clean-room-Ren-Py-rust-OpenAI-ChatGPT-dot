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

#[test]
fn explicit_cut_and_stage_wire_names() {
    let e = Engine::new(
        Story::parse("scene start|room\ntransition cut\nshow mira|blink|center\nhide missing\nend")
            .unwrap(),
    )
    .unwrap();
    assert_eq!(e.transition().as_str(), "cut");
    assert_eq!(e.sprites().next().unwrap().0.as_str(), "center");
    assert_eq!(Transition::Dissolve.as_str(), "dissolve");
}

#[test]
fn history_contains_only_accepted_interactions_and_replays_exactly() {
    use storyloom_core::HistoryEntry;
    let story=Story::parse("scene start|room\nsay A|Hi\nchoice Go|there\nchoice Stay|here\nscene there|room\nsay B|Go\nend\nscene here|room\nend").unwrap();
    let mut e = Engine::new(story.clone()).unwrap();
    assert_eq!(e.history(100).count(), 0);
    assert!(e.apply(Action::Choose(1)).is_err());
    e.apply(Action::Advance).unwrap();
    e.apply(Action::Choose(0)).unwrap();
    assert_eq!(
        e.history(100).collect::<Vec<_>>(),
        vec![
            HistoryEntry::Dialogue {
                speaker: "A",
                text: "Hi"
            },
            HistoryEntry::Choice { text: "Go" }
        ]
    );
    assert_eq!(
        e.history(1).collect::<Vec<_>>(),
        vec![HistoryEntry::Choice { text: "Go" }]
    );
    let restored = Engine::load(story, &e.save()).unwrap();
    assert_eq!(
        restored.history(100).collect::<Vec<_>>(),
        e.history(100).collect::<Vec<_>>()
    );
    e.rollback().unwrap();
    assert_eq!(
        e.history(100).collect::<Vec<_>>(),
        vec![HistoryEntry::Dialogue {
            speaker: "A",
            text: "Hi"
        }]
    );
}

#[test]
fn transforms_and_timed_transitions_follow_replay() {
    let source = "scene start|room\nshow mira|neutral|left\ntransform mira|10|-15|125|75\ntransition slide|600\nsay A|First\ntransform mira|-5|0|50|100\ntransition fade|100\nsay A|Second\nshow mira|smile|right\nsay A|Third\nend";
    let story = Story::parse(source).unwrap();
    let mut e = Engine::new(story.clone()).unwrap();
    let first = e.sprites().next().unwrap().1.transform;
    assert_eq!(
        (first.x, first.y, first.scale, first.opacity),
        (10, -15, 125, 75)
    );
    assert_eq!(e.transition(), Transition::Slide);
    assert_eq!(e.transition_duration_ms(), 600);
    e.apply(Action::Advance).unwrap();
    assert_eq!(e.transition_duration_ms(), 100);
    let token = e.save();
    let restored = Engine::load(story, &token).unwrap();
    assert_eq!(
        restored.sprites().next().unwrap().1.transform,
        e.sprites().next().unwrap().1.transform
    );
    e.apply(Action::Advance).unwrap();
    assert_eq!(e.sprites().next().unwrap().1.transform, Default::default());
    assert_eq!(e.transition_duration_ms(), 0);
    e.rollback().unwrap();
    assert_eq!(e.save(), token);
}

#[test]
fn transform_validation_rejects_out_of_range_or_hidden() {
    for command in [
        "transform bad name|0|0|100|100",
        "transform mira|oops|0|100|100",
        "transform mira|101|0|100|100",
        "transform mira|0|-101|100|100",
        "transform mira|0|0|24|100",
        "transform mira|0|0|100|101",
        "transition slide|oops",
        "transition slide|2001",
    ] {
        assert!(
            Story::parse(&format!("scene start|room\n{command}\nend")).is_err(),
            "{command}"
        );
    }
    let mut e = Engine::new(
        Story::parse("scene start|room\nsay A|Before\ntransform mira|0|0|100|100\nend").unwrap(),
    )
    .unwrap();
    let saved = e.save();
    assert!(e.apply(Action::Advance).is_err());
    assert_eq!(e.save(), saved);
}
