//! A scripted MCP server: it answers the handshake, lists the tools it is given and answers each
//! `tools/call` as it was told to, recording the calls it received.

use std::sync::{Arc, Condvar, Mutex, PoisonError};

use serde_json::{Value, json};

use super::script::{Action, Script};
use crate::adapters::journey_server::transport::LINE_CAP;

/// What the server answers a `tools/call` with.
#[derive(Debug, Clone)]
pub enum Reply {
    /// A result whose `structuredContent` is this value.
    Structured(Value),
    /// A result with `isError` true and these `content` items.
    Refused(Vec<Value>),
    /// This line, as it is.
    Line(String),
    /// An `error` object in place of a result.
    ProtocolError,
    /// No answer at all.
    Silent,
    /// The process ends.
    Exit,
    /// A line longer than the adapter reads.
    Oversized,
}

/// What a test reads and changes while a server runs.
#[derive(Default)]
struct McpState {
    tools: Mutex<Vec<String>>,
    calls: Mutex<Vec<Value>>,
    /// Signalled each time a call is recorded.
    called: Condvar,
    /// Whether the test released the replies a holding server keeps back.
    released: Mutex<bool>,
    /// Signalled when the test releases them.
    on_release: Condvar,
}

/// The test's hold on a running scripted server.
#[derive(Clone)]
pub struct McpHandle(Arc<McpState>);

impl McpHandle {
    /// The `params` of each `tools/call` the server received, in order.
    pub fn calls(&self) -> Vec<Value> {
        self.0
            .calls
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Waits until the server has received a `tools/call`: the test waits on the call itself,
    /// with no deadline of its own (`testing_doctrine.md`, layer 2).
    pub fn wait_for_a_call(&self) {
        let calls = self.0.calls.lock().unwrap_or_else(PoisonError::into_inner);
        drop(
            self.0
                .called
                .wait_while(calls, |calls| calls.is_empty())
                .unwrap_or_else(PoisonError::into_inner),
        );
    }

    /// Lets a server made with `holding_each_reply_until_released` give its replies.
    pub fn release(&self) {
        *self
            .0
            .released
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = true;
        self.0.on_release.notify_all();
    }

    /// The tools the next `tools/list` gives.
    pub fn set_tools(&self, tools: &[&str]) {
        *self.0.tools.lock().unwrap_or_else(PoisonError::into_inner) =
            tools.iter().map(|tool| (*tool).to_owned()).collect();
    }
}

/// A scripted MCP server.
pub struct ScriptedMcp {
    state: Arc<McpState>,
    replies: Vec<(String, Reply)>,
    notifies: bool,
    holds: bool,
}

impl ScriptedMcp {
    /// A server that lists these tools and answers no call until it is told to.
    pub fn new(tools: &[&str]) -> Self {
        let mcp = Self {
            state: Arc::new(McpState::default()),
            replies: Vec::new(),
            notifies: false,
            holds: false,
        };
        McpHandle(Arc::clone(&mcp.state)).set_tools(tools);
        mcp
    }

    /// Answers calls of `tool` with `reply`; the last answer given for a tool is the one used.
    pub fn answering(mut self, tool: &str, reply: Reply) -> Self {
        self.replies.retain(|(name, _)| name != tool);
        self.replies.push((tool.to_owned(), reply));
        self
    }

    /// Writes a notification line, which has no `id`, before each reply to a call.
    pub fn with_a_notification_before_each_reply(mut self) -> Self {
        self.notifies = true;
        self
    }

    /// Keeps back the reply to each call until the test calls `McpHandle::release`, so a test
    /// can act while a call is in flight and end it on an event of its own.
    pub fn holding_each_reply_until_released(mut self) -> Self {
        self.holds = true;
        self
    }

    pub fn handle(&self) -> McpHandle {
        McpHandle(Arc::clone(&self.state))
    }

    /// The script a launcher runs.
    pub fn script(self) -> Script {
        Box::new(move |line| self.respond(line))
    }

    fn respond(&self, line: &str) -> Vec<Action> {
        let Ok(request) = serde_json::from_str::<Value>(line) else {
            return Vec::new();
        };
        let id = request["id"].clone();
        match request["method"].as_str() {
            Some("initialize") => vec![write(&result(
                &id,
                &json!({
                    "protocolVersion": "2025-06-18",
                    "capabilities": {"tools": {}},
                    "serverInfo": {"name": "scripted", "version": "0"},
                }),
            ))],
            Some("tools/list") => {
                let tools = self
                    .state
                    .tools
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner);
                let listed: Vec<Value> = tools.iter().map(|name| json!({"name": name})).collect();
                vec![write(&result(&id, &json!({"tools": listed})))]
            }
            Some("tools/call") => self.call(&id, &request["params"]),
            _ => Vec::new(),
        }
    }

    fn call(&self, id: &Value, params: &Value) -> Vec<Action> {
        self.state
            .calls
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(params.clone());
        self.state.called.notify_all();
        if self.holds {
            let released = self
                .state
                .released
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            drop(
                self.state
                    .on_release
                    .wait_while(released, |released| !*released)
                    .unwrap_or_else(PoisonError::into_inner),
            );
        }
        let name = params["name"].as_str().unwrap_or_default();
        let reply = self
            .replies
            .iter()
            .find(|(tool, _)| tool == name)
            .map_or(Reply::Silent, |(_, reply)| reply.clone());
        let mut actions = Vec::new();
        if self.notifies && !matches!(reply, Reply::Silent | Reply::Exit) {
            let notice = json!({"jsonrpc": "2.0", "method": "notifications/message", "params": {}});
            actions.push(write(&notice));
        }
        actions.extend(match reply {
            Reply::Structured(value) => vec![write(&result(
                id,
                &json!({
                    "content": [{"type": "text", "text": value.to_string()}],
                    "structuredContent": value,
                    "isError": false,
                }),
            ))],
            Reply::Refused(items) => {
                vec![write(&result(
                    id,
                    &json!({"content": items, "isError": true}),
                ))]
            }
            Reply::Line(line) => vec![Action::Write(line)],
            Reply::ProtocolError => vec![write(&json!({
                "jsonrpc": "2.0",
                "id": id,
                "error": {"code": -32602, "message": "invalid params"},
            }))],
            Reply::Silent => Vec::new(),
            Reply::Exit => vec![Action::Exit],
            Reply::Oversized => vec![Action::Write("x".repeat(LINE_CAP + 1))],
        });
        actions
    }
}

fn result(id: &Value, result: &Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "result": result})
}

fn write(message: &Value) -> Action {
    Action::Write(message.to_string())
}
