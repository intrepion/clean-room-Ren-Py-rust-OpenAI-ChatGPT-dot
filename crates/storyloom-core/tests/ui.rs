use storyloom_core::{Action, Engine, Story, Theme};

#[test]
fn authored_theme_screen_and_rollback() {
    let story = Story::parse("scene start|room\ntheme midnight\nscreen Main menu|Choose a route.\nchoice Play|play\nchoice Credits|credits\nscene play|room\ntheme rose\nsay Mira|Welcome.\nend\nscene credits|room\nsay Author|Original story.\ngo start").unwrap();
    let mut engine = Engine::new(story.clone()).unwrap();
    assert_eq!(engine.theme(), Theme::Midnight);
    assert_eq!(engine.screen(), Some(("Main menu", "Choose a route.")));
    engine.apply(Action::Choose(0)).unwrap();
    assert_eq!(engine.theme(), Theme::Rose);
    assert_eq!(engine.screen(), None);
    let restored = Engine::load(story, &engine.save()).unwrap();
    assert_eq!(restored.theme(), Theme::Rose);
    engine.rollback().unwrap();
    assert_eq!(engine.theme(), Theme::Midnight);
    assert_eq!(engine.screen(), Some(("Main menu", "Choose a route.")));
}

#[test]
fn ui_commands_validate_and_default_to_classic() {
    for command in [
        "theme invalid",
        "screen Missing prompt",
        "screen |Prompt",
        "screen Title|Prompt|Extra",
    ] {
        assert!(Story::parse(&format!("scene start|room\n{command}\nend")).is_err());
    }
    assert!(
        Story::parse(&format!(
            "scene start|room\nscreen {}|Prompt\nend",
            "a".repeat(81)
        ))
        .is_err()
    );
    assert!(
        Story::parse(&format!(
            "scene start|room\nscreen Title|{}\nend",
            "a".repeat(321)
        ))
        .is_err()
    );
    let engine = Engine::new(Story::parse("scene start|room\nend").unwrap()).unwrap();
    assert_eq!(engine.theme(), Theme::Classic);
    assert_eq!(engine.theme().as_str(), "classic");
    assert_eq!(Theme::Midnight.as_str(), "midnight");
    assert_eq!(Theme::Rose.as_str(), "rose");
    assert!(Story::parse("scene start|room\ntheme classic\nend").is_ok());
}

#[test]
fn panel_placement_replays_and_invalid_placement_is_rejected() {
    use storyloom_core::PanelPlacement;
    let source = "scene start|room\npanel top\nsay A|Top.\npanel bottom\nsay A|Bottom.\nend";
    let mut e = Engine::new(Story::parse(source).unwrap()).unwrap();
    assert_eq!(e.panel(), PanelPlacement::Top);
    assert_eq!(e.panel().as_str(), "top");
    e.apply(Action::Advance).unwrap();
    assert_eq!(e.panel(), PanelPlacement::Bottom);
    assert_eq!(e.panel().as_str(), "bottom");
    e.rollback().unwrap();
    assert_eq!(e.panel(), PanelPlacement::Top);
    assert!(Story::parse("scene start|room\npanel middle\nend").is_err());
    assert_eq!(
        Engine::new(Story::parse("scene start|room\nend").unwrap())
            .unwrap()
            .panel(),
        PanelPlacement::Bottom
    );
}
