use storyloom_core::{Action, Engine, Story};
#[test]
fn authored_typography_is_bounded_and_replays() {
    let source = "scene start|room\nsay A|Default\ntypography serif|center|120\nsay A|Centered\ntypography mono|end|80\nsay A|Record\ntypography sans|auto|100\nsay A|Plain\ntypography classic|auto|100\nend";
    let story = Story::parse(source).unwrap();
    let mut engine = Engine::new(story.clone()).unwrap();
    assert_eq!(engine.typography_wire(), "classic|auto|100");
    for expected in [
        "serif|center|120",
        "mono|end|80",
        "sans|auto|100",
        "classic|auto|100",
    ] {
        engine.apply(Action::Advance).unwrap();
        assert_eq!(engine.typography_wire(), expected);
        let restored = Engine::load(story.clone(), &engine.save()).unwrap();
        assert_eq!(restored.typography(), engine.typography());
    }
    engine.rollback().unwrap();
    assert_eq!(engine.typography_wire(), "sans|auto|100");
    for bad in [
        "bad|auto|100",
        "sans|bad|100",
        "sans|auto|abc",
        "sans|auto|79",
        "sans|auto|121",
        "sans|auto",
    ] {
        assert!(Story::parse(&format!("scene start|room\ntypography {bad}\nend")).is_err());
    }
}
