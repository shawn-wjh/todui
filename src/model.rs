//! Data model and JSON persistence.

use std::fs;
use std::io;
use std::path::PathBuf;

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Priority {
    Xhigh,
    High,
    Low,
}

impl Priority {
    /// Lower rank sorts first. `Low` deliberately ranks below unset priority,
    /// so explicitly de-prioritized tasks sink beneath ordinary ones.
    pub fn rank(p: Option<Priority>) -> u8 {
        match p {
            Some(Priority::Xhigh) => 0,
            Some(Priority::High) => 1,
            None => 2,
            Some(Priority::Low) => 3,
        }
    }

    /// Cycle order used by the priority keybinding: none -> low -> high -> xhigh -> none.
    pub fn next(p: Option<Priority>) -> Option<Priority> {
        match p {
            None => Some(Priority::Low),
            Some(Priority::Low) => Some(Priority::High),
            Some(Priority::High) => Some(Priority::Xhigh),
            Some(Priority::Xhigh) => None,
        }
    }

    pub fn tag(p: Option<Priority>) -> &'static str {
        match p {
            Some(Priority::Xhigh) => "XH",
            Some(Priority::High) => "H ",
            Some(Priority::Low) => "L ",
            None => "  ",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Task {
    pub id: String,
    pub text: String,
    #[serde(default)]
    pub done: bool,
    #[serde(default)]
    pub priority: Option<Priority>,
    /// ISO `YYYY-MM-DD`, or `None`.
    #[serde(default)]
    pub due: Option<String>,
    /// Unix timestamp of when the task was added.
    #[serde(default)]
    pub created: i64,
    /// Unix timestamp of when the task was completed; cleared when un-done.
    #[serde(default)]
    pub completed_at: Option<i64>,
}

impl Task {
    pub fn new(text: String) -> Self {
        Task {
            id: gen_id(),
            text,
            done: false,
            priority: None,
            due: None,
            created: chrono::Local::now().timestamp(),
            completed_at: None,
        }
    }

    pub fn due_date(&self) -> Option<NaiveDate> {
        self.due
            .as_deref()
            .and_then(|s| NaiveDate::parse_from_str(s, "%Y-%m-%d").ok())
    }

    /// Local calendar date the task was added.
    pub fn created_date(&self) -> Option<NaiveDate> {
        ts_to_local_date(self.created)
    }

    /// Local calendar date the task was completed, if it is done.
    pub fn completed_date(&self) -> Option<NaiveDate> {
        self.completed_at.and_then(ts_to_local_date)
    }
}

fn ts_to_local_date(ts: i64) -> Option<NaiveDate> {
    use chrono::{Local, TimeZone};
    match Local.timestamp_opt(ts, 0) {
        chrono::LocalResult::Single(dt) => Some(dt.date_naive()),
        _ => None,
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Group {
    pub name: String,
    #[serde(default)]
    pub tasks: Vec<Task>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct State {
    pub groups: Vec<Group>,
    #[serde(default = "default_true")]
    pub show_completed: bool,
}

fn default_true() -> bool {
    true
}

impl Default for State {
    fn default() -> Self {
        State {
            groups: vec![Group {
                name: "Tasks".into(),
                tasks: Vec::new(),
            }],
            show_completed: true,
        }
    }
}

impl State {
    pub fn ensure_group(&mut self) {
        if self.groups.is_empty() {
            self.groups.push(Group {
                name: "Tasks".into(),
                tasks: Vec::new(),
            });
        }
    }
}

/// Location of the JSON store. Honors `$TODUI_DATA_FILE` for testing / custom setups.
pub fn data_file() -> PathBuf {
    if let Ok(p) = std::env::var("TODUI_DATA_FILE") {
        return PathBuf::from(p);
    }
    let base = dirs::data_dir().unwrap_or_else(|| PathBuf::from("."));
    base.join("todui").join("todos.json")
}

pub fn load() -> State {
    let path = data_file();
    match fs::read_to_string(&path) {
        Ok(s) => {
            let mut state: State = serde_json::from_str(&s).unwrap_or_default();
            state.ensure_group();
            state
        }
        Err(_) => State::default(),
    }
}

/// Atomically write the state to disk (write to a temp file, then rename).
pub fn save(state: &State) -> io::Result<()> {
    let path = data_file();
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("json.tmp");
    let json = serde_json::to_string_pretty(state).expect("serialize state");
    fs::write(&tmp, json)?;
    fs::rename(&tmp, &path)?;
    Ok(())
}

/// A short random-ish id. Good enough to distinguish tasks without an extra crate.
fn gen_id() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("{nanos:x}")
}
