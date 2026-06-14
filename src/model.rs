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
    /// Lower rank sorts first. Unset priority (`None`) ranks below `Low`.
    pub fn rank(p: Option<Priority>) -> u8 {
        match p {
            Some(Priority::Xhigh) => 0,
            Some(Priority::High) => 1,
            Some(Priority::Low) => 2,
            None => 3,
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
    #[serde(default)]
    pub created: i64,
}

impl Task {
    pub fn new(text: String) -> Self {
        Task {
            id: gen_id(),
            text,
            done: false,
            priority: None,
            due: None,
            created: chrono::Utc::now().timestamp(),
        }
    }

    pub fn due_date(&self) -> Option<NaiveDate> {
        self.due
            .as_deref()
            .and_then(|s| NaiveDate::parse_from_str(s, "%Y-%m-%d").ok())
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
