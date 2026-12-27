use serde_json::{Value, json};
use storyloom_core::{Action, Engine, Story};
use storyloom_project::{
    Checkpoint, GalleryEntry, Project,
    progress::{PROFILE_LIMIT, Progress, read_key},
};
const SOURCE: &str = "scene start|room\nsay A|Same\nsay A|Same\nchoice Go|memory\nchoice Stay|stay\nscene memory|room\nset unlock_m|yes\nsay A|Memory\nsay A|Again\ngo stay\nscene stay|room\nsay A|Home\nend";
fn engine() -> Engine {
    Engine::new(Story::parse(SOURCE).unwrap()).unwrap()
}
fn row() -> Value {
    json!({"id":"m","title":"A memory","description":"Remember","background":"room","unlock":"unlock_m","scene":"memory"})
}
fn gallery() -> Vec<GalleryEntry> {
    GalleryEntry::parse(Some(&json!([row()]))).unwrap()
}
fn progress() -> Progress {
    Progress::new("Game", SOURCE, &[], gallery())
}
fn advance(e: &mut Engine, p: &mut Progress, a: Action) {
    let read = read_key(e);
    e.apply(a).unwrap();
    p.record(read, e);
    p.after_replay_action(e).unwrap();
}
#[test]
fn gallery_schema_and_metadata_roundtrip() {
    assert!(GalleryEntry::parse(None).unwrap().is_empty());
    for invalid in [
        json!({}),
        json!(vec![row(); 65]),
        json!([row(), row()]),
        json!([null]),
    ] {
        assert!(GalleryEntry::parse(Some(&invalid)).is_err());
    }
    for (key, v) in [
        ("id", json!("bad id")),
        ("title", json!("")),
        ("title", json!("a".repeat(121))),
        ("description", json!("x".repeat(501))),
        ("background", json!("/")),
        ("unlock", json!("bad")),
        ("scene", json!("bad scene")),
        ("scene", json!(4)),
        ("title", json!(2)),
        ("description", json!(1)),
        ("background", json!(null)),
        ("unlock", json!(null)),
    ] {
        let mut r = row();
        r[key] = v;
        assert!(GalleryEntry::parse(Some(&json!([r]))).is_err(), "{key}");
    }
    let mut no_scene = row();
    no_scene.as_object_mut().unwrap().remove("scene");
    let rows = GalleryEntry::parse(Some(&json!([no_scene]))).unwrap();
    assert_eq!(rows[0].json(), no_scene);
    let raw =
        json!({"format":"storyloom-project-v1","title":"Game","source":SOURCE,"gallery":[row()]});
    let p = Project::parse(&raw.to_string()).unwrap();
    let cp = Checkpoint {
        title: Some(p.title),
        gallery: p.gallery,
        source: p.source,
        assets: p.assets,
        save: engine().save(),
    };
    assert_eq!(Checkpoint::parse(&cp.json()).unwrap(), cp);
    let mut raw: Value = serde_json::from_str(&cp.json()).unwrap();
    for v in [json!(7), json!("x".repeat(121))] {
        raw["title"] = v;
        assert!(Checkpoint::parse(&raw.to_string()).is_err());
    }
}
#[test]
fn isolated_exact_position_reads_replay_and_persistent_unlocks() {
    let mut e = engine();
    let mut p = progress();
    let start = e.save();
    assert!(!p.seen(&e));
    assert!(!p.can_rollback(&e));
    assert_eq!(p.gallery_json(), json!([{"unlocked":false}]));
    assert!(p.start_replay(0, &mut e).is_err());
    assert!(p.start_replay(3, &mut e).is_err());
    assert!(p.return_replay(&mut e).is_err());
    advance(&mut e, &mut p, Action::Advance);
    assert!(!p.seen(&e));
    assert!(p.can_rollback(&e));
    e.rollback().unwrap();
    assert!(p.seen(&e));
    advance(&mut e, &mut p, Action::Advance);
    advance(&mut e, &mut p, Action::Advance);
    assert!(!p.seen(&e));
    advance(&mut e, &mut p, Action::Choose(0));
    assert!(p.unlocked("m"));
    assert_eq!(p.gallery_json()[0]["title"], "A memory");
    let memory = e.save();
    advance(&mut e, &mut p, Action::Advance);
    advance(&mut e, &mut p, Action::Advance);
    let home = e.save();
    let data = p.json();
    let mut reopened = progress();
    reopened.restore(&data, &e).unwrap();
    assert_eq!(data, reopened.json());
    assert!(reopened.unlocked("m"));
    assert_eq!(reopened.gallery().len(), 1);
    reopened.start_replay(0, &mut e).unwrap();
    assert_eq!(e.save(), memory);
    assert!(!reopened.can_rollback(&e));
    assert!(reopened.start_replay(0, &mut e).is_err());
    assert!(reopened.restore(&data, &e).is_err());
    advance(&mut e, &mut reopened, Action::Advance);
    assert!(reopened.can_rollback(&e));
    assert!(reopened.replaying());
    advance(&mut e, &mut reopened, Action::Advance);
    assert!(!reopened.replaying());
    assert_eq!(e.save(), home);
    assert_eq!(reopened.json(), data);
    reopened.start_replay(0, &mut e).unwrap();
    reopened.return_replay(&mut e).unwrap();
    assert_eq!(e.save(), home);
    e.restart().unwrap();
    assert_eq!(e.save(), start);
    assert!(reopened.seen(&e));
    assert!(reopened.unlocked("m"));
    let wrong = Progress::new("Other", SOURCE, &[], gallery());
    assert_ne!(wrong.scope(), p.scope());
    let mut wrong = wrong;
    assert!(wrong.restore(&data, &e).is_err());
}
#[test]
fn profile_validates_all_records_and_bounds_atomically() {
    let mut e = engine();
    let mut p = progress();
    let start = e.save();
    advance(&mut e, &mut p, Action::Advance);
    advance(&mut e, &mut p, Action::Advance);
    advance(&mut e, &mut p, Action::Choose(0));
    let memory = e.save();
    advance(&mut e, &mut p, Action::Advance);
    advance(&mut e, &mut p, Action::Advance);
    let home = e.save();
    let raw = p.json();
    let value: Value = serde_json::from_str(&raw).unwrap();
    let mut test = progress();
    let pristine = test.json();
    let wrong = [
        ("format", json!("wrong")),
        ("scope", json!("wrong")),
        ("seen", json!({})),
        ("seen", json!(vec!["x"; 8193])),
        ("seen", json!([null])),
        ("seen", json!(["short"])),
        ("seen", json!(["Z".repeat(64)])),
        ("memories", json!(null)),
        ("memories", json!({"m":memory,"other":memory})),
        ("memories", json!({"other":memory})),
        ("memories", json!({"m":false})),
        ("memories", json!({"m":"bogus"})),
        ("memories", json!({"m":start})),
        ("memories", json!({"m":home})),
    ];
    for (key, val) in wrong {
        let mut invalid = value.clone();
        invalid[key] = val;
        assert!(
            test.restore(&invalid.to_string(), &e).is_err(),
            "{key}: {invalid}"
        );
        assert_eq!(test.json(), pristine);
    }
    assert!(test.restore("no JSON", &e).is_err());
    assert!(test.restore(&" ".repeat(PROFILE_LIMIT + 1), &e).is_err());
    let mut large = value;
    large["seen"] = json!((0..8192).map(|n| format!("{n:064x}")).collect::<Vec<_>>());
    test.restore(&large.to_string(), &e).unwrap();
    test.record(read_key(&e), &e);
    assert!(!test.seen(&e));
    large["seen"] = json!(["f".repeat(64)]);
    test.restore(&large.to_string(), &e).unwrap();
    assert!(!test.seen(&e));
    assert_eq!(
        serde_json::from_str::<Value>(&test.json()).unwrap()["seen"]
            .as_array()
            .unwrap()
            .len(),
        8192
    );
    let mut no_scene = row();
    no_scene.as_object_mut().unwrap().remove("scene");
    let mut p = Progress::new(
        "Game",
        SOURCE,
        &[],
        GalleryEntry::parse(Some(&json!([no_scene]))).unwrap(),
    );
    p.record(None, &e);
    assert!(p.unlocked("m"));
    let raw = p.json();
    p.restore(&raw, &e).unwrap();
    // A gallery whose scene criterion does not match may not capture this checkpoint.
    let mut other = progress();
    other.record(None, &e);
    assert!(!other.unlocked("m"));
}
