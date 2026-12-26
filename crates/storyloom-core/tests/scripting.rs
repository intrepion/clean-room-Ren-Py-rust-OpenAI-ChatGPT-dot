#![cfg(feature = "scripting")]
use storyloom_core::{Action, Engine, Story, View};
#[test]
fn deterministic_script_puzzle_functions_collections_and_rollback() {
    let source = r#"scene start|archive
set credits|4
say Clerk|Choose.
choice Inspect|inspect
choice Leave|leave
scene inspect|archive
script-begin
fn score(values) {
    let sum = 0;
    for x in values { sum += x; }
    sum
}
let evidence = [1, 2, 3];
let labels = #{found: true, name: "Tide"};
vars.credits += score(evidence);
vars.discovered = labels.found;
vars.record = labels.name;
vars.die = roll(6);
script-end
when-num credits|eq|10|success
end
scene success|archive
say Clerk|Record recovered.
end
scene leave|archive
say Clerk|Leaving.
end"#;
    let story = Story::parse(source).unwrap();
    let mut e = Engine::new(story.clone()).unwrap();
    e.apply(Action::Advance).unwrap();
    let before = e.save();
    e.apply(Action::Choose(0)).unwrap();
    assert_eq!(e.variable("credits"), Some("10"));
    assert_eq!(e.variable("discovered"), Some("true"));
    assert_eq!(e.variable("record"), Some("Tide"));
    let die = e.variable("die").unwrap().to_string();
    assert!((1..=6).contains(&die.parse::<u32>().unwrap()));
    assert!(matches!(
        e.view(),
        View::Dialogue {
            text: "Record recovered.",
            ..
        }
    ));
    let after = e.save();
    let loaded = Engine::load(story, &after).unwrap();
    assert_eq!(
        loaded.variables().collect::<Vec<_>>(),
        e.variables().collect::<Vec<_>>()
    );
    e.rollback().unwrap();
    assert_eq!(e.save(), before);
    assert_eq!(e.variable("credits"), Some("4"));
    e.apply(Action::Choose(0)).unwrap();
    assert_eq!(e.variable("die"), Some(die.as_str()));
    assert_eq!(e.save(), after);
    e.rollback().unwrap();
    e.apply(Action::Choose(1)).unwrap();
    assert_eq!(e.variable("die"), None);
}
#[test]
fn rejected_scripts_never_mutate_story_state_or_rng() {
    for code in [
        "vars.value = 99; let x = 1 / 0;",
        "vars.value = 99; while true {}",
        "vars.value = 99; fn recurse() { recurse() } recurse();",
        "vars.value = [1, 2];",
        "vars[\"bad/id\"] = 1;",
        "vars.value = 99; roll(1);",
        "vars.value = 99; sleep(0);",
        "vars.value = 99; timestamp();",
        "vars.value = 99; read_file(\"x\");",
        "vars.value = 99; let a = []; for x in 0..300 { a.push(x); }",
        "vars.value = 99; roll(6); throw \"error\";",
    ] {
        let source =
            format!("scene start|room\nset value|1\nsay A|Before\nscript {code}\nsay A|After\nend");
        let mut engine = Engine::new(Story::parse(&source).unwrap()).unwrap();
        let before = engine.save();
        assert!(engine.apply(Action::Advance).is_err(), "{code}");
        assert_eq!(engine.save(), before, "{code}");
        assert_eq!(engine.variable("value"), Some("1"), "{code}");
    }
}
#[test]
fn script_parse_bounds_and_forbidden_import_eval() {
    for source in [
        "scene start|room\nscript\nend".to_string(),
        "scene start|room\nscript-begin\nvars.x=1;\nend".into(),
        "scene start|room\nscript let x = ;\nend".into(),
        "scene start|room\nscript import \"file\";\nend".into(),
        "scene start|room\nscript eval(\"1+1\");\nend".into(),
        format!("scene start|room\nscript {}\nend", "x".repeat(16385)),
    ] {
        assert!(Story::parse(&source).is_err(), "{source:.50}");
    }
}

#[test]
fn script_scalar_types_roundtrip_and_bad_reassignment_is_transactional() {
    let source = "scene start|room\nset yes|true\nset no|false\nset leading|001\nset text|archive\nscript vars.result = vars.yes && !vars.no; vars.label = vars.leading + vars.text;\nsay A|Before\nscript vars = 7;\nend";
    let mut e = Engine::new(Story::parse(source).unwrap()).unwrap();
    assert_eq!(e.variable("result"), Some("true"));
    assert_eq!(e.variable("label"), Some("001archive"));
    let before = e.save();
    assert!(e.apply(Action::Advance).is_err());
    assert_eq!(e.save(), before);
}
#[test]
fn script_input_and_output_budgets() {
    let mut source = "scene start|room\n".to_string();
    for i in 0..257 {
        source += &format!("set k{i}|1\n");
    }
    source += "script vars.result = 1;\nend";
    assert!(
        Engine::new(Story::parse(&source).unwrap())
            .unwrap_err()
            .to_string()
            .contains("budget")
    );
    let mut source = "scene start|room\n".to_string();
    for i in 0..17 {
        source += &format!("set k{i}|{}\n", "a".repeat(4000));
    }
    source += "script vars.result = 1;\nend";
    assert!(
        Engine::new(Story::parse(&source).unwrap())
            .unwrap_err()
            .to_string()
            .contains("budget")
    );
    let source = format!(
        "scene start|room\nset k|{}\nscript vars.result = 1;\nend",
        "a".repeat(4097)
    );
    assert!(
        Engine::new(Story::parse(&source).unwrap())
            .unwrap_err()
            .to_string()
            .contains("string")
    );
    // Local script values can be collections; persistent store is bounded and scalar only.
    let source = format!(
        "scene start|room\nsay A|Before\nscript let val=\"{}\"; for n in 0..20 {{ vars[\"k\" + n] = val; }}\nend",
        "a".repeat(4000)
    );
    let mut e = Engine::new(Story::parse(&source).unwrap()).unwrap();
    assert!(e.apply(Action::Advance).is_err());
    assert_eq!(e.variable("k0"), None);
}
#[test]
fn aggregate_script_budgets_prevent_replay_abuse() {
    let source = format!(
        "scene start|room\nsay A|Before\n{}end",
        "script vars.x=1;\n".repeat(17)
    );
    let mut e = Engine::new(Story::parse(&source).unwrap()).unwrap();
    assert!(
        e.apply(Action::Advance)
            .unwrap_err()
            .to_string()
            .contains("execution budget")
    );
    assert_eq!(e.variable("x"), None);
    let mut e = Engine::new(
        Story::parse("scene start|room\nscript vars.x=1;\nsay A|Again\ngo start").unwrap(),
    )
    .unwrap();
    for _ in 0..4095 {
        e.apply(Action::Advance).unwrap();
    }
    let save = e.save();
    assert!(
        e.apply(Action::Advance)
            .unwrap_err()
            .to_string()
            .contains("execution budget")
    );
    assert_eq!(e.save(), save);
}
