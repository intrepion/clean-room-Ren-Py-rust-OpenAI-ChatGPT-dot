use storyloom_core::{Action, DialogueMode, Engine, HistoryEntry, Story, UiKind, View};

fn engine(src: &str) -> Engine {
    Engine::new(Story::parse(src).unwrap()).unwrap()
}
fn reject(src: &str, message: &str) {
    let err = Story::parse(src).and_then(Engine::new).unwrap_err();
    assert!(err.to_string().contains(message), "{err}");
}

#[test]
fn character_format_call_return_and_novel_page_replay() {
    let source = "character mae|Mae\nscene start|room\nset day|1\ndialogue-mode novel\nspeak mae|Welcome.\ncall visit\nsay-format Mae|Day ${day}.\npage-break\nsay Rich|A new page.\ndialogue-mode bubble\nsay Mae|Here.\ndialogue-mode standard\nsay Mae|Done.\nend\nscene visit|garden\nadd day|1\nsay-format Mae|Day ${day}: ${day}\ncall greeting\nreturn\nscene greeting|room\nsay-rich Mae|Hello [em]friend[/em] and [strong]guest[/strong].\nreturn";
    let story = Story::parse(source).unwrap();
    assert!(story.authoring_wire().contains("E\tstart\tvisit\tcall\t"));
    assert!(story.speakers().contains(&"Mae"));
    let mut e = Engine::new(story.clone()).unwrap();
    assert_eq!(e.dialogue_mode(), DialogueMode::Novel);
    assert!(e.novel_page().next().is_none());
    assert_eq!(
        e.view(),
        View::Dialogue {
            speaker: "Mae",
            text: "Welcome."
        }
    );
    e.apply(Action::Advance).unwrap();
    assert_eq!(e.background(), "garden");
    assert_eq!(
        e.view(),
        View::Dialogue {
            speaker: "Mae",
            text: "Day 2: 2"
        }
    );
    assert_eq!(
        e.novel_page().collect::<Vec<_>>(),
        vec![("Mae", "Welcome.")]
    );
    e.apply(Action::Advance).unwrap();
    assert_eq!(
        e.text_effects()
            .iter()
            .map(|s| (s.start, s.end, s.style))
            .collect::<Vec<_>>(),
        vec![(6, 12, "em"), (17, 22, "strong")]
    );
    assert!(e.dialogue_wire().contains("6,12,em;17,22,strong"));
    let save = e.save();
    assert_eq!(
        Engine::load(story.clone(), &save).unwrap().dialogue_wire(),
        e.dialogue_wire()
    );
    e.apply(Action::Advance).unwrap();
    assert_eq!(
        e.view(),
        View::Dialogue {
            speaker: "Mae",
            text: "Day 2."
        }
    );
    assert_eq!(e.background(), "room");
    assert_eq!(
        e.history(3).nth(1),
        Some(HistoryEntry::Dialogue {
            speaker: "Mae",
            text: "Day 2: 2"
        })
    );
    e.rollback().unwrap();
    assert_eq!(e.save(), save);
    e.apply(Action::Advance).unwrap();
    e.apply(Action::Advance).unwrap();
    assert_eq!(e.novel_page().count(), 0);
    e.apply(Action::Advance).unwrap();
    assert_eq!(e.dialogue_mode(), DialogueMode::Bubble);
    assert!(e.dialogue_wire().starts_with("bubble\n"));
    e.apply(Action::Advance).unwrap();
    assert_eq!(e.dialogue_mode(), DialogueMode::Standard);
    assert!(e.dialogue_wire().starts_with("standard\n"));
}

#[test]
fn novel_pages_are_bounded_and_translations_do_not_misapply_spans() {
    let mut e = engine(
        "translate es|Hello friend|Hola\nscene start|room\ndialogue-mode novel\nsay-rich A|Hello [em]friend[/em]\ngo start",
    );
    assert_eq!(e.text_effects().len(), 1);
    e.set_locale("es").unwrap();
    assert_eq!(e.text_effects().len(), 0);
    // Each mode statement starts a fresh page.
    e.apply(Action::Advance).unwrap();
    assert_eq!(e.novel_page().count(), 0);
    let mut e = engine(
        "scene start|room\ndialogue-mode novel\ngo loop\nscene loop|room\nsay A|Line\ngo loop",
    );
    for _ in 0..8 {
        e.apply(Action::Advance).unwrap();
    }
    assert_eq!(e.novel_page().count(), 6);
}

#[test]
fn definition_and_dialogue_validation() {
    for (source, message) in [
        (
            "character bad/name|A\nscene start|a\nend",
            "invalid or duplicate",
        ),
        (
            "character a|A\ncharacter a|B\nscene start|a\nend",
            "invalid or duplicate",
        ),
        (
            "scene start|a\nspeak missing|Hello\nend",
            "unknown character",
        ),
        (
            "scene start|a\ndialogue-mode odd\nend",
            "invalid dialogue mode",
        ),
        (
            "scene start|a\nsay-format A|${oops\nend",
            "unterminated text variable",
        ),
        (
            "scene start|a\nsay-format A|${oops?}\nend",
            "invalid text variable",
        ),
        (
            "scene start|a\nsay-format A|${missing}\nend",
            "uninitialized text variable",
        ),
        (
            "scene start|a\nsay-rich A|Some [em word\nend",
            "unterminated text effect",
        ),
        (
            "scene start|a\nsay-rich A|Some [weird]word[/weird]\nend",
            "unknown text effect",
        ),
        (
            "scene start|a\nsay-rich A|Some [em]word\nend",
            "unclosed text effect",
        ),
        ("scene start|a\nsay-rich A|[em][/em]\nend", "empty, nested"),
        (
            "scene start|a\nsay-rich A|[em][strong]word[/strong][/em]\nend",
            "empty, nested",
        ),
        ("scene start|a\nreturn", "return without"),
        ("scene start|a\nreturn extra", "unknown or invalid"),
        ("scene start|a\npage-break extra\nend", "unknown or invalid"),
        ("scene start|a\ncall invalid/id\nend", "unknown or invalid"),
        ("scene start|a\nui-use missing\nend", "unknown or invalid"),
        ("scene start|a\ncall start\nend", "call depth"),
        ("scene start|a\ncall absent\nend", "unknown target"),
    ] {
        reject(source, message);
    }
    reject(
        &format!("character a|{}\nscene start|a\nend", "x".repeat(81)),
        "invalid or duplicate",
    );
    let many = (0..129)
        .map(|i| format!("character a{i}|A\n"))
        .collect::<String>();
    reject(&(many + "scene start|a\nend"), "invalid or duplicate");
    reject(
        &format!("scene start|a\nsay-format A|{}\nend", "x${a}".repeat(40)),
        "too many text variables",
    );
    reject(
        &format!(
            "scene start|a\nsay-rich A|{}\nend",
            "[strong]x[/strong]".repeat(33)
        ),
        "empty, nested",
    );
    reject(
        &format!(
            "scene start|a\nset a|{}\nsay-format A|${{a}}\nend",
            "x".repeat(1025)
        ),
        "formatted text exceeds",
    );
    let mut e = engine("scene start|a\nsay A|Safe\nsay-format A|${missing}\nend");
    let save = e.save();
    assert!(e.apply(Action::Advance).is_err());
    assert_eq!(e.save(), save);
}

#[cfg(feature = "scripting")]
#[test]
fn reject_dynamic_delimiters_from_script() {
    reject(
        "scene start|a\nscript vars.x = \"a|b\";\nsay-format A|${x}\nend",
        "delimiter",
    );
}

#[test]
fn reusable_nested_ui_and_choice_backed_interactions() {
    let source = "ui-template stats|column\ntemplate-widget stats|label-format|energy|Day ${day}\nui-template controls|anchor\ntemplate-style controls|#112233|#eeeeee|#abcdef|110\ntemplate-embed controls|stats|hud|0|0|1000|200\ntemplate-widget controls|match|cup|1|2|Place the cup\ntemplate-place controls|cup|0|200|1000|400\ntemplate-widget controls|hotspot|door|3|Exit\ntemplate-place controls|door|0|600|1000|400\nui-template code|column\ntemplate-widget code|entry|answer|1|2|Type a word\nscene start|room\nset day|2\nui-use controls\nchoice Table|answer\nchoice Sink|answer\nchoice Exit|finish\nscene answer|room\nui-use code\nchoice Red|finish\nchoice Blue|finish\nscene finish|room\nend";
    let story = Story::parse(source).unwrap();
    let graph = story.authoring_wire();
    assert!(graph.contains("506c6163652074686520637570"));
    assert!(!graph.contains("44617920247b6461797d"));
    let mut e = Engine::new(story.clone()).unwrap();
    let items = e.ui_items();
    assert_eq!(items[0].id, "hud-energy");
    assert_eq!(items[0].text, "Day 2");
    assert_eq!(items[1].kind, UiKind::Slider(0, 2));
    assert_eq!(items[2].kind, UiKind::Choice(2));
    assert_eq!(e.ui_interactions_wire(), "cup|match\ndoor|hotspot");
    assert_eq!(e.ui().unwrap().style.panel, [17, 34, 51]);
    let first = e.save();
    e.apply(Action::Choose(1)).unwrap();
    assert_eq!(e.ui_interactions_wire(), "answer|entry");
    let second = e.save();
    e.apply(Action::Choose(0)).unwrap();
    assert_eq!(e.ui_interactions_wire(), "");
    e.rollback().unwrap();
    assert_eq!(e.save(), second);
    e.rollback().unwrap();
    assert_eq!(e.save(), first);
    assert_eq!(e.ui_items(), items);
    assert_eq!(e.ui_wire(), Engine::load(story, &first).unwrap().ui_wire());
}

#[test]
fn invalid_template_and_embedding_inputs_are_rejected() {
    let base = "\nscene start|a\nend";
    reject(&("ui-template a|column\ntemplate-widget a|label|x|A\nui-template b|anchor\ntemplate-embed b|a|prefix|0|0|1000|80".to_owned()+base),"too small");

    for (prefix, message) in [
        ("ui-template no-delimiter", "missing UI template"),
        ("ui-template *|column", "invalid UI template"),
        (
            "ui-template a|column\nui-template a|row",
            "duplicate or too many",
        ),
        (
            "template-widget unknown|label|l|Label",
            "unknown UI template",
        ),
        (
            "ui-template a|anchor\ntemplate-embed a|a|prefix|0|0|1000|1000",
            "cannot embed itself",
        ),
        (
            "ui-template a|anchor\ntemplate-embed a|b|prefix|0|0|1000|1000",
            "unknown child",
        ),
        (
            "ui-template a|column\ntemplate-widget a|label|x|A\ntemplate-embed b|a|prefix|0|0|1000|1000",
            "unknown UI template",
        ),
        (
            "ui-template a|column\ntemplate-widget a|label|x|A\nui-template b|row\ntemplate-embed b|a|prefix|0|0|1000|1000",
            "needs an anchor",
        ),
        (
            "ui-template a|column\ntemplate-widget a|label|x|A\nui-template b|anchor\ntemplate-embed b|a|*|0|0|1000|1000",
            "needs an anchor",
        ),
        (
            "ui-template a|column\nui-template b|anchor\ntemplate-embed b|a|prefix|0|0|1000|1000",
            "invalid widget count",
        ),
        (
            "ui-template a|column\ntemplate-widget a|label|x|A\nui-template b|anchor\ntemplate-embed b|a|prefix|0|0|80|1000",
            "too small",
        ),
    ] {
        reject(&(prefix.to_owned() + base), message);
    }
    reject(&("ui-template a|column\ntemplate-widget a|label|x|A\nui-template b|anchor\ntemplate-embed b|a|".to_owned()+"x".repeat(64).as_str()+"|0|0|1000|1000"+base),"ID exceeds");
    let many = (0..65)
        .map(|i| format!("ui-template a{i}|column\n"))
        .collect::<String>();
    reject(&(many + base), "duplicate or too many");
    reject(
        "scene start|a\nui column\nwidget label-format|hud|${missing}\nwidget advance|ok|OK\nsay A|Hi\nend",
        "uninitialized",
    );
    reject(
        &format!(
            "scene start|a\nset val|{}\nui column\nwidget label-format|hud|${{val}}\nwidget advance|ok|OK\nsay A|Hi\nend",
            "x".repeat(257)
        ),
        "formatted UI text exceeds",
    );
}

#[test]
fn presentation_api_and_malformed_condition() {
    let e = engine("scene start|a\ntransition slide\nsay A|Slide\nend");
    assert_eq!(e.transition().as_str(), "slide");
    assert_eq!(e.transition().duration_ms(), 300);
    reject(
        "scene start|a\nwidget-if flag|yes|bad-widget\nend",
        "missing widget fields",
    );
}
