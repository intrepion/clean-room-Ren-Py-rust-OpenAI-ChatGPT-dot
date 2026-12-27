use axum::{
    body::{Body, to_bytes},
    http::Request,
};
use serde_json::{Value, json};
use storyloom_core::{Engine, Story};
use storyloom_project::Checkpoint;
use storyloom_sync::{Store, SyncService};
use tower::ServiceExt;
const TOKEN: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
async fn call(app: axum::Router, method: &str, body: Value, token: Option<&str>) -> (u16, Value) {
    let mut req = Request::builder()
        .method("POST")
        .uri(format!("/storyloom.sync.v1.CheckpointService/{method}"))
        .header("content-type", "application/json")
        .header("connect-protocol-version", "1");
    if let Some(t) = token {
        req = req.header("authorization", format!("Bearer {t}"));
    }
    let response = app
        .oneshot(req.body(Body::from(body.to_string())).unwrap())
        .await
        .unwrap();
    let status = response.status().as_u16();
    let payload = to_bytes(
        response.into_body(),
        2 * storyloom_project::FILE_LIMIT + 4096,
    )
    .await
    .unwrap();
    (status, serde_json::from_slice(&payload).unwrap())
}
#[tokio::test]
async fn real_connect_service_requires_token_and_checks_revisions() {
    let app = SyncService::new(Store::memory().unwrap(), TOKEN.into())
        .unwrap()
        .router();
    let source = "scene start|room\nsay A|hello\nend";
    let engine = Engine::new(Story::parse(source).unwrap()).unwrap();
    let checkpoint = Checkpoint {
        title: None,
        gallery: Vec::new(),
        source: source.into(),
        save: engine.save(),
        assets: vec![],
    }
    .json();
    let (status, error) = call(app.clone(), "Get", json!({"slot":"demo"}), None).await;
    assert_eq!(status, 401);
    assert_eq!(error["code"], "unauthenticated");
    let (status, _) = call(app.clone(), "Get", json!({"slot":"demo"}), Some(TOKEN)).await;
    assert_eq!(status, 404);
    let write = json!({"slot":"demo","expectedRevision":"0","checkpointJson":checkpoint});
    let (status, record) = call(app.clone(), "Put", write.clone(), Some(TOKEN)).await;
    assert_eq!(status, 200);
    assert_eq!(record["revision"], "1");
    assert_eq!(record["checkpointJson"], checkpoint);
    let (status, error) = call(app.clone(), "Put", write, Some(TOKEN)).await;
    assert_eq!(status, 409);
    assert_eq!(error["code"], "aborted");
    let (status, error) = call(
        app.clone(),
        "Put",
        json!({"slot":"demo","expectedRevision":"1","checkpointJson":"{}"}),
        Some(TOKEN),
    )
    .await;
    assert_eq!(status, 400);
    assert_eq!(error["code"], "invalid_argument");
    let (_, read) = call(app, "Get", json!({"slot":"demo"}), Some(TOKEN)).await;
    assert_eq!(read, record);
}

#[tokio::test]
async fn invalid_token_and_full_slots_have_bounded_errors() {
    assert!(SyncService::new(Store::memory().unwrap(), "short".into()).is_err());
    assert!(SyncService::new(Store::memory().unwrap(), "z".repeat(64)).is_err());
    let store = Store::memory().unwrap();
    let source = "scene start|room\nend";
    let engine = Engine::new(Story::parse(source).unwrap()).unwrap();
    let checkpoint = Checkpoint {
        title: None,
        gallery: Vec::new(),
        source: source.into(),
        save: engine.save(),
        assets: vec![],
    }
    .json();
    for i in 0..64 {
        store.put(&format!("slot-{i}"), 0, &checkpoint).unwrap();
    }
    let app = SyncService::new(store, TOKEN.into()).unwrap().router();
    let wrong = "b".repeat(64);
    let (status, _) = call(app.clone(), "Get", json!({"slot":"slot-0"}), Some(&wrong)).await;
    assert_eq!(status, 401);
    let (_, error) = call(app.clone(), "Get", json!({"slot":"../"}), Some(TOKEN)).await;
    assert_eq!(error["code"], "invalid_argument");
    let (_, error) = call(
        app.clone(),
        "Put",
        json!({"slot":"overflow","checkpointJson":checkpoint}),
        Some(TOKEN),
    )
    .await;
    assert_eq!(error["code"], "resource_exhausted");
    let response = app
        .oneshot(
            Request::builder()
                .uri("/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), 200);
    assert_eq!(to_bytes(response.into_body(), 16).await.unwrap(), "OK");
}

#[tokio::test]
async fn database_failure_is_not_leaked_and_unauthenticated_put_is_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("sync.sqlite");
    let store = Store::open(&path).unwrap();
    let other = rusqlite::Connection::open(path).unwrap();
    other.execute("DROP TABLE checkpoints", []).unwrap();
    let app = SyncService::new(store, TOKEN.into()).unwrap().router();
    let (status, error) = call(app.clone(), "Get", json!({"slot":"one"}), Some(TOKEN)).await;
    assert_eq!(status, 500);
    assert_eq!(error["message"], "database operation failed");
    let (_, error) = call(
        app,
        "Put",
        json!({"slot":"one","checkpointJson":"{}"}),
        None,
    )
    .await;
    assert_eq!(error["code"], "unauthenticated");
}

#[tokio::test]
async fn long_checkpoint_roundtrip() {
    let app = SyncService::new(Store::memory().unwrap(), TOKEN.into())
        .unwrap()
        .router();
    let source = format!(
        "scene start|room\nsay A|hello\ngo start\n#{}",
        "x".repeat(235_000)
    );
    let mut engine = Engine::new(Story::parse(&source).unwrap()).unwrap();
    for _ in 0..4096 {
        engine.apply(storyloom_core::Action::Advance).unwrap();
    }
    let checkpoint = Checkpoint {
        title: None,
        gallery: Vec::new(),
        source,
        save: engine.save(),
        assets: vec![],
    }
    .json();
    let (status, record) = call(
        app.clone(),
        "Put",
        json!({"slot":"long","expectedRevision":"0","checkpointJson":checkpoint}),
        Some(TOKEN),
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(record["checkpointJson"], checkpoint);
    let (status, read) = call(app, "Get", json!({"slot":"long"}), Some(TOKEN)).await;
    assert_eq!(status, 200);
    assert_eq!(read, record);
}
