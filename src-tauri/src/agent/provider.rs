//! The one boundary to a model provider: any OpenAI-compatible chat completions endpoint.

use futures_util::StreamExt;
use serde_json::{Value, json};
use std::future::Future;
use std::pin::Pin;
use tokio_util::sync::CancellationToken;

#[derive(Debug, Clone)]
pub struct ToolCall {
    pub id: String,
    pub name: String,
    pub arguments: String,
}

#[derive(Debug, Clone, Default)]
pub struct ChatOutcome {
    #[allow(dead_code)]
    pub text: String,
    pub tool_calls: Vec<ToolCall>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ProviderError {
    /// No connection could be made: offline, wrong address, server not running.
    Unavailable(String),
    /// The provider answered with an error.
    Rejected(String),
    Cancelled,
}

pub struct ChatRequest {
    /// Messages in chat-completions wire format.
    pub messages: Vec<Value>,
    /// Tool definitions in chat-completions wire format; empty for plain conversation.
    pub tools: Vec<Value>,
}

pub type TextSink<'a> = &'a mut (dyn FnMut(&str) + Send);
pub type ChatFuture<'a> =
    Pin<Box<dyn Future<Output = Result<ChatOutcome, ProviderError>> + Send + 'a>>;

pub trait ChatProvider: Send + Sync {
    /// Streams one model response. Text arrives through `on_text` as it is produced.
    fn stream<'a>(
        &'a self,
        request: ChatRequest,
        on_text: TextSink<'a>,
        cancel: CancellationToken,
    ) -> ChatFuture<'a>;
}

pub struct OpenAiCompatible {
    pub base_url: String,
    pub model: String,
    pub api_key: Option<String>,
    client: reqwest::Client,
}

/// Accepts a base address with or without a trailing `/v1`.
pub fn api_root(base_url: &str) -> String {
    let trimmed = base_url.trim().trim_end_matches('/');
    if trimmed.ends_with("/v1") {
        trimmed.to_string()
    } else {
        format!("{trimmed}/v1")
    }
}

impl OpenAiCompatible {
    pub fn new(base_url: &str, model: &str, api_key: Option<String>) -> Self {
        OpenAiCompatible {
            base_url: api_root(base_url),
            model: model.to_string(),
            api_key: api_key.filter(|k| !k.is_empty()),
            client: reqwest::Client::builder()
                .connect_timeout(std::time::Duration::from_secs(10))
                .build()
                .unwrap_or_default(),
        }
    }

    fn authorized(&self, request: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        match &self.api_key {
            Some(key) => request.bearer_auth(key),
            None => request,
        }
    }

    /// Lists the models the endpoint offers; used to test a connection.
    pub async fn models(&self) -> Result<Vec<String>, ProviderError> {
        let response = self
            .authorized(self.client.get(format!("{}/models", self.base_url)))
            .timeout(std::time::Duration::from_secs(15))
            .send()
            .await
            .map_err(|e| ProviderError::Unavailable(describe(&e)))?;
        let status = response.status();
        let body: Value = response.json().await.unwrap_or(Value::Null);
        if !status.is_success() {
            return Err(ProviderError::Rejected(rejection(status.as_u16(), &body)));
        }
        Ok(body["data"]
            .as_array()
            .map(|items| {
                items
                    .iter()
                    .filter_map(|m| m["id"].as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default())
    }

    async fn run(
        &self,
        request: ChatRequest,
        on_text: TextSink<'_>,
    ) -> Result<ChatOutcome, ProviderError> {
        let mut body = json!({
            "model": self.model,
            "stream": true,
            "messages": request.messages,
        });
        if !request.tools.is_empty() {
            body["tools"] = Value::Array(request.tools);
        }
        let response = self
            .authorized(
                self.client
                    .post(format!("{}/chat/completions", self.base_url)),
            )
            .json(&body)
            .send()
            .await
            .map_err(|e| ProviderError::Unavailable(describe(&e)))?;
        let status = response.status();
        if !status.is_success() {
            let body: Value = response.json().await.unwrap_or(Value::Null);
            return Err(ProviderError::Rejected(rejection(status.as_u16(), &body)));
        }

        let mut parser = SseParser::default();
        let mut stream = response.bytes_stream();
        while let Some(chunk) = stream.next().await {
            let chunk = chunk.map_err(|e| ProviderError::Unavailable(describe(&e)))?;
            for text in parser.push(&chunk) {
                on_text(&text);
            }
            if parser.done {
                break;
            }
        }
        Ok(parser.finish())
    }
}

fn describe(e: &reqwest::Error) -> String {
    if e.is_connect() {
        "The model provider could not be reached.".into()
    } else if e.is_timeout() {
        "The model provider did not answer in time.".into()
    } else {
        format!("The connection to the model provider failed: {e}")
    }
}

fn rejection(status: u16, body: &Value) -> String {
    let detail = body["error"]["message"]
        .as_str()
        .or_else(|| body["error"].as_str())
        .unwrap_or("no detail given");
    format!("The model provider refused the request ({status}): {detail}")
}

impl ChatProvider for OpenAiCompatible {
    fn stream<'a>(
        &'a self,
        request: ChatRequest,
        on_text: TextSink<'a>,
        cancel: CancellationToken,
    ) -> ChatFuture<'a> {
        Box::pin(async move {
            tokio::select! {
                _ = cancel.cancelled() => Err(ProviderError::Cancelled),
                outcome = self.run(request, on_text) => outcome,
            }
        })
    }
}

/// Incremental parser for the server-sent event stream of chat completions.
#[derive(Default)]
pub struct SseParser {
    buffer: Vec<u8>,
    text: String,
    calls: Vec<ToolCall>,
    pub done: bool,
}

impl SseParser {
    /// Feeds raw bytes and returns the text pieces completed by them.
    pub fn push(&mut self, bytes: &[u8]) -> Vec<String> {
        self.buffer.extend_from_slice(bytes);
        let mut pieces = Vec::new();
        while let Some(end) = self.buffer.iter().position(|b| *b == b'\n') {
            let line: Vec<u8> = self.buffer.drain(..=end).collect();
            let line = String::from_utf8_lossy(&line);
            let line = line.trim();
            let Some(data) = line.strip_prefix("data:") else {
                continue;
            };
            let data = data.trim();
            if data == "[DONE]" {
                self.done = true;
                continue;
            }
            let Ok(event) = serde_json::from_str::<Value>(data) else {
                continue;
            };
            let delta = &event["choices"][0]["delta"];
            if let Some(text) = delta["content"].as_str()
                && !text.is_empty()
            {
                self.text.push_str(text);
                pieces.push(text.to_string());
            }
            for call in delta["tool_calls"].as_array().into_iter().flatten() {
                let index = call["index"].as_u64().unwrap_or(0) as usize;
                while self.calls.len() <= index {
                    self.calls.push(ToolCall {
                        id: String::new(),
                        name: String::new(),
                        arguments: String::new(),
                    });
                }
                let slot = &mut self.calls[index];
                if let Some(id) = call["id"].as_str() {
                    slot.id = id.to_string();
                }
                if let Some(name) = call["function"]["name"].as_str() {
                    slot.name.push_str(name);
                }
                if let Some(arguments) = call["function"]["arguments"].as_str() {
                    slot.arguments.push_str(arguments);
                }
            }
        }
        pieces
    }

    pub fn finish(self) -> ChatOutcome {
        ChatOutcome {
            text: self.text,
            tool_calls: self
                .calls
                .into_iter()
                .filter(|c| !c.name.is_empty())
                .collect(),
        }
    }
}

/// A scripted provider for automated tests. It is never offered as a connected model.
#[cfg(test)]
#[derive(Default)]
pub struct StubProvider {
    pub script: std::sync::Mutex<std::collections::VecDeque<Result<ChatOutcome, ProviderError>>>,
    pub requests: std::sync::Mutex<Vec<Vec<Value>>>,
    pub tools_seen: std::sync::Mutex<Vec<usize>>,
    /// When set, the stub waits for cancellation instead of answering.
    pub hang: bool,
    /// Shown before a scripted failure, for a connection that breaks in the middle of a reply.
    pub said_before_failing: &'static str,
}

#[cfg(test)]
impl StubProvider {
    pub fn replying(outcomes: Vec<Result<ChatOutcome, ProviderError>>) -> Self {
        StubProvider {
            script: std::sync::Mutex::new(outcomes.into()),
            ..Default::default()
        }
    }
    pub fn text(text: &str) -> Result<ChatOutcome, ProviderError> {
        Ok(ChatOutcome {
            text: text.to_string(),
            tool_calls: vec![],
        })
    }
    pub fn call(name: &str, arguments: Value) -> Result<ChatOutcome, ProviderError> {
        Ok(ChatOutcome {
            text: String::new(),
            tool_calls: vec![ToolCall {
                id: format!("call_{name}"),
                name: name.to_string(),
                arguments: arguments.to_string(),
            }],
        })
    }
}

#[cfg(test)]
impl ChatProvider for StubProvider {
    fn stream<'a>(
        &'a self,
        request: ChatRequest,
        on_text: TextSink<'a>,
        cancel: CancellationToken,
    ) -> ChatFuture<'a> {
        Box::pin(async move {
            self.requests.lock().unwrap().push(request.messages);
            self.tools_seen.lock().unwrap().push(request.tools.len());
            if self.hang {
                on_text("partial ");
                cancel.cancelled().await;
                return Err(ProviderError::Cancelled);
            }
            let next = self.script.lock().unwrap().pop_front();
            let next = next.unwrap_or_else(|| StubProvider::text("(no scripted reply)"));
            if next.is_err() && !self.said_before_failing.is_empty() {
                on_text(self.said_before_failing);
            }
            let outcome = next?;
            // Deliver in two pieces so that streaming paths are exercised.
            let middle = outcome
                .text
                .char_indices()
                .nth(outcome.text.chars().count() / 2);
            match middle {
                Some((at, _)) if at > 0 => {
                    on_text(&outcome.text[..at]);
                    on_text(&outcome.text[at..]);
                }
                _ if !outcome.text.is_empty() => on_text(&outcome.text),
                _ => {}
            }
            Ok(outcome)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn api_root_accepts_both_forms() {
        assert_eq!(
            api_root("http://127.0.0.1:8317"),
            "http://127.0.0.1:8317/v1"
        );
        assert_eq!(
            api_root("http://127.0.0.1:8317/v1/"),
            "http://127.0.0.1:8317/v1"
        );
    }

    #[test]
    fn parses_text_split_across_chunks() {
        let mut p = SseParser::default();
        let a = p.push(b"data: {\"choices\":[{\"delta\":{\"content\":\"Hel");
        assert!(a.is_empty());
        let b = p.push(b"lo\"}}]}\n\ndata: {\"choices\":[{\"delta\":{\"content\":\" there\"}}]}\n\ndata: [DONE]\n\n");
        assert_eq!(b, vec!["Hello", " there"]);
        assert!(p.done);
        assert_eq!(p.finish().text, "Hello there");
    }

    #[test]
    fn assembles_tool_calls_from_fragments() {
        let mut p = SseParser::default();
        p.push(b"data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"id\":\"c1\",\"function\":{\"name\":\"task_create\",\"arguments\":\"\"}}]}}]}\n");
        p.push(b"data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"function\":{\"arguments\":\"{\\\"title\\\":\"}}]}}]}\n");
        p.push(b"data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"function\":{\"arguments\":\"\\\"x\\\"}\"}}]}}]}\n");
        let out = p.finish();
        assert_eq!(out.tool_calls.len(), 1);
        assert_eq!(out.tool_calls[0].id, "c1");
        assert_eq!(out.tool_calls[0].arguments, "{\"title\":\"x\"}");
    }
}
