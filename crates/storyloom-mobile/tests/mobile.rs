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
        title: None,
        gallery: Vec::new(),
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
    let rolled_back = scene(&mut s, 3, 0, &[]);
    assert_eq!(rolled_back["read"], true);
    let mut expected = initial;
    expected["read"] = serde_json::json!(true);
    assert_eq!(rolled_back, expected);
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

#[test]
fn media_import_is_chunked_transactional_and_checkpoint_is_small() {
    use serde_json::json;
    // The previous version relied on a 4 MiB FFI message cap; exercise a
    // >4 MiB valid bundle made from original silent PCM blobs.
    fn digest(bytes: &[u8]) -> String {
        use sha2::{Digest, Sha256};
        Sha256::digest(bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    }
    let mut wave = Vec::new();
    let n = 5 * 1024 * 1024u32;
    wave.extend(b"RIFF");
    wave.extend((n + 36).to_le_bytes());
    wave.extend(b"WAVEfmt ");
    wave.extend(16_u32.to_le_bytes());
    wave.extend(1_u16.to_le_bytes());
    wave.extend(1_u16.to_le_bytes());
    wave.extend(22050_u32.to_le_bytes());
    wave.extend(44100_u32.to_le_bytes());
    wave.extend(2_u16.to_le_bytes());
    wave.extend(16_u16.to_le_bytes());
    wave.extend(b"data");
    wave.extend(n.to_le_bytes());
    wave.resize(n as usize + 44, 0);
    let hash = digest(&wave);
    let m=json!({"format":"storyloom-media-v1","project":{"format":"storyloom-project-v2","title":"Library","activeFile":"s.loom","files":[{"name":"s.loom","source":"scene start|room\nsay A|Media\nsay A|Second\nend"}]},"blobs":[{"sha256":hash,"size":wave.len()}],"assets":[{"kind":"audio","id":"silence","pose":"","sha256":hash}]}).to_string();
    let mut bundle = b"SLB1".to_vec();
    bundle.extend((m.len() as u32).to_be_bytes());
    bundle.extend(m.as_bytes());
    bundle.extend(wave);
    assert!(bundle.len() > storyloom_project::FILE_LIMIT);
    let mut s = Session::default();
    let demo = scene(&mut s, 0, 0, &[]);
    let dummy = serde_json::json!({"format":"storyloom-media-checkpoint-v1","revision":"0".repeat(64),"save":"SL1:0123456789abcdef:"});
    assert!(s.execute(16, 0, dummy.to_string().as_bytes()).is_err());
    for op in [12, 13, 14, 16] {
        assert!(s.execute(op, 0, &[]).is_err());
    }
    assert_eq!(s.execute(11, 0, &[]).unwrap(), b"");
    assert!(s.execute(12, 0, &[]).is_err());
    s.execute(12, 0, b"bad").unwrap();
    assert!(s.execute(13, 0, &[]).is_err());
    assert_eq!(scene(&mut s, 9, 0, &[]), demo);
    s.execute(11, 0, &[]).unwrap();
    for chunk in bundle.chunks(1024 * 1024) {
        s.execute(12, 0, chunk).unwrap();
    }
    let rev = s.execute(13, 0, &[]).unwrap();
    assert_eq!(rev, digest(m.as_bytes()).as_bytes());
    assert_eq!(scene(&mut s, 9, 0, &[]), demo);
    s.execute(15, 0, &[]).unwrap();
    assert!(s.execute(14, 0, &[]).is_err());
    let stage = |s: &mut Session| {
        s.execute(11, 0, &[]).unwrap();
        for chunk in bundle.chunks(1024 * 1024) {
            s.execute(12, 0, chunk).unwrap();
        }
        s.execute(13, 0, &[]).unwrap();
    };
    stage(&mut s);
    assert_eq!(scene(&mut s, 14, 0, &[])["text"], "Media");
    assert_eq!(scene(&mut s, 1, 0, &[])["text"], "Second");
    let saved = s.execute(4, 0, &[]).unwrap();
    assert!(saved.len() < 256);
    let mut reopened = Session::default();
    assert!(reopened.execute(16, 0, &saved).is_err());
    assert!(reopened.execute(17, 0, &saved).is_err());
    stage(&mut reopened);
    assert!(reopened.execute(17, 0, b"{}").is_err());
    let mut mismatch: Value = serde_json::from_slice(&saved).unwrap();
    mismatch["revision"] = json!("0".repeat(64));
    assert!(
        reopened
            .execute(17, 0, mismatch.to_string().as_bytes())
            .is_err()
    );
    mismatch = serde_json::from_slice(&saved).unwrap();
    mismatch["save"] = json!("SL1:0123456789abcdef:");
    assert!(
        reopened
            .execute(17, 0, mismatch.to_string().as_bytes())
            .is_err()
    );
    reopened.execute(17, 0, &saved).unwrap();
    assert_eq!(scene(&mut reopened, 14, 0, &[])["text"], "Second");
    assert_eq!(scene(&mut reopened, 16, 0, &saved)["text"], "Second");
    assert_eq!(reopened.execute(4, 0, &[]).unwrap(), saved);
    assert!(reopened.execute(16, 0, b"{}").is_err());
    let mut wrong: Value = serde_json::from_slice(&saved).unwrap();
    wrong["revision"] = json!("0".repeat(64));
    assert!(
        reopened
            .execute(16, 0, wrong.to_string().as_bytes())
            .is_err()
    );
    wrong = serde_json::from_slice(&saved).unwrap();
    wrong["save"] = json!("SL1:0123456789abcdef:");
    assert!(
        reopened
            .execute(16, 0, wrong.to_string().as_bytes())
            .is_err()
    );
    assert_eq!(reopened.execute(4, 0, &[]).unwrap(), saved);
}

#[test]
fn media_chunk_cap_rejects_without_touching_active_session() {
    let mut s = Session::default();
    let initial = scene(&mut s, 0, 0, &[]);
    s.execute(11, 0, &[]).unwrap();
    let chunk = vec![0; storyloom_project::FILE_LIMIT];
    for _ in 0..storyloom_project::BUNDLE_LIMIT / storyloom_project::FILE_LIMIT {
        s.execute(12, 0, &chunk).unwrap();
    }
    assert!(s.execute(12, 0, &[1]).is_err());
    s.execute(15, 0, &[]).unwrap();
    assert_eq!(scene(&mut s, 9, 0, &[]), initial);
}

#[test]
fn mobile_custom_ui_wire_matches_shared_model() {
    let source = include_str!("../../../examples/custom-ui.loom");
    let mut s = Session::default();
    let project = serde_json::json!({"format":"storyloom-project-v1","title":"UI","source":source});
    scene(&mut s, 7, 0, project.to_string().as_bytes());
    let state = scene(&mut s, 1, 0, &[]);
    let mut e = storyloom_core::Engine::new(storyloom_core::Story::parse(source).unwrap()).unwrap();
    e.apply(storyloom_core::Action::Advance).unwrap();
    assert_eq!(state["uiWire"], e.ui_wire());
    assert_eq!(scene(&mut s, 2, 2, &[])["text"], "Low.");
    assert_eq!(scene(&mut s, 3, 0, &[]), state);
}

#[test]
fn mobile_rig_samples_equal_shared_integer_mesh() {
    let source = include_str!("../../../examples/rig-fixture.loom");
    let project =
        serde_json::json!({"format":"storyloom-project-v1","title":"Rig","source":source});
    let mut s = Session::default();
    assert!(s.execute(18, 0, &[]).is_err());
    scene(&mut s, 7, 0, project.to_string().as_bytes());
    let state = scene(&mut s, 1, 0, &[]);
    let mut e = storyloom_core::Engine::new(storyloom_core::Story::parse(source).unwrap()).unwrap();
    e.apply(storyloom_core::Action::Advance).unwrap();
    assert_eq!(state["rigWire"], e.rig_wire(None));
    assert_eq!(
        s.execute(18, 250, &[]).unwrap(),
        e.rig_wire(Some(250)).as_bytes()
    );
    assert_eq!(
        s.execute(18, u32::MAX, &[]).unwrap(),
        e.rig_wire(None).as_bytes()
    );
}

#[test]
fn video_frames_are_bounded_and_do_not_advance_the_story() {
    use serde_json::json;
    use sha2::{Digest, Sha256};
    let clip = include_bytes!("../../../examples/video-fixture.avi");
    let hash: String = Sha256::digest(clip)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let png = [
        137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1, 8, 6,
        0, 0, 0, 31, 21, 196, 137, 0, 0, 0, 13, 73, 68, 65, 84, 120, 156, 99, 152, 25, 106, 252,
        31, 0, 4, 205, 2, 33, 168, 195, 94, 136, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
    ];
    let png_hash: String = Sha256::digest(png)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let source = "scene start|room\nsay A|Ready\nvideo missing|chart|No clip|once\nsay A|Fallback\nvideo tide|chart|Caption|once\nsay A|Film\nvideo tide2|chart|Second clip|once\nsay A|Second\nend";
    let raw=json!({"format":"storyloom-media-v1","project":{"format":"storyloom-project-v2","title":"Video","activeFile":"s.loom","files":[{"name":"s.loom","source":source}]},"blobs":[{"sha256":hash,"size":clip.len()},{"sha256":png_hash,"size":png.len()}],"assets":[{"kind":"background","id":"chart","pose":"","sha256":png_hash},{"kind":"video","id":"tide","pose":"","sha256":hash},{"kind":"video","id":"tide2","pose":"","sha256":hash}]}).to_string();
    let mut bundle = b"SLB1".to_vec();
    bundle.extend((raw.len() as u32).to_be_bytes());
    bundle.extend(raw.bytes());
    bundle.extend(clip);
    bundle.extend(png);
    let mut s = Session::default();
    assert!(s.execute(19, 0, &[]).is_err());
    assert!(s.execute(20, 0, &[]).is_err());
    s.execute(11, 0, &[]).unwrap();
    s.execute(12, 0, &bundle).unwrap();
    s.execute(13, 0, &[]).unwrap();
    s.execute(14, 0, &[]).unwrap();
    assert!(s.execute(19, 0, &[]).is_err());
    s.execute(1, 0, &[]).unwrap();
    assert!(s.execute(19, 0, &[]).is_err());
    assert_eq!(
        scene(&mut s, 1, 0, &[])["videoWire"],
        "tide|chart|Caption|once"
    );
    let save = s.execute(4, 0, &[]).unwrap();
    let info: serde_json::Value = serde_json::from_slice(&s.execute(19, 0, &[]).unwrap()).unwrap();
    assert_eq!(
        info,
        json!({"width":160,"height":90,"duration":2000,"frames":24})
    );
    let first = s.execute(20, 0, &[]).unwrap();
    let last = s.execute(20, 2000, &[]).unwrap();
    assert_ne!(first, last);
    assert_eq!(last, s.execute(20, u32::MAX, &[]).unwrap());
    assert_eq!(save, s.execute(4, 0, &[]).unwrap());
    s.execute(1, 0, &[]).unwrap();
    assert_eq!(s.execute(20, 0, &[]).unwrap(), first);
}

#[test]
fn packaged_game_identity_and_first_launch_are_verified() {
    use serde_json::json;
    use sha2::{Digest, Sha256};
    fn hash(bytes: &[u8]) -> String {
        Sha256::digest(bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    }
    fn metadata(game: &str, digest: &str) -> Vec<u8> {
        json!({"format":"storyloom-mobile-game-v1","game":game,"sha256":digest})
            .to_string()
            .into_bytes()
    }
    let mut s = Session::default();
    let demo = s.execute(0, 0, &[]).unwrap();
    assert!(s.execute(22, 0, b"{}").is_err());
    for invalid in [
        vec![0; 4097],
        b"{".to_vec(),
        b"{}".to_vec(),
        b"{\"format\":\"storyloom-mobile-game-v1\"}".to_vec(),
        metadata("../game.json", &"0".repeat(64)),
        b"{\"format\":\"storyloom-mobile-game-v1\",\"game\":\"game.json\"}".to_vec(),
        metadata("game.json", "0"),
        metadata("game.json", &"G".repeat(64)),
    ] {
        assert!(s.execute(21, 0, &invalid).is_err());
    }
    let game = include_bytes!("../../../examples/standalone-project.json");
    let meta = metadata("game.json", &hash(game));
    assert_eq!(s.execute(21, 0, &meta).unwrap(), b"game.json");
    assert!(s.execute(22, 0, b"tampered").is_err());
    assert_eq!(s.execute(9, 0, &[]).unwrap(), demo);
    s.execute(22, 0, game).unwrap();
    let saved = s.execute(4, 0, &[]).unwrap();
    assert_ne!(s.execute(9, 0, &[]).unwrap(), demo);
    assert!(s.execute(22, 0, game).is_err());
    s.execute(21, 0, &metadata("game.slb", &hash(game)))
        .unwrap();
    assert!(s.execute(22, 0, game).is_err());
    s.execute(15, 0, &[]).unwrap();
    assert_eq!(s.execute(4, 0, &[]).unwrap(), saved);
    // Valid small media manifest/fixture: no assets, still a standalone SLB envelope.
    let manifest=json!({"format":"storyloom-media-v1","project":{"format":"storyloom-project-v2","title":"Bundle","activeFile":"main.loom","files":[{"name":"main.loom","source":"scene start|room\nsay A|Bundled media\nend"}]},"blobs":[],"assets":[]}).to_string();
    let mut bundle = b"SLB1".to_vec();
    bundle.extend((manifest.len() as u32).to_be_bytes());
    bundle.extend(manifest.bytes());
    let meta = metadata("game.slb", &hash(&bundle));
    assert_eq!(s.execute(21, 0, &meta).unwrap(), b"game.slb");
    s.execute(11, 0, &[]).unwrap();
    s.execute(12, 0, b"wrong").unwrap();
    assert!(s.execute(13, 0, &[]).is_err());
    assert_eq!(s.execute(4, 0, &[]).unwrap(), saved);
    s.execute(15, 0, &[]).unwrap();
    s.execute(21, 0, &meta).unwrap();
    s.execute(11, 0, &[]).unwrap();
    s.execute(12, 0, &bundle).unwrap();
    s.execute(13, 0, &[]).unwrap();
    assert_eq!(s.execute(4, 0, &[]).unwrap(), saved);
    assert_eq!(scene(&mut s, 14, 0, &[])["text"], "Bundled media");
}
#[test]
fn profile_gallery_replay_isolated_and_survives_checkpoint_import() {
    let source = "scene start|room\nsay A|Hello\ngo memory\nscene memory|room\nset unlock_m|yes\nsay A|Memory\ngo home\nscene home|room\nsay A|Home\nend";
    let project = serde_json::json!({"format":"storyloom-project-v1","title":"Game","source":source,"gallery":[{"id":"m","title":"Memory","description":"Recall","background":"room","unlock":"unlock_m","scene":"memory"}]});
    let mut s = Session::default();
    let start = scene(&mut s, 7, 0, project.to_string().as_bytes());
    assert_eq!(start["gallery"][0]["unlocked"], false);
    let old = s.execute(4, 0, &[]).unwrap();
    assert!(s.execute(25, 0, &[]).is_err());
    assert_eq!(scene(&mut s, 1, 0, &[])["gallery"][0]["unlocked"], true);
    scene(&mut s, 1, 0, &[]);
    let save = s.execute(4, 0, &[]).unwrap();
    let profile = s.execute(23, 0, &[]).unwrap();
    let mem = scene(&mut s, 25, 0, &[]);
    assert_eq!(mem["text"], "Memory");
    assert_eq!(mem["replaying"], true);
    assert_eq!(mem["canRollback"], false);
    for op in [
        0, 4, 5, 6, 7, 11, 12, 13, 14, 15, 16, 17, 21, 22, 23, 24, 25,
    ] {
        assert!(s.execute(op, 0, &[]).is_err(), "{op}");
    }
    assert!(s.execute(3, 0, &[]).is_err());
    assert_eq!(scene(&mut s, 1, 0, &[])["text"], "Home");
    assert_eq!(s.execute(4, 0, &[]).unwrap(), save);
    assert_eq!(s.execute(23, 0, &[]).unwrap(), profile);
    scene(&mut s, 25, 0, &[]);
    assert_eq!(scene(&mut s, 26, 0, &[])["text"], "Home");
    let earlier = scene(&mut s, 5, 0, &old);
    assert_eq!(earlier["read"], true);
    assert_eq!(earlier["gallery"][0]["unlocked"], true);
    assert_eq!(s.execute(23, 0, &[]).unwrap(), profile);
    let mut s2 = Session::default();
    let state = scene(&mut s2, 5, 0, &save);
    assert_eq!(state["profileScope"], start["profileScope"]);
    assert_eq!(
        scene(&mut s2, 24, 0, &profile)["gallery"][0]["unlocked"],
        true
    );
    assert_eq!(scene(&mut s2, 6, 0, &[])["read"], true);
    assert!(s2.execute(24, 0, b"bad").is_err());
}
