//! The application core: the one authority over state. Everything reaches it through `ops`.

use crate::agent::provider::ChatProvider;
use crate::profile::Profile;
use crate::secrets::SecretStore;
use rusqlite::Connection;
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard};
use tokio_util::sync::CancellationToken;

#[derive(Debug, Clone, Serialize)]
pub struct OpError {
    pub code: String,
    pub message: String,
}

impl OpError {
    pub fn new(code: &str, message: impl Into<String>) -> Self {
        OpError {
            code: code.to_string(),
            message: message.into(),
        }
    }
    pub fn invalid(message: impl Into<String>) -> Self {
        Self::new("invalid_input", message)
    }
    pub fn not_found(what: &str) -> Self {
        Self::new("not_found", format!("{what} was not found"))
    }
    pub fn conflict(message: impl Into<String>) -> Self {
        Self::new("conflict", message)
    }
    pub fn internal(message: impl Into<String>) -> Self {
        Self::new("internal", message)
    }
}

impl From<rusqlite::Error> for OpError {
    fn from(e: rusqlite::Error) -> Self {
        match e {
            rusqlite::Error::QueryReturnedNoRows => OpError::not_found("The record"),
            other => OpError::internal(other.to_string()),
        }
    }
}

pub type OpResult = Result<Value, OpError>;

/// A response the agent is producing right now. Owned by the core so that no view can stop
/// it by closing; views read it through `agent.status` and the delta events.
#[derive(Clone)]
pub struct ActiveTurn {
    pub message_id: String,
    pub text: Arc<Mutex<String>>,
    pub cancel: CancellationToken,
}

type Emitter = Box<dyn Fn(&str, &Value) + Send + Sync>;

pub struct Core {
    pub profile: Profile,
    db: Mutex<Connection>,
    emitter: Emitter,
    pub secrets: Box<dyn SecretStore>,
    pub turns: Mutex<HashMap<String, ActiveTurn>>,
    pub presentation: Mutex<crate::presentation::State>,
    /// Replaces the configured provider; used by tests only.
    pub provider_override: Mutex<Option<Arc<dyn ChatProvider>>>,
    pub approvals: Mutex<HashMap<String, tokio::sync::oneshot::Sender<bool>>>,
    pub jobs: Mutex<Vec<crate::jobs::Job>>,
    pub voice: crate::voice::VoiceState,
    pub scheduler_wake: tokio::sync::Notify,
    /// Why a shortcut's key combination could not be registered, by shortcut id.
    pub hotkey_errors: Mutex<HashMap<String, String>>,
    /// Extra instruction for the next reply in a conversation, set by a triggered interaction.
    pub turn_notes: Mutex<HashMap<String, String>>,
    /// The embedding model, loaded on first use when it is installed.
    pub embedder: Mutex<Option<Arc<dyn crate::embed::Embedder>>>,
    pub embed_installing: std::sync::atomic::AtomicBool,
    /// Background learning from conversations: whether it runs, and how it last went.
    pub learning: crate::learn::State,
    /// Whether an enabled automation rule waits for something the user does. When set, a
    /// successful change wakes the scheduler so the rule runs at once.
    pub event_rules: std::sync::atomic::AtomicBool,
    /// What the last few replies were given, in memory only. See `trace`.
    pub traces: Mutex<std::collections::VecDeque<crate::trace::Trace>>,
    /// The line about Endroll kept for the prompt, and the program runner a test set.
    pub endroll: crate::ext::endroll::State,
    /// Connections to the user's other applications.
    pub apps: crate::ext::apps::State,
}

impl Core {
    pub fn new(
        profile: Profile,
        db: Connection,
        secrets: Box<dyn SecretStore>,
        emitter: Emitter,
    ) -> Arc<Core> {
        Arc::new(Core {
            profile,
            db: Mutex::new(db),
            emitter,
            secrets,
            turns: Mutex::new(HashMap::new()),
            presentation: Mutex::new(crate::presentation::State::default()),
            provider_override: Mutex::new(None),
            approvals: Mutex::new(HashMap::new()),
            jobs: Mutex::new(Vec::new()),
            voice: Default::default(),
            scheduler_wake: tokio::sync::Notify::new(),
            hotkey_errors: Mutex::new(HashMap::new()),
            turn_notes: Mutex::new(HashMap::new()),
            embedder: Mutex::new(None),
            embed_installing: Default::default(),
            learning: Default::default(),
            event_rules: Default::default(),
            traces: Default::default(),
            endroll: Default::default(),
            apps: Default::default(),
        })
    }

    pub fn db(&self) -> MutexGuard<'_, Connection> {
        self.db.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// Makes the scheduler look at its deadlines again after one of them changed.
    pub fn wake_scheduler(&self) {
        self.scheduler_wake.notify_one();
    }

    /// Publishes a state-change event. Call only after the change is committed.
    pub fn emit(&self, topic: &str, payload: Value) {
        (self.emitter)(topic, &payload);
    }
}

pub fn now() -> String {
    chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}

pub fn new_id() -> String {
    uuid::Uuid::new_v4().simple().to_string()
}

pub fn parse<T: serde::de::DeserializeOwned>(input: Value) -> Result<T, OpError> {
    serde_json::from_value(input).map_err(|e| OpError::invalid(e.to_string()))
}

#[cfg(test)]
pub mod testing {
    use super::*;
    use crate::secrets::MemoryStore;

    pub type Events = Arc<Mutex<Vec<(String, Value)>>>;

    /// A core on an in-memory database in a temporary profile, recording its events.
    pub fn core() -> (Arc<Core>, Events, tempfile::TempDir) {
        let dir = tempfile::tempdir().unwrap();
        let profile = Profile::open("test", dir.path()).unwrap();
        let events: Events = Arc::new(Mutex::new(Vec::new()));
        let sink = events.clone();
        let core = Core::new(
            profile,
            crate::store::open_in_memory(),
            Box::new(MemoryStore::default()),
            Box::new(move |topic, payload| {
                sink.lock()
                    .unwrap()
                    .push((topic.to_string(), payload.clone()));
            }),
        );
        (core, events, dir)
    }
}
