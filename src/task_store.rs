//! SikaDive: every supervised task keeps its memory and its log in a folder of its own on
//! this computer, `<state folder>/tasks/<task id>/`:
//!
//! - `memory.json` — what the task is and what is known about it: the goal, where it
//!   stands, the rolling summary, the facts collected (name and value) and the progress
//!   lines since the last summary. It is rewritten whenever something changes, so the task
//!   can be picked up again in the same session, in a new one, or after a restart.
//! - `log.jsonl` — one line per event with its time, only ever added to: every time the
//!   task was stated, every report, step, fact, summary, message from the supervisor and
//!   change of state. What the model reported stays here when the memory is compacted.
//!
//! Nothing in these files leaves the computer by itself: the supervisor reads them through
//! `sikadive mcp`, and you can open them in any editor.
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const MEMORY_FILE: &str = "memory.json";
pub const LOG_FILE: &str = "log.jsonl";
/// Overrides where task folders are kept.
const TASKS_DIR_ENV: &str = "SIKADIVE_TASKS_DIR";

/// One thing the model was asked to find, or learned and will need later.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Fact {
    pub name: String,
    pub value: String,
}

/// The part of a task that is kept on disk.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Memory {
    pub id: String,
    pub goal: String,
    /// `working`, `done`, `blocked`, `stalled`, `timed_out`, `stopped` or `interrupted`.
    pub state: String,
    /// The result of a finished task, or why a blocked one stopped.
    pub detail: String,
    /// What is done and what is left, in the model's or the supervisor's words. Each new
    /// summary replaces the last one and the notes it covers: the task's compact memory.
    pub summary: String,
    pub facts: Vec<Fact>,
    /// Progress lines since the summary, oldest first.
    pub notes: Vec<String>,
    /// UTC times, `2026-12-17T14:03:22Z`.
    pub created: String,
    pub updated: String,
    /// Sessions the task has run in.
    pub sessions: u32,
    /// Times the task was stated again to the model, over all sessions.
    pub restated: u32,
    /// Times a new summary replaced the notes.
    pub compactions: u32,
    /// Actions on the screen and seconds of work, over all sessions.
    pub actions: u64,
    pub seconds: u64,
}

pub fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

/// Year, month, day, hour, minute and second of a Unix time, in UTC.
fn civil(secs: u64) -> (i64, i64, i64, u64, u64, u64) {
    let rest = secs % 86_400;
    // Days to a calendar date, after Howard Hinnant's `civil_from_days`.
    let z = (secs / 86_400) as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year, month, day, rest / 3600, rest % 3600 / 60, rest % 60)
}

/// `2026-12-17T14:03:22Z`.
pub fn utc_stamp(secs: u64) -> String {
    let (year, month, day, hour, minute, second) = civil(secs);
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
}

/// A folder name for a new task: when it was made and the first words of its goal.
pub fn new_id(goal: &str, secs: u64) -> String {
    let (year, month, day, hour, minute, second) = civil(secs);
    let mut slug = String::new();
    for word in goal
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .take(5)
    {
        if slug.len() + word.len() > 32 {
            break;
        }
        if !slug.is_empty() {
            slug.push('-');
        }
        slug.push_str(&word.to_ascii_lowercase());
    }
    if slug.is_empty() {
        slug.push_str("task");
    }
    format!("{year:04}{month:02}{day:02}-{hour:02}{minute:02}{second:02}-{slug}")
}

/// A task id is a plain folder name: it can never point outside the tasks folder.
pub fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 96
        && !id.starts_with('-')
        && id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// Where task folders live: `$SIKADIVE_TASKS_DIR`, or `tasks` in the app's state folder.
pub fn root() -> Option<PathBuf> {
    std::env::var_os(TASKS_DIR_ENV)
        .filter(|dir| !dir.is_empty())
        .map(PathBuf::from)
        .or_else(|| crate::config::default_state_dir().map(|dir| dir.join("tasks")))
}

#[cfg(unix)]
fn owner_only(path: &Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    let _ = fs::set_permissions(path, fs::Permissions::from_mode(mode));
}

#[cfg(not(unix))]
fn owner_only(_path: &Path, _mode: u32) {}

/// The folder of one task.
#[derive(Clone, Debug)]
pub struct Store {
    dir: PathBuf,
}

impl Store {
    /// The task's folder, made if it is not there yet.
    pub fn open(root: &Path, id: &str) -> Result<Self> {
        ensure!(valid_id(id), "Not a task id: {id:?}");
        let dir = root.join(id);
        fs::create_dir_all(&dir)
            .with_context(|| format!("Could not make the task folder {}", dir.display()))?;
        // Reports and collected values are private to the person who owns the computer.
        owner_only(root, 0o700);
        owner_only(&dir, 0o700);
        Ok(Self { dir })
    }

    /// The folder of a task that was saved before.
    pub fn existing(root: &Path, id: &str) -> Result<Self> {
        ensure!(valid_id(id), "Not a task id: {id:?}");
        let dir = root.join(id);
        ensure!(
            dir.join(MEMORY_FILE).is_file(),
            "No saved task with the id {id}"
        );
        Ok(Self { dir })
    }

    pub fn memory_path(&self) -> PathBuf {
        self.dir.join(MEMORY_FILE)
    }

    pub fn log_path(&self) -> PathBuf {
        self.dir.join(LOG_FILE)
    }

    pub fn load(&self) -> Result<Option<Memory>> {
        let path = self.memory_path();
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error).context(format!("Could not read {}", path.display())),
        };
        serde_json::from_str(&text)
            .map(Some)
            .with_context(|| format!("{} is not a task memory", path.display()))
    }

    /// Replace the memory file in one step, so a crash never leaves half of one behind.
    pub fn save(&self, memory: &Memory) -> Result<()> {
        let path = self.memory_path();
        let mut file = tempfile::NamedTempFile::new_in(&self.dir)?;
        serde_json::to_writer_pretty(&mut file, memory)?;
        file.write_all(b"\n")?;
        owner_only(file.path(), 0o600);
        file.persist(&path)
            .with_context(|| format!("Could not write {}", path.display()))?;
        Ok(())
    }

    /// Add one event to the log, with the time it happened.
    pub fn log(&self, event: &Value) -> Result<()> {
        let mut line = serde_json::Map::new();
        line.insert("at".into(), utc_stamp(unix_now()).into());
        if let Some(fields) = event.as_object() {
            line.extend(fields.clone());
        } else {
            line.insert("event".into(), event.clone());
        }
        let path = self.log_path();
        let fresh = !path.exists();
        let mut file = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)?;
        if fresh {
            owner_only(&path, 0o600);
        }
        writeln!(file, "{}", Value::Object(line))?;
        Ok(())
    }

    /// The last `count` events of the log, oldest first.
    pub fn log_tail(&self, count: usize) -> Vec<Value> {
        let Ok(text) = fs::read_to_string(self.log_path()) else {
            return Vec::new();
        };
        let lines: Vec<&str> = text.lines().collect();
        lines[lines.len().saturating_sub(count)..]
            .iter()
            .filter_map(|line| serde_json::from_str(line).ok())
            .collect()
    }
}

/// Every saved task, the most recently changed first.
pub fn list(root: &Path) -> Vec<Memory> {
    let Ok(entries) = fs::read_dir(root) else {
        return Vec::new();
    };
    let mut tasks: Vec<Memory> = entries
        .filter_map(|entry| {
            let name = entry.ok()?.file_name();
            let store = Store::existing(root, name.to_str()?).ok()?;
            store.load().ok().flatten()
        })
        .collect();
    tasks.sort_by(|a, b| b.updated.cmp(&a.updated).then_with(|| b.id.cmp(&a.id)));
    tasks
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn times_and_ids_are_readable_and_safe() {
        assert_eq!(utc_stamp(0), "1970-01-01T00:00:00Z");
        assert_eq!(utc_stamp(1_700_000_000), "2023-11-14T22:13:20Z");
        assert_eq!(utc_stamp(951_782_400), "2000-02-29T00:00:00Z");
        assert_eq!(
            new_id("Test the Sign-up form, please!", 1_700_000_000),
            "20231114-221320-test-the-sign-up-form"
        );
        assert_eq!(new_id("اختبر النموذج", 0), "19700101-000000-task");
        assert!(new_id(&"longword ".repeat(20), 0).len() <= 96);
        for id in ["20231114-221320-task", "a", "x-1"] {
            assert!(valid_id(id), "{id}");
        }
        for id in ["", "../x", "a/b", "A", "-a", "a b", "a.b", &"a".repeat(97)] {
            assert!(!valid_id(id), "{id}");
        }
    }

    #[test]
    fn a_task_folder_keeps_its_memory_and_its_log() -> Result<()> {
        let root = tempfile::tempdir()?;
        assert!(Store::existing(root.path(), "20231114-221320-a").is_err());
        assert!(Store::open(root.path(), "../escape").is_err());
        let store = Store::open(root.path(), "20231114-221320-a")?;
        assert_eq!(store.load()?, None);
        let mut memory = Memory {
            id: "20231114-221320-a".into(),
            goal: "Collect the test configuration".into(),
            state: "working".into(),
            facts: vec![Fact {
                name: "api url".into(),
                value: "http://localhost:8080".into(),
            }],
            updated: utc_stamp(10),
            ..Memory::default()
        };
        store.save(&memory)?;
        memory.summary = "Found the URL; the port is left".into();
        store.save(&memory)?;
        assert_eq!(store.load()?.as_ref(), Some(&memory));
        assert_eq!(
            Store::existing(root.path(), &memory.id)?.load()?,
            Some(memory.clone())
        );

        store.log(&json!({"event":"report","text":"line one\nline two"}))?;
        store.log(&json!({"event":"done"}))?;
        let log = fs::read_to_string(store.log_path())?;
        assert_eq!(log.lines().count(), 2, "one event per line: {log}");
        let tail = store.log_tail(1);
        assert_eq!(tail.len(), 1);
        assert_eq!(tail[0]["event"], "done");
        assert!(tail[0]["at"].as_str().is_some_and(|at| at.ends_with('Z')));
        assert_eq!(store.log_tail(10)[0]["text"], "line one\nline two");

        // A newer task is listed first; a folder without a memory is not a task.
        let newer = Store::open(root.path(), "20231115-000000-b")?;
        newer.save(&Memory {
            id: "20231115-000000-b".into(),
            updated: utc_stamp(20),
            ..Memory::default()
        })?;
        fs::create_dir(root.path().join("not-a-task"))?;
        let ids: Vec<String> = list(root.path()).into_iter().map(|task| task.id).collect();
        assert_eq!(ids, ["20231115-000000-b", "20231114-221320-a"]);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(store.memory_path())?.permissions().mode() & 0o777;
            assert_eq!(mode, 0o600);
        }
        Ok(())
    }
}
