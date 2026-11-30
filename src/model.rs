// Data model. JSON field names match meowdo.c exactly:
// {"version":1,"theme","tasks":[{"pinned","done","tag","text","desc",
//   "created","done_at","sched_at"}],"notes":[{"text","created"}]}

use serde::{Deserialize, Serialize};

fn default_tag() -> String {
    "none".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Todo {
    #[serde(default)]
    pub pinned: bool,
    #[serde(default)]
    pub done: bool,
    #[serde(default = "default_tag")]
    pub tag: String,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub desc: String,
    #[serde(default, rename = "created")]
    pub created_at: i64,
    #[serde(default)]
    pub done_at: i64,
    #[serde(default)]
    pub sched_at: i64,
}

impl Default for Todo {
    fn default() -> Self {
        Todo {
            pinned: false,
            done: false,
            tag: default_tag(),
            text: String::new(),
            desc: String::new(),
            created_at: 0,
            done_at: 0,
            sched_at: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Note {
    #[serde(default)]
    pub text: String,
    #[serde(default, rename = "created")]
    pub created_at: i64,
}

impl Default for Note {
    fn default() -> Self {
        Note {
            text: String::new(),
            created_at: 0,
        }
    }
}

// tab order: Tab cycles TASKS -> SCHEDULED -> NOTES -> TASKS
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    Tasks,
    Sched,
    Notes,
}

impl View {
    pub fn index(self) -> usize {
        match self {
            View::Tasks => 0,
            View::Sched => 1,
            View::Notes => 2,
        }
    }

    pub fn from_index(i: usize) -> View {
        match i % 3 {
            0 => View::Tasks,
            1 => View::Sched,
            _ => View::Notes,
        }
    }

    pub fn next(self) -> View {
        View::from_index(self.index() + 1)
    }

    pub fn prev(self) -> View {
        View::from_index(self.index() + 2)
    }
}

// sort class: 0 = pinned+pending, 1 = pinned+done, 2 = pending, 3 = done
pub fn todo_class(t: &Todo) -> u8 {
    (if t.pinned { 0 } else { 2 }) + (if t.done { 1 } else { 0 })
}

// a task is hidden while its schedule time is in the future
pub fn is_hidden(t: &Todo, now: i64) -> bool {
    t.sched_at != 0 && t.sched_at > now
}
