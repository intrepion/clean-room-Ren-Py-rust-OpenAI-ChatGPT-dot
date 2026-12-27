pub mod proto {
    connectrpc::include_generated!();
}

use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use std::{path::Path, sync::Mutex, time::Duration};
use storyloom_core::{Engine, Story};
use storyloom_project::{Checkpoint, FILE_LIMIT};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoreError {
    Invalid,
    Missing,
    Conflict,
    Full,
    Database,
}
type Result<T> = std::result::Result<T, StoreError>;
impl From<rusqlite::Error> for StoreError {
    fn from(_: rusqlite::Error) -> Self {
        Self::Database
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub slot: String,
    pub revision: u64,
    pub checkpoint_json: String,
}
pub struct Store {
    db: Mutex<Connection>,
}
const MAX_SLOTS: i64 = 64;
fn slot_valid(slot: &str) -> bool {
    !slot.is_empty()
        && slot.len() <= 64
        && slot
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}
fn validate_checkpoint(json: &str) -> Result<()> {
    if json.len() > FILE_LIMIT {
        return Err(StoreError::Invalid);
    }
    let cp = Checkpoint::parse(json).map_err(|_| StoreError::Invalid)?;
    let story = Story::parse(&cp.source).map_err(|_| StoreError::Invalid)?;
    Engine::load(story, &cp.save).map_err(|_| StoreError::Invalid)?;
    Ok(())
}
impl Store {
    pub fn open(path: &Path) -> Result<Self> {
        Self::from_connection(Connection::open(path)?)
    }
    pub fn memory() -> Result<Self> {
        Self::from_connection(Connection::open_in_memory()?)
    }
    fn from_connection(db: Connection) -> Result<Self> {
        db.busy_timeout(Duration::from_secs(5))?;
        db.execute_batch(
            "CREATE TABLE IF NOT EXISTS checkpoints (
          slot TEXT PRIMARY KEY NOT NULL, revision INTEGER NOT NULL CHECK(revision > 0),
          checkpoint_json TEXT NOT NULL
        ) STRICT;",
        )?;
        Ok(Self { db: Mutex::new(db) })
    }
    pub fn get(&self, slot: &str) -> Result<Record> {
        if !slot_valid(slot) {
            return Err(StoreError::Invalid);
        }
        let db = self.db.lock().map_err(|_| StoreError::Database)?;
        db.query_row(
            "SELECT revision, checkpoint_json FROM checkpoints WHERE slot=?1",
            [slot],
            |row| {
                Ok(Record {
                    slot: slot.into(),
                    revision: row.get::<_, i64>(0)? as u64,
                    checkpoint_json: row.get(1)?,
                })
            },
        )
        .optional()?
        .ok_or(StoreError::Missing)
    }
    pub fn put(&self, slot: &str, expected: u64, json: &str) -> Result<Record> {
        if !slot_valid(slot) || expected >= i64::MAX as u64 {
            return Err(StoreError::Invalid);
        }
        validate_checkpoint(json)?;
        let mut db = self.db.lock().map_err(|_| StoreError::Database)?;
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let current: Option<i64> = tx
            .query_row(
                "SELECT revision FROM checkpoints WHERE slot=?1",
                [slot],
                |row| row.get(0),
            )
            .optional()?;
        if current.unwrap_or(0) != expected as i64 {
            return Err(StoreError::Conflict);
        }
        if current.is_none() {
            let count: i64 =
                tx.query_row("SELECT COUNT(*) FROM checkpoints", [], |row| row.get(0))?;
            if count >= MAX_SLOTS {
                return Err(StoreError::Full);
            }
        }
        let revision = expected + 1;
        tx.execute("INSERT INTO checkpoints(slot,revision,checkpoint_json) VALUES (?1,?2,?3) ON CONFLICT(slot) DO UPDATE SET revision=excluded.revision,checkpoint_json=excluded.checkpoint_json",params![slot,revision as i64,json])?;
        tx.commit()?;
        Ok(Record {
            slot: slot.into(),
            revision,
            checkpoint_json: json.into(),
        })
    }
}

use connectrpc::{ConnectError, RequestContext, Response, ServiceRequest, ServiceResult};
use proto::storyloom::sync::v1::{CheckpointRecord, CheckpointService, GetRequest, PutRequest};
use std::sync::Arc;

pub struct SyncService {
    store: Arc<Store>,
    token: String,
}
impl SyncService {
    pub fn new(store: Store, token: String) -> Result<Self> {
        if token.len() != 64 || !token.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(StoreError::Invalid);
        }
        Ok(Self {
            store: Arc::new(store),
            token,
        })
    }
    fn authorize(&self, ctx: &RequestContext) -> std::result::Result<(), ConnectError> {
        let provided = ctx
            .headers()
            .get("authorization")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "))
            .unwrap_or("");
        if provided.len() != self.token.len()
            || provided
                .bytes()
                .zip(self.token.bytes())
                .fold(0u8, |all, (a, b)| all | (a ^ b))
                != 0
        {
            return Err(ConnectError::unauthenticated(
                "valid local sync token required",
            ));
        }
        Ok(())
    }
    pub fn router(self) -> axum::Router {
        let rpc = connectrpc::Router::new().add_service(Arc::new(self));
        axum::Router::new()
            .route("/health", axum::routing::get(|| async { "OK" }))
            .fallback_service(
                rpc.into_axum_service().with_limits(
                    connectrpc::Limits::default()
                        .with_max_message_size(2 * FILE_LIMIT + 4096)
                        .with_max_request_body_size(2 * FILE_LIMIT + 4096),
                ),
            )
    }
}
fn rpc_error(e: StoreError) -> ConnectError {
    match e {
        StoreError::Invalid => {
            ConnectError::invalid_argument("invalid slot, revision or checkpoint")
        }
        StoreError::Missing => ConnectError::not_found("checkpoint not found"),
        StoreError::Conflict => ConnectError::aborted("checkpoint revision conflict"),
        StoreError::Full => ConnectError::resource_exhausted("checkpoint slot limit reached"),
        StoreError::Database => ConnectError::internal("database operation failed"),
    }
}
fn response(record: Record) -> ServiceResult<CheckpointRecord> {
    Response::ok(CheckpointRecord {
        slot: record.slot,
        revision: record.revision,
        checkpoint_json: record.checkpoint_json,
        ..Default::default()
    })
}
impl CheckpointService for SyncService {
    async fn get<'a>(
        &'a self,
        ctx: RequestContext,
        request: ServiceRequest<'_, GetRequest>,
    ) -> ServiceResult<impl connectrpc::Encodable<CheckpointRecord> + Send + use<'a>> {
        self.authorize(&ctx)?;
        let store = self.store.clone();
        let slot = request.slot.to_owned();
        let record = tokio::task::spawn_blocking(move || store.get(&slot))
            .await
            .map_err(|_| rpc_error(StoreError::Database))?
            .map_err(rpc_error)?;
        response(record)
    }
    async fn put<'a>(
        &'a self,
        ctx: RequestContext,
        request: ServiceRequest<'_, PutRequest>,
    ) -> ServiceResult<impl connectrpc::Encodable<CheckpointRecord> + Send + use<'a>> {
        self.authorize(&ctx)?;
        let store = self.store.clone();
        let slot = request.slot.to_owned();
        let revision = request.expected_revision;
        let json = request.checkpoint_json.to_owned();
        let record = tokio::task::spawn_blocking(move || store.put(&slot, revision, &json))
            .await
            .map_err(|_| rpc_error(StoreError::Database))?
            .map_err(rpc_error)?;
        response(record)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn damaged_database_and_poisoned_mutex_are_safe_errors() {
        let store = Store::memory().unwrap();
        let source = "scene start|room\nend";
        let engine = Engine::new(Story::parse(source).unwrap()).unwrap();
        let saved = Checkpoint {
            title: None,
            gallery: Vec::new(),
            source: source.into(),
            save: engine.save(),
            assets: vec![],
        }
        .json();
        store
            .db
            .lock()
            .unwrap()
            .execute("DROP TABLE checkpoints", [])
            .unwrap();
        assert_eq!(store.get("one"), Err(StoreError::Database));
        assert_eq!(store.put("one", 0, &saved), Err(StoreError::Database));
        let _ = std::panic::catch_unwind(|| {
            let _guard = store.db.lock().unwrap();
            panic!("synthetic interrupted writer");
        });
        assert_eq!(store.get("one"), Err(StoreError::Database));
        assert_eq!(store.put("one", 0, &saved), Err(StoreError::Database));
    }
}
