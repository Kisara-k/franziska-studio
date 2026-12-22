//! A scripted model for automated tests. It runs the tool loop the way the library does,
//! against the real tool host, and is never offered as a connected model.

use super::model::{Model, wire};
use agent_kit::models::{
    Answer, AnswerRequest, Error, ProviderId, Resolved, Result, RunEvent, RunOutcome, RunRequest,
    Stop, Usage,
};
use async_trait::async_trait;
use serde_json::{Value, json};
use std::collections::VecDeque;
use std::sync::Mutex;

/// One model turn: some words, and the tools it then asks for.
#[derive(Default)]
pub struct Step {
    pub text: String,
    pub calls: Vec<(String, Value)>,
}

#[derive(Default)]
pub struct ScriptedModel {
    pub script: Mutex<VecDeque<Result<Step>>>,
    /// What the model was sent at each turn.
    pub requests: Mutex<Vec<Vec<Value>>>,
    pub tools_seen: Mutex<Vec<usize>>,
    /// The task each request was for.
    pub tasks: Mutex<Vec<String>>,
    /// When set, the model waits for cancellation instead of answering.
    pub hang: bool,
    /// Shown before a scripted failure, for a connection that breaks in the middle of a reply.
    pub said_before_failing: &'static str,
}

impl ScriptedModel {
    pub fn replying(steps: Vec<Result<Step>>) -> Self {
        ScriptedModel {
            script: Mutex::new(steps.into()),
            ..Default::default()
        }
    }
    pub fn text(text: &str) -> Result<Step> {
        Ok(Step {
            text: text.to_string(),
            calls: vec![],
        })
    }
    pub fn call(name: &str, arguments: Value) -> Result<Step> {
        Ok(Step {
            text: String::new(),
            calls: vec![(name.to_string(), arguments)],
        })
    }

    fn next(&self) -> Result<Step> {
        self.script
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or_else(|| Self::text("(no scripted reply)"))
    }

    fn resolved() -> Resolved {
        Resolved {
            preset: "standard".into(),
            provider: ProviderId::Ollama,
            model: "scripted".into(),
            reasoning: None,
        }
    }
}

/// Delivers text in two pieces so that streaming paths are exercised.
fn deliver(text: &str, out: &dyn Fn(&str)) {
    let middle = text.char_indices().nth(text.chars().count() / 2);
    match middle {
        Some((at, _)) if at > 0 => {
            out(&text[..at]);
            out(&text[at..]);
        }
        _ if !text.is_empty() => out(text),
        _ => {}
    }
}

#[async_trait]
impl Model for ScriptedModel {
    async fn answer(&self, task: &str, req: AnswerRequest) -> Result<Answer> {
        self.tasks.lock().unwrap().push(task.to_string());
        self.requests
            .lock()
            .unwrap()
            .push(wire(&req.system, &req.messages));
        self.tools_seen.lock().unwrap().push(0);
        let step = self.next()?;
        if let Some(sink) = &req.on_text {
            deliver(&step.text, &|piece| sink(piece));
        }
        Ok(Answer {
            text: step.text,
            structured: None,
            usage: Usage::default(),
            resolved: Self::resolved(),
        })
    }

    async fn run(&self, task: &str, req: RunRequest) -> Result<RunOutcome> {
        let emit = |event| {
            if let Some(sink) = &req.on_event {
                sink(event);
            }
        };
        let mut messages = wire(&req.system, &req.messages);
        let tools = req.tools.tools().len();
        let mut text = String::new();
        let mut steps = 0;
        let stop = loop {
            if req.cancel.is_cancelled() {
                break Stop::Cancelled;
            }
            if steps >= req.limits.max_steps {
                break Stop::StepLimit;
            }
            steps += 1;
            self.tasks.lock().unwrap().push(task.to_string());
            self.requests.lock().unwrap().push(messages.clone());
            self.tools_seen.lock().unwrap().push(tools);
            if self.hang {
                emit(RunEvent::Text("partial ".into()));
                req.cancel.cancelled().await;
                break Stop::Cancelled;
            }
            let next = self.next();
            if next.is_err() && !self.said_before_failing.is_empty() {
                emit(RunEvent::Text(self.said_before_failing.into()));
            }
            let step = next?;
            if !step.text.is_empty() {
                if !text.is_empty() {
                    text.push_str("\n\n");
                    emit(RunEvent::Text("\n\n".into()));
                }
                text.push_str(&step.text);
                deliver(&step.text, &|piece| emit(RunEvent::Text(piece.to_string())));
            }
            if step.calls.is_empty() {
                break Stop::Done;
            }
            messages.push(json!({ "role": "assistant", "content": null }));
            for (name, args) in step.calls {
                if req.cancel.is_cancelled() {
                    break;
                }
                emit(RunEvent::ToolStarted {
                    name: name.clone(),
                    args: args.clone(),
                });
                let (tools, called) = (req.tools.clone(), name.clone());
                let result = tokio::spawn(async move { tools.call(&called, args).await })
                    .await
                    .map_err(|e| Error::Provider(e.to_string()))?;
                emit(RunEvent::ToolFinished {
                    name,
                    is_error: result.is_error,
                });
                messages.push(json!({ "role": "tool", "content": result.content }));
            }
        };
        Ok(RunOutcome {
            text,
            structured: None,
            stop,
            steps,
            usage: Usage::default(),
            resolved: Self::resolved(),
        })
    }

    fn available(&self, _task: &str) -> std::result::Result<String, String> {
        Ok("scripted".into())
    }

    async fn ui(&self, _cmd: &str, _args: Value) -> Result<Value> {
        Err(Error::Config(
            "The scripted model has no Models page.".into(),
        ))
    }
}
