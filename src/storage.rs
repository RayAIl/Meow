// Пути, загрузка/сохранение JSON.

#![warn(clippy::all, clippy::pedantic)]

use crate::{
    constants::{MAX_DESC, MAX_LINE, MAX_NOTE, MAX_NOTES, MAX_TAG, MAX_TODOS},
    keybinds::KeyBindings,
    model::{Note, Todo},
    settings::Language,
    state::App,
    textutil::clamp_bytes,
    theme, timeutil,
};
use serde::{Deserialize, Serialize};
use std::{
    env::var,
    fs,
    path::{Path, PathBuf},
    str::from_utf8,
};

fn dir_writable(directory: &Path) -> bool {
    let probe_path = directory.join(".meow_write_probe");
    match fs::OpenOptions::new()
        .create(true)
        .write(true)
        .open(&probe_path)
    {
        Ok(_) => {
            let _ = fs::remove_file(&probe_path);
            true
        }
        Err(_) => false,
    }
}

#[must_use]
pub fn build_paths() -> (PathBuf, PathBuf) {
    let xdg_data_home = var("XDG_DATA_HOME").ok().filter(|value| !value.is_empty());
    let home_directory = var("HOME").ok().filter(|value| !value.is_empty());
    let base_directory: PathBuf = if let Some(xdg_path) = xdg_data_home {
        PathBuf::from(xdg_path).join("meow")
    } else if let Some(home_path) = home_directory {
        PathBuf::from(home_path).join(".local/share/meow")
    } else {
        PathBuf::from(".")
    };
    let _ = fs::create_dir_all(&base_directory);
    if dir_writable(&base_directory) {
        (
            base_directory.join("meow.json"),
            base_directory.join("todos.txt"),
        )
    } else {
        (PathBuf::from("meow.json"), PathBuf::from("todos.txt"))
    }
}

#[derive(Serialize, Deserialize)]
struct Store {
    #[serde(default = "default_version")]
    version: u32,
    #[serde(default)]
    theme: String,
    #[serde(default)]
    language: String,
    #[serde(default)]
    tasks: Vec<Todo>,
    #[serde(default)]
    notes: Vec<Note>,
    // Переназначенные горячие клавиши, #[serde(default)] для старой версии файла.
    #[serde(default)]
    keys: KeyBindings,
}

fn default_version() -> u32 {
    1
}

pub fn load(app: &mut App) -> bool {
    let Ok(metadata) = fs::metadata(&app.todo_path) else {
        return false;
    };
    if metadata.len() > (1 << 20) {
        return false;
    }
    let Ok(buffer) = fs::read(&app.todo_path) else {
        return false;
    };
    let Ok(store) = serde_json::from_slice::<Store>(&buffer) else {
        return false;
    };
    app.todos = store.tasks;
    app.notes = store.notes;
    app.keys = store.keys;
    app.todos.truncate(MAX_TODOS);
    app.notes.truncate(MAX_NOTES);
    for todo in &mut app.todos {
        clamp_bytes(&mut todo.tag, MAX_TAG);
        clamp_bytes(&mut todo.text, MAX_LINE);
        clamp_bytes(&mut todo.desc, MAX_DESC);
    }
    for note in &mut app.notes {
        clamp_bytes(&mut note.text, MAX_NOTE);
    }
    if theme::theme_index_by_name(&store.theme).is_some() {
        app.theme_name = store.theme;
    }
    if let Some(language) = Language::from_code(&store.language) {
        app.language = language;
    }
    true
}

pub fn save(app: &App) {
    let mut tasks = app.todos.clone();
    for todo in &mut tasks {
        if todo.tag.is_empty() {
            todo.tag = "none".to_string();
        }
    }
    let store = Store {
        version: 1,
        theme: app.theme_name.clone(),
        language: app.language.code().to_string(),
        tasks,
        notes: app.notes.clone(),
        keys: app.keys.clone(),
    };
    if let Ok(mut json) = serde_json::to_string_pretty(&store) {
        json.push('\n');
        let _ = fs::write(&app.todo_path, json);
    }
}

fn c_atol(input: &[u8]) -> i64 {
    let mut position = 0;
    while position < input.len() && input[position].is_ascii_whitespace() {
        position += 1;
    }
    let mut negative = false;
    if position < input.len() && (input[position] == b'+' || input[position] == b'-') {
        negative = input[position] == b'-';
        position += 1;
    }
    let digits_start = position;
    while position < input.len() && input[position].is_ascii_digit() {
        position += 1;
    }
    if digits_start == position {
        return 0;
    }
    let value: i64 = from_utf8(&input[digits_start..position])
        .ok()
        .and_then(|digits| digits.parse().ok())
        .unwrap_or(0);
    if negative { -value } else { value }
}

pub fn import_legacy(app: &mut App) -> bool {
    let Ok(buffer) = fs::read(&app.legacy_path) else {
        return false;
    };
    app.todos.clear();
    let now = timeutil::now();
    for line in buffer.split(|&byte| byte == b'\n') {
        if app.todos.len() >= MAX_TODOS {
            break;
        }
        if line.len() < 5 {
            continue;
        }
        let pinned = line[0] == b'P';
        let done = line[2] == b'x';
        let Some(tag_end) = line[4..]
            .iter()
            .position(|&byte| byte == b'|')
            .map(|offset| offset + 4)
        else {
            continue;
        };
        let mut todo = Todo {
            pinned,
            done,
            ..Default::default()
        };
        todo.tag = String::from_utf8_lossy(&line[4..tag_end]).into_owned();
        clamp_bytes(&mut todo.tag, MAX_TAG);
        let text_start = tag_end + 1;
        if let Some(text_end_offset) = line[text_start..].iter().position(|&byte| byte == b'|') {
            let text_end = text_start + text_end_offset;
            todo.text = String::from_utf8_lossy(&line[text_start..text_end]).into_owned();
            let rest = &line[text_end + 1..];
            if let Some(created_end) = rest.iter().position(|&byte| byte == b'|') {
                todo.created_at = c_atol(&rest[..created_end]);
                todo.done_at = c_atol(&rest[created_end + 1..]);
            } else {
                todo.created_at = c_atol(rest);
            }
        } else {
            todo.text = String::from_utf8_lossy(&line[text_start..]).into_owned();
            todo.created_at = now;
        }
        clamp_bytes(&mut todo.text, MAX_LINE);
        app.todos.push(todo);
    }
    !app.todos.is_empty()
}
