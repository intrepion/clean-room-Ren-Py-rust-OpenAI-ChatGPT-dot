use storyloom_core::{Action, Engine, MAX_ACTIONS, MAX_SOURCE, Story, View};

const SAMPLE: &str = "scene start|harbor\nsay Ada|Hello.\nchoice Stay|stay\nchoice Leave|leave\nscene stay|harbor\nset visited|yes\nsay Ada|Welcome home.\nend\nscene leave|hill\nsay Ada|Goodbye.\nend\n";

#[test]
fn dialogue_choices_save_restore_and_rollback() {
    let story = Story::parse(SAMPLE).unwrap();
    let mut game = Engine::new(story.clone()).unwrap();
    assert_eq!(
        game.view(),
        View::Dialogue {
            speaker: "Ada",
            text: "Hello."
        }
    );
    game.apply(Action::Advance).unwrap();
    assert!(matches!(game.view(), View::Choices(_)));
    let before = game.save();
    assert!(game.apply(Action::Choose(2)).is_err());
    assert_eq!(game.save(), before);
    game.apply(Action::Choose(0)).unwrap();
    assert_eq!(game.variable("visited"), Some("yes"));
    let after = game.save();
    let mut loaded = Engine::load(story.clone(), &after).unwrap();
    assert_eq!(loaded.view(), game.view());
    assert_eq!(loaded.save(), after);
    loaded.rollback().unwrap();
    assert_eq!(loaded.save(), before);
    assert_eq!(loaded.variable("visited"), None);
    loaded.apply(Action::Choose(1)).unwrap();
    assert_eq!(loaded.background(), "hill");
    loaded.apply(Action::Advance).unwrap();
    assert_eq!(loaded.view(), View::End);
    assert!(loaded.apply(Action::Advance).is_err());
    assert!(Engine::load(story, "bad").is_err());
}

#[test]
fn condition_and_validation() {
    let source = "scene start|room\nset arrived|yes\nwhen arrived|yes|correct\ngo wrong\nscene correct|room\nsay Narrator|Correct.\nend\nscene wrong|room\nend\n";
    let game = Engine::new(Story::parse(source).unwrap()).unwrap();
    assert_eq!(
        game.view(),
        View::Dialogue {
            speaker: "Narrator",
            text: "Correct."
        }
    );
    let false_condition = source.replace("set arrived|yes", "set arrived|no");
    assert_eq!(
        Engine::new(Story::parse(&false_condition).unwrap())
            .unwrap()
            .view(),
        View::End
    );
    for invalid in [
        "",
        "say A|B",
        "scene x|bg\nend",
        "scene start|bg\ngo missing",
        "scene start|bg\nsay A|B",
        "scene start|bg\nend\nscene start|bg\nend",
        "scene start|bg\nchoice A|start\nend",
        "scene start|bg\nunknown",
        "scene start|bg\nsay |B\nend",
    ] {
        assert!(Story::parse(invalid).is_err(), "accepted {invalid}");
    }
    let cycle = Story::parse("scene start|bg\ngo start").unwrap();
    assert!(Engine::new(cycle).is_err());
}

#[test]
fn deterministic_replay_across_both_routes() {
    let story = Story::parse(SAMPLE).unwrap();
    for i in 0..2 {
        let mut a = Engine::new(story.clone()).unwrap();
        let mut b = Engine::new(story.clone()).unwrap();
        for action in [Action::Advance, Action::Choose(i), Action::Advance] {
            a.apply(action).unwrap();
            b.apply(action).unwrap();
            assert_eq!(a.save(), b.save());
            assert_eq!(
                Engine::load(story.clone(), &a.save()).unwrap().view(),
                a.view()
            );
        }
    }
    let a = Engine::new(story.clone()).unwrap();
    let other = Story::parse(&SAMPLE.replace("Hello.", "Different.")).unwrap();
    assert!(Engine::load(other, &a.save()).is_err());
    assert!(a.save().ends_with(':'));
}

#[test]
fn rejected_actions_and_cycles_leave_original_state() {
    let s = "scene start|room\nsay A|B\ngo loop\nscene loop|room\ngo loop";
    let mut game = Engine::new(Story::parse(s).unwrap()).unwrap();
    let before = game.save();
    assert!(game.rollback().is_err());
    assert!(game.apply(Action::Choose(0)).is_err());
    assert!(game.apply(Action::Advance).is_err());
    assert_eq!(game.save(), before);
    assert_eq!(
        game.view(),
        View::Dialogue {
            speaker: "A",
            text: "B"
        }
    );
}

#[test]
fn limits_and_bad_save_bytes() {
    assert!(Story::parse(&"x".repeat(MAX_SOURCE + 1)).is_err());
    let mut many = "scene start|room\n".to_string();
    for _ in 0..17 {
        many.push_str("choice A|start\n");
    }
    assert!(Story::parse(&many).is_err());
    let story = Story::parse("scene start|room\nsay A|B\ngo start").unwrap();
    let mut game = Engine::new(story.clone()).unwrap();
    let save = game.save();
    for suffix in ["P", "z", "é"] {
        assert!(Engine::load(story.clone(), &(save.clone() + suffix)).is_err());
    }
    assert!(
        Engine::load(
            story.clone(),
            &(save + "a".repeat(MAX_ACTIONS + 1).as_str())
        )
        .is_err()
    );
    for _ in 0..MAX_ACTIONS {
        game.apply(Action::Advance).unwrap();
    }
    assert!(game.apply(Action::Advance).is_err());
    game.rollback().unwrap();
    assert!(game.apply(Action::Advance).is_ok());
}
#[test]
fn malformed_syntax_has_line_diagnostics() {
    for s in [
        "scene start|room\nset bad key|a\nend",
        "scene start|room\nwhen bad key|a|start\nend",
        "scene start|room\ngo nowhere",
        "scene start|room\nchoice X|nowhere",
        "scene start|room\nwhen a|b|nowhere\nend",
        "scene start|room\nend\nchoice Go|start",
        "scene start|room\nend extra",
        "scene start|room\nsay A|B|C\nend",
    ] {
        assert!(Story::parse(s).is_err(), "{s}");
    }
    let s = "# comment\n\nscene start|room\n say A|B\nend";
    assert!(Story::parse(s).is_ok());
    assert!(
        Story::parse("scene start|room\ninvalid")
            .unwrap_err()
            .to_string()
            .contains("line 2")
    );
}
#[test]
fn identifiers_and_references() {
    for invalid in [
        "scene bad.id|room\nend",
        "scene start|bad room\nend",
        "scene start|room\ngo bad target",
        "scene start|room\ngo",
        "scene start|room\nset |y\nend",
        "scene start|room\nset x|\nend",
    ] {
        assert!(Story::parse(invalid).is_err());
    }
    assert!(Story::parse(&format!("scene start|{}\nend", "a".repeat(65))).is_err());
    let s = "scene start|sea_1\ngo a-b\nscene a-b|sea_2\nend";
    assert_eq!(
        Engine::new(Story::parse(s).unwrap()).unwrap().background(),
        "sea_2"
    );
}
#[test]
fn story_metadata_and_current_variables_are_deterministic() {
    let story = Story::parse(SAMPLE).unwrap();
    assert_eq!(story.speakers(), vec!["Ada"]);
    assert_eq!(story.backgrounds(), vec!["harbor", "hill"]);
    let mut game = Engine::new(story).unwrap();
    assert_eq!(game.variables().collect::<Vec<_>>(), vec![]);
    game.apply(Action::Advance).unwrap();
    game.apply(Action::Choose(0)).unwrap();
    assert_eq!(
        game.variables().collect::<Vec<_>>(),
        vec![("visited", "yes")]
    );
    game.rollback().unwrap();
    assert_eq!(game.variables().collect::<Vec<_>>(), vec![]);
}

#[test]
fn replay_save_property_across_generated_action_sequences() {
    let story = Story::parse(SAMPLE).unwrap();
    let mut seed = 0x91ac_u64;
    for _ in 0..256 {
        let mut a = Engine::new(story.clone()).unwrap();
        for _ in 0..24 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let before = a.save();
            let result = match (seed >> 32) % 4 {
                0 => a.apply(Action::Advance),
                1 => a.apply(Action::Choose(0)),
                2 => a.apply(Action::Choose(1)),
                _ => a.rollback(),
            };
            if result.is_err() {
                assert_eq!(a.save(), before);
            }
            let restored = Engine::load(story.clone(), &a.save()).unwrap();
            assert_eq!(restored.view(), a.view());
            assert_eq!(restored.background(), a.background());
            assert_eq!(
                restored.variables().collect::<Vec<_>>(),
                a.variables().collect::<Vec<_>>()
            );
            assert_eq!(restored.save(), a.save());
        }
    }
}

#[test]
fn longer_story_and_journal_roundtrip() {
    let mut source = String::from("scene start|room\n");
    for i in 0..4000 {
        source.push_str(&format!(
            "say A|Line {i:04} - a longer chapter with room for branching prose.\n"
        ));
    }
    source.push_str("end\n");
    assert!(source.len() > 128 * 1024);
    let story = Story::parse(&source).unwrap();
    let mut game = Engine::new(story.clone()).unwrap();
    for _ in 0..3500 {
        game.apply(Action::Advance).unwrap();
    }
    let saved = game.save();
    let mut restored = Engine::load(story, &saved).unwrap();
    assert_eq!(restored.view(), game.view());
    assert_eq!(restored.save(), saved);
    restored.rollback().unwrap();
    restored.apply(Action::Advance).unwrap();
    assert_eq!(restored.save(), saved);
}
