use serde_json::Value;
use storyloom_mobile::{DEMO, Session};

fn scene(session: &mut Session, op: u32, arg: u32, input: &[u8]) -> Value {
    serde_json::from_slice(&session.execute(op, arg, input).unwrap()).unwrap()
}

#[test]
fn shared_native_playthrough_and_transactional_restore() {
    let mut s = Session::default();
    assert!(s.execute(1, 0, &[]).is_err());
    let start = scene(&mut s, 0, 0, &[]);
    assert_eq!(start["kind"], "dialogue");
    assert_eq!(start["background"], "harbor");
    assert_eq!(start["canRollback"], false);
    let sprite = scene(&mut s, 1, 0, &[]);
    assert_eq!(sprite["sprites"][0]["character"], "mira");
    let choice = scene(&mut s, 1, 0, &[]);
    assert_eq!(choice["choices"][0], "Give Mira the letter");
    assert!(s.execute(2, 99, &[]).is_err());
    assert_eq!(scene(&mut s, 9, 0, &[]), choice);
    let saved = s.execute(4, 0, &[]).unwrap();
    let decoded: Value = serde_json::from_slice(&saved).unwrap();
    assert_eq!(decoded["source"], DEMO);
    let a = scene(&mut s, 2, 0, &[]);
    assert!(a["text"].as_str().unwrap().contains("seal"));
    assert_eq!(scene(&mut s, 3, 0, &[]), choice);
    let b = scene(&mut s, 2, 1, &[]);
    assert!(b["text"].as_str().unwrap().contains("signals"));
    assert!(s.execute(5, 0, b"{}").is_err());
    assert_eq!(scene(&mut s, 9, 0, &[]), b);
    let mut reopened = Session::default();
    assert_eq!(scene(&mut reopened, 5, 0, &saved), choice);
    assert_eq!(scene(&mut reopened, 6, 0, &[]), start);
    assert!(reopened.execute(3, 0, &[]).is_err());
    assert!(reopened.execute(100, 0, &[]).is_err());
}

#[test]
fn valid_projects_and_end_and_invalid_inputs() {
    let mut s = Session::default();
    let source = "scene start|room\nsay A|Hello\nend";
    let project =
        serde_json::json!({"format":"storyloom-project-v1","title":"Test","source":source});
    assert_eq!(
        scene(&mut s, 7, 0, project.to_string().as_bytes())["text"],
        "Hello"
    );
    let end = scene(&mut s, 1, 0, &[]);
    assert_eq!(end["kind"], "end");
    assert!(s.execute(7, 0, b"\xff").is_err());
    assert!(s.execute(7, 0, b"{}").is_err());
    assert!(s.execute(8, 0, b"background|room|").is_err());
    assert!(s.execute(8, 0, b"\xff").is_err());
    assert!(
        s.execute(5, 0, &vec![0; storyloom_project::FILE_LIMIT + 1])
            .is_err()
    );
    assert_eq!(scene(&mut s, 9, 0, &[]), end);
}

#[test]
fn c_bridge_owns_bounded_buffers_and_reports_errors() {
    use storyloom_mobile::*;
    assert!(sl_input_buffer(storyloom_project::FILE_LIMIT + 1).is_null());
    assert_eq!(sl_execute(9, 0), 1);
    assert!(sl_output_len() > 0);
    // C, Swift and JNI copy the output before making another operation.
    let error = unsafe { std::slice::from_raw_parts(sl_output_ptr(), sl_output_len()) };
    assert_eq!(error, b"no story loaded");
    assert!(!sl_input_buffer(0).is_null());
    assert_eq!(sl_execute(0, 0), 0);
    let data = unsafe { std::slice::from_raw_parts(sl_output_ptr(), sl_output_len()) };
    let v: Value = serde_json::from_slice(data).unwrap();
    assert_eq!(v["background"], "harbor");
}

#[test]
fn png_and_invalid_replacements_are_transactional() {
    let mut s = Session::default();
    for op in [1, 2, 3, 4, 6, 8, 9] {
        assert!(s.execute(op, 0, &[]).is_err());
    }
    let initial = scene(&mut s, 0, 0, &[]);
    let project = |source: &str| {
        serde_json::json!({"format":"storyloom-project-v1","title":"Test","source":source})
            .to_string()
    };
    assert!(s.execute(7, 0, project("broken").as_bytes()).is_err());
    let stale = serde_json::json!({"source":DEMO,"save":"SL1:0000000000000000:a"});
    assert!(s.execute(5, 0, stale.to_string().as_bytes()).is_err());
    assert!(s.execute(5, 0, b"\xff").is_err());
    assert_eq!(scene(&mut s, 9, 0, &[]), initial);
    assert!(s.execute(2, 0, &[]).is_err());
    let source = "scene start|harbor\nsay A|Hi\nend";
    let p = serde_json::json!({"format":"storyloom-project-v3","title":"Art","activeFile":"start.loom","files":[{"name":"start.loom","source":source}],"assets":[{"kind":"background","id":"harbor","pose":"","data":"iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR4nGOYGWr8HwAEzQIhqMNeiAAAAABJRU5ErkJggg=="}]});
    let snapshot = scene(&mut s, 7, 0, p.to_string().as_bytes());
    assert_eq!(snapshot["assetKeys"][0], "background|harbor|");
    let png = s.execute(8, 0, b"background|harbor|").unwrap();
    assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
    let saved = s.execute(4, 0, &[]).unwrap();
    scene(&mut s, 0, 0, &[]);
    assert_eq!(scene(&mut s, 5, 0, &saved), snapshot);
    assert_eq!(s.execute(8, 0, b"background|harbor|").unwrap(), png);
    assert!(s.execute(8, 0, b"background|wrong|").is_err());
    scene(&mut s, 1, 0, &[]);
    assert!(s.execute(1, 0, &[]).is_err());
}

#[test]
fn mobile_accepts_long_story_checkpoint_and_rolls_back() {
    let source = format!(
        "scene start|room\nsay A|First\nsay A|Second\ngo start\n#{}",
        "x".repeat(200_000)
    );
    let mut engine =
        storyloom_core::Engine::new(storyloom_core::Story::parse(&source).unwrap()).unwrap();
    for _ in 0..4097 {
        engine.apply(storyloom_core::Action::Advance).unwrap();
    }
    let save = storyloom_project::Checkpoint {
        source,
        save: engine.save(),
        assets: vec![],
    }
    .json();
    let mut session = Session::default();
    assert_eq!(scene(&mut session, 5, 0, save.as_bytes())["text"], "Second");
    assert_eq!(scene(&mut session, 3, 0, &[])["text"], "First");
    assert_eq!(scene(&mut session, 1, 0, &[])["text"], "Second");
    assert_eq!(session.execute(4, 0, &[]).unwrap(), save.as_bytes());
}

#[test]
fn native_mobile_deterministic_logic_uses_shared_engine() {
    let source = "scene start|room\nset coins|4\nsay A|Market\nchoice Buy|buy\nscene buy|room\nadd coins|-3\nwhen-num coins|eq|1|done\nend\nscene done|room\nsay A|Purchased\nend";
    let project =
        serde_json::json!({"format":"storyloom-project-v1","title":"Shop","source":source});
    let mut s = Session::default();
    scene(&mut s, 7, 0, project.to_string().as_bytes());
    scene(&mut s, 1, 0, &[]);
    assert_eq!(scene(&mut s, 2, 0, &[])["text"], "Purchased");
    let cp = s.execute(4, 0, &[]).unwrap();
    scene(&mut s, 3, 0, &[]);
    assert_eq!(scene(&mut s, 2, 0, &[])["text"], "Purchased");
    assert_eq!(s.execute(4, 0, &[]).unwrap(), cp);
}

#[test]
fn mobile_snapshot_audio_cues_are_exact() {
    let source = "scene start|room\nplay music|theme\nplay voice|intro\nsay A|First\nplay sound|bell\nsay A|Second\nend";
    let project =
        serde_json::json!({"format":"storyloom-project-v1","title":"Audio","source":source});
    let mut s = Session::default();
    let initial = scene(&mut s, 7, 0, project.to_string().as_bytes());
    assert_eq!(initial["audio"]["music"], "theme");
    assert_eq!(initial["audio"]["voice"], "intro");
    let next = scene(&mut s, 1, 0, &[]);
    assert_eq!(next["audio"]["sound"], "bell");
    assert!(next["audio"]["voice"].is_null());
    assert_eq!(scene(&mut s, 3, 0, &[]), initial);
}

#[test]
fn mobile_transform_snapshot_is_portable() {
    let source = "scene start|room\nshow mira|neutral|left\ntransform mira|10|-20|150|75\ntransition slide|500\nsay A|First\nend";
    let p =
        serde_json::json!({"format":"storyloom-project-v1","title":"Transforms","source":source});
    let mut session = Session::default();
    let state = scene(&mut session, 7, 0, p.to_string().as_bytes());
    assert_eq!(state["transition"], "slide");
    assert_eq!(state["transitionDurationMs"], 500);
    assert_eq!(
        state["sprites"][0]["transform"],
        serde_json::json!({"x":10,"y":-20,"scale":150,"opacity":75})
    );
}

#[test]
fn mobile_ui_snapshot_replays() {
    let source = "scene start|room\ntheme midnight\npanel top\nscreen Title|Prompt\nchoice Play|story\nscene story|room\ntheme rose\npanel bottom\nend";
    let p = serde_json::json!({"format":"storyloom-project-v1","title":"Menu","source":source});
    let mut session = Session::default();
    let state = scene(&mut session, 7, 0, p.to_string().as_bytes());
    assert_eq!(state["theme"], "midnight");
    assert_eq!(state["panel"], "top");
    assert_eq!(state["screenTitle"], "Title");
    assert_eq!(state["screenPrompt"], "Prompt");
    let next = scene(&mut session, 2, 0, &[]);
    assert_eq!(next["theme"], "rose");
    assert_eq!(next["panel"], "bottom");
    assert_eq!(next["screenTitle"], "");
    assert_eq!(scene(&mut session, 3, 0, &[]), state);
}

#[test]
fn mobile_localization_is_presentation_only() {
    let source = "translate es|Welcome.|¡Bienvenido!\ntranslate es|Play|Jugar\nscene start|room\nsay Mira|Welcome.\nchoice Play|done\nscene done|room\nend";
    let p = serde_json::json!({"format":"storyloom-project-v1","title":"Locale","source":source});
    let mut session = Session::default();
    assert!(session.execute(10, 0, b"es").is_err());
    scene(&mut session, 7, 0, p.to_string().as_bytes());
    let saved = session.execute(4, 0, &[]).unwrap();
    assert!(session.execute(10, 0, b"missing").is_err());
    assert!(session.execute(10, 0, &[255]).is_err());
    let state = scene(&mut session, 10, 0, b"es");
    assert_eq!(state["text"], "¡Bienvenido!");
    assert_eq!(state["locale"], "es");
    assert_eq!(state["locales"], serde_json::json!(["default", "es"]));
    assert_eq!(session.execute(4, 0, &[]).unwrap(), saved);
    assert_eq!(scene(&mut session, 1, 0, &[])["choices"][0], "Jugar");
    assert_eq!(scene(&mut session, 6, 0, &[])["locale"], "es");
}
