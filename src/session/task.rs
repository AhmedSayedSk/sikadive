//! SikaDive: a task handed over by a supervisor that outlives the service's short memory.
//!
//! The Skydive service keeps only a short, rolling memory, counted in pictures of the screen.
//! On a long job it sooner or later loses the request it is working on and asks what to do.
//! A supervisor with a long memory of its own — Claude, through `sikadive mcp` — gives the job
//! as a *task*. This keeper holds the task for as long as it takes and works the way a long
//! conversation is compacted and continued:
//!
//! 1. The task is stated to the model: the goal and anything already known.
//! 2. The model works and reports in short lines. `FACT: name = value` records something it
//!    was asked to find; `DONE: …` ends the task; `BLOCKED: …` hands it back.
//! 3. Before the model's memory can run out — after a set number of pictures, at a quiet
//!    moment if one comes soon enough — the task is stated again with what is known, and the
//!    model is asked for one `SUMMARY: …` line. That summary replaces the progress lines it
//!    covers: the task's memory stays small however long the work runs.
//! 4. The same happens when the model says it has lost the task (`TASK?`), when the work
//!    stalls, and when the supervisor asks. Then back to step 2, until the task is finished.
//!
//! The memory and a log of every event are kept on this computer (`crate::task_store`), so a
//! task can also be carried on in a new session, from where it stood.
//!
//! This type only decides, words the messages and keeps the files; the session sends them.
use std::{collections::VecDeque, path::PathBuf, time::Duration};

use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use tokio::time::Instant;

use crate::task_store::{self, Fact, Memory, Store};

/// How a task message to the model starts.
pub(crate) const CARD_PREFIX: &str = "[Task from Claude]";
/// How any other message from the supervisor starts.
pub(crate) const TELL_PREFIX: &str = "[Claude]";
/// What the model writes when the task is no longer in its memory.
pub(crate) const LOST_WORD: &str = "TASK?";

/// Pictures sent since the task was last stated after which it is stated again at the next
/// quiet moment. In scripted sessions a fact survived 240 pictures and was gone after 420.
const PICTURES_SOFT: u32 = 150;
/// ... and after which it is stated again at once, quiet moment or not.
const PICTURES_HARD: u32 = 210;
/// No action for this long counts as a quiet moment.
const QUIET: Duration = Duration::from_millis(1500);
/// The task is not stated twice within this time, whatever the reason.
const MIN_GAP: Duration = Duration::from_secs(6);
/// Neither an action nor a line from the model for this long, with the task unfinished.
const STALL: Duration = Duration::from_secs(30);
/// Stalls in a row, each answered with a reminder, before the supervisor is asked.
const MAX_NUDGES: u32 = 3;
/// Reminders in one session, of any kind, before the supervisor is asked: a runaway stop.
const MAX_CONTINUES: u32 = 80;
/// Progress lines kept since the last summary, and the most characters of each.
const NOTES_KEPT: usize = 10;
const NOTE_CHARS: usize = 240;
const SUMMARY_CHARS: usize = 800;
const GOAL_CHARS: usize = 2000;
/// Facts kept, and the most characters of a name and of a value.
const FACTS_KEPT: usize = 30;
const FACT_NAME_CHARS: usize = 60;
const FACT_VALUE_CHARS: usize = 300;
/// The model's latest status labels kept: what it was doing just before a reminder.
const STEPS_KEPT: usize = 4;
const STEP_CHARS: usize = 120;
const DEFAULT_LIMIT: Duration = Duration::from_secs(15 * 60);
const MAX_LIMIT: Duration = Duration::from_secs(120 * 60);
/// A fact with a name like this is not written down: the file and the supervisor get a note
/// instead of the value.
const SECRET_NAMES: [&str; 12] = [
    "password",
    "passwd",
    "passphrase",
    "secret",
    "token",
    "api key",
    "apikey",
    "api_key",
    "private key",
    "credential",
    "cvv",
    "card number",
];
const WITHHELD: &str = "(not recorded: it looks like a secret)";
const TIME_UP: &str = "[Claude] The time for this task is up. Stop now, release every key and \
    button, and wait for further instructions.";
const CANCELLED: &str = "[Claude] This task is cancelled. Stop now, release every key and \
    button, and wait for further instructions.";

/// Where a task stands.
#[derive(Clone, Debug, PartialEq, Eq)]
enum State {
    Working,
    /// The model reported `DONE:` with this result.
    Done(String),
    /// The model reported `BLOCKED:` with this reason; the supervisor has to answer.
    Blocked(String),
    /// Reminders did not get it moving; the supervisor has to look.
    Stalled,
    /// The task's time limit ran out.
    TimedOut,
    /// The supervisor ended it.
    Stopped,
    /// The session ended while the task was unfinished. It can be carried on in a new one.
    Interrupted,
}

impl State {
    fn name(&self) -> &'static str {
        match self {
            Self::Working => "working",
            Self::Done(_) => "done",
            Self::Blocked(_) => "blocked",
            Self::Stalled => "stalled",
            Self::TimedOut => "timed_out",
            Self::Stopped => "stopped",
            Self::Interrupted => "interrupted",
        }
    }

    fn detail(&self) -> &str {
        match self {
            Self::Done(text) | Self::Blocked(text) => text,
            _ => "",
        }
    }

    /// Nothing the model writes changes a task in one of these states.
    fn closed(&self) -> bool {
        matches!(self, Self::Stopped | Self::TimedOut | Self::Interrupted)
    }
}

/// Why the task is stated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reason {
    Start,
    /// A saved task carries on in a new session.
    Resume,
    /// The model wrote `TASK?`.
    Lost,
    /// The picture count says it is about to fall out of memory.
    Memory,
    Stall,
    /// The supervisor asked.
    Asked,
}

impl Reason {
    fn name(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Resume => "resume",
            Self::Lost => "lost",
            Self::Memory => "memory",
            Self::Stall => "stall",
            Self::Asked => "asked",
        }
    }
}

/// Something the supervisor should hear about, printed as one `[TASK] {json}` line.
pub(super) type Event = Value;

/// What the supervisor asks for with `/task start`.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Start<'a> {
    /// The id of the task: required to carry on a saved one, made up when left out.
    pub id: Option<&'a str>,
    pub goal: &'a str,
    /// Things already done or known, added to the task's progress lines.
    pub notes: &'a [String],
    pub minutes: Option<f64>,
    /// Carry on the saved task `id` instead of starting a new one.
    pub resume: bool,
}

#[derive(Debug)]
struct Task {
    /// The part that is kept on disk.
    memory: Memory,
    store: Option<Store>,
    state: State,
    /// The status labels the model showed last, oldest first.
    steps: VecDeque<String>,
    started: Instant,
    /// Seconds worked in earlier sessions.
    carried: u64,
    limit: Duration,
    /// When the time allowed runs out: `limit` after the start, or after a late `continue`.
    ends: Instant,
    /// Pictures sent since the task was last stated.
    pictures: u32,
    stated: Instant,
    last_action: Option<Instant>,
    /// The last action or line from the model: the stall clock.
    progress: Instant,
    /// Reminders in this session.
    continues: u32,
    nudges: u32,
    /// A reminder is owed as soon as `MIN_GAP` allows.
    owed: Option<Reason>,
}

/// Holds at most one task. With none it does nothing and costs nothing.
#[derive(Debug, Default)]
pub(super) struct Keeper {
    /// Where task folders are kept; without one a task lives only as long as the session.
    root: Option<PathBuf>,
    task: Option<Task>,
}

fn clip(text: &str, chars: usize) -> String {
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() <= chars {
        flat
    } else {
        let mut short: String = flat.chars().take(chars.saturating_sub(1)).collect();
        short.push('…');
        short
    }
}

/// The text after `word` when `reply` starts with it as a word of its own, whatever the
/// letter case: `DONE: x` and `done.` count, `Done so far I opened it` does not.
fn after_word<'a>(reply: &'a str, word: &str) -> Option<&'a str> {
    let reply = reply.trim_start();
    let head = reply.get(..word.len())?;
    if !head.eq_ignore_ascii_case(word) {
        return None;
    }
    let rest = &reply[word.len()..];
    let marked =
        rest.is_empty() || word.ends_with('?') || rest.starts_with([':', '-', '—', '.', '!']);
    marked.then(|| {
        rest.trim_start_matches([':', '-', '—', '.', '!', ' '])
            .trim()
    })
}

/// `name = value` or `name: value`. Anything else is a value without a name.
fn name_and_value(text: &str) -> (&str, &str) {
    let split = text
        .split_once(" = ")
        .or_else(|| text.split_once('='))
        .or_else(|| text.split_once(": "));
    match split {
        Some((name, value))
            if !name.trim().is_empty()
                && name.chars().count() <= FACT_NAME_CHARS
                && !name.contains('/') =>
        {
            (name.trim(), value.trim())
        }
        _ => ("", text.trim()),
    }
}

impl Task {
    fn note(&mut self, line: String) {
        let notes = &mut self.memory.notes;
        if line.is_empty() || notes.last() == Some(&line) {
            return;
        }
        if notes.len() == NOTES_KEPT {
            // The oldest line leaves the memory; it stays in the log.
            notes.remove(0);
        }
        notes.push(line);
    }

    fn step(&mut self, step: String) -> bool {
        if self.steps.back() == Some(&step) {
            return false;
        }
        if self.steps.len() == STEPS_KEPT {
            self.steps.pop_front();
        }
        self.steps.push_back(step);
        true
    }

    /// Record `name = value`, replacing an earlier value of the same name.
    fn fact(&mut self, text: &str) -> Option<Fact> {
        let (name, value) = name_and_value(text);
        let value = clip(value, FACT_VALUE_CHARS);
        if value.is_empty() {
            return None;
        }
        let facts = &mut self.memory.facts;
        let name = if name.is_empty() {
            format!("fact {}", facts.len() + 1)
        } else {
            clip(name, FACT_NAME_CHARS)
        };
        let lower = name.to_lowercase();
        let value = if SECRET_NAMES.iter().any(|secret| lower.contains(secret)) {
            WITHHELD.to_owned()
        } else {
            value
        };
        let fact = Fact { name, value };
        match facts
            .iter_mut()
            .find(|known| known.name.eq_ignore_ascii_case(&fact.name))
        {
            Some(known) => known.value.clone_from(&fact.value),
            None => {
                if facts.len() == FACTS_KEPT {
                    facts.remove(0);
                }
                facts.push(fact.clone());
            }
        }
        Some(fact)
    }

    /// One summary takes the place of the last one and of the lines it covers.
    fn compact(&mut self, summary: String) {
        self.memory.summary = summary;
        self.memory.notes.clear();
        self.memory.compactions += 1;
    }

    /// `TASK?`, `SUMMARY: …`, `FACT: …`, `DONE: …` or `BLOCKED: …` at the start of a line.
    fn marker(&mut self, line: &str) -> Option<Event> {
        if after_word(line, LOST_WORD).is_some() {
            if self.state == State::Working {
                self.owed = Some(Reason::Lost);
            }
            return Some(json!({"event":"lost"}));
        }
        if let Some(summary) = after_word(line, "SUMMARY").filter(|text| !text.is_empty()) {
            let summary = clip(summary, SUMMARY_CHARS);
            self.compact(summary.clone());
            return Some(json!({"event":"compacted","text":summary}));
        }
        if let Some(text) = after_word(line, "FACT") {
            let fact = self.fact(text)?;
            return Some(json!({"event":"fact","name":fact.name,"value":fact.value}));
        }
        if let Some(result) = after_word(line, "DONE") {
            let result = clip(result, 600);
            self.state = State::Done(result.clone());
            self.owed = None;
            return Some(json!({"event":"done","text":result}));
        }
        if let Some(why) = after_word(line, "BLOCKED") {
            let why = clip(why, 600);
            self.state = State::Blocked(why.clone());
            self.owed = None;
            return Some(json!({"event":"blocked","text":why}));
        }
        None
    }

    /// The message that states the task. The first one starts it; later ones say plainly
    /// that the work is under way, carry what is known, and ask for a fresh summary.
    fn card(&self, reason: Reason) -> String {
        let memory = &self.memory;
        let mut card = String::from(CARD_PREFIX);
        match reason {
            Reason::Start => {}
            Reason::Resume => card.push_str(
                " You began this task in an earlier session. Carry on from where it stands; \
                 do not start again.",
            ),
            _ => card.push_str(
                " You are in the middle of this task. Carry on from where it stands; \
                 do not start again.",
            ),
        }
        card.push_str("\nGoal: ");
        card.push_str(&memory.goal);
        if !memory.summary.is_empty() {
            card.push_str("\nSummary so far: ");
            card.push_str(&memory.summary);
        }
        if !memory.notes.is_empty() {
            card.push_str(if memory.summary.is_empty() {
                "\nDone so far:"
            } else {
                "\nSince that summary:"
            });
            for note in &memory.notes {
                card.push_str("\n- ");
                card.push_str(note);
            }
        }
        if !memory.facts.is_empty() {
            card.push_str("\nFacts found:");
            for fact in &memory.facts {
                card.push_str("\n- ");
                card.push_str(&fact.name);
                card.push_str(" = ");
                card.push_str(&fact.value);
            }
        }
        if reason != Reason::Start && !self.steps.is_empty() {
            card.push_str("\nYour last steps: ");
            card.push_str(&Vec::from_iter(self.steps.iter().map(String::as_str)).join("; "));
        }
        if reason == Reason::Start {
            card.push_str(
                "\nNow: look at the screen and take the first step. Work one step at a time: \
                 write one short line before each step and one after it. Write \"FACT: name = \
                 value\" for every value you are asked to find. When the whole goal is reached \
                 write \"DONE: \" and the result. If you cannot go on or need an answer write \
                 \"BLOCKED: \" and why, then wait.",
            );
        } else {
            card.push_str(
                "\nNow: first write one line that starts with \"SUMMARY: \" and says what is \
                 done and what is left. Then look at the screen and take the next step. Keep \
                 writing one short line per step, \"FACT: name = value\" for values you find, \
                 and at the end \"DONE: \" with the result or \"BLOCKED: \" with the reason.",
            );
        }
        card
    }

    fn log(&self, event: &Value) {
        if let Some(store) = &self.store
            && let Err(error) = store.log(event)
        {
            eprintln!("[TASK] Could not write the task log: {error:#}");
        }
    }

    /// Write the memory file as the task stands now.
    fn persist(&mut self, now: Instant) {
        self.memory.state = self.state.name().to_owned();
        self.memory.detail = self.state.detail().to_owned();
        self.memory.seconds = self.carried + now.saturating_duration_since(self.started).as_secs();
        self.memory.updated = task_store::utc_stamp(task_store::unix_now());
        if let Some(store) = &self.store
            && let Err(error) = store.save(&self.memory)
        {
            eprintln!("[TASK] Could not save the task memory: {error:#}");
        }
    }

    /// State the task again now.
    fn restate(&mut self, reason: Reason, now: Instant) -> (String, Event) {
        self.owed = None;
        self.pictures = 0;
        self.stated = now;
        self.progress = now;
        self.continues += 1;
        self.memory.restated += 1;
        let card = self.card(reason);
        self.log(&json!({"event":"stated","reason":reason.name(),"text":card}));
        self.persist(now);
        let event = json!({"event":"restated","reason":reason.name(),"count":self.continues});
        (card, event)
    }

    fn status(&self, now: Instant) -> Value {
        let mut status = serde_json::to_value(&self.memory).unwrap_or_else(|_| json!({}));
        status["state"] = self.state.name().into();
        status["detail"] = self.state.detail().into();
        status["seconds"] =
            (self.carried + now.saturating_duration_since(self.started).as_secs()).into();
        status["limit_seconds"] = self.limit.as_secs().into();
        status["seconds_left"] = self.ends.saturating_duration_since(now).as_secs().into();
        status["seconds_since_action"] = self
            .last_action
            .map(|at| now.saturating_duration_since(at).as_secs())
            .into();
        status["pictures_since_stated"] = self.pictures.into();
        status["last_steps"] = json!(self.steps);
        if let Some(store) = &self.store {
            status["memory_file"] = store.memory_path().display().to_string().into();
            status["log_file"] = store.log_path().display().to_string().into();
        }
        status
    }
}

impl Keeper {
    pub(super) fn new(root: Option<PathBuf>) -> Self {
        Self { root, task: None }
    }

    /// An id no saved task has yet.
    fn fresh_id(&self, goal: &str) -> String {
        let base = task_store::new_id(goal, task_store::unix_now());
        let Some(root) = &self.root else { return base };
        let mut id = base.clone();
        let mut copy = 1;
        while root.join(&id).exists() {
            copy += 1;
            id = format!("{base}-{copy}");
        }
        id
    }

    /// Take on a task — a new one, or a saved one that carries on — replacing any other.
    /// Returns the message to send and what to report.
    pub(super) fn start(&mut self, start: Start<'_>, now: Instant) -> Result<(String, Event)> {
        let limit = start
            .minutes
            .filter(|minutes| minutes.is_finite() && *minutes > 0.0)
            .map_or(DEFAULT_LIMIT, |minutes| {
                Duration::from_secs_f64(minutes * 60.0)
            })
            .min(MAX_LIMIT);
        let goal = clip(start.goal, GOAL_CHARS);
        let (mut memory, store, reason) = if start.resume {
            let id = start.id.context("Say which saved task to carry on")?;
            let root = self
                .root
                .as_deref()
                .context("There is no folder for task memory on this computer")?;
            let store = Store::existing(root, id)?;
            let mut memory = store
                .load()?
                .with_context(|| format!("The task {id} has no saved memory"))?;
            if !goal.is_empty() {
                memory.goal = goal;
            }
            (memory, Some(store), Reason::Resume)
        } else {
            ensure!(!goal.is_empty(), "A task needs a goal");
            let id = match start.id {
                Some(id) => {
                    ensure!(task_store::valid_id(id), "Not a task id: {id:?}");
                    id.to_owned()
                }
                None => self.fresh_id(&goal),
            };
            let store = self.root.as_deref().and_then(|root| {
                Store::open(root, &id)
                    .map_err(|error| eprintln!("[TASK] No task folder: {error:#}"))
                    .ok()
            });
            let memory = Memory {
                id,
                goal,
                created: task_store::utc_stamp(task_store::unix_now()),
                ..Memory::default()
            };
            (memory, store, Reason::Start)
        };
        if let Some(old) = &mut self.task
            && old.state == State::Working
            && old.memory.id != memory.id
        {
            old.state = State::Stopped;
            old.log(&json!({"event":"stopped","text":"another task took its place"}));
            old.persist(now);
        }
        memory.sessions += 1;
        let mut task = Task {
            carried: memory.seconds,
            memory,
            store,
            state: State::Working,
            steps: VecDeque::new(),
            started: now,
            limit,
            ends: now + limit,
            pictures: 0,
            stated: now,
            last_action: None,
            progress: now,
            continues: 0,
            nudges: 0,
            owed: None,
        };
        for note in start.notes {
            task.note(clip(note, NOTE_CHARS));
        }
        let card = task.card(reason);
        task.log(&json!({"event":"stated","reason":reason.name(),"text":card}));
        task.persist(now);
        let event = json!({
            "event": if start.resume { "resumed" } else { "started" },
            "id": task.memory.id,
            "goal": task.memory.goal,
            "limit_seconds": limit.as_secs(),
        });
        self.task = Some(task);
        Ok((card, event))
    }

    /// The supervisor ended the task. Returns the message that tells the model to stop.
    pub(super) fn stop(&mut self, now: Instant) -> Option<(String, Event)> {
        let task = self.task.as_mut()?;
        task.state = State::Stopped;
        task.owed = None;
        task.persist(now);
        Some((CANCELLED.to_owned(), json!({"event":"stopped"})))
    }

    /// The session is over. An unfinished task is marked so, to be carried on later.
    pub(super) fn session_ended(&mut self, now: Instant) -> Option<Event> {
        let task = self.task.as_mut()?;
        if task.state != State::Working {
            task.persist(now);
            return None;
        }
        task.state = State::Interrupted;
        task.owed = None;
        task.persist(now);
        Some(json!({"event":"interrupted"}))
    }

    /// The supervisor adds to what is known, without a message to the model: a summary of
    /// its own that replaces the old one, a progress line, or a fact (`name = value`).
    pub(super) fn remember(&mut self, entry: &Value, now: Instant) {
        let Some(task) = &mut self.task else { return };
        if let Some(summary) = entry["summary"]
            .as_str()
            .map(|text| clip(text, SUMMARY_CHARS))
            && !summary.is_empty()
        {
            task.compact(summary);
        }
        if let Some(note) = entry["note"].as_str() {
            task.note(clip(note, NOTE_CHARS));
        }
        if let Some(fact) = entry["fact"].as_str() {
            task.fact(fact);
        }
        task.persist(now);
    }

    /// The supervisor typed to the model — an answer, a correction, the next step. It is
    /// kept in the record, and a blocked, stalled or finished task is working again.
    pub(super) fn told(&mut self, text: &str, now: Instant) {
        let Some(task) = &mut self.task else { return };
        task.note(clip(&format!("Claude said: {text}"), NOTE_CHARS));
        if matches!(
            task.state,
            State::Blocked(_) | State::Stalled | State::Done(_)
        ) {
            task.state = State::Working;
        }
        task.progress = now;
        task.nudges = 0;
        task.persist(now);
    }

    /// The supervisor asks for the task to be stated again now: carry on in this session.
    pub(super) fn ask(&mut self, now: Instant) -> Option<(String, Event)> {
        let task = self.task.as_mut()?;
        if matches!(task.state, State::Stopped) {
            return None;
        }
        if task.state == State::TimedOut {
            task.ends = now + task.limit;
        }
        task.state = State::Working;
        task.nudges = 0;
        Some(task.restate(Reason::Asked, now))
    }

    /// A picture of the screen went to the service.
    pub(super) fn picture_sent(&mut self) {
        if let Some(task) = &mut self.task {
            task.pictures = task.pictures.saturating_add(1);
        }
    }

    /// The model did something on the screen.
    pub(super) fn acted(&mut self, now: Instant) {
        if let Some(task) = &mut self.task {
            task.memory.actions += 1;
            task.last_action = Some(now);
            task.progress = now;
            task.nudges = 0;
        }
    }

    /// The model is waiting for a confirmation: that is not a stall.
    pub(super) fn waiting(&mut self, now: Instant) {
        if let Some(task) = &mut self.task {
            task.progress = now;
        }
    }

    /// The model wrote a reply. Returns what to tell the supervisor.
    pub(super) fn replied(&mut self, text: &str, now: Instant) -> Vec<Event> {
        self.heard(text, now, false)
    }

    /// The model changed its status label: the short line that says what it is doing. A
    /// label can carry the same markers as a reply. Any other label is kept as the latest
    /// step and goes to the log, not to the supervisor one by one.
    pub(super) fn labelled(&mut self, text: &str, now: Instant) -> Vec<Event> {
        self.heard(text, now, true)
    }

    fn heard(&mut self, text: &str, now: Instant, label: bool) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(task) = self.task.as_mut().filter(|task| !task.state.closed()) else {
            return events;
        };
        let mut plain = Vec::new();
        for line in text.lines().map(str::trim).filter(|line| !line.is_empty()) {
            match task.marker(line) {
                Some(event) => events.push(event),
                None => plain.push(line),
            }
        }
        if events.is_empty() && plain.is_empty() {
            return events;
        }
        task.progress = now;
        if !plain.is_empty() {
            let plain = plain.join(" ");
            if label {
                let step = clip(&plain, STEP_CHARS);
                if task.step(step.clone()) {
                    task.log(&json!({"event":"step","text":step}));
                }
            } else {
                let line = clip(&plain, NOTE_CHARS);
                task.note(line.clone());
                events.insert(0, json!({"event":"report","text":line}));
            }
        }
        if !events.is_empty() {
            task.persist(now);
        }
        events
    }

    /// Called about once a second: the message to send now, if there is one, and anything
    /// to tell the supervisor.
    pub(super) fn due(&mut self, now: Instant) -> (Option<String>, Vec<Event>) {
        let mut events = Vec::new();
        let Some(task) = &mut self.task else {
            return (None, events);
        };
        if task.state != State::Working {
            return (None, events);
        }
        if now >= task.ends {
            task.state = State::TimedOut;
            task.owed = None;
            task.persist(now);
            events.push(json!({"event":"timed_out"}));
            return (Some(TIME_UP.to_owned()), events);
        }
        let quiet = task
            .last_action
            .is_none_or(|at| now.saturating_duration_since(at) >= QUIET);
        let reason = if let Some(owed) = task.owed {
            Some(owed)
        } else if task.pictures >= PICTURES_HARD || (task.pictures >= PICTURES_SOFT && quiet) {
            Some(Reason::Memory)
        } else if now.saturating_duration_since(task.progress) >= STALL {
            Some(Reason::Stall)
        } else {
            None
        };
        let Some(reason) = reason else {
            return (None, events);
        };
        if now.saturating_duration_since(task.stated) < MIN_GAP {
            return (None, events);
        }
        let gave_up = if reason == Reason::Stall && task.nudges >= MAX_NUDGES {
            Some("it did not move after several reminders")
        } else if task.continues >= MAX_CONTINUES {
            Some("it was stated again too many times")
        } else {
            None
        };
        if let Some(why) = gave_up {
            task.state = State::Stalled;
            task.persist(now);
            events.push(json!({"event":"stalled","text":why}));
            return (None, events);
        }
        if reason == Reason::Stall {
            task.nudges += 1;
        }
        let (card, event) = task.restate(reason, now);
        events.push(event);
        (Some(card), events)
    }

    /// Add an event to the task's log on disk.
    pub(super) fn record(&self, event: &Value) {
        if let Some(task) = &self.task {
            task.log(event);
        }
    }

    /// The whole picture, for the supervisor.
    pub(super) fn status(&self, now: Instant) -> Value {
        match &self.task {
            Some(task) => task.status(now),
            None => json!({"state":"none"}),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn secs(s: u64) -> Duration {
        Duration::from_secs(s)
    }

    fn goal(goal: &str) -> Start<'_> {
        Start {
            goal,
            ..Start::default()
        }
    }

    fn started(text: &str) -> (Keeper, Instant) {
        let now = Instant::now();
        let mut keeper = Keeper::default();
        let (card, event) = keeper.start(goal(text), now).unwrap();
        assert!(card.starts_with(CARD_PREFIX));
        assert!(card.contains(text));
        assert!(!card.contains("in the middle"));
        assert!(
            !card.contains("SUMMARY"),
            "a first card asks for no summary"
        );
        assert_eq!(event["event"], "started");
        (keeper, now)
    }

    #[test]
    fn no_task_means_no_messages() {
        let mut keeper = Keeper::default();
        let now = Instant::now();
        keeper.picture_sent();
        keeper.acted(now);
        assert!(keeper.replied("hello", now).is_empty());
        assert!(keeper.labelled("Clicking", now).is_empty());
        assert_eq!(keeper.due(now + secs(999)), (None, vec![]));
        assert_eq!(keeper.status(now)["state"], "none");
        assert!(keeper.ask(now).is_none());
        assert!(keeper.stop(now).is_none());
        assert!(
            keeper.start(goal("  "), now).is_err(),
            "a task needs a goal"
        );
    }

    #[test]
    fn the_task_is_stated_again_before_it_falls_out_of_memory() {
        let (mut keeper, t0) = started("Test the sign-up form");
        // Busy clicking: under the hard count nothing interrupts it.
        for _ in 0..PICTURES_SOFT {
            keeper.picture_sent();
        }
        keeper.acted(t0 + secs(20));
        assert_eq!(
            keeper.due(t0 + secs(20)).0,
            None,
            "not in the middle of an action"
        );
        // A quiet moment: now it is said again, and says so.
        let (card, events) = keeper.due(t0 + secs(22));
        let card = card.expect("stated again");
        assert!(card.contains("in the middle of this task"));
        assert!(card.contains("Test the sign-up form"));
        assert!(card.contains("SUMMARY: "), "it asks for a fresh summary");
        assert_eq!(events[0]["reason"], "memory");
        assert_eq!(keeper.status(t0 + secs(22))["pictures_since_stated"], 0);
        // With no quiet moment it still happens at the hard count.
        for _ in 0..PICTURES_HARD {
            keeper.picture_sent();
        }
        keeper.acted(t0 + secs(40));
        let (card, events) = keeper.due(t0 + secs(40));
        assert!(card.is_some());
        assert_eq!(events[0]["count"], 2);
        assert_eq!(keeper.status(t0 + secs(40))["restated"], 2);
    }

    #[test]
    fn a_summary_compacts_the_memory_and_the_next_card_carries_it() {
        let (mut keeper, t0) = started("Collect the test configuration of the staging app");
        keeper.replied("Opened the settings page", t0 + secs(3));
        keeper.replied("Opened the Network tab", t0 + secs(6));
        // Several markers can come in one reply, a line each.
        let events = keeper.replied(
            "Read the values\nFACT: api url = http://localhost:8080/api?v=1\nFACT: Timeout: 30 s",
            t0 + secs(9),
        );
        let kinds: Vec<&str> = events.iter().filter_map(|e| e["event"].as_str()).collect();
        assert_eq!(kinds, ["report", "fact", "fact"]);
        assert_eq!(events[1]["value"], "http://localhost:8080/api?v=1");
        assert_eq!(events[2]["name"], "Timeout");
        let status = keeper.status(t0 + secs(9));
        assert_eq!(status["notes"].as_array().unwrap().len(), 3);
        assert_eq!(status["facts"][1]["value"], "30 s");

        // The model answers the reminder with a summary: the three lines become one.
        let (card, _) = keeper.ask(t0 + secs(20)).unwrap();
        assert!(
            card.contains("Done so far:\n- Opened the settings page"),
            "{card}"
        );
        assert!(card.contains("Facts found:\n- api url = http://localhost:8080/api?v=1"));
        let events = keeper.replied(
            "SUMMARY: Network values are collected; the database page is left.",
            t0 + secs(24),
        );
        assert_eq!(events[0]["event"], "compacted");
        let status = keeper.status(t0 + secs(24));
        assert_eq!(status["compactions"], 1);
        assert_eq!(status["notes"], json!([]), "the summary covers them");
        assert_eq!(
            status["facts"].as_array().unwrap().len(),
            2,
            "facts are kept"
        );

        keeper.replied("Opened the Database page", t0 + secs(30));
        // A newer value replaces the old one of the same name; a secret is not written down.
        keeper.replied(
            "fact: TIMEOUT = 45 s\nFACT: admin password = hunter2",
            t0 + secs(31),
        );
        let (card, _) = keeper.ask(t0 + secs(40)).unwrap();
        assert!(
            card.contains(
                "Summary so far: Network values are collected; the database page is left.\n\
                 Since that summary:\n- Opened the Database page"
            ),
            "{card}"
        );
        assert!(card.contains("- Timeout = 45 s"), "{card}");
        assert!(!card.contains("hunter2"), "{card}");
        assert!(
            card.contains(&format!("- admin password = {WITHHELD}")),
            "{card}"
        );
        // The supervisor can compact as well, and add what it knows.
        keeper.remember(
            &json!({"summary":"All values collected.","fact":"env = staging","note":"Check the port"}),
            t0 + secs(41),
        );
        let status = keeper.status(t0 + secs(41));
        assert_eq!(status["summary"], "All values collected.");
        assert_eq!(status["notes"], json!(["Check the port"]));
        assert_eq!(status["facts"][3]["name"], "env");
        assert_eq!(status["compactions"], 2);
    }

    #[test]
    fn a_model_that_lost_the_task_gets_it_back_with_what_was_done() {
        let (mut keeper, t0) = started("Check every menu item opens");
        keeper.acted(t0 + secs(1));
        let report = keeper.replied("Opened File and Edit, both fine", t0 + secs(8));
        assert_eq!(report[0]["event"], "report");
        assert_eq!(keeper.replied(" task? ", t0 + secs(9))[0]["event"], "lost");
        let (card, events) = keeper.due(t0 + secs(10));
        let card = card.expect("stated again at once");
        assert_eq!(events[0]["reason"], "lost");
        assert!(card.contains("Done so far:\n- Opened File and Edit, both fine"));
        // Not twice in a row, however often it asks.
        keeper.replied("TASK?", t0 + secs(11));
        assert_eq!(keeper.due(t0 + secs(12)).0, None);
        assert!(keeper.due(t0 + secs(17)).0.is_some());
    }

    #[test]
    fn done_and_blocked_end_the_reminders_and_an_answer_resumes_them() {
        let (mut keeper, t0) = started("Find the price of the yearly plan");
        let blocked = keeper.replied("Blocked: the page asks for a password", t0 + secs(5));
        assert_eq!(blocked[0]["text"], "the page asks for a password");
        assert_eq!(keeper.status(t0 + secs(5))["state"], "blocked");
        assert_eq!(keeper.due(t0 + secs(500)), (None, vec![]));

        keeper.told("It is unlocked now, go on", t0 + secs(60));
        assert_eq!(keeper.status(t0 + secs(60))["state"], "working");
        let done = keeper.replied("DONE: 96 dollars a year", t0 + secs(70));
        assert_eq!(done[0]["text"], "96 dollars a year");
        assert_eq!(keeper.status(t0 + secs(70))["detail"], "96 dollars a year");
        assert_eq!(keeper.due(t0 + secs(400)), (None, vec![]));
        // The supervisor's words are part of the record.
        let notes = keeper.status(t0 + secs(70))["notes"].to_string();
        assert!(
            notes.contains("Claude said: It is unlocked now, go on"),
            "{notes}"
        );
    }

    #[test]
    fn status_labels_are_the_last_steps_and_can_end_the_task() {
        let (mut keeper, t0) = started("Rename the file to notes.txt");
        // An ordinary sentence that happens to start with the word is not a verdict.
        let report = keeper.replied("Done so far: opened the folder", t0 + secs(2));
        assert_eq!(report[0]["event"], "report");
        assert_eq!(keeper.status(t0 + secs(2))["state"], "working");
        for (at, label) in [
            (3, "Opening Files"),
            (4, "Opening Files"),
            (5, "Pressing F2"),
        ] {
            assert!(keeper.labelled(label, t0 + secs(at)).is_empty());
        }
        let (card, _) = keeper.ask(t0 + secs(20)).unwrap();
        assert!(
            card.contains("Your last steps: Opening Files; Pressing F2"),
            "{card}"
        );
        // A label counts as life: no stall while labels keep coming.
        assert!(keeper.labelled("Typing the name", t0 + secs(45)).is_empty());
        assert_eq!(keeper.due(t0 + secs(60)).0, None);
        let done = keeper.labelled("DONE. The file is notes.txt", t0 + secs(61));
        assert_eq!(done[0]["text"], "The file is notes.txt");
        assert_eq!(keeper.status(t0 + secs(61))["state"], "done");
        assert_eq!(keeper.labelled("Task?", t0 + secs(62))[0]["event"], "lost");
        assert_eq!(
            keeper.due(t0 + secs(90)),
            (None, vec![]),
            "a finished task is not restated"
        );
    }

    #[test]
    fn a_stall_is_nudged_a_few_times_and_then_handed_to_the_supervisor() {
        let (mut keeper, t0) = started("Scroll to the end of the list");
        let mut now = t0;
        for nudge in 1..=MAX_NUDGES {
            now += STALL + secs(1);
            let (card, events) = keeper.due(now);
            assert!(card.is_some(), "nudge {nudge}");
            assert_eq!(events[0]["reason"], "stall");
        }
        // Waiting for a confirmation is not a stall.
        keeper.waiting(now + secs(25));
        assert_eq!(keeper.due(now + secs(40)), (None, vec![]));
        now += secs(25) + STALL + secs(1);
        let (card, events) = keeper.due(now);
        assert_eq!(card, None);
        assert_eq!(events[0]["event"], "stalled");
        assert_eq!(keeper.status(now)["state"], "stalled");
        // The supervisor can set it going again in the same session.
        let (card, event) = keeper.ask(now + secs(5)).unwrap();
        assert!(card.contains("in the middle of this task"));
        assert_eq!(event["reason"], "asked");
        assert_eq!(keeper.status(now + secs(5))["state"], "working");
        // An action in between resets the count of nudges.
        keeper.acted(now + secs(6));
        assert_eq!(keeper.due(now + secs(20)).0, None);
    }

    #[test]
    fn the_time_limit_and_stop_end_it_and_the_record_stays_short() {
        let now = Instant::now();
        let mut keeper = Keeper::default();
        let earlier = vec![
            "Logged in".to_owned(),
            "Logged in".to_owned(),
            String::new(),
        ];
        let start = Start {
            goal: "Export the report",
            notes: &earlier,
            minutes: Some(1.0),
            ..Start::default()
        };
        let (card, event) = keeper.start(start, now).unwrap();
        assert_eq!(event["limit_seconds"], 60);
        assert_eq!(card.matches("- Logged in").count(), 1, "{card}");
        for step in 0..30 {
            keeper.replied(&format!("step {step} {}", "x".repeat(400)), now + secs(1));
        }
        let status = keeper.status(now + secs(2));
        assert_eq!(status["notes"].as_array().unwrap().len(), NOTES_KEPT);
        assert!(status["notes"][0].as_str().unwrap().chars().count() <= NOTE_CHARS);
        let (stop, events) = keeper.due(now + secs(61));
        assert_eq!(stop.as_deref(), Some(TIME_UP), "the model is told to stop");
        assert_eq!(events[0]["event"], "timed_out");
        assert!(keeper.replied("late", now + secs(62)).is_empty());
        // A continue after the time ran out gives the same allowance again.
        assert!(keeper.ask(now + secs(100)).is_some());
        assert_eq!(keeper.due(now + secs(120)), (None, vec![]));
        assert_eq!(keeper.due(now + secs(161)).1[0]["event"], "timed_out");

        let (mut keeper, t0) = started("Anything");
        let (stop, event) = keeper.stop(t0 + secs(1)).unwrap();
        assert_eq!(stop, CANCELLED);
        assert_eq!(event["event"], "stopped");
        assert_eq!(keeper.due(t0 + secs(900)), (None, vec![]));
        assert!(keeper.ask(t0 + secs(901)).is_none());
        // A new task replaces it.
        let long = Start {
            goal: "Next job",
            minutes: Some(9999.0),
            ..Start::default()
        };
        let (card, _) = keeper.start(long, t0 + secs(902)).unwrap();
        assert!(card.contains("Next job"));
        assert_eq!(
            keeper.status(t0 + secs(902))["limit_seconds"],
            MAX_LIMIT.as_secs()
        );
    }

    #[test]
    fn a_task_is_saved_on_this_computer_and_carries_on_in_a_new_session() -> Result<()> {
        let folder = tempfile::tempdir()?;
        let t0 = Instant::now();
        let mut first = Keeper::new(Some(folder.path().to_owned()));
        let (_, event) = first.start(goal("Collect the printer settings"), t0)?;
        let id = event["id"].as_str().unwrap().to_owned();
        assert!(task_store::valid_id(&id), "{id}");
        first.acted(t0 + secs(2));
        first.labelled("Opening Printers", t0 + secs(3));
        first.replied("Opened the printer page\nFACT: paper = A4", t0 + secs(4));
        first.replied(
            "SUMMARY: Paper size found; ink level is left.",
            t0 + secs(5),
        );
        first.record(&json!({"event":"report","text":"as printed for the supervisor"}));
        let status = first.status(t0 + secs(5));
        let memory_file = status["memory_file"].as_str().unwrap();
        assert!(memory_file.ends_with("memory.json"), "{memory_file}");
        // The session ends with the task unfinished.
        assert_eq!(
            first.session_ended(t0 + secs(50)).unwrap()["event"],
            "interrupted"
        );

        let store = Store::existing(folder.path(), &id)?;
        let saved = store.load()?.unwrap();
        assert_eq!(saved.state, "interrupted");
        assert_eq!(saved.summary, "Paper size found; ink level is left.");
        assert_eq!(saved.facts[0].value, "A4");
        assert_eq!((saved.sessions, saved.actions, saved.seconds), (1, 1, 50));
        let log = store.log_tail(50);
        let kinds: Vec<&str> = log.iter().filter_map(|e| e["event"].as_str()).collect();
        assert_eq!(kinds, ["stated", "step", "report"], "{log:?}");
        assert!(
            log[0]["text"]
                .as_str()
                .unwrap()
                .contains("Collect the printer settings")
        );

        // A new session — a new keeper — picks the task up from the files.
        let mut second = Keeper::new(Some(folder.path().to_owned()));
        let resume = Start {
            id: Some(&id),
            resume: true,
            ..Start::default()
        };
        let (card, event) = second.start(resume, t0 + secs(500))?;
        assert_eq!(event["event"], "resumed");
        assert!(
            card.contains("You began this task in an earlier session"),
            "{card}"
        );
        assert!(
            card.contains("Goal: Collect the printer settings"),
            "{card}"
        );
        assert!(card.contains("Summary so far: Paper size found; ink level is left."));
        assert!(card.contains("- paper = A4"), "{card}");
        second.replied("DONE: paper A4, ink 80%", t0 + secs(520));
        assert!(
            second.session_ended(t0 + secs(530)).is_none(),
            "a finished task stays done"
        );
        let saved = store.load()?.unwrap();
        assert_eq!(saved.state, "done");
        assert_eq!(saved.detail, "paper A4, ink 80%");
        assert_eq!((saved.sessions, saved.seconds), (2, 80));

        // Only a saved task can be carried on, and an id never leaves the folder.
        let missing = Start {
            id: Some("20200101-000000-nothing"),
            resume: true,
            ..Start::default()
        };
        assert!(second.start(missing, t0).is_err());
        let escape = Start {
            id: Some("../outside"),
            goal: "x",
            ..Start::default()
        };
        assert!(second.start(escape, t0).is_err());
        // Two tasks made in the same second get folders of their own.
        let (_, a) = second.start(goal("Same words"), t0)?;
        let (_, b) = second.start(goal("Same words"), t0)?;
        assert_ne!(a["id"], b["id"]);
        Ok(())
    }
}
