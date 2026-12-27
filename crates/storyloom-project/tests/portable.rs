use base64::prelude::*;
use serde_json::{Value, json};
use storyloom_project::{Checkpoint, Project, read_text};
fn png_data(color: png::ColorType, bytes: &[u8]) -> String {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, 1, 1);
    encoder.set_color(color);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(bytes).unwrap();
    drop(writer);
    BASE64_STANDARD.encode(out)
}
fn entry(kind: &str, id: &str, pose: &str, data: &str) -> Value {
    json!({"kind":kind,"id":id,"pose":pose,"data":data})
}
fn project(assets: Value) -> Value {
    json!({"format":"storyloom-project-v3","title":"Demo","activeFile":"start.loom","files":[{"name":"start.loom","source":"scene start|harbor\nsay A|Hi\ngo next\n"},{"name":"next.loom","source":"scene next|tower\nend"}],"assets":assets})
}
fn parse(p: &Value) -> Project {
    Project::parse(&p.to_string()).unwrap()
}
#[test]
fn file_order_versions_and_exact_asset_roundtrip() {
    let p = project(json!([
        entry(
            "sprite",
            "mira",
            "neutral",
            &png_data(png::ColorType::Rgba, &[1, 2, 3, 4])
        ),
        entry(
            "background",
            "harbor",
            "",
            &png_data(png::ColorType::Rgb, &[5, 6, 7])
        )
    ]));
    let parsed = parse(&p);
    assert!(parsed.source.contains("go next\n\nscene"));
    assert_eq!(parsed.assets[0].key(), "background|harbor|");
    assert_eq!(parsed.assets[0].decode().unwrap().rgba, [5, 6, 7, 255]);
    assert_eq!(parsed.assets[1].decode().unwrap().rgba, [1, 2, 3, 4]);
    let cp = Checkpoint {
        title: None,
        gallery: Vec::new(),
        source: parsed.source.clone(),
        save: "SL1:0123456789abcdef:aABC".into(),
        assets: parsed.assets.clone(),
    };
    assert_eq!(Checkpoint::parse(&cp.json()).unwrap(), cp);
    let legacy =
        parse(&json!({"format":"storyloom-project-v1","title":"Old","source":"legacy\r\ntext"}));
    assert_eq!(legacy.source, "legacy\r\ntext");
    assert!(legacy.assets.is_empty());
    let mut v2 = p.clone();
    v2["format"] = json!("storyloom-project-v2");
    assert!(parse(&v2).assets.is_empty());
    assert!(
        Checkpoint::parse("{\"source\":\"abc\",\"save\":\"SL1:0123456789abcdef:\"}")
            .unwrap()
            .assets
            .is_empty()
    );
    for (color, data, expected) in [
        (png::ColorType::Grayscale, vec![8], vec![8, 8, 8, 255]),
        (
            png::ColorType::GrayscaleAlpha,
            vec![9, 10],
            vec![9, 9, 9, 10],
        ),
    ] {
        let p = parse(&project(json!([entry(
            "background",
            "bg",
            "",
            &png_data(color, &data)
        )])));
        assert_eq!(p.assets[0].decode().unwrap().rgba, expected);
    }
}
#[test]
fn reject_invalid_structures_and_assets() {
    let p = project(json!([]));
    for (key, value) in [
        ("format", json!("unknown")),
        ("title", json!("x".repeat(121))),
        ("activeFile", json!("missing.loom")),
        ("files", json!([])),
        ("files", json!([{"name":"../bad.loom","source":"x"}])),
        (
            "files",
            json!([{"name":"start.loom","source":"x"},{"name":"START.loom","source":"y"}]),
        ),
        (
            "files",
            json!([{"name":"start.loom","source":"x".repeat(storyloom_project::SOURCE_LIMIT+1)}]),
        ),
        ("assets", json!({})),
    ] {
        let mut changed = p.clone();
        changed[key] = value;
        assert!(Project::parse(&changed.to_string()).is_err());
    }
    let png = png_data(png::ColorType::Rgba, &[1, 2, 3, 4]);
    let valid = entry("background", "harbor", "", &png);
    for one in [
        entry("external", "harbor", "", &png),
        entry("background", "../bad", "", &png),
        entry("background", "harbor", "pose", &png),
        entry("sprite", "mira", "", &png),
        entry("background", "harbor", "", "invalid!"),
        entry(
            "background",
            "harbor",
            "",
            &BASE64_STANDARD.encode(b"not a png"),
        ),
        entry("background", "harbor", "", &"A".repeat(400000)),
    ] {
        assert!(Project::parse(&project(json!([one])).to_string()).is_err());
    }
    assert!(Project::parse(&project(json!([valid.clone(), valid.clone()])).to_string()).is_err());
    assert!(Project::parse(&project(json!(vec![valid; 17])).to_string()).is_err());
    assert!(Project::parse("bad").is_err());
    assert!(Project::parse("{}").is_err());
    assert!(Project::parse(&" ".repeat(storyloom_project::FILE_LIMIT + 1)).is_err());
    for token in [
        "bad",
        "SL1:0123456789abcdef:z",
        "SL1:0123456789ABCDEF:a",
        "SL1:abc:a",
        "SL1:0123456789abcdef:a:b",
    ] {
        assert!(Checkpoint::parse(&json!({"source":"x","save":token}).to_string()).is_err());
    }
    assert!(
        Checkpoint::parse(
            &json!({"format":"bad","source":"x","save":"SL1:0123456789abcdef:"}).to_string()
        )
        .is_err()
    );
}
#[test]
fn bounded_file_read() {
    let p = std::env::temp_dir().join(format!("storyloom-project-{}.txt", std::process::id()));
    std::fs::write(&p, "x".repeat(16)).unwrap();
    assert_eq!(read_text(&p, 16).unwrap(), "x".repeat(16));
    assert!(read_text(&p, 15).is_err());
    std::fs::write(&p, [0xff]).unwrap();
    assert!(read_text(&p, 16).is_err());
    std::fs::remove_file(&p).unwrap();
    assert!(read_text(&p, 16).is_err());
}

#[test]
fn rejects_all_png_header_and_decoder_failures() {
    let generated = png_data(png::ColorType::Rgba, &[1, 2, 3, 4]);
    let bytes = BASE64_STANDARD.decode(&generated).unwrap();
    for (index, value) in [
        (0, 0),
        (8, 1),
        (12, b'B'),
        (16, 1),
        (20, 1),
        (19, 0),
        (23, 0),
        (29, 0),
    ] {
        let mut b = bytes.clone();
        b[index] = value;
        let p = project(json!([entry(
            "background",
            "bg",
            "",
            &BASE64_STANDARD.encode(b)
        )]));
        assert!(
            Project::parse(&p.to_string()).is_err(),
            "modified byte {index}"
        );
    }
    let mut broken = bytes.clone();
    broken.truncate(36);
    assert!(
        Project::parse(
            &project(json!([entry(
                "background",
                "bg",
                "",
                &BASE64_STANDARD.encode(broken)
            )]))
            .to_string()
        )
        .is_err()
    );
    let mut too_big = vec![0; 256 * 1024 + 1];
    too_big[..bytes.len()].copy_from_slice(&bytes);
    assert!(
        Project::parse(
            &project(json!([entry(
                "background",
                "bg",
                "",
                &BASE64_STANDARD.encode(too_big)
            )]))
            .to_string()
        )
        .is_err()
    );
    let mut apng = Vec::new();
    let mut encoder = png::Encoder::new(&mut apng, 1, 1);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_animated(2, 0).unwrap();
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(&[1, 2, 3, 4]).unwrap();
    writer.write_image_data(&[5, 6, 7, 8]).unwrap();
    drop(writer);
    assert!(
        Project::parse(
            &project(json!([entry(
                "background",
                "bg",
                "",
                &BASE64_STANDARD.encode(apng)
            )]))
            .to_string()
        )
        .is_err()
    );
}
#[test]
fn rejects_missing_fields_and_limits_without_executing_source() {
    let p = project(json!([]));
    for key in ["format", "title", "files", "activeFile"] {
        let mut changed = p.clone();
        changed.as_object_mut().unwrap().remove(key);
        assert!(Project::parse(&changed.to_string()).is_err());
    }
    for file in [
        json!({"source":"x"}),
        json!({"name":"start.loom"}),
        json!({"name":"wrong.ext","source":"x"}),
        json!({"name":".loom","source":"x"}),
        json!({"name":"start?file.loom","source":"x"}),
        json!({"name":format!("{}.loom","a".repeat(61)),"source":"x"}),
    ] {
        let mut changed = p.clone();
        changed["files"] = json!([file]);
        assert!(Project::parse(&changed.to_string()).is_err());
    }
    let mut changed = p.clone();
    changed["files"] = json!(vec![json!({"name":"start.loom","source":"x"}); 33]);
    assert!(Project::parse(&changed.to_string()).is_err());
    assert!(Project::parse("{\"format\":\"storyloom-project-v1\",\"title\":\"x\"}").is_err());
    for input in [
        "bad".into(),
        "{}".into(),
        json!({"format":3,"source":"x","save":"SL1:0123456789abcdef:"}).to_string(),
        json!({"source":"x"}).to_string(),
        json!({"source":"x".repeat(storyloom_project::SOURCE_LIMIT+1),"save":"SL1:0123456789abcdef:"}).to_string(),
        json!({"source":"x","save":format!("SL1:0123456789abcdef:{}","a".repeat(storyloom_core::MAX_ACTIONS + 1))})
            .to_string(),
        json!({"source":"x","save":"SL2:0123456789abcdef:"}).to_string(),
        json!({"source":"x","save":"SL1:0123456789abcdef:","assets":null}).to_string(),
    ] {
        assert!(Checkpoint::parse(&input).is_err(), "{input}");
    }
    let data = png_data(png::ColorType::Rgba, &[1, 2, 3, 4]);
    for key in ["kind", "id", "pose", "data"] {
        let mut asset = entry("background", "harbor", "", &data);
        asset.as_object_mut().unwrap().remove(key);
        assert!(Project::parse(&project(json!([asset])).to_string()).is_err());
    }
    let long = "a".repeat(65);
    assert!(
        Project::parse(&project(json!([entry("background", &long, "", &data)])).to_string())
            .is_err()
    );
    assert!(
        Project::parse(
            &project(json!([entry("sprite", "mira-one", "pose_two", &data)])).to_string()
        )
        .is_ok()
    );
    // Generate large but bounded compressed PNGs; each fits individually, three exceed total.
    let mut rng = 1_u64;
    let raw: Vec<u8> = (0..245 * 245 * 4)
        .map(|_| {
            rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
            (rng >> 32) as u8
        })
        .collect();
    let mut bytes = Vec::new();
    let mut enc = png::Encoder::new(&mut bytes, 245, 245);
    enc.set_color(png::ColorType::Rgba);
    let mut writer = enc.write_header().unwrap();
    writer.write_image_data(&raw).unwrap();
    drop(writer);
    assert!(bytes.len() < 256 * 1024 && bytes.len() > 512 * 1024 / 3);
    let large = BASE64_STANDARD.encode(bytes);
    assert!(
        Project::parse(
            &project(json!([
                entry("background", "one", "", &large),
                entry("background", "two", "", &large),
                entry("background", "three", "", &large)
            ]))
            .to_string()
        )
        .is_err()
    );
}

#[test]
fn bounded_dimensions_and_truncated_idat() {
    for (w, h) in [(2049, 1), (1, 2049)] {
        let mut bytes = Vec::new();
        let encoder = png::Encoder::new(&mut bytes, w, h);
        drop(encoder.write_header().unwrap());
        let p = project(json!([entry(
            "background",
            "bg",
            "",
            &BASE64_STANDARD.encode(bytes)
        )]));
        assert!(
            Project::parse(&p.to_string())
                .unwrap_err()
                .contains("dimensions exceed")
        );
    }
    let mut bytes = BASE64_STANDARD
        .decode(png_data(png::ColorType::Rgba, &[1, 2, 3, 4]))
        .unwrap();
    bytes.truncate(bytes.len() - 18);
    assert!(
        Project::parse(
            &project(json!([entry(
                "background",
                "bg",
                "",
                &BASE64_STANDARD.encode(bytes)
            )]))
            .to_string()
        )
        .is_err()
    );
}

#[test]
fn larger_project_and_checkpoint_limits_are_consistent() {
    let files = (0..128)
        .map(|i| {
            json!({
                "name": format!("chapter-{i}.loom"),
                "source": format!("# chapter {i}\n{}", "x".repeat(1400))
            })
        })
        .collect::<Vec<_>>();
    let mut p = json!({"format":"storyloom-project-v3","title":"Long novel","activeFile":"chapter-0.loom","files":files,"assets":[]});
    let source = Project::parse(&p.to_string()).unwrap().source;
    assert!(source.len() > 128 * 1024);
    p["files"]
        .as_array_mut()
        .unwrap()
        .push(json!({"name":"extra.loom","source":"x"}));
    assert!(Project::parse(&p.to_string()).is_err());
    let source = format!(
        "scene start|room\nsay A|Again\ngo start\n#{}",
        "x".repeat(200_000)
    );
    let story = storyloom_core::Story::parse(&source).unwrap();
    let mut engine = storyloom_core::Engine::new(story.clone()).unwrap();
    for _ in 0..4000 {
        engine.apply(storyloom_core::Action::Advance).unwrap();
    }
    let cp = Checkpoint {
        title: None,
        gallery: Vec::new(),
        source,
        save: engine.save(),
        assets: vec![],
    };
    let restored = Checkpoint::parse(&cp.json()).unwrap();
    assert_eq!(restored, cp);
    assert_eq!(
        storyloom_core::Engine::load(story, &restored.save)
            .unwrap()
            .save(),
        cp.save
    );
}

fn wave() -> Vec<u8> {
    // Original test-only silent PCM frame; no music or external asset.
    let mut b = b"RIFF".to_vec();
    b.extend(38u32.to_le_bytes());
    b.extend(b"WAVEfmt ");
    b.extend(16u32.to_le_bytes());
    b.extend(1u16.to_le_bytes());
    b.extend(1u16.to_le_bytes());
    b.extend(22050u32.to_le_bytes());
    b.extend(44100u32.to_le_bytes());
    b.extend(2u16.to_le_bytes());
    b.extend(16u16.to_le_bytes());
    b.extend(b"data");
    b.extend(2u32.to_le_bytes());
    b.extend(0i16.to_le_bytes());
    b
}

#[test]
fn portable_pcm_audio_is_bounded_and_roundtrips() {
    let bytes = wave();
    let media = entry("audio", "theme", "", &BASE64_STANDARD.encode(&bytes));
    let p = Project::parse(&project(json!([media])).to_string()).unwrap();
    assert_eq!(p.assets[0].key(), "audio|theme|");
    assert_eq!(p.assets[0].bytes(), bytes);
    let info = p.assets[0].wave_info().unwrap();
    assert_eq!(info.channels, 1);
    assert_eq!(info.sample_rate, 22050);
    let cp = Checkpoint {
        title: None,
        gallery: Vec::new(),
        source: p.source,
        save: "SL1:0123456789abcdef:".into(),
        assets: p.assets,
    };
    assert_eq!(Checkpoint::parse(&cp.json()).unwrap(), cp);
}

#[test]
fn malformed_wav_headers_lengths_metadata_and_budgets_rejected() {
    let valid = wave();
    let reject = |bytes: &[u8]| {
        let a = entry("audio", "a", "", &BASE64_STANDARD.encode(bytes));
        assert!(Project::parse(&project(json!([a])).to_string()).is_err());
    };
    reject(&valid[..10]);
    for offset in [0, 8, 4, 16, 20, 34, 36, 22, 24, 32, 28, 40] {
        let mut bad = valid.clone();
        bad[offset] = 0xff;
        reject(&bad);
    }
    let mut bad_rate = valid.clone();
    bad_rate[24..28].copy_from_slice(&0u32.to_le_bytes());
    reject(&bad_rate);
    let mut empty = valid[..44].to_vec();
    empty[4..8].copy_from_slice(&36u32.to_le_bytes());
    empty[40..44].copy_from_slice(&0u32.to_le_bytes());
    reject(&empty);
    let mut odd = valid[..45].to_vec();
    odd[4..8].copy_from_slice(&37u32.to_le_bytes());
    odd[40..44].copy_from_slice(&1u32.to_le_bytes());
    reject(&odd);
    let data = BASE64_STANDARD.encode(&valid);
    assert!(
        Project::parse(&project(json!([entry("audio", "a", "bad", &data)])).to_string()).is_err()
    );
    let mut big = valid;
    big.resize(800_044, 0);
    let n = (big.len() - 8) as u32;
    big[4..8].copy_from_slice(&n.to_le_bytes());
    big[40..44].copy_from_slice(&800000u32.to_le_bytes());
    let data = BASE64_STANDARD.encode(&big);
    let list = (0..3)
        .map(|i| entry("audio", &format!("a{i}"), "", &data))
        .collect::<Vec<_>>();
    assert!(Project::parse(&project(json!(list)).to_string()).is_err());
    reject(&vec![0; 1_048_577]);
    reject(&vec![0; 1_048_580]);
    let img = png_data(png::ColorType::Rgba, &[1, 2, 3, 4]);
    let list = (0..17)
        .map(|i| entry("background", &format!("b{i}"), "", &img))
        .collect::<Vec<_>>();
    assert!(Project::parse(&project(json!(list)).to_string()).is_err());
    let p =
        Project::parse(&project(json!([entry("background", "a", "", &img)])).to_string()).unwrap();
    assert!(p.assets[0].wave_info().is_err());
    let list = (0..129)
        .map(|i| entry("audio", &format!("a{i}"), "", ""))
        .collect::<Vec<_>>();
    assert!(Project::parse(&project(json!(list)).to_string()).is_err());
}
