//! The one boundary to a model: the shared `agent-kit` library, which runs each of the
//! character's tasks on the preset the owner chose for it (R20). Nothing here names a
//! provider or a model.

use crate::core::Core;
use agent_kit::models::{
    Answer, AnswerRequest, Error, Message, Models, Need, Result, Role, RunOutcome, RunRequest,
    TaskSpec,
};
use async_trait::async_trait;
use serde_json::{Value, json};
use std::sync::Arc;

/// Talking with the user: replies, prompted replies, rules that speak and the preview.
pub const CHAT: &str = "franziska.chat";
/// Background learning from conversations and the journal.
pub const REMEMBER: &str = "franziska.remember";

const APP: &str = "franziska";

/// The character's AI tasks, as the Models page lists them.
pub fn tasks() -> Vec<TaskSpec> {
    let task = |id: &str, name: &str, description: &str, starts_at: &str, needs| TaskSpec {
        id: id.into(),
        name: name.into(),
        description: description.into(),
        starts_at: starts_at.into(),
        needs,
    };
    vec![
        task(
            CHAT,
            "Chat",
            "Talks with you and uses her tools",
            "standard",
            vec![Need::Tools],
        ),
        task(
            REMEMBER,
            "Remember",
            "Saves what is worth keeping after a conversation",
            "quick",
            vec![Need::Schema],
        ),
    ]
}

#[async_trait]
pub trait Model: Send + Sync {
    /// One question, one answer, no tools.
    async fn answer(&self, task: &str, req: AnswerRequest) -> Result<Answer>;
    /// A reply that may use tools, until done or a limit.
    async fn run(&self, task: &str, req: RunRequest) -> Result<RunOutcome>;
    /// The name of the model the task runs on, or why it cannot run, in plain words.
    /// Makes no network call.
    fn available(&self, task: &str) -> std::result::Result<String, String>;
    /// The Models page's commands.
    async fn ui(&self, cmd: &str, args: Value) -> Result<Value>;
}

/// The real implementation, over the folder the owner's applications share.
pub struct Library(Models);

#[async_trait]
impl Model for Library {
    async fn answer(&self, task: &str, req: AnswerRequest) -> Result<Answer> {
        self.0.answer(task, req).await
    }
    async fn run(&self, task: &str, req: RunRequest) -> Result<RunOutcome> {
        self.0.run(task, req).await
    }
    fn available(&self, task: &str) -> std::result::Result<String, String> {
        self.0
            .resolve(task, None)
            .map(|r| r.model)
            .map_err(|e| e.to_string())
    }
    async fn ui(&self, cmd: &str, args: Value) -> Result<Value> {
        self.0.ui(cmd, args).await
    }
}

/// Adds the character's tasks to the shared list, keeping the presets chosen for them.
/// Called once at start. A shared file that cannot be read is reported and left alone.
#[cfg(not(test))]
pub fn register() {
    if let Err(e) = Models::open(APP).and_then(|m| m.register_tasks(&tasks())) {
        eprintln!("could not register the model tasks: {e}");
    }
}

#[cfg(test)]
pub fn register() {}

/// What this core's tasks run on.
pub fn of(core: &Core) -> Result<Arc<dyn Model>> {
    if let Some(model) = core.model_override.lock().unwrap().clone() {
        return Ok(model);
    }
    default(core)
}

#[cfg(not(test))]
fn default(_core: &Core) -> Result<Arc<dyn Model>> {
    Ok(Arc::new(Library(Models::open(APP)?)))
}

/// Tests never touch the real shared folder or credential store: without a model of their
/// own they get the library on a folder inside their profile, where nothing is chosen.
#[cfg(test)]
fn default(core: &Core) -> Result<Arc<dyn Model>> {
    let models = test_models(core.profile.dir.join("shared"))?;
    models.register_tasks(&tasks())?;
    Ok(Arc::new(Library(models)))
}

#[cfg(test)]
pub fn test_models(folder: std::path::PathBuf) -> Result<Models> {
    #[derive(Default)]
    struct Keys(std::sync::Mutex<std::collections::HashMap<String, String>>);
    impl agent_kit::models::SecretStore for Keys {
        fn get(&self, account: &str) -> Result<Option<String>> {
            Ok(self.0.lock().unwrap().get(account).cloned())
        }
        fn set(&self, account: &str, value: &str) -> Result<()> {
            self.0.lock().unwrap().insert(account.into(), value.into());
            Ok(())
        }
        fn delete(&self, account: &str) -> Result<()> {
            self.0.lock().unwrap().remove(account);
            Ok(())
        }
    }
    Models::with(APP, folder, Arc::new(Keys::default()))
}

/// The error code the interface knows. A model that is not chosen or cannot be reached is
/// "unavailable"; one that answered with a refusal or nonsense is an error of its own.
pub fn code(error: &Error) -> &'static str {
    match error.kind() {
        "no_model" | "not_connected" | "timeout" => "provider_unavailable",
        "cancelled" => "cancelled",
        _ => "provider_error",
    }
}

/// The instructions and messages as one list, for the look into a reply.
pub fn wire(system: &str, messages: &[Message]) -> Vec<Value> {
    let mut out = vec![json!({ "role": "system", "content": system })];
    out.extend(messages.iter().map(|m| {
        let role = match m.role {
            Role::User => "user",
            Role::Assistant => "assistant",
        };
        json!({ "role": role, "content": m.content })
    }));
    out
}
