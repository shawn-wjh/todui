//! Application state, actions, and key handling.

use chrono::{Datelike, Local};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::date::parse_due;
use crate::model::{self, Group, Priority, State, Task};

/// What a line-input prompt is collecting, so we know what to do on submit.
#[derive(Clone, Copy, PartialEq)]
pub enum InputKind {
    NewTask,
    EditTask,
    Due,
    NewGroup,
    RenameGroup,
    DeleteGroup,
}

pub struct Input {
    pub label: String,
    pub kind: InputKind,
    buf: Vec<char>,
    cursor: usize,
}

impl Input {
    fn new(label: impl Into<String>, kind: InputKind, prefill: &str) -> Self {
        let buf: Vec<char> = prefill.chars().collect();
        let cursor = buf.len();
        Input {
            label: label.into(),
            kind,
            buf,
            cursor,
        }
    }

    pub fn text(&self) -> String {
        self.buf.iter().collect()
    }

    pub fn cursor(&self) -> usize {
        self.cursor
    }
}

pub struct App {
    pub state: State,
    pub group_idx: usize,
    pub sel: usize,
    pub search: String,
    pub message: String,
    pub input: Option<Input>,
    pub should_quit: bool,
}

impl App {
    pub fn new(state: State) -> Self {
        App {
            state,
            group_idx: 0,
            sel: 0,
            search: String::new(),
            message: String::new(),
            input: None,
            should_quit: false,
        }
    }

    // ---- data helpers ---------------------------------------------------

    pub fn group(&self) -> &Group {
        &self.state.groups[self.group_idx]
    }

    fn group_mut(&mut self) -> &mut Group {
        &mut self.state.groups[self.group_idx]
    }

    /// Indices into the current group's `tasks`, filtered and sorted for display.
    pub fn visible_indices(&self) -> Vec<usize> {
        let g = self.group();
        let needle = self.search.to_lowercase();
        let mut idxs: Vec<usize> = g
            .tasks
            .iter()
            .enumerate()
            .filter(|(_, t)| self.state.show_completed || !t.done)
            .filter(|(_, t)| needle.is_empty() || t.text.to_lowercase().contains(&needle))
            .map(|(i, _)| i)
            .collect();

        idxs.sort_by(|&a, &b| sort_key(&g.tasks[a]).cmp(&sort_key(&g.tasks[b])));
        idxs
    }

    /// The real index (into `group().tasks`) of the selected row, if any.
    pub fn selected_real(&self) -> Option<usize> {
        self.visible_indices().get(self.sel).copied()
    }

    fn save(&mut self) {
        if let Err(e) = model::save(&self.state) {
            self.message = format!("save failed: {e}");
        }
    }

    /// Re-point the selection at the task with `id` after a mutation reorders things.
    fn reselect(&mut self, id: &str) {
        let view = self.visible_indices();
        let g = self.group();
        if let Some(pos) = view.iter().position(|&i| g.tasks[i].id == id) {
            self.sel = pos;
        } else {
            self.sel = self.sel.min(view.len().saturating_sub(1));
        }
    }

    fn clamp_sel(&mut self) {
        let len = self.visible_indices().len();
        if len == 0 {
            self.sel = 0;
        } else if self.sel >= len {
            self.sel = len - 1;
        }
    }

    // ---- actions --------------------------------------------------------

    fn add_task(&mut self, text: String) {
        let task = Task::new(text);
        let id = task.id.clone();
        self.search.clear();
        self.group_mut().tasks.push(task);
        self.save();
        self.reselect(&id);
    }

    fn edit_task(&mut self, text: String) {
        if let Some(i) = self.selected_real() {
            let id = self.group().tasks[i].id.clone();
            self.group_mut().tasks[i].text = text;
            self.save();
            self.reselect(&id);
        }
    }

    fn set_due(&mut self, text: String) {
        let Some(i) = self.selected_real() else { return };
        match parse_due(&text, Local::now().date_naive()) {
            Ok(due) => {
                let id = self.group().tasks[i].id.clone();
                self.group_mut().tasks[i].due = due.map(|d| d.format("%Y-%m-%d").to_string());
                self.message = match due {
                    None => "due cleared".into(),
                    Some(d) => format!("due {}", crate::date::humanize(d, Local::now().date_naive())),
                };
                self.save();
                self.reselect(&id);
            }
            Err(e) => self.message = e,
        }
    }

    fn cycle_priority(&mut self) {
        if let Some(i) = self.selected_real() {
            let id = self.group().tasks[i].id.clone();
            let cur = self.group().tasks[i].priority;
            self.group_mut().tasks[i].priority = Priority::next(cur);
            self.save();
            self.reselect(&id);
        }
    }

    fn toggle_done(&mut self) {
        if let Some(i) = self.selected_real() {
            let id = self.group().tasks[i].id.clone();
            let now_done = !self.group().tasks[i].done;
            let task = &mut self.group_mut().tasks[i];
            task.done = now_done;
            task.completed_at = if now_done {
                Some(Local::now().timestamp())
            } else {
                None
            };
            self.save();
            self.reselect(&id);
        }
    }

    fn delete_task(&mut self) {
        if let Some(i) = self.selected_real() {
            self.group_mut().tasks.remove(i);
            self.save();
            self.clamp_sel();
        }
    }

    fn add_group(&mut self, name: String) {
        self.state.groups.push(Group {
            name,
            tasks: Vec::new(),
        });
        self.group_idx = self.state.groups.len() - 1;
        self.sel = 0;
        self.search.clear();
        self.save();
    }

    fn rename_group(&mut self, name: String) {
        self.group_mut().name = name;
        self.save();
    }

    fn delete_group(&mut self, answer: String) {
        if answer.to_lowercase().starts_with('y') {
            self.state.groups.remove(self.group_idx);
            self.state.ensure_group();
            if self.group_idx >= self.state.groups.len() {
                self.group_idx = self.state.groups.len() - 1;
            }
            self.sel = 0;
            self.search.clear();
            self.save();
        }
    }

    fn switch_group(&mut self, delta: isize) {
        let n = self.state.groups.len() as isize;
        self.group_idx = (((self.group_idx as isize + delta) % n + n) % n) as usize;
        self.sel = 0;
        self.search.clear();
    }

    fn move_sel(&mut self, delta: isize) {
        let len = self.visible_indices().len() as isize;
        if len == 0 {
            return;
        }
        self.sel = (self.sel as isize + delta).clamp(0, len - 1) as usize;
    }

    fn toggle_completed(&mut self) {
        self.state.show_completed = !self.state.show_completed;
        self.clamp_sel();
        self.save();
    }

    // ---- key handling ---------------------------------------------------

    pub fn on_key(&mut self, key: KeyEvent) {
        if self.input.is_some() {
            self.on_key_input(key);
        } else {
            self.on_key_list(key);
        }
    }

    fn begin(&mut self, label: &str, kind: InputKind, prefill: &str) {
        self.message.clear();
        self.input = Some(Input::new(label, kind, prefill));
    }

    fn on_key_list(&mut self, key: KeyEvent) {
        self.message.clear();
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);

        match key.code {
            KeyCode::Char(c) if ctrl => match c {
                'n' => self.begin("new task:", InputKind::NewTask, ""),
                'e' => {
                    if let Some(i) = self.selected_real() {
                        let text = self.group().tasks[i].text.clone();
                        self.begin("edit:", InputKind::EditTask, &text);
                    }
                }
                'p' => self.cycle_priority(),
                'd' => {
                    if self.selected_real().is_some() {
                        self.begin(
                            "due (fri, tmw, 22 jun … empty clears):",
                            InputKind::Due,
                            "",
                        );
                    }
                }
                'x' => self.delete_task(),
                't' => self.begin("new group:", InputKind::NewGroup, ""),
                'r' => {
                    let name = self.group().name.clone();
                    self.begin("rename group:", InputKind::RenameGroup, &name);
                }
                'w' => {
                    let name = self.group().name.clone();
                    self.begin(&format!("delete group '{name}'? (y/N):"), InputKind::DeleteGroup, "");
                }
                'h' => self.toggle_completed(),
                'q' => self.should_quit = true,
                _ => {}
            },
            KeyCode::Left => self.switch_group(-1),
            KeyCode::Right => self.switch_group(1),
            KeyCode::Down => self.move_sel(1),
            KeyCode::Up => self.move_sel(-1),
            KeyCode::Enter => self.toggle_done(),
            KeyCode::Tab => self.toggle_completed(),
            KeyCode::Delete => self.delete_task(),
            KeyCode::Backspace => {
                self.search.pop();
                self.sel = 0;
            }
            KeyCode::Esc => {
                if !self.search.is_empty() {
                    self.search.clear();
                    self.sel = 0;
                }
            }
            // Navigation via the vim-style keys this i3 setup uses.
            KeyCode::Char('j') => self.switch_group(-1),
            KeyCode::Char(';') => self.switch_group(1),
            KeyCode::Char('k') => self.move_sel(1),
            KeyCode::Char('l') => self.move_sel(-1),
            // Anything else printable starts/continues a live search.
            KeyCode::Char(c) => {
                self.search.push(c);
                self.sel = 0;
            }
            _ => {}
        }
    }

    fn on_key_input(&mut self, key: KeyEvent) {
        let Some(input) = self.input.as_mut() else { return };
        match key.code {
            KeyCode::Enter => {
                let kind = input.kind;
                let text = input.text().trim().to_string();
                self.input = None;
                // DeleteGroup/Due accept empty input; the rest ignore it.
                let allow_empty = matches!(kind, InputKind::Due | InputKind::DeleteGroup);
                if text.is_empty() && !allow_empty {
                    return;
                }
                match kind {
                    InputKind::NewTask => self.add_task(text),
                    InputKind::EditTask => self.edit_task(text),
                    InputKind::Due => self.set_due(text),
                    InputKind::NewGroup => self.add_group(text),
                    InputKind::RenameGroup => self.rename_group(text),
                    InputKind::DeleteGroup => self.delete_group(text),
                }
            }
            KeyCode::Esc => self.input = None,
            KeyCode::Backspace => {
                if input.cursor > 0 {
                    input.cursor -= 1;
                    input.buf.remove(input.cursor);
                }
            }
            KeyCode::Delete => {
                if input.cursor < input.buf.len() {
                    input.buf.remove(input.cursor);
                }
            }
            KeyCode::Left => input.cursor = input.cursor.saturating_sub(1),
            KeyCode::Right => input.cursor = (input.cursor + 1).min(input.buf.len()),
            KeyCode::Home => input.cursor = 0,
            KeyCode::End => input.cursor = input.buf.len(),
            KeyCode::Char(c) => {
                input.buf.insert(input.cursor, c);
                input.cursor += 1;
            }
            _ => {}
        }
    }
}

/// Sort key: incomplete first, then by priority, then by due date, then creation order.
fn sort_key(t: &Task) -> (u8, u8, i64, i64) {
    let due_ord = t
        .due_date()
        .map(|d| d.num_days_from_ce() as i64)
        .unwrap_or(i64::MAX);
    (
        t.done as u8,
        Priority::rank(t.priority),
        due_ord,
        t.created,
    )
}
