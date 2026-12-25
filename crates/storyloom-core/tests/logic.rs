use storyloom_core::{Action, Engine, Story, View};

fn new(source: &str) -> Engine {
    Engine::new(Story::parse(source).unwrap()).unwrap()
}

#[test]
fn inventory_arithmetic_and_numeric_branches_restore_exactly() {
    let source = "scene start|room\nset coins|4\nset keys|0\nsay A|Shop\nchoice Buy|buy\nchoice Leave|exit\nscene buy|room\nadd coins|-3\nadd keys|1\nwhen-num coins|ge|1|exit\nend\nscene exit|room\nsay A|Done\nend";
    let story = Story::parse(source).unwrap();
    let mut e = Engine::new(story.clone()).unwrap();
    e.apply(Action::Advance).unwrap();
    let before = e.save();
    e.apply(Action::Choose(0)).unwrap();
    assert_eq!(e.variable("coins"), Some("1"));
    assert_eq!(e.variable("keys"), Some("1"));
    assert_eq!(
        e.view(),
        View::Dialogue {
            speaker: "A",
            text: "Done"
        }
    );
    let saved = e.save();
    let mut restored = Engine::load(story, &saved).unwrap();
    assert_eq!(
        restored.variables().collect::<Vec<_>>(),
        e.variables().collect::<Vec<_>>()
    );
    restored.rollback().unwrap();
    assert_eq!(restored.save(), before);
    assert_eq!(restored.variable("coins"), Some("4"));
    assert_eq!(restored.variable("keys"), Some("0"));
    restored.apply(Action::Choose(1)).unwrap();
    assert_eq!(restored.variable("coins"), Some("4"));
}

#[test]
fn all_numeric_comparisons_and_false_fallthrough() {
    for (op, yes, no) in [
        ("eq", 3, 4),
        ("ne", 4, 3),
        ("lt", 4, 3),
        ("le", 3, 2),
        ("gt", 2, 3),
        ("ge", 3, 4),
    ] {
        for (rhs, wanted) in [(yes, "Correct"), (no, "Wrong")] {
            let source = format!(
                "scene start|room\nset value|3\nwhen-num value|{op}|{rhs}|yes\ngo no\nscene yes|room\nsay A|Correct\nend\nscene no|room\nsay A|Wrong\nend"
            );
            assert_eq!(
                new(&source).view(),
                View::Dialogue {
                    speaker: "A",
                    text: wanted
                }
            );
        }
    }
}

#[test]
fn numeric_invalid_and_overflow_are_transactional() {
    for command in [
        "add bad key|1",
        "add val|oops",
        "when-num bad key|eq|1|start",
        "when-num val|other|1|start",
        "when-num val|eq|oops|start",
        "when-num val|eq|1|missing",
        "roll bad key|6",
        "roll val|oops",
        "roll val|1",
        "roll val|1000001",
    ] {
        assert!(
            Story::parse(&format!("scene start|room\n{command}\nend")).is_err(),
            "{command}"
        );
    }
    for prefix in [
        "",
        "set val|not-a-number\n",
        "set val|9223372036854775807\n",
    ] {
        let source = format!("scene start|room\n{prefix}say A|Before\nadd val|1\nend");
        let mut e = new(&source);
        let before = e.save();
        assert!(e.apply(Action::Advance).is_err());
        assert_eq!(e.save(), before);
        assert_eq!(
            e.view(),
            View::Dialogue {
                speaker: "A",
                text: "Before"
            }
        );
    }
    for prefix in ["", "set val|hello\n"] {
        let mut e = new(&format!(
            "scene start|room\n{prefix}say A|Before\nwhen-num val|eq|0|start\nend"
        ));
        let before = e.save();
        assert!(e.apply(Action::Advance).is_err());
        assert_eq!(e.save(), before);
    }
}

#[test]
fn deterministic_chance_minigame_replays_and_rolls_back() {
    let source = "scene start|room\nsay A|Ready\nroll die|6\nsay A|First\nroll die|1000000\nsay A|Second\nend";
    let story = Story::parse(source).unwrap();
    let mut e = Engine::new(story.clone()).unwrap();
    e.apply(Action::Advance).unwrap();
    let first = e.variable("die").unwrap().parse::<u32>().unwrap();
    assert!((1..=6).contains(&first));
    e.apply(Action::Advance).unwrap();
    let second = e.variable("die").unwrap().parse::<u32>().unwrap();
    assert!((1..=1000000).contains(&second));
    let save = e.save();
    let mut loaded = Engine::load(story, &save).unwrap();
    assert_eq!(loaded.variable("die"), e.variable("die"));
    loaded.rollback().unwrap();
    assert_eq!(loaded.variable("die"), Some(first.to_string().as_str()));
    loaded.apply(Action::Advance).unwrap();
    assert_eq!(loaded.variable("die"), Some(second.to_string().as_str()));
    assert_eq!(loaded.save(), save);
}
