//! SikaDive: `sikadive mcp` — a Model Context Protocol server on stdin and stdout, so that
//! Claude (Claude Code, Claude Desktop or any other MCP client) can hand SikaDive a task on
//! this computer's screen and stay with it until it is finished.
//!
//! The server opens a SikaDive session of its own when the first task comes
//! (`--interactive --task-link`), types the task to it as `/task …` lines, and reads the
//! `[TASK] {json}` lines the session prints back. Keeping the task in the screen model's
//! short memory — stating it again, compacting it, saving it on disk — is the session's job
//! (`session/task.rs`); this file only carries messages between the two.
//!
//! Standard output belongs to the protocol: one JSON-RPC message a line. Everything else goes
//! to standard error.
use std::{
    collections::VecDeque,
    ffi::OsString,
    path::{Path, PathBuf},
    process::Stdio,
    sync::{Arc, Mutex},
    time::Duration,
};

use anyhow::{Context, Result, anyhow, bail, ensure};
use serde_json::{Value, json};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    process::{Child, ChildStdin, ChildStdout, Command},
    sync::{Mutex as AsyncMutex, Notify, mpsc},
    time::{Instant, timeout},
};

use crate::task_store::{self, Store};

/// The protocol versions this server can speak, newest first.
const PROTOCOLS: [&str; 3] = ["2025-06-18", "2025-03-26", "2024-11-05"];
/// Another program to start as the session, instead of this one.
const ENGINE_ENV: &str = "SIKADIVE_MCP_ENGINE";
/// More arguments for the session, separated by spaces (`--trace file`, `--fps 2` …).
const ARGS_ENV: &str = "SIKADIVE_MCP_ARGS";
/// Set by a sandbox launcher: where this process's home folder really is on the computer,
/// so file paths handed to the supervisor are the ones the user can open.
const HOST_HOME_ENV: &str = "SIKADIVE_HOST_HOME";
/// A session can ask the user to pick a screen first; that takes a person a while.
const READY_WAIT: Duration = Duration::from_secs(90);
/// How long a `/task` line may take to be answered.
const ANSWER_WAIT: Duration = Duration::from_secs(8);
/// The longest one status call waits for news.
const MAX_WAIT_SECONDS: f64 = 120.0;
/// A session with no task at work and no call from the supervisor is closed after this, so
/// it stops using the user's allowance.
const IDLE_END: Duration = Duration::from_secs(180);
/// The most a session may last: the longest task and some room.
const SESSION_SECONDS: &str = "7800";
const EVENTS_KEPT: usize = 200;
const TAIL_KEPT: usize = 12;

const INSTRUCTIONS: &str = "SikaDive is a screen assistant on this computer: it sees the screen \
and works the mouse and keyboard. Use it for hands-on work that cannot be done from a terminal: \
testing an app by clicking through it, reading settings and values out of windows, checking that \
a page looks right.\n\n\
How to work with it:\n\
1. sikadive_start_task with one precise goal: what to do, where, what counts as finished, and \
which values to report.\n\
2. sikadive_task_status with wait_seconds (30 to 60) until the state is no longer \"working\".\n\
3. \"blocked\" or \"stalled\": answer with sikadive_tell, or use sikadive_continue. \
\"interrupted\" or \"timed_out\": sikadive_continue carries the same task on, in the open \
session or in a new one, from its saved memory.\n\
4. The result is in task.detail and the collected values are in task.facts.\n\n\
You do not have to repeat the task to it. SikaDive keeps the task in its screen model's short \
memory by itself: it states the task again before that memory runs out and compacts the \
progress into a summary. Every task has a folder on this computer with its memory and its log \
(task.memory_file, task.log_file); sikadive_tasks reads them.\n\n\
It acts on the user's real screen and uses the user's ChatGPT allowance while a session is \
open. Start only what the user asked for. Never have it type passwords or payment details. \
When it asks for a confirmation, ask the user before you answer with sikadive_confirm.";

/// What the session has said so far.
#[derive(Default)]
struct View {
    ready: bool,
    /// Why the session is over, once it is.
    ended: Option<String>,
    disconnect: Option<String>,
    /// The task as the session last described it.
    task: Value,
    /// The session's `[TASK]` events, each numbered in `n`.
    events: VecDeque<Value>,
    count: u64,
    /// The question the screen model is waiting on, if any.
    confirm: Option<String>,
    /// The last other lines, to explain a session that would not open.
    tail: VecDeque<String>,
}

impl View {
    fn state(&self) -> &str {
        self.task["state"].as_str().unwrap_or("none")
    }

    /// Nothing more will happen by itself: there is news for the supervisor.
    fn settled(&self) -> bool {
        self.ended.is_some() || self.confirm.is_some() || self.state() != "working"
    }

    fn has_since(&self, after: u64, kinds: &[&str]) -> bool {
        self.events.iter().any(|event| {
            event["n"].as_u64() > Some(after)
                && kinds.contains(&event["event"].as_str().unwrap_or_default())
        })
    }

    fn absorb(&mut self, line: &str) {
        if line.starts_with("[READY]") {
            self.ready = true;
            return;
        }
        if let Some(reason) = line.strip_prefix("[DISCONNECTED]") {
            self.disconnect = Some(reason.trim().to_owned());
        }
        if let Some(text) = line.strip_prefix("[TASK] ")
            && let Ok(Value::Object(mut event)) = serde_json::from_str::<Value>(text)
        {
            if let Some(task) = event.remove("task").filter(Value::is_object) {
                self.task = task;
            }
            match event.get("event").and_then(Value::as_str) {
                Some("confirm") => {
                    let detail = event.get("detail").and_then(Value::as_str);
                    let title = event.get("text").and_then(Value::as_str);
                    self.confirm = Some(
                        [title, detail]
                            .into_iter()
                            .flatten()
                            .collect::<Vec<_>>()
                            .join(" — "),
                    );
                }
                Some("confirm_result") => self.confirm = None,
                _ => {}
            }
            self.count += 1;
            event.insert("n".into(), self.count.into());
            if self.events.len() == EVENTS_KEPT {
                self.events.pop_front();
            }
            self.events.push_back(Value::Object(event));
            return;
        }
        if self.tail.len() == TAIL_KEPT {
            self.tail.pop_front();
        }
        self.tail.push_back(line.chars().take(300).collect());
    }

    fn end(&mut self) {
        let reason = self.disconnect.take().filter(|reason| !reason.is_empty());
        self.ended = Some(reason.unwrap_or_else(|| "The session ended".to_owned()));
        self.confirm = None;
        if self.state() == "working" {
            self.task["state"] = "interrupted".into();
        }
    }
}

#[derive(Default)]
struct Shared {
    view: Mutex<View>,
    changed: Notify,
}

async fn read_session(stdout: ChildStdout, shared: Arc<Shared>) {
    let mut lines = BufReader::new(stdout).lines();
    while let Ok(Some(line)) = lines.next_line().await {
        shared.view.lock().unwrap().absorb(&line);
        shared.changed.notify_waiters();
    }
    shared.view.lock().unwrap().end();
    shared.changed.notify_waiters();
}

/// Wait until what the session has said satisfies `done`.
async fn until(shared: &Shared, mut done: impl FnMut(&View) -> bool) {
    loop {
        // Registered before the look, so a change in between is not missed.
        let changed = shared.changed.notified();
        if done(&shared.view.lock().unwrap()) {
            return;
        }
        changed.await;
    }
}

struct Live {
    child: Child,
    stdin: ChildStdin,
    shared: Arc<Shared>,
    screen: String,
}

pub struct Server {
    /// The program that runs a session, and the arguments that come first.
    launch: Vec<OsString>,
    extra: Vec<String>,
    /// Where task folders are kept.
    root: Option<PathBuf>,
    live: Option<Live>,
    /// The number of the last event handed to the supervisor.
    reported: u64,
    /// The task this server worked on last, to carry on after its session is gone.
    last_task: Option<String>,
    touched: Instant,
}

/// A path as the user can open it on this computer.
fn host_path(path: &str) -> String {
    let (Some(host), Some(home)) = (
        std::env::var_os(HOST_HOME_ENV).filter(|dir| !dir.is_empty()),
        std::env::var_os("HOME"),
    ) else {
        return path.to_owned();
    };
    match Path::new(path).strip_prefix(&home) {
        Ok(rest) => Path::new(&host).join(rest).display().to_string(),
        Err(_) => path.to_owned(),
    }
}

fn text_arg<'a>(args: &'a Value, key: &str) -> Option<&'a str> {
    args[key]
        .as_str()
        .map(str::trim)
        .filter(|text| !text.is_empty())
}

/// What the supervisor would sensibly do next.
fn next_step(session: &str, state: &str, confirm: bool) -> &'static str {
    if confirm {
        return "SikaDive is waiting for a yes or no. Ask the user, then answer with \
                sikadive_confirm.";
    }
    match (state, session) {
        ("working", "open") => {
            "It is working. Call sikadive_task_status with wait_seconds to follow it."
        }
        ("done", _) => "Finished: the result is in task.detail and the values in task.facts.",
        ("blocked", "open") => {
            "It needs an answer (task.detail). Reply with sikadive_tell, or end with \
             sikadive_stop."
        }
        ("stalled", "open") => {
            "It stopped moving. Guide it with sikadive_tell, or state the task again with \
             sikadive_continue."
        }
        ("timed_out", "open") => {
            "The time ran out. sikadive_continue gives it the same time again."
        }
        ("none", _) => "No task yet. Start one with sikadive_start_task.",
        ("stopped", _) => "The task was stopped. Start a new one with sikadive_start_task.",
        _ => {
            "The task is unfinished and its session is gone. sikadive_continue carries it on \
             in a new session from its saved memory."
        }
    }
}

impl Server {
    pub fn new(launch: Vec<OsString>, extra: Vec<String>, root: Option<PathBuf>) -> Self {
        Self {
            launch,
            extra,
            root,
            live: None,
            reported: 0,
            last_task: None,
            touched: Instant::now(),
        }
    }

    pub fn from_env() -> Result<Self> {
        let engine = match std::env::var_os(ENGINE_ENV).filter(|engine| !engine.is_empty()) {
            Some(engine) => engine,
            None => std::env::current_exe()
                .context("Could not find the SikaDive program")?
                .into_os_string(),
        };
        let extra = std::env::var(ARGS_ENV)
            .unwrap_or_default()
            .split_whitespace()
            .map(str::to_owned)
            .collect();
        Ok(Self::new(vec![engine], extra, task_store::root()))
    }

    /// The open session, if there is one.
    fn open_session(&self) -> Result<Arc<Shared>> {
        self.live
            .as_ref()
            .map(|live| live.shared.clone())
            .filter(|shared| shared.view.lock().unwrap().ended.is_none())
            .context(
                "No SikaDive session is open. sikadive_start_task opens one; sikadive_continue \
                 carries a saved task on in a new one.",
            )
    }

    async fn send(&mut self, line: &str) -> Result<()> {
        let live = self.live.as_mut().context("No SikaDive session is open")?;
        live.stdin.write_all(line.as_bytes()).await?;
        live.stdin.write_all(b"\n").await?;
        live.stdin.flush().await?;
        Ok(())
    }

    /// Send a line to the session and wait for one of the events that answer it.
    async fn command(&mut self, line: &str, answers: &[&str]) -> Result<()> {
        let shared = self.open_session()?;
        let before = shared.view.lock().unwrap().count;
        self.send(line).await?;
        let mut kinds = answers.to_vec();
        kinds.push("error");
        let answered = timeout(
            ANSWER_WAIT,
            until(&shared, |view| {
                view.ended.is_some() || view.has_since(before, &kinds)
            }),
        )
        .await
        .is_ok();
        let view = shared.view.lock().unwrap();
        if let Some(error) = view
            .events
            .iter()
            .find(|event| event["n"].as_u64() > Some(before) && event["event"] == "error")
        {
            bail!(
                "{}",
                error["text"].as_str().unwrap_or("SikaDive refused that")
            );
        }
        if let Some(reason) = &view.ended {
            bail!("The session ended: {reason}");
        }
        ensure!(answered, "SikaDive did not answer in time");
        Ok(())
    }

    /// Open a session on the user's desktop, or on the built-in practice screen.
    async fn open(&mut self, screen: &str) -> Result<()> {
        self.close().await;
        let mode = match screen {
            "sandbox" => "sandbox",
            _ if cfg!(windows) => "windows",
            _ => "linux",
        };
        let (program, leading) = self
            .launch
            .split_first()
            .context("No session program is configured")?;
        let mut command = Command::new(program);
        command
            .args(leading)
            .args(["--mode", mode, "--interactive", "--task-link", "--no-mic"])
            .args(["--timeout", SESSION_SECONDS])
            .args(&self.extra)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .kill_on_drop(true);
        let mut child = command
            .spawn()
            .with_context(|| format!("Could not start {}", Path::new(program).display()))?;
        let stdin = child.stdin.take().context("The session has no input")?;
        let stdout = child.stdout.take().context("The session has no output")?;
        let shared = Arc::new(Shared::default());
        tokio::spawn(read_session(stdout, shared.clone()));
        let _ = timeout(
            READY_WAIT,
            until(&shared, |view| view.ready || view.ended.is_some()),
        )
        .await;
        let failure = {
            let view = shared.view.lock().unwrap();
            (!view.ready || view.ended.is_some())
                .then(|| Vec::from_iter(view.tail.iter().cloned()).join("\n"))
        };
        if let Some(tail) = failure {
            let _ = child.start_kill();
            bail!(
                "SikaDive could not open a session (is it signed in, and was the screen \
                 shared when the desktop asked?). Its last lines:\n{tail}"
            );
        }
        self.live = Some(Live {
            child,
            stdin,
            shared,
            screen: screen.to_owned(),
        });
        self.reported = 0;
        Ok(())
    }

    /// End the session, if there is one: ask first, then make sure.
    async fn close(&mut self) {
        let Some(mut live) = self.live.take() else {
            return;
        };
        if live.shared.view.lock().unwrap().ended.is_none() {
            let _ = live.stdin.write_all(b"/quit\n").await;
            let _ = live.stdin.flush().await;
            let _ = timeout(Duration::from_secs(5), live.child.wait()).await;
        }
        let _ = live.child.start_kill();
        let _ = timeout(Duration::from_secs(2), live.child.wait()).await;
    }

    /// A task's memory as it is saved on this computer.
    fn saved(&self, id: &str) -> Option<(Value, Store)> {
        let store = Store::existing(self.root.as_deref()?, id).ok()?;
        let memory = store.load().ok().flatten()?;
        let mut task = serde_json::to_value(memory).ok()?;
        task["memory_file"] = store.memory_path().display().to_string().into();
        task["log_file"] = store.log_path().display().to_string().into();
        Some((task, store))
    }

    /// The id of the task the open session is working on.
    fn live_task(&self) -> Option<String> {
        let shared = self.open_session().ok()?;
        let view = shared.view.lock().unwrap();
        view.task["id"].as_str().map(str::to_owned)
    }

    /// Everything the supervisor needs to decide what to do next.
    fn report(&mut self) -> Value {
        let mut session = "none";
        let mut report = json!({});
        let mut task = Value::Null;
        if let Some(live) = &self.live {
            let view = live.shared.view.lock().unwrap();
            session = if view.ended.is_some() {
                "ended"
            } else {
                "open"
            };
            report["screen"] = live.screen.clone().into();
            if let Some(reason) = &view.ended {
                report["session_ended_because"] = reason.clone().into();
            }
            if let Some(question) = &view.confirm {
                report["needs_confirmation"] = question.clone().into();
            }
            let reported = self.reported;
            let news: Vec<Value> = view
                .events
                .iter()
                .filter(|event| {
                    event["n"].as_u64() > Some(reported)
                        && !matches!(event["event"].as_str(), Some("status" | "remembered"))
                })
                .cloned()
                .collect();
            report["new_events"] = news.into();
            self.reported = view.count;
            if view.task.is_object() {
                task = view.task.clone();
            }
        }
        if let Some(id) = task["id"].as_str() {
            self.last_task = Some(id.to_owned());
        }
        // Without a session the files are what is known about the task.
        if session != "open"
            && let Some(id) = &self.last_task
            && let Some((mut saved, _)) = self.saved(id)
        {
            if saved["state"] == "working" {
                saved["state"] = "interrupted".into();
            }
            task = saved;
        }
        for file in ["memory_file", "log_file"] {
            if let Some(path) = task[file].as_str().map(host_path) {
                task[file] = path.into();
            }
        }
        let state = task["state"].as_str().unwrap_or("none");
        let asking = report.get("needs_confirmation").is_some();
        report["next"] = next_step(session, state, asking).into();
        report["session"] = session.into();
        if task.is_object() {
            report["task"] = task;
        }
        report
    }

    async fn start_task(&mut self, args: &Value) -> Result<Value> {
        let goal = text_arg(args, "goal").context("Give the task a goal")?;
        let screen = text_arg(args, "screen").unwrap_or("desktop");
        self.session_on(screen).await?;
        let mut start = json!({"goal": goal});
        if let Some(notes) = args["notes"].as_array() {
            start["notes"] = notes.clone().into();
        }
        if let Some(minutes) = args["minutes"].as_f64() {
            start["minutes"] = minutes.into();
        }
        self.command(&format!("/task start {start}"), &["started"])
            .await?;
        Ok(self.report())
    }

    /// Make sure a session is open on `screen`.
    async fn session_on(&mut self, screen: &str) -> Result<()> {
        ensure!(
            matches!(screen, "desktop" | "sandbox"),
            "screen is \"desktop\" or \"sandbox\""
        );
        if self.open_session().is_err() {
            return self.open(screen).await;
        }
        let open_on = self.live.as_ref().map(|live| live.screen.as_str());
        ensure!(
            open_on == Some(screen),
            "A session is open on the other screen. End it first: sikadive_stop with \
             end_session."
        );
        Ok(())
    }

    async fn tell(&mut self, args: &Value) -> Result<Value> {
        let text = text_arg(args, "text").context("Say what to tell it")?;
        self.command(&format!("/task tell {}", json!({"text": text})), &["told"])
            .await?;
        Ok(self.report())
    }

    /// Carry a task on: in the open session when it holds the task, in a new one otherwise.
    async fn carry_on(&mut self, args: &Value) -> Result<Value> {
        let wanted = text_arg(args, "task_id").map(str::to_owned);
        let mut memory = json!({});
        for key in ["note", "fact", "summary"] {
            if let Some(text) = text_arg(args, key) {
                memory[key] = text.into();
            }
        }
        let live = self.live_task();
        if live.is_some() && (wanted.is_none() || wanted == live) {
            self.command(&format!("/task continue {memory}"), &["restated"])
                .await?;
            return Ok(self.report());
        }
        let id = wanted
            .or_else(|| self.last_task.clone())
            .or_else(|| {
                // The newest task that is not finished.
                task_store::list(self.root.as_deref()?)
                    .into_iter()
                    .find(|task| !matches!(task.state.as_str(), "done" | "stopped"))
                    .map(|task| task.id)
            })
            .context("There is no unfinished task to carry on. Give a task_id, or start one.")?;
        ensure!(
            self.saved(&id).is_some(),
            "No saved task with the id {id}. sikadive_tasks lists them."
        );
        self.session_on(text_arg(args, "screen").unwrap_or("desktop"))
            .await?;
        let mut start = json!({"id": id, "resume": true});
        if let Some(minutes) = args["minutes"].as_f64() {
            start["minutes"] = minutes.into();
        }
        if memory.as_object().is_some_and(|memory| !memory.is_empty()) {
            // Known before the task is stated, so the first message already carries it.
            self.remember_saved(&id, &memory);
        }
        self.command(&format!("/task start {start}"), &["resumed"])
            .await?;
        Ok(self.report())
    }

    /// Add the supervisor's note, fact or summary to a saved task that no session holds.
    fn remember_saved(&self, id: &str, entry: &Value) {
        let Some(root) = self.root.as_deref() else {
            return;
        };
        let Ok(store) = Store::existing(root, id) else {
            return;
        };
        let Ok(Some(mut memory)) = store.load() else {
            return;
        };
        if let Some(summary) = entry["summary"].as_str() {
            memory.summary = summary.to_owned();
            memory.notes.clear();
            memory.compactions += 1;
        }
        if let Some(note) = entry["note"].as_str() {
            memory.notes.push(note.to_owned());
        }
        if let Some((name, value)) = entry["fact"].as_str().and_then(|fact| fact.split_once('=')) {
            memory.facts.push(task_store::Fact {
                name: name.trim().to_owned(),
                value: value.trim().to_owned(),
            });
        }
        let _ = store.save(&memory);
        let mut logged = entry.clone();
        logged["event"] = "remembered".into();
        let _ = store.log(&logged);
    }

    async fn confirm(&mut self, args: &Value) -> Result<Value> {
        let allow = args["allow"].as_bool().context("allow is true or false")?;
        let shared = self.open_session()?;
        ensure!(
            shared.view.lock().unwrap().confirm.is_some(),
            "SikaDive is not waiting for a confirmation"
        );
        let line = if allow { "/allow" } else { "/deny" };
        self.command(line, &["confirm_result"]).await?;
        Ok(self.report())
    }

    async fn stop(&mut self, args: &Value) -> Result<Value> {
        if self.live_task().is_some() {
            // A task that is already over answers with an error; the session still closes.
            let _ = self.command("/task stop", &["stopped"]).await;
        }
        let mut report = self.report();
        if args["end_session"] == true {
            self.close().await;
            report["session"] = "none".into();
        }
        Ok(report)
    }

    /// The saved tasks, or one of them with the end of its log.
    fn tasks(&self, args: &Value) -> Result<Value> {
        let root = self
            .root
            .as_deref()
            .context("There is no folder for task memory on this computer")?;
        let live = self.live_task();
        let seen = |mut task: Value| {
            // A task marked as working with no session behind it was cut short.
            if task["state"] == "working" && task["id"].as_str() != live.as_deref() {
                task["state"] = "interrupted".into();
            }
            for file in ["memory_file", "log_file"] {
                if let Some(path) = task[file].as_str().map(host_path) {
                    task[file] = path.into();
                }
            }
            task
        };
        if let Some(id) = text_arg(args, "task_id") {
            let (task, store) = self
                .saved(id)
                .with_context(|| format!("No saved task with the id {id}"))?;
            return Ok(json!({"task": seen(task), "log": store.log_tail(40)}));
        }
        let tasks: Vec<Value> = task_store::list(root)
            .into_iter()
            .map(|task| {
                seen(json!({
                    "id": task.id,
                    "goal": task.goal,
                    "state": task.state,
                    "detail": task.detail,
                    "updated": task.updated,
                    "facts": task.facts.len(),
                    "sessions": task.sessions,
                }))
            })
            .collect();
        Ok(json!({
            "folder": host_path(&root.display().to_string()),
            "tasks": tasks,
        }))
    }
}

fn tools() -> Value {
    json!([
        {
            "name": "sikadive_start_task",
            "description": "Give SikaDive a task to carry out on this computer's screen: it sees \
                the screen and works the mouse and keyboard. Use it for hands-on testing of an \
                app, or to collect settings and values from windows. It opens a session by itself \
                when none is open (the desktop may ask the user to share the screen). The task is \
                kept until it is finished: SikaDive states it again to its screen model before \
                that model's short memory runs out, compacts the progress into a summary, and \
                saves the task's memory and log in a folder on this computer. Returns at once; \
                follow the work with sikadive_task_status. Start only what the user asked for; \
                an open session uses the user's ChatGPT allowance.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "goal": {"type":"string","description":"What to do, where, what counts as finished, and which values to report. Ask for values as named facts, for example: report the API URL and the port."},
                    "notes": {"type":"array","items":{"type":"string"},"description":"Things already done or known that it should not redo."},
                    "minutes": {"type":"number","description":"Time allowed for the task. 15 by default, 120 at most."},
                    "screen": {"type":"string","enum":["desktop","sandbox"],"description":"desktop (default) is the user's real screen. sandbox is a built-in practice screen that touches nothing, for trying the link."}
                },
                "required": ["goal"]
            }
        },
        {
            "name": "sikadive_task_status",
            "description": "How the task stands: its state (working, done, blocked, stalled, \
                timed_out, stopped, interrupted), the result, the summary, the facts collected, \
                what happened since the last call, and what to do next. With wait_seconds it \
                waits for news — the task finished, got stuck, or needs a confirmation — and \
                returns as soon as there is some.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "wait_seconds": {"type":"number","description":"How long to wait for news, up to 120. 0 or left out returns at once."}
                }
            }
        },
        {
            "name": "sikadive_tell",
            "description": "Type a message to SikaDive in the open session: the answer to a \
                BLOCKED question, a correction, or the next instruction. A blocked, stalled or \
                finished task is working again afterwards, and the message is kept in the \
                task's memory.",
            "inputSchema": {
                "type": "object",
                "properties": {"text": {"type":"string"}},
                "required": ["text"]
            }
        },
        {
            "name": "sikadive_continue",
            "description": "Carry the same task on until it is finished. With the session still \
                open, the task is stated again there with everything known so far. With the \
                session gone — it ended, timed out or the app was restarted — a new session is \
                opened and the task carries on from its saved memory. Without task_id it is the \
                last task, or the newest unfinished one.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "task_id": {"type":"string","description":"A saved task, from sikadive_tasks."},
                    "note": {"type":"string","description":"A line to add to what is known."},
                    "fact": {"type":"string","description":"A value to add, as name = value."},
                    "summary": {"type":"string","description":"Your own summary of what is done and what is left. It replaces the task's summary and its progress lines."},
                    "minutes": {"type":"number","description":"Time allowed in a new session."},
                    "screen": {"type":"string","enum":["desktop","sandbox"]}
                }
            }
        },
        {
            "name": "sikadive_confirm",
            "description": "Answer a confirmation SikaDive is waiting for (needs_confirmation in \
                the status) before an action that matters. Ask the user first and pass on their \
                answer.",
            "inputSchema": {
                "type": "object",
                "properties": {"allow": {"type":"boolean"}},
                "required": ["allow"]
            }
        },
        {
            "name": "sikadive_stop",
            "description": "Stop the task: SikaDive is told to stop and release the mouse and \
                keyboard. With end_session the session is closed too, which also stops using \
                the user's allowance. An idle session closes by itself after three minutes.",
            "inputSchema": {
                "type": "object",
                "properties": {"end_session": {"type":"boolean"}}
            }
        },
        {
            "name": "sikadive_tasks",
            "description": "The tasks saved on this computer. Without task_id: the list, newest \
                first. With task_id: that task's whole memory — goal, state, result, summary, \
                facts, progress lines — the end of its log, and where the two files are.",
            "inputSchema": {
                "type": "object",
                "properties": {"task_id": {"type":"string"}}
            }
        }
    ])
}

async fn status(server: &AsyncMutex<Server>, args: &Value) -> Result<Value> {
    let wait = args["wait_seconds"]
        .as_f64()
        .filter(|seconds| seconds.is_finite())
        .unwrap_or(0.0)
        .clamp(0.0, MAX_WAIT_SECONDS);
    let shared = {
        let mut server = server.lock().await;
        server.touched = Instant::now();
        server.open_session().ok()
    };
    // The server is free while this waits, so a stop or a message can come in between.
    if let Some(shared) = &shared
        && wait > 0.0
    {
        let _ = timeout(Duration::from_secs_f64(wait), until(shared, View::settled)).await;
    }
    let mut server = server.lock().await;
    server.touched = Instant::now();
    if server.open_session().is_ok() {
        // Fresh counters; an answer that does not come leaves the last known ones.
        let _ = server.command("/task status", &["status"]).await;
    }
    Ok(server.report())
}

async fn call(server: &AsyncMutex<Server>, params: &Value) -> Value {
    let name = params["name"].as_str().unwrap_or_default();
    let args = &params["arguments"];
    let result = if name == "sikadive_task_status" {
        status(server, args).await
    } else {
        let mut server = server.lock().await;
        server.touched = Instant::now();
        match name {
            "sikadive_start_task" => server.start_task(args).await,
            "sikadive_tell" => server.tell(args).await,
            "sikadive_continue" => server.carry_on(args).await,
            "sikadive_confirm" => server.confirm(args).await,
            "sikadive_stop" => server.stop(args).await,
            "sikadive_tasks" => server.tasks(args),
            _ => Err(anyhow!("Unknown tool: {name}")),
        }
    };
    match result {
        Ok(value) => {
            let text = serde_json::to_string_pretty(&value).unwrap_or_else(|_| value.to_string());
            json!({"content":[{"type":"text","text":text}]})
        }
        Err(error) => {
            json!({"content":[{"type":"text","text":format!("{error:#}")}],"isError":true})
        }
    }
}

/// Answer one JSON-RPC message. A notification gets no answer.
async fn handle(server: &AsyncMutex<Server>, request: Value) -> Option<Value> {
    let id = request.get("id").filter(|id| !id.is_null()).cloned();
    let result = match request["method"].as_str().unwrap_or_default() {
        "initialize" => {
            let asked = request["params"]["protocolVersion"].as_str();
            let version = asked
                .filter(|asked| PROTOCOLS.contains(asked))
                .unwrap_or(PROTOCOLS[0]);
            Ok(json!({
                "protocolVersion": version,
                "capabilities": {"tools": {}},
                "serverInfo": {
                    "name": "sikadive",
                    "title": "SikaDive",
                    "version": env!("CARGO_PKG_VERSION"),
                },
                "instructions": INSTRUCTIONS,
            }))
        }
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({"tools": tools()})),
        "tools/call" => Ok(call(server, &request["params"]).await),
        method => Err(format!("Method not found: {method}")),
    };
    let id = id?;
    Some(match result {
        Ok(result) => json!({"jsonrpc":"2.0","id":id,"result":result}),
        Err(message) => {
            json!({"jsonrpc":"2.0","id":id,"error":{"code":-32601,"message":message}})
        }
    })
}

/// Close a session nobody is using, so it stops costing the user anything.
async fn close_idle(server: Arc<AsyncMutex<Server>>) {
    let mut tick = tokio::time::interval(Duration::from_secs(5));
    loop {
        tick.tick().await;
        let mut server = server.lock().await;
        let idle = server.touched.elapsed() > IDLE_END
            && server
                .open_session()
                .is_ok_and(|shared| shared.view.lock().unwrap().settled());
        let waiting = server
            .open_session()
            .is_ok_and(|shared| shared.view.lock().unwrap().confirm.is_some());
        if idle && !waiting {
            eprintln!("[MCP] Closing the idle SikaDive session");
            server.close().await;
        }
    }
}

async fn serve(server: Server) -> Result<()> {
    let server = Arc::new(AsyncMutex::new(server));
    let (answers, mut outbox) = mpsc::unbounded_channel::<Value>();
    let writer = tokio::spawn(async move {
        let mut stdout = tokio::io::stdout();
        while let Some(message) = outbox.recv().await {
            let line = format!("{message}\n");
            if stdout.write_all(line.as_bytes()).await.is_err() || stdout.flush().await.is_err() {
                break;
            }
        }
    });
    tokio::spawn(close_idle(server.clone()));
    let mut lines = BufReader::new(tokio::io::stdin()).lines();
    while let Some(line) = lines.next_line().await? {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let request: Value = match serde_json::from_str(line) {
            Ok(request) => request,
            Err(error) => {
                let _ = answers.send(json!({
                    "jsonrpc":"2.0","id":null,
                    "error":{"code":-32700,"message":format!("Parse error: {error}")},
                }));
                continue;
            }
        };
        // Each request on its own, so a status call that waits does not hold up a stop.
        let (server, answers) = (server.clone(), answers.clone());
        tokio::spawn(async move {
            if let Some(answer) = handle(&server, request).await {
                let _ = answers.send(answer);
            }
        });
    }
    // The client is gone: the session goes with it.
    let _ = timeout(Duration::from_secs(10), async {
        server.lock().await.close().await;
    })
    .await;
    drop(answers);
    let _ = timeout(Duration::from_secs(1), writer).await;
    Ok(())
}

const USAGE: &str = "sikadive mcp — let Claude give SikaDive tasks on this computer's screen

This is a Model Context Protocol server on stdin and stdout. Add it to Claude Code with:

    claude mcp add --scope user sikadive -- sikadive mcp

Tools: sikadive_start_task, sikadive_task_status, sikadive_tell, sikadive_continue,
sikadive_confirm, sikadive_stop, sikadive_tasks.

Environment:
    SIKADIVE_MCP_ARGS   more arguments for the session it opens, e.g. \"--fps 2\"
    SIKADIVE_TASKS_DIR  where task folders (memory.json, log.jsonl) are kept
";

/// `sikadive mcp`: serve until the client closes stdin.
pub fn run(args: &[OsString]) -> Result<()> {
    if args.iter().any(|arg| arg == "--help" || arg == "-h") {
        print!("{USAGE}");
        return Ok(());
    }
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()?;
    let server = Server::from_env()?;
    runtime.block_on(serve(server))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(id: u64, method: &str, params: Value) -> Value {
        json!({"jsonrpc":"2.0","id":id,"method":method,"params":params})
    }

    /// The JSON a tool call answered with, and whether it was an error.
    async fn tool(server: &AsyncMutex<Server>, name: &str, arguments: Value) -> (Value, bool) {
        let answer = handle(
            server,
            request(7, "tools/call", json!({"name":name,"arguments":arguments})),
        )
        .await
        .expect("a call is answered");
        let result = &answer["result"];
        let text = result["content"][0]["text"].as_str().expect("text content");
        let failed = result["isError"] == true;
        (
            serde_json::from_str(text).unwrap_or_else(|_| text.into()),
            failed,
        )
    }

    #[tokio::test]
    async fn it_speaks_the_protocol_without_a_session() {
        let server = AsyncMutex::new(Server::new(
            vec!["/nonexistent/sikadive".into()],
            vec![],
            None,
        ));
        let hello = handle(
            &server,
            request(
                1,
                "initialize",
                json!({"protocolVersion":"2025-03-26","capabilities":{}}),
            ),
        )
        .await
        .unwrap();
        assert_eq!(hello["id"], 1);
        assert_eq!(hello["result"]["protocolVersion"], "2025-03-26");
        assert_eq!(hello["result"]["serverInfo"]["name"], "sikadive");
        assert!(hello["result"]["capabilities"]["tools"].is_object());
        let newer = handle(
            &server,
            request(2, "initialize", json!({"protocolVersion":"2099-01-01"})),
        )
        .await
        .unwrap();
        assert_eq!(newer["result"]["protocolVersion"], PROTOCOLS[0]);
        // Notifications are not answered, known or not.
        for method in ["notifications/initialized", "notifications/cancelled"] {
            assert!(
                handle(&server, json!({"jsonrpc":"2.0","method":method}))
                    .await
                    .is_none()
            );
        }
        assert_eq!(
            handle(&server, request(3, "ping", json!({})))
                .await
                .unwrap()["result"],
            json!({})
        );
        let unknown = handle(&server, request(4, "resources/list", json!({})))
            .await
            .unwrap();
        assert_eq!(unknown["error"]["code"], -32601);

        let listed = handle(&server, request(5, "tools/list", json!({})))
            .await
            .unwrap();
        let tools = listed["result"]["tools"].as_array().unwrap();
        let names: Vec<&str> = tools
            .iter()
            .filter_map(|tool| tool["name"].as_str())
            .collect();
        assert_eq!(
            names,
            [
                "sikadive_start_task",
                "sikadive_task_status",
                "sikadive_tell",
                "sikadive_continue",
                "sikadive_confirm",
                "sikadive_stop",
                "sikadive_tasks",
            ]
        );
        for tool in tools {
            assert_eq!(tool["inputSchema"]["type"], "object", "{tool}");
            let description = tool["description"].as_str().unwrap();
            assert!(
                description.len() > 40 && !description.contains("  "),
                "{description}"
            );
        }

        let (status, failed) =
            tool(&server, "sikadive_task_status", json!({"wait_seconds": 30})).await;
        assert!(!failed);
        assert_eq!(status["session"], "none");
        assert!(
            status["next"]
                .as_str()
                .unwrap()
                .contains("sikadive_start_task")
        );
        for (name, arguments) in [
            ("sikadive_tell", json!({"text":"hello"})),
            ("sikadive_confirm", json!({"allow":true})),
            ("sikadive_start_task", json!({})),
            ("sikadive_start_task", json!({"goal":"x","screen":"moon"})),
            (
                "sikadive_start_task",
                json!({"goal":"x","screen":"sandbox"}),
            ),
            ("sikadive_continue", json!({})),
            ("sikadive_tasks", json!({})),
            ("sikadive_nothing", json!({})),
        ] {
            let (answer, failed) = tool(&server, name, arguments.clone()).await;
            assert!(failed, "{name} {arguments}: {answer}");
        }
        // Stopping when nothing runs is not an error.
        let (stopped, failed) = tool(&server, "sikadive_stop", json!({"end_session":true})).await;
        assert!(!failed, "{stopped}");
    }

    #[test]
    fn it_reads_what_the_session_prints() {
        let mut view = View::default();
        assert!(view.settled(), "no task is nothing to wait for");
        view.absorb("Connecting…");
        view.absorb("[READY] Enter an instruction");
        assert!(view.ready);
        view.absorb(r#"[TASK] {"event":"started","id":"t1","task":{"id":"t1","state":"working"}}"#);
        assert!(!view.settled());
        assert_eq!(view.state(), "working");
        view.absorb(r#"[TASK] {"event":"confirm","text":"Delete the file?","detail":"notes.txt","task":{"id":"t1","state":"working"}}"#);
        assert_eq!(
            view.confirm.as_deref(),
            Some("Delete the file? — notes.txt")
        );
        assert!(view.settled(), "a question is news");
        view.absorb(r#"[TASK] {"event":"confirm_result","text":"denied","task":{"id":"t1","state":"working"}}"#);
        assert!(!view.settled());
        view.absorb("[TASK] not json");
        assert_eq!(view.count, 3);
        assert!(view.has_since(1, &["confirm"]));
        assert!(!view.has_since(2, &["confirm"]));
        assert!(view.events.iter().all(|event| event.get("task").is_none()));
        view.absorb("[DISCONNECTED] Session limit reached");
        view.end();
        assert_eq!(view.ended.as_deref(), Some("Session limit reached"));
        assert_eq!(
            view.state(),
            "interrupted",
            "an unfinished task was cut short"
        );
        assert!(view.tail.iter().any(|line| line == "Connecting…"));
    }

    /// A stand-in for the session: it speaks the same lines and touches nothing.
    #[cfg(unix)]
    const FAKE_SESSION: &str = r#"
echo "$*" >> "$0.args"
echo "Connecting"
echo "[READY] ok"
state=none
while IFS= read -r line; do
  echo "$line" >> "$0.lines"
  case "$line" in
    "/task start "*resume*)
      state=working
      echo '[TASK] {"event":"resumed","id":"t0","task":{"id":"t0","state":"working"}}'
      ;;
    "/task start "*)
      state=working
      echo '[TASK] {"event":"started","id":"t1","task":{"id":"t1","state":"working","goal":"Collect"}}'
      echo '[TASK] {"event":"report","text":"Opened Settings","task":{"id":"t1","state":"working"}}'
      echo '[TASK] {"event":"confirm","text":"Change the setting?","task":{"id":"t1","state":"working"}}'
      ;;
    "/allow")
      state=done
      echo '[TASK] {"event":"confirm_result","text":"approved","task":{"id":"t1","state":"working"}}'
      echo '[TASK] {"event":"fact","name":"port","value":"8080","task":{"id":"t1","state":"working"}}'
      echo '[TASK] {"event":"done","text":"port is 8080","task":{"id":"t1","state":"done","detail":"port is 8080","facts":[{"name":"port","value":"8080"}]}}'
      ;;
    "/task status"*) echo "[TASK] {\"event\":\"status\",\"task\":{\"id\":\"t1\",\"state\":\"$state\",\"detail\":\"port is 8080\"}}" ;;
    "/task tell "*) state=working; echo '[TASK] {"event":"told","task":{"id":"t1","state":"working"}}' ;;
    "/task continue"*) echo '[TASK] {"event":"restated","reason":"asked","task":{"id":"t1","state":"working"}}' ;;
    "/task stop"*) state=stopped; echo '[TASK] {"event":"stopped","task":{"id":"t1","state":"stopped"}}' ;;
    "/quit") echo "[DISCONNECTED] quit"; exit 0 ;;
  esac
done
"#;

    #[cfg(unix)]
    #[tokio::test]
    async fn it_carries_a_task_through_a_session_and_on_into_a_new_one() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let script = dir.path().join("session.sh");
        std::fs::write(&script, FAKE_SESSION)?;
        let root = dir.path().join("tasks");
        // Two tasks saved earlier: the one the stand-in session reports, and an older one.
        for (id, goal) in [("t1", "Collect the port"), ("t0", "An older job")] {
            let store = Store::open(&root, id)?;
            store.save(&task_store::Memory {
                id: id.into(),
                goal: goal.into(),
                state: "working".into(),
                updated: format!("2026-01-0{}T00:00:00Z", if id == "t1" { 2 } else { 1 }),
                ..Default::default()
            })?;
            store.log(&json!({"event":"stated","text":goal}))?;
        }
        let server = AsyncMutex::new(Server::new(
            vec!["/bin/sh".into(), script.clone().into()],
            vec!["--fps".into(), "2".into()],
            Some(root),
        ));

        let (started, failed) = tool(
            &server,
            "sikadive_start_task",
            json!({"goal":"Collect the port","minutes":5,"screen":"sandbox"}),
        )
        .await;
        assert!(!failed, "{started}");
        assert_eq!(started["session"], "open");
        assert_eq!(started["task"]["id"], "t1");
        let args = std::fs::read_to_string(dir.path().join("session.sh.args"))?;
        for flag in [
            "--mode sandbox",
            "--interactive",
            "--task-link",
            "--no-mic",
            "--timeout 7800",
            "--fps 2",
        ] {
            assert!(args.contains(flag), "{flag}: {args}");
        }

        // The wait ends at once: the screen model has a question.
        let (asking, _) = tool(&server, "sikadive_task_status", json!({"wait_seconds":20})).await;
        assert_eq!(
            asking["needs_confirmation"], "Change the setting?",
            "{asking}"
        );
        assert!(
            asking["next"]
                .as_str()
                .unwrap()
                .contains("sikadive_confirm")
        );
        let (allowed, failed) = tool(&server, "sikadive_confirm", json!({"allow":true})).await;
        assert!(!failed, "{allowed}");
        let (done, _) = tool(&server, "sikadive_task_status", json!({"wait_seconds":20})).await;
        assert_eq!(done["task"]["state"], "done", "{done}");
        assert_eq!(done["task"]["detail"], "port is 8080");
        assert!(done.get("needs_confirmation").is_none());
        // Every event reaches the supervisor once, in order, across the calls.
        let mut kinds = Vec::new();
        for report in [&started, &asking, &allowed, &done] {
            for event in report["new_events"].as_array().unwrap() {
                kinds.push(event["event"].as_str().unwrap().to_owned());
            }
        }
        assert_eq!(
            kinds,
            [
                "started",
                "report",
                "confirm",
                "confirm_result",
                "fact",
                "done"
            ]
        );

        // The saved tasks: the one in the session is as the file says, the other was cut short.
        let (listed, _) = tool(&server, "sikadive_tasks", json!({})).await;
        let states: Vec<(&str, &str)> = listed["tasks"]
            .as_array()
            .unwrap()
            .iter()
            .map(|task| {
                (
                    task["id"].as_str().unwrap(),
                    task["state"].as_str().unwrap(),
                )
            })
            .collect();
        assert_eq!(states, [("t1", "working"), ("t0", "interrupted")]);
        let (one, _) = tool(&server, "sikadive_tasks", json!({"task_id":"t0"})).await;
        assert_eq!(one["task"]["goal"], "An older job");
        assert_eq!(one["log"][0]["event"], "stated");
        assert!(
            one["task"]["memory_file"]
                .as_str()
                .unwrap()
                .ends_with("t0/memory.json")
        );

        // A follow-up in the same session, then the session is closed.
        let (told, failed) = tool(
            &server,
            "sikadive_tell",
            json!({"text":"Also read the host"}),
        )
        .await;
        assert!(!failed, "{told}");
        let (again, failed) =
            tool(&server, "sikadive_continue", json!({"note":"host is next"})).await;
        assert!(!failed, "{again}");
        let (stopped, failed) = tool(&server, "sikadive_stop", json!({"end_session":true})).await;
        assert!(!failed, "{stopped}");
        assert_eq!(stopped["session"], "none");
        let (gone, failed) = tool(&server, "sikadive_tell", json!({"text":"anyone?"})).await;
        assert!(failed, "{gone}");

        // The older task carries on in a session of its own, with what the supervisor adds.
        let (resumed, failed) = tool(
            &server,
            "sikadive_continue",
            json!({"task_id":"t0","summary":"Half done.","screen":"sandbox"}),
        )
        .await;
        assert!(!failed, "{resumed}");
        assert_eq!(resumed["session"], "open");
        let lines = std::fs::read_to_string(dir.path().join("session.sh.lines"))?;
        let resume = lines.lines().last().unwrap();
        assert!(resume.starts_with("/task start "), "{lines}");
        assert!(
            resume.contains(r#""id":"t0""#) && resume.contains(r#""resume":true"#),
            "{resume}"
        );
        assert!(
            lines.contains(r#"/task tell {"text":"Also read the host"}"#),
            "{lines}"
        );
        assert!(
            lines.contains(r#"/task continue {"note":"host is next"}"#),
            "{lines}"
        );
        assert_eq!(lines.matches("/quit").count(), 1, "{lines}");
        let (memory, _) = tool(&server, "sikadive_tasks", json!({"task_id":"t0"})).await;
        assert_eq!(memory["task"]["summary"], "Half done.");
        let (unknown, failed) = tool(&server, "sikadive_continue", json!({"task_id":"nope"})).await;
        assert!(failed, "{unknown}");
        server.lock().await.close().await;
        Ok(())
    }
}
