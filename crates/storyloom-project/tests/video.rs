use storyloom_project::VideoIndex;
const MOVIE: &[u8] = include_bytes!("../../../examples/video-fixture.avi");
#[test]
fn standard_mjpeg_video_index_is_bounded_and_seekable() {
    let index = VideoIndex::parse(MOVIE).unwrap();
    assert_eq!(
        (index.width, index.height, index.frame_count()),
        (160, 90, 24)
    );
    assert_eq!(index.duration_ms(), 2000);
    assert_eq!(index.interval_ms(), 83);
    assert_eq!(index.frame_at(0), 0);
    assert_eq!(index.frame_at(1000), 12);
    assert_eq!(index.frame_at(2000), 23);
    let first = index.frame(MOVIE, 0).unwrap();
    let last = index.frame(MOVIE, 23).unwrap();
    assert!(first.starts_with(&[0xff, 0xd8]));
    assert_ne!(first, last);
    assert!(index.frame(MOVIE, 24).is_none());
}
#[test]
fn rejects_invalid_or_truncated_containers() {
    for n in [0, 4, 11, 100, MOVIE.len() - 1] {
        assert!(VideoIndex::parse(&MOVIE[..n]).is_err());
    }
    let mut bad = MOVIE.to_vec();
    bad[8..12].copy_from_slice(b"WEBM");
    assert!(VideoIndex::parse(&bad).is_err());
    let mut bad = MOVIE.to_vec();
    let i = bad.windows(4).position(|x| x == b"MJPG").unwrap();
    bad[i..i + 4].copy_from_slice(b"H264");
    assert!(VideoIndex::parse(&bad).is_err());
}

#[test]
fn binary_media_bundle_contains_indexed_video_not_base64() {
    use serde_json::json;
    use sha2::{Digest, Sha256};
    let hash: String = Sha256::digest(MOVIE)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let manifest=json!({"format":"storyloom-media-v1","project":{"format":"storyloom-project-v2","title":"Video","activeFile":"s.loom","files":[{"name":"s.loom","source":"scene start|room\nvideo tide|poster|Caption|once\nsay A|See record\nend"}]},"blobs":[{"sha256":hash,"size":MOVIE.len()}],"assets":[{"kind":"video","id":"tide","pose":"","sha256":hash}]}).to_string();
    let mut bytes = b"SLB1".to_vec();
    bytes.extend((manifest.len() as u32).to_be_bytes());
    bytes.extend(manifest.as_bytes());
    bytes.extend(MOVIE);
    let bundle = storyloom_project::MediaBundle::parse(&bytes).unwrap();
    let video = &bundle.project().assets[0];
    assert_eq!(video.kind, "video");
    assert_eq!(video.video_info().unwrap().frame_count(), 24);
    assert_eq!(video.bytes(), MOVIE);
}

#[test]
fn video_info_rejects_non_video_asset() {
    let project=storyloom_project::Project::parse(r#"{"format":"storyloom-project-v3","title":"Sample","activeFile":"s.loom","files":[{"name":"s.loom","source":"scene start|room\nsay A|Hi\nend"}],"assets":[{"kind":"background","id":"chart","pose":"","data":"iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR4nGOYGWr8HwAEzQIhqMNeiAAAAABJRU5ErkJggg=="}]}"#).unwrap();
    assert!(project.assets[0].video_info().is_err());
}
