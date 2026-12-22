//! Models: providers, presets, tasks, `answer` and `run`.
//! Contract: `docs/INTERFACES.md` section 2. Public items here are frozen; bodies are the models worker's.
use std::path::PathBuf;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio_util::sync::CancellationToken;

use crate::ToolHost;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("No model is chosen for {0}.")]
    NoModel(String),
    #[error("{0}")]
    NotConnected(String),
    #[error("{0}")]
    Unsuitable(String),
    #[error("{0}")]
    Provider(String),
    #[error("Cancelled.")]
    Cancelled,
    #[error("The model took too long.")]
    Timeout,
    #[error("{0}")]
    Conflict(String),
    #[error("{0}")]
    Config(String),
}

impl Error {
    pub fn kind(&self) -> &'static str {
        match self {
            Error::NoModel(_) => "no_model",
            Error::NotConnected(_) => "not_connected",
            Error::Unsuitable(_) => "unsuitable",
            Error::Provider(_) => "provider",
            Error::Cancelled => "cancelled",
            Error::Timeout => "timeout",
            Error::Conflict(_) => "conflict",
            Error::Config(_) => "config",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProviderId {
    Claude,
    Openrouter,
    Ollama,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Need {
    Tools,
    Schema,
    WebSearch,
}

/// What a task runs on right now.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Resolved {
    pub preset: String,
    pub provider: ProviderId,
    pub model: String,
    pub reasoning: Option<String>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Usage {
    pub input_tokens: u64,
    pub output_tokens: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Limits {
    pub max_steps: u32,
    pub max_seconds: u64,
    pub max_output_tokens: Option<u32>,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_steps: 24,
            max_seconds: 600,
            max_output_tokens: None,
        }
    }
}

/// Where keys live. The real one is Windows Credential Manager; tests inject one in memory.
/// `account` is the provider id (`openrouter`).
pub trait SecretStore: Send + Sync {
    fn get(&self, account: &str) -> Result<Option<String>>;
    fn set(&self, account: &str, value: &str) -> Result<()>;
    fn delete(&self, account: &str) -> Result<()>;
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TaskSpec {
    /// `<app>.<task>`, for example `engram.assistant`.
    pub id: String,
    pub name: String,
    pub description: String,
    /// Preset id the task uses until the user changes it: `quick`, `standard` or `deep`.
    pub starts_at: String,
    pub needs: Vec<Need>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    User,
    Assistant,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Message {
    pub role: Role,
    pub content: String,
}

pub type TextSink = Arc<dyn Fn(&str) + Send + Sync>;
pub type EventSink = Arc<dyn Fn(RunEvent) + Send + Sync>;

#[derive(Clone, Default)]
pub struct AnswerRequest {
    pub system: String,
    pub messages: Vec<Message>,
    pub schema: Option<Value>,
    /// One-time preset instead of the task's own.
    pub preset: Option<String>,
    pub limits: Limits,
    pub cancel: CancellationToken,
    pub on_text: Option<TextSink>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Answer {
    pub text: String,
    pub structured: Option<Value>,
    pub usage: Usage,
    pub resolved: Resolved,
}

#[derive(Clone)]
pub struct RunRequest {
    pub system: String,
    pub messages: Vec<Message>,
    pub tools: Arc<dyn ToolHost>,
    pub web_search: bool,
    pub schema: Option<Value>,
    pub preset: Option<String>,
    pub limits: Limits,
    pub cancel: CancellationToken,
    pub on_event: Option<EventSink>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum RunEvent {
    Text(String),
    ToolStarted {
        name: String,
        args: Value,
    },
    ToolFinished {
        name: String,
        is_error: bool,
    },
    /// A question sent to the web, shown to the user.
    WebQuery(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stop {
    Done,
    StepLimit,
    TimeLimit,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RunOutcome {
    pub text: String,
    pub structured: Option<Value>,
    pub stop: Stop,
    pub steps: u32,
    pub usage: Usage,
    pub resolved: Resolved,
}

/// Wraps text read from outside (mail, pages, source documents) so the model treats it as content.
pub fn quote_untrusted(_label: &str, _text: &str) -> String {
    String::new()
}

#[allow(dead_code)]
pub struct Models {
    app: String,
    dir: PathBuf,
    secrets: Arc<dyn SecretStore>,
}

fn not_built<T>() -> Result<T> {
    Err(Error::Config("not built yet".into()))
}

impl Models {
    /// The shared folder and Windows Credential Manager.
    pub fn open(_app: &str) -> Result<Self> {
        not_built()
    }

    /// A given folder (`<dir>/models/models.json`) and secret store. Tests use this.
    pub fn with(app: &str, dir: PathBuf, secrets: Arc<dyn SecretStore>) -> Result<Self> {
        Ok(Self {
            app: app.to_string(),
            dir,
            secrets,
        })
    }

    /// Idempotent. Adds or updates this app's tasks and keeps the user's preset choice.
    pub fn register_tasks(&self, _tasks: &[TaskSpec]) -> Result<()> {
        not_built()
    }

    pub fn resolve(&self, _task: &str, _preset_override: Option<&str>) -> Result<Resolved> {
        not_built()
    }

    /// One question, one answer. No tools.
    pub async fn answer(&self, _task: &str, _req: AnswerRequest) -> Result<Answer> {
        not_built()
    }

    /// An agent: the model uses tools until done or a limit is reached.
    pub async fn run(&self, _task: &str, _req: RunRequest) -> Result<RunOutcome> {
        not_built()
    }

    /// The Models page's commands, `docs/INTERFACES.md` section 2.4.
    pub async fn ui(&self, _cmd: &str, _args: Value) -> Result<Value> {
        not_built()
    }
}
