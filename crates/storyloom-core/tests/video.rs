use storyloom_core::{Action, Engine, Story};
#[test]
fn video_is_presentation_only_and_cue_is_replayed() {
    let story=Story::parse("translate es|Tide rises.|Sube la marea.\nscene start|archive\nsay Clerk|Ready\nvideo tide|chart|Tide rises.|loop\nsay Clerk|The written record says the tide rises.\nsay Clerk|Done\nend").unwrap();
    let mut e = Engine::new(story.clone()).unwrap();
    assert!(e.video().is_none());
    assert!(e.video_wire().is_empty());
    e.apply(Action::Advance).unwrap();
    let cue = e.video().unwrap();
    assert_eq!(cue.asset, "tide");
    assert_eq!(cue.poster, "chart");
    assert!(cue.looping);
    let save = e.save();
    assert_eq!(e.video_wire(), "tide|chart|Tide rises.|loop");
    e.set_locale("es").unwrap();
    assert_eq!(e.video_wire(), "tide|chart|Sube la marea.|loop");
    assert_eq!(e.save(), save);
    e.apply(Action::Advance).unwrap();
    assert!(e.video().is_none());
    e.rollback().unwrap();
    assert_eq!(e.save(), save);
    assert_eq!(e.video_wire(), "tide|chart|Sube la marea.|loop");
    let loaded = Engine::load(story, &save).unwrap();
    assert_eq!(loaded.video_wire(), "tide|chart|Tide rises.|loop");
}
#[test]
fn invalid_media_cues_and_explicit_stop() {
    for cmd in [
        "video bad/id|chart|Caption|once",
        "video tide|../chart|Caption|once",
        "video tide|chart|Caption|maybe",
        "video tide|chart|Caption",
        "stop-video now",
    ] {
        assert!(Story::parse(&format!("scene start|room\n{cmd}\nend")).is_err());
    }
    assert!(
        Story::parse(&format!(
            "scene start|room\nvideo tide|chart|{}|once\nend",
            "x".repeat(513)
        ))
        .is_err()
    );
    let source = "scene start|room\nvideo tide|chart|Caption|once\nsay A|One\nvideo tide|chart|Caption|once\nstop-video\nsay A|Two\nend";
    let mut e = Engine::new(Story::parse(source).unwrap()).unwrap();
    assert!(!e.video().unwrap().looping);
    assert!(e.video_wire().ends_with("|once"));
    e.apply(Action::Advance).unwrap();
    assert!(e.video().is_none());
}
