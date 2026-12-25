use serde_json::json;
use sha2::{Digest, Sha256};
use storyloom_project::MediaBundle;

fn digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn wave(tag: u8) -> Vec<u8> {
    let payload = 1024 * 1024;
    let mut bytes = Vec::new();
    bytes.extend(b"RIFF");
    bytes.extend(((payload + 36) as u32).to_le_bytes());
    bytes.extend(b"WAVEfmt ");
    bytes.extend(16_u32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(22050_u32.to_le_bytes());
    bytes.extend(44100_u32.to_le_bytes());
    bytes.extend(2_u16.to_le_bytes());
    bytes.extend(16_u16.to_le_bytes());
    bytes.extend(b"data");
    bytes.extend((payload as u32).to_le_bytes());
    bytes.resize(44 + payload, tag);
    bytes
}
fn manifest(blobs: &[Vec<u8>]) -> serde_json::Value {
    json!({
        "format":"storyloom-media-v1",
        "project":{"format":"storyloom-project-v2","title":"Library","activeFile":"start.loom",
            "files":[{"name":"start.loom","source":"scene start|room\nend"}]},
        "blobs":blobs.iter().map(|b|json!({"sha256":digest(b),"size":b.len()})).collect::<Vec<_>>(),
        "assets":blobs.iter().enumerate().map(|(i,b)|json!({"kind":"audio","id":format!("track{i}"),"pose":"","sha256":digest(b)})).collect::<Vec<_>>()
    })
}
fn pack(m: &serde_json::Value, blobs: &[Vec<u8>]) -> Vec<u8> {
    let m = m.to_string();
    let mut out = b"SLB1".to_vec();
    out.extend((m.len() as u32).to_be_bytes());
    out.extend(m.as_bytes());
    for b in blobs {
        out.extend(b);
    }
    out
}
#[test]
fn library_over_four_mib_deduplicates_and_preserves_revision() {
    let blobs: Vec<_> = (0..17).map(wave).collect();
    let mut m = manifest(&blobs);
    m["assets"]
        .as_array_mut()
        .unwrap()
        .push(json!({"kind":"audio","id":"alias","pose":"","sha256":digest(&blobs[0])}));
    let bytes = pack(&m, &blobs);
    assert!(bytes.len() > 16 * 1024 * 1024);
    let bundle = MediaBundle::parse(&bytes).unwrap();
    assert_eq!(bundle.project().title, "Library");
    assert_eq!(bundle.project().assets.len(), 18);
    assert_eq!(
        bundle.project().assets[0].bytes().as_ptr(),
        bundle.project().assets[1].bytes().as_ptr()
    );
    assert_eq!(
        bundle.project().assets[0].wave_info().unwrap().sample_rate,
        22050
    );
    assert_eq!(bundle.revision(), digest(m.to_string().as_bytes()));
}
#[test]
fn rejects_corruption_invalid_metadata_and_extra_bytes() {
    let blobs = vec![wave(1)];
    let m = manifest(&blobs);
    let bytes = pack(&m, &blobs);
    for end in [0, 4, 7, 8, bytes.len() - 1] {
        assert!(MediaBundle::parse(&bytes[..end]).is_err());
    }
    let mut corrupted = bytes.clone();
    *corrupted.last_mut().unwrap() ^= 1;
    assert!(MediaBundle::parse(&corrupted).is_err());
    let mut extra = bytes.clone();
    extra.push(0);
    assert!(MediaBundle::parse(&extra).is_err());
    let mut changed = m.clone();
    changed["assets"][0]["id"] = json!("../secret");
    assert!(MediaBundle::parse(&pack(&changed, &blobs)).is_err());
    let mut changed = m.clone();
    changed["assets"][0]["sha256"] = json!("a".repeat(64));
    assert!(MediaBundle::parse(&pack(&changed, &blobs)).is_err());
    let mut changed = m.clone();
    changed["blobs"][0]["size"] = json!(0);
    assert!(MediaBundle::parse(&pack(&changed, &blobs)).is_err());
    let mut changed = m.clone();
    changed["assets"]
        .as_array_mut()
        .unwrap()
        .push(m["assets"][0].clone());
    assert!(MediaBundle::parse(&pack(&changed, &blobs)).is_err());
    let mut changed = m.clone();
    changed["blobs"]
        .as_array_mut()
        .unwrap()
        .push(m["blobs"][0].clone());
    assert!(MediaBundle::parse(&pack(&changed, &[wave(1), wave(1)])).is_err());
}

#[test]
fn checkpoint_binds_exact_bundle_without_media_bytes() {
    use storyloom_project::MediaCheckpoint;
    let blobs = vec![wave(1)];
    let m = manifest(&blobs);
    let bundle = MediaBundle::parse(&pack(&m, &blobs)).unwrap();
    let saved = MediaCheckpoint::new(&bundle, "SL1:0123456789abcdef:aABC").unwrap();
    let text = saved.json();
    assert!(text.len() < 256);
    let parsed = MediaCheckpoint::parse(&text).unwrap();
    assert_eq!(parsed, saved);
    assert_eq!(
        parsed.save_for(bundle.revision()).unwrap(),
        "SL1:0123456789abcdef:aABC"
    );
    assert!(parsed.save_for(&"0".repeat(64)).is_err());
    assert!(MediaCheckpoint::new(&bundle, "invalid").is_err());
}

fn png(width: u32, height: u32) -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, width, height);
    encoder.set_color(png::ColorType::Grayscale);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().unwrap();
    writer
        .write_image_data(&vec![42; (width * height) as usize])
        .unwrap();
    drop(writer);
    out
}
#[test]
fn images_are_bounded_and_available_for_lazy_rendering() {
    let blobs = vec![png(1, 1)];
    let mut m = manifest(&blobs);
    m["assets"][0]["kind"] = json!("background");
    let b = MediaBundle::parse(&pack(&m, &blobs))
        .unwrap()
        .into_project();
    assert_eq!(b.assets[0].decode().unwrap().rgba, [42, 42, 42, 255]);
    m["assets"][0]["kind"] = json!("sprite");
    m["assets"][0]["pose"] = json!("happy");
    assert!(MediaBundle::parse(&pack(&m, &blobs)).is_ok());
    m["assets"][0]["pose"] = json!("");
    assert!(MediaBundle::parse(&pack(&m, &blobs)).is_err());
    m["assets"][0]["kind"] = json!("background");
    m["assets"][0]["pose"] = json!("wrong");
    assert!(MediaBundle::parse(&pack(&m, &blobs)).is_err());
    m["assets"][0]["kind"] = json!("unknown");
    assert!(MediaBundle::parse(&pack(&m, &blobs)).is_err());
    for bytes in [png(2049, 1), png(1, 2049), b"not png".to_vec()] {
        let blobs = vec![bytes];
        let mut m = manifest(&blobs);
        m["assets"][0]["kind"] = json!("background");
        assert!(MediaBundle::parse(&pack(&m, &blobs)).is_err());
    }
    let blobs = vec![b"bad wave".to_vec()];
    assert!(MediaBundle::parse(&pack(&manifest(&blobs), &blobs)).is_err());
}
#[test]
fn manifest_bounds_versions_and_required_fields() {
    let blobs = vec![wave(1)];
    let m = manifest(&blobs);
    assert!(MediaBundle::parse(&vec![0; storyloom_project::BUNDLE_LIMIT + 1]).is_err());
    for size in [0, 1024 * 1024 + 1] {
        let mut bytes = b"SLB1".to_vec();
        bytes.extend((size as u32).to_be_bytes());
        assert!(MediaBundle::parse(&bytes).is_err());
    }
    assert!(MediaBundle::parse(b"SLB1\x00\x00\x00\x01{").is_err());
    for (key, value) in [
        ("format", json!("old")),
        ("project", json!(null)),
        ("assets", json!(null)),
        ("blobs", json!(null)),
        ("blobs", json!(vec![json!({}); 4097])),
    ] {
        let mut bad = m.clone();
        bad[key] = value;
        assert!(MediaBundle::parse(&pack(&bad, &blobs)).is_err(), "{key}");
    }
    let mut bad = m.clone();
    bad["project"]["format"] = json!("storyloom-project-v3");
    assert!(MediaBundle::parse(&pack(&bad, &blobs)).is_err());
    let mut bad = m.clone();
    bad["assets"] = json!([]);
    assert!(MediaBundle::parse(&pack(&bad, &blobs)).is_err());
    for h in ["short".to_string(), "z".repeat(64), "A".repeat(64)] {
        let mut bad = m.clone();
        bad["blobs"][0]["sha256"] = json!(h);
        assert!(MediaBundle::parse(&pack(&bad, &blobs)).is_err());
    }
    for size in [json!(null), json!(64 * 1024 * 1024 + 1)] {
        let mut bad = m.clone();
        bad["blobs"][0]["size"] = size;
        assert!(MediaBundle::parse(&pack(&bad, &blobs)).is_err());
    }
    let mut bad = m.clone();
    bad["project"]["files"] = json!([]);
    assert!(MediaBundle::parse(&pack(&bad, &blobs)).is_err());
    use storyloom_project::MediaCheckpoint;
    for cp in [
        json!({"format":"other"}),
        json!({"format":"storyloom-media-checkpoint-v1","revision":"bad","save":"SL1:0123456789abcdef:"}),
        json!({"format":"storyloom-media-checkpoint-v1","revision":"a".repeat(64),"save":"bad"}),
    ] {
        assert!(MediaCheckpoint::parse(&cp.to_string()).is_err());
    }
}

#[test]
fn open_rejects_directory_and_invalid_file() {
    let dir = std::env::temp_dir().join(format!("storyloom-media-open-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    assert!(MediaBundle::open(&dir).is_err());
    let file = dir.join("invalid.slb");
    std::fs::write(&file, b"invalid").unwrap();
    assert!(MediaBundle::open(&file).is_err());
    std::fs::remove_file(file).unwrap();
    std::fs::remove_dir(dir).unwrap();
}
