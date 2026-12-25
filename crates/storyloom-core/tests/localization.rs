use storyloom_core::{Action, Engine, Story};

#[test]
fn translations_are_read_only_and_branch_replay_unchanged() {
    let source = "translate es|Welcome.|¡Bienvenido!\ntranslate es|Play|Jugar\ntranslate fr|Play|Jouer\nscene start|room\nsay Mira|Welcome.\nchoice Play|done\nscene done|room\nend";
    let story = Story::parse(source).unwrap();
    let mut e = Engine::new(story.clone()).unwrap();
    assert_eq!(e.locales(), vec!["default", "es", "fr"]);
    assert_eq!(e.translate("es", "Welcome."), "¡Bienvenido!");
    assert_eq!(e.translate("default", "Welcome."), "Welcome.");
    assert_eq!(e.translate("fr", "Welcome."), "Welcome.");
    assert_eq!(e.translate("missing", "Play"), "Play");
    assert_eq!(e.translate("fr", "Play"), "Jouer");
    let initial = e.save();
    assert_eq!(initial, e.save());
    e.apply(Action::Advance).unwrap();
    e.apply(Action::Choose(0)).unwrap();
    let save = e.save();
    assert_eq!(Engine::load(story, &save).unwrap().save(), save);
    e.rollback().unwrap();
    assert_eq!(e.translate("es", "Play"), "Jugar");
}

#[test]
fn invalid_translation_declarations_rejected() {
    for decl in [
        "translate default|Hello|Hola",
        "translate es mx|Hello|Hola",
        "translate es|Hello",
        "translate es|Hello|Hola\ntranslate es|Hello|Hola otra vez",
    ] {
        assert!(Story::parse(&format!("{decl}\nscene start|room\nend")).is_err());
    }
    let no_translations = Engine::new(Story::parse("scene start|room\nend").unwrap()).unwrap();
    assert_eq!(no_translations.locales(), vec!["default"]);
    let excess = (0..33)
        .map(|i| format!("translate lang-{i}|Hello|Hola\n"))
        .collect::<String>();
    assert!(Story::parse(&format!("{excess}scene start|room\nend")).is_err());
}

#[test]
fn language_selection_does_not_change_save_or_replay() {
    let source = "translate es|Welcome.|¡Bienvenido!\ntranslate es|Menu|Menú\ntranslate es|Choose.|Elige.\ntranslate es|Play|Jugar\nscene start|room\nsay Mira|Welcome.\nscreen Menu|Choose.\nchoice Play|done\nscene done|room\nend";
    let mut e = Engine::new(Story::parse(source).unwrap()).unwrap();
    let start = e.save();
    assert!(e.set_locale("missing").is_err());
    assert_eq!(e.locale(), "default");
    e.set_locale("es").unwrap();
    assert_eq!(e.save(), start);
    assert_eq!(
        e.view(),
        storyloom_core::View::Dialogue {
            speaker: "Mira",
            text: "¡Bienvenido!"
        }
    );
    e.apply(Action::Advance).unwrap();
    assert_eq!(e.screen(), Some(("Menú", "Elige.")));
    assert_eq!(
        e.history(1).next(),
        Some(storyloom_core::HistoryEntry::Dialogue {
            speaker: "Mira",
            text: "¡Bienvenido!"
        })
    );
    let menu = e.save();
    e.apply(Action::Choose(0)).unwrap();
    assert_eq!(
        e.history(1).next(),
        Some(storyloom_core::HistoryEntry::Choice { text: "Jugar" })
    );
    e.rollback().unwrap();
    assert_eq!(e.locale(), "es");
    assert_eq!(e.save(), menu);
    e.restart().unwrap();
    assert_eq!(e.save(), start);
    assert_eq!(e.locale(), "es");
    e.restore(&menu).unwrap();
    assert_eq!(e.screen(), Some(("Menú", "Elige.")));
    assert!(e.restore("invalid").is_err());
    assert_eq!(e.save(), menu);
    e.set_locale("default").unwrap();
    assert_eq!(e.screen(), Some(("Menu", "Choose.")));
}

#[test]
fn full_locale_catalog_still_accepts_existing_locale_entries() {
    let mut source = (0..32)
        .map(|i| format!("translate lang-{i}|Hello|Hola\n"))
        .collect::<String>();
    source.push_str("translate lang-0|Bye|Adiós\nscene start|room\nend");
    let e = Engine::new(Story::parse(&source).unwrap()).unwrap();
    assert_eq!(e.locales().len(), 33);
    assert_eq!(e.translate("lang-0", "Bye"), "Adiós");
}
