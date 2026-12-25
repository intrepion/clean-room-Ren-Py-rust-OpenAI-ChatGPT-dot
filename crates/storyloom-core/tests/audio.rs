use storyloom_core::{Action, Engine, Story};

#[test]
fn persistent_music_and_one_shot_cues_follow_exact_journal() {
    let source = "scene start|room\nplay music|harbor\nplay voice|intro\nsay A|First\nplay sound|bell\nsay A|Second\nstop music\nplay voice|goodbye\nsay A|Third\nend";
    let story = Story::parse(source).unwrap();
    let mut game = Engine::new(story.clone()).unwrap();
    assert_eq!(game.audio().music.as_deref(), Some("harbor"));
    assert_eq!(game.audio().voice.as_deref(), Some("intro"));
    assert_eq!(game.audio().sound, None);
    game.apply(Action::Advance).unwrap();
    assert_eq!(game.audio().music.as_deref(), Some("harbor"));
    assert_eq!(game.audio().sound.as_deref(), Some("bell"));
    assert_eq!(game.audio().voice, None);
    let saved = game.save();
    game.apply(Action::Advance).unwrap();
    assert_eq!(game.audio().music, None);
    assert_eq!(game.audio().sound, None);
    assert_eq!(game.audio().voice.as_deref(), Some("goodbye"));
    game.rollback().unwrap();
    let restored = Engine::load(story, &saved).unwrap();
    assert_eq!(game.audio(), restored.audio());
    assert_eq!(game.save(), saved);
    game.apply(Action::Advance).unwrap();
    game.apply(Action::Advance).unwrap();
    assert_eq!(game.audio().voice, None);
}

#[test]
fn audio_validation_and_explicit_stops_are_transactional() {
    for command in [
        "play ambient|x",
        "play music|bad path",
        "play voice|",
        "play sound",
        "stop ambient",
        "stop music|x",
    ] {
        assert!(
            Story::parse(&format!("scene start|room\n{command}\nend")).is_err(),
            "{command}"
        );
    }
    let story = Story::parse("scene start|room\nplay music|a\nplay sound|b\nplay voice|c\nstop sound\nstop voice\nsay A|Before\nstop music\ngo loop\nscene loop|room\ngo loop").unwrap();
    let mut game = Engine::new(story).unwrap();
    assert_eq!(game.audio().voice, None);
    assert_eq!(game.audio().sound, None);
    assert_eq!(game.audio().music.as_deref(), Some("a"));
    let before = game.save();
    assert!(game.apply(Action::Advance).is_err());
    assert_eq!(game.save(), before);
    assert_eq!(game.audio().music.as_deref(), Some("a"));
}
