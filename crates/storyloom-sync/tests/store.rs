use storyloom_core::{Action, Engine, Story};
use storyloom_project::Checkpoint;
use storyloom_sync::{Store, StoreError};

fn checkpoint(advance: bool) -> String {
    let source = "scene start|room\nsay A|One\nsay A|Two\nend";
    let mut engine = Engine::new(Story::parse(source).unwrap()).unwrap();
    if advance {
        engine.apply(Action::Advance).unwrap();
    }
    Checkpoint {
        title: None,
        gallery: Vec::new(),
        source: source.into(),
        save: engine.save(),
        assets: vec![],
    }
    .json()
}
#[test]
fn revision_conflicts_and_invalid_writes_preserve_exact_bytes() {
    let db = Store::memory().unwrap();
    assert_eq!(db.get("slot"), Err(StoreError::Missing));
    let one = checkpoint(false);
    let two = checkpoint(true);
    assert_eq!(db.put("slot", 1, &one), Err(StoreError::Conflict));
    let record = db.put("slot", 0, &one).unwrap();
    assert_eq!(record.revision, 1);
    assert_eq!(record.checkpoint_json, one);
    assert_eq!(db.put("slot", 0, &two), Err(StoreError::Conflict));
    assert!(matches!(db.put("slot", 1, "{}"), Err(StoreError::Invalid)));
    assert_eq!(db.get("slot").unwrap(), record);
    let changed = db.put("slot", 1, &two).unwrap();
    assert_eq!(changed.revision, 2);
    assert_eq!(db.get("slot").unwrap(), changed);
    assert_eq!(db.put("../oops", 0, &one), Err(StoreError::Invalid));
    assert_eq!(db.get(""), Err(StoreError::Invalid));
    assert_eq!(db.put("slot", u64::MAX, &one), Err(StoreError::Invalid));
}
#[test]
fn atomically_reopen_and_concurrent_writers() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("sync.sqlite");
    let initial = checkpoint(false);
    let first = Store::open(&file).unwrap();
    first.put("one", 0, &initial).unwrap();
    drop(first);
    let a = Store::open(&file).unwrap();
    let b = Store::open(&file).unwrap();
    assert_eq!(a.get("one").unwrap().checkpoint_json, initial);
    let barrier = std::sync::Arc::new(std::sync::Barrier::new(2));
    let left = barrier.clone();
    let t = std::thread::spawn(move || {
        left.wait();
        a.put("one", 1, &checkpoint(true))
    });
    barrier.wait();
    let other = b.put("one", 1, &checkpoint(false));
    let results = [t.join().unwrap(), other];
    assert_eq!(results.iter().filter(|r| r.is_ok()).count(), 1);
    assert_eq!(
        results
            .iter()
            .filter(|r| **r == Err(StoreError::Conflict))
            .count(),
        1
    );
    assert_eq!(b.get("one").unwrap().revision, 2);
}

#[test]
fn bounded_slot_and_payload_limits() {
    let db = Store::memory().unwrap();
    let good = checkpoint(false);
    assert_eq!(db.put(&"x".repeat(65), 0, &good), Err(StoreError::Invalid));
    assert_eq!(
        db.put("slot", 0, &"x".repeat(storyloom_project::FILE_LIMIT + 1)),
        Err(StoreError::Invalid)
    );
    let invalid_source =
        serde_json::json!({"source":"broken","save":"SL1:0000000000000000:"}).to_string();
    assert_eq!(db.put("slot", 0, &invalid_source), Err(StoreError::Invalid));
    let stale =
        serde_json::json!({"source":"scene start|room\nend","save":"SL1:0000000000000000:"})
            .to_string();
    assert_eq!(db.put("slot", 0, &stale), Err(StoreError::Invalid));
    for i in 0..64 {
        db.put(&format!("slot-{i}"), 0, &good).unwrap();
    }
    assert_eq!(db.put("overflow", 0, &good), Err(StoreError::Full));
    assert_eq!(db.put("slot-0", 1, &good).unwrap().revision, 2);
    let dir = tempfile::tempdir().unwrap();
    assert!(matches!(Store::open(dir.path()), Err(StoreError::Database)));
}
