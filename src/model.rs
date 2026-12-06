// Модель данных. Имена полей JSON совпадают с meowdo.c:
// {"version":1,"theme","tasks":[{"pinned","done","tag","text","desc",
//   "created","done_at","sched_at"}],"notes":[{"text","created"}]}

#![warn(clippy::all, clippy::pedantic)]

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

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Note {
    #[serde(default)]
    pub text: String,
    #[serde(default, rename = "created")]
    pub created_at: i64,
}

// Порядок вкладок: Tab циклически TASKS -> SCHEDULED -> NOTES -> TASKS.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    Tasks,
    Sched,
    Notes,
}

impl View {
    #[must_use]
    pub fn index(self) -> usize {
        match self {
            View::Tasks => 0,
            View::Sched => 1,
            View::Notes => 2,
        }
    }

    #[must_use]
    pub fn from_index(index: usize) -> View {
        match index % 3 {
            0 => View::Tasks,
            1 => View::Sched,
            _ => View::Notes,
        }
    }

    #[must_use]
    pub fn next(self) -> View {
        View::from_index(self.index() + 1)
    }

    #[must_use]
    pub fn prev(self) -> View {
        View::from_index(self.index() + 2)
    }
}

// Класс сортировки: 0 = закреплённые+активные, 1 = закреплённые+готовые,
// 2 = активные, 3 = готовые.
#[must_use]
pub fn todo_class(todo: &Todo) -> u8 {
    (if todo.pinned { 0 } else { 2 }) + u8::from(todo.done)
}

// Задача скрыта, пока время её расписания в будущем.
#[must_use]
pub fn is_hidden(todo: &Todo, now: i64) -> bool {
    todo.sched_at != 0 && todo.sched_at > now
}
