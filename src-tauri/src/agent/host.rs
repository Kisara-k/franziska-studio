//! What one reply gives the library: the character's tools, executed here whichever
//! provider asked, and the streamed words on their way to the interface.

use super::{
    MoodFilter, REPEAT_NOTE, REPEAT_NOTE_AT, REPEAT_STOP, REPEAT_STOP_AT, ToolCall, fingerprint,
    op_for_tool, run_tool_call,
};
use crate::core::{ActiveTurn, Core};
use crate::ops::Risk;
use crate::presentation;
use agent_kit::models::{EventSink, RunEvent};
use agent_kit::{ToolDef, ToolHost, ToolResult};
use async_trait::async_trait;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tokio_util::sync::CancellationToken;

pub(super) struct Host {
    pub core: Arc<Core>,
    pub thread_id: String,
    pub turn: ActiveTurn,
    /// As offered to this chat.
    pub tools: Vec<ToolDef>,
    /// Ends the run without the user having asked: a child of the reply's own token.
    pub stop: CancellationToken,
    /// A tool was called: the request must not be sent again.
    pub ran: AtomicBool,
    /// A call was asked for after the model was told to answer in words.
    pub gave_up: AtomicBool,
    /// Held over a whole call, so that calls run one at a time, as they always have.
    pub calls: tokio::sync::Mutex<Calls>,
}

#[derive(Default)]
pub(super) struct Calls {
    /// Failed calls of this reply by fingerprint; any success clears them.
    failed: HashMap<String, u32>,
    words_only: bool,
    count: u32,
    /// The fingerprint and id of the latest call that changes something.
    last_change: Option<(String, String)>,
}

impl Calls {
    /// The library gives no call ids. The same change asked for again, with no other change
    /// in between, is the same execution and returns the first result; anything else is new.
    fn id(&mut self, message_id: &str, print: &str, changes: bool) -> String {
        if let Some((last, id)) = &self.last_change
            && changes
            && last == print
        {
            return id.clone();
        }
        self.count += 1;
        let id = format!("{message_id}:{}", self.count);
        if changes {
            self.last_change = Some((print.to_string(), id.clone()));
        }
        id
    }
}

#[async_trait]
impl ToolHost for Host {
    fn tools(&self) -> Vec<ToolDef> {
        self.tools.clone()
    }

    async fn call(&self, name: &str, args: Value) -> ToolResult {
        let mut calls = self.calls.lock().await;
        if self.turn.cancel.is_cancelled() {
            return ToolResult::error("The request was stopped.");
        }
        if calls.words_only {
            self.gave_up.store(true, Ordering::SeqCst);
            self.stop.cancel();
            return ToolResult::error("Not run. The reply has ended.");
        }
        self.ran.store(true, Ordering::SeqCst);
        presentation::set(&self.core, Some("thinking"), None);
        let mut call = ToolCall {
            id: String::new(),
            name: name.to_string(),
            arguments: if args.is_null() {
                String::new()
            } else {
                args.to_string()
            },
        };
        let print = fingerprint(&call);
        let changes =
            op_for_tool(&self.core, &self.thread_id, name).is_some_and(|op| op.risk != Risk::Read);
        call.id = calls.id(&self.turn.message_id, &print, changes);

        let mut result = run_tool_call(&self.core, &self.thread_id, &call, &self.turn.cancel).await;
        crate::trace::operation(
            &self.core,
            &self.turn.message_id,
            &call.name,
            &call.arguments,
            &result,
        );
        let failed = result["ok"] == false;
        if failed {
            let times = calls.failed.entry(print).or_insert(0);
            *times += 1;
            let times = *times;
            // Said to the model only: the stored result stays what the operation returned.
            if times >= REPEAT_STOP_AT {
                calls.words_only = true;
                result["note"] = json!(REPEAT_STOP);
            } else if times >= REPEAT_NOTE_AT {
                result["note"] = json!(REPEAT_NOTE);
            }
        } else {
            calls.failed.clear();
        }
        ToolResult {
            content: result.to_string(),
            is_error: failed,
            images: Vec::new(),
        }
    }
}

/// The words of one attempt on their way to the interface.
pub(super) struct Speaker {
    core: Arc<Core>,
    thread_id: String,
    turn: ActiveTurn,
    state: Mutex<Speech>,
}

#[derive(Default)]
struct Speech {
    filter: MoodFilter,
    shown: bool,
    /// Tools ran since the last words: what follows starts a paragraph.
    gap: bool,
}

impl Speaker {
    pub fn new(core: &Arc<Core>, thread_id: &str, turn: &ActiveTurn) -> Arc<Speaker> {
        Arc::new(Speaker {
            core: core.clone(),
            thread_id: thread_id.to_string(),
            turn: turn.clone(),
            state: Mutex::default(),
        })
    }

    pub fn sink(self: &Arc<Self>) -> EventSink {
        let speaker = self.clone();
        Arc::new(move |event| match event {
            RunEvent::Text(chunk) => speaker.say(&chunk),
            // Each turn of the model may start with a mood tag of its own.
            RunEvent::ToolStarted { .. } | RunEvent::ToolFinished { .. } => {
                speaker.flush();
                let mut speech = speaker.state.lock().unwrap();
                speech.filter = MoodFilter::default();
                speech.gap = true;
            }
            // Web lookup is not offered yet.
            RunEvent::WebQuery(_) => {}
        })
    }

    /// Whether anything was shown to the user.
    pub fn shown(&self) -> bool {
        self.state.lock().unwrap().shown
    }

    /// Keeps what the mood filter still holds back.
    pub fn flush(&self) {
        let rest = self.state.lock().unwrap().filter.finish();
        if !rest.trim().is_empty() {
            self.turn.text.lock().unwrap().push_str(&rest);
        }
    }

    fn say(&self, chunk: &str) {
        let mut speech = self.state.lock().unwrap();
        let mut shown = speech.filter.push(chunk);
        if let Some(mood) = speech.filter.mood.take() {
            presentation::set(&self.core, None, Some(&mood));
        }
        if shown.is_empty() {
            return;
        }
        {
            let mut text = self.turn.text.lock().unwrap();
            if std::mem::take(&mut speech.gap)
                && !text.is_empty()
                && !text.ends_with('\n')
                && !shown.starts_with('\n')
            {
                shown.insert_str(0, "\n\n");
            }
            text.push_str(&shown);
        }
        speech.shown = true;
        presentation::set(&self.core, Some("speaking"), None);
        crate::voice::on_reply_text(&self.core, &shown);
        self.core.emit(
            "agent.delta",
            json!({ "thread_id": self.thread_id, "message_id": self.turn.message_id, "text": shown }),
        );
    }
}
