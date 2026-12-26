use storyloom_core::{Action, Engine, Story};
const SOURCE: &str = r#"rig paper|2|2
rig-layer paper|body|familiar|body|-150|150|300|600
rig-layer paper|face|familiar|face|-90|200|180|200
rig-clip paper|greet|1000|2|linear
rig-key paper|greet|body|0|4|0|0
rig-key paper|greet|body|500|4|100|-40
rig-key paper|greet|body|1000|4|0|0
rig-opacity paper|greet|face|0|1000
rig-opacity paper|greet|face|500|0
rig-opacity paper|greet|face|1000|1000
scene start|archive
say Clerk|Ready.
rig-show paper|center
rig-play paper|greet
say Clerk|Greetings.
say Clerk|Done.
rig-hide paper
end"#;
#[test]
fn layered_mesh_samples_integer_keys_and_finite_cycles() {
    let mut e = Engine::new(Story::parse(SOURCE).unwrap()).unwrap();
    assert!(e.rig_frame(None).is_empty());
    e.apply(Action::Advance).unwrap();
    assert_eq!(e.rig_duration_ms(), 2000);
    let first = e.rig_frame(Some(0));
    assert_eq!(first.len(), 2);
    assert_eq!(first[0].points[4], [500, 450]);
    let mid = e.rig_frame(Some(250));
    assert_eq!(mid[0].points[4], [550, 430]);
    assert_eq!(mid[1].opacity, 500);
    assert_eq!(e.rig_frame(Some(1250)), mid);
    assert_eq!(e.rig_frame(Some(2000)), e.rig_frame(None));
    let saved = e.save();
    assert!(e.rig_wire(Some(250)).contains("familiar|body"));
    e.apply(Action::Advance).unwrap();
    assert_eq!(e.rig_duration_ms(), 0);
    assert_eq!(e.rig_frame(Some(250)), e.rig_frame(None));
    e.rollback().unwrap();
    assert_eq!(e.save(), saved);
    assert_eq!(e.rig_frame(Some(250)), mid);
    let loaded = Engine::load(Story::parse(SOURCE).unwrap(), &saved).unwrap();
    assert_eq!(loaded.rig_frame(Some(250)), mid);
    e.apply(Action::Advance).unwrap();
    e.apply(Action::Advance).unwrap();
    assert!(e.rig_frame(None).is_empty());
}
#[test]
fn deformation_validation_and_visibility() {
    for def in [
        "rig r|0|2",
        "rig r|2|2\nrig r|2|2",
        "rig-layer missing|body|a|b|0|0|300|500",
        "rig r|2|2\nrig-layer r|body|a|b|0|0|0|500",
        "rig r|2|2\nrig-clip r|clip|0|1|linear",
        "rig r|2|2\nrig-clip r|clip|1000|1|bogus",
        "rig r|2|2\nrig-layer r|body|a|b|0|0|300|500\nrig-clip r|clip|1000|1|linear\nrig-key r|clip|body|500|99|0|0",
        "rig r|2|2\nrig-layer r|body|a|b|0|0|300|500\nrig-clip r|clip|1000|1|linear\nrig-key r|clip|body|1001|0|0|0",
        "rig r|2|2\nrig-layer r|body|a|b|0|0|300|500\nrig-clip r|clip|1000|1|linear\nrig-key r|clip|body|0|0|500|0",
    ] {
        assert!(
            Story::parse(&format!("{def}\nscene start|room\nend")).is_err(),
            "{def}"
        );
    }
    assert!(
        Story::parse("scene start|room\nrig-show unknown|left\nend")
            .and_then(Engine::new)
            .is_err()
    );
    assert!(Story::parse("rig r|1|1\nrig-layer r|body|a|b|0|0|100|200\nrig-clip r|clip|100|1|smooth\nscene start|room\nrig-play r|clip\nend").and_then(Engine::new).is_err());
}

#[test]
fn smooth_easing_holds_last_key_and_background_clears_rig() {
    let source = "rig r|1|1\nrig-layer r|a|paper|body|-100|100|200|400\nrig-clip r|wave|1000|1|smooth\nrig-key r|wave|a|400|0|100|0\nscene start|room\nrig-show r|left\nrig-play r|wave\nsay A|One\nrig-show r|right\nsay A|Two\ngo next\nscene next|other\nend";
    let mut e = Engine::new(Story::parse(source).unwrap()).unwrap();
    assert_eq!(e.rig_frame(Some(100))[0].points[0], [135, 100]); // smoothstep 0.25 ≈ 0.156
    assert_eq!(e.rig_frame(Some(900))[0].points[0], [220, 100]);
    e.apply(Action::Advance).unwrap();
    assert_eq!(e.rig_frame(None)[0].points[0], [680, 100]);
    assert_eq!(e.rig_duration_ms(), 0);
    e.apply(Action::Advance).unwrap();
    assert!(e.rig_frame(None).is_empty());
}
#[test]
fn rig_limits_and_invalid_references_are_rejected() {
    let base = "rig r|2|2\nrig-layer r|body|a|b|0|0|300|500\nrig-clip r|clip|1000|1|linear\n";
    for invalid in [
        "rig bad/id|1|1",
        "rig r|a|2",
        "rig r|2|foo",
        "rig r",
        "rig-layer r|body|a|b|0|0|300|500",
        "rig-layer r|other|a|b|0|900|300|500",
        "rig-layer r|bad/id|a|b|0|0|300|500",
        "rig-layer r|other|a|b|0|0|300|",
        "rig-clip r|clip|1000|1|linear",
        "rig-clip r|other|1000|5|linear",
        "rig-clip missing|other|1000|1|linear",
        "rig-key r|clip|missing|10|0|1|1",
        "rig-key r|missing|body|10|0|1|1",
        "rig-key missing|clip|body|10|0|1|1",
        "rig-key r|clip|body|0|0|0|0\nrig-key r|clip|body|0|0|1|1",
        "rig-key r|clip|body|10|0|0|251",
        "rig-opacity r|clip|body|100|1001",
        "rig-opacity r|clip|missing|100|100",
        "rig-opacity r|missing|body|100|100",
        "rig-opacity missing|clip|body|100|100",
        "rig-opacity r|clip|body|100|100\nrig-opacity r|clip|body|100|200",
    ] {
        let text = format!("{base}{invalid}\nscene start|room\nend");
        assert!(Story::parse(&text).is_err(), "{invalid}");
    }
    for cmd in [
        "rig-show r|bogus",
        "rig-play r|missing",
        "rig-hide missing",
        "rig-play missing|clip",
    ] {
        assert!(Story::parse(&format!("{base}scene start|room\n{cmd}\nend")).is_err());
    }
    assert!(Story::parse("rig r|1|1\nscene start|room\nrig-show r|center\nend").is_err());
    let rigs = (0..17)
        .map(|i| format!("rig r{i}|1|1\n"))
        .collect::<String>();
    assert!(Story::parse(&format!("{rigs}scene start|room\nend")).is_err());
    let layers = (0..8)
        .map(|i| format!("rig-layer r|l{i}|a|b|0|0|100|100\n"))
        .collect::<String>();
    assert!(Story::parse(&format!("{base}{layers}scene start|room\nend")).is_err());
    let clips = (0..16)
        .map(|i| format!("rig-clip r|c{i}|1|1|linear\n"))
        .collect::<String>();
    assert!(Story::parse(&format!("{base}{clips}scene start|room\nend")).is_err());
    let keys = (0..513)
        .map(|i| format!("rig-key r|clip|body|{i}|0|0|0\n"))
        .collect::<String>();
    assert!(Story::parse(&format!("{base}{keys}scene start|room\nend")).is_err());
}
