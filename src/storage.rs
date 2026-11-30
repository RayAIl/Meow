// Paths, JSON load/save (same schema as meowdo.c), legacy todos.txt import.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::constants::*;
use crate::model::{Note, Todo};
use crate::state::App;
use crate::textutil::clamp_bytes;
use crate::theme;
use crate::timeutil;

fn dir_writable(dir: &Path) -> bool {
    let probe = dir.join(".meowdo_write_probe");
    match fs::OpenOptions::new().create(true).write(true).open(&probe) {
        Ok(_) => {
            let _ = fs::remove_file(&probe);
            true
        }
        Err(_) => false,
    }
}

// XDG_DATA_HOME/meowdo, else HOME/.local/share/meowdo, else cwd fallback.
pub fn build_paths() -> (PathBuf, PathBuf) {
    let xdg = std::env::var("XDG_DATA_HOME")
        .ok()
        .filter(|s| !s.is_empty());
    let home = std::env::var("HOME").ok().filter(|s| !s.is_empty());
    let base: PathBuf = if let Some(x) = xdg {
        PathBuf::from(x).join("meowdo")
    } else if let Some(h) = home {
        PathBuf::from(h).join(".local/share/meowdo")
    } else {
        PathBuf::from(".")
    };
    let _ = fs::create_dir_all(&base); // mkdir -p
    if dir_writable(&base) {
        (base.join("meowdo.json"), base.join("todos.txt"))
    } else {
        (PathBuf::from("meowdo.json"), PathBuf::from("todos.txt"))
    }
}

#[derive(Serialize, Deserialize)]
struct Store {
    #[serde(default = "default_version")]
    version: u32,
    #[serde(default)]
    theme: String,
    #[serde(default)]
    tasks: Vec<Todo>,
    #[serde(default)]
    notes: Vec<Note>,
}

fn default_version() -> u32 {
    1
}

pub fn load(app: &mut App) -> bool {
    let Ok(meta) = fs::metadata(&app.todo_path) else {
        return false;
    };
    if meta.len() > (1 << 20) {
        return false; // same 1 MiB cap as the C loader
    }
    let Ok(buf) = fs::read(&app.todo_path) else {
        return false;
    };
    let Ok(store) = serde_json::from_slice::<Store>(&buf) else {
        return false;
    };
    app.todos = store.tasks;
    app.notes = store.notes;
    app.todos.truncate(MAX_TODOS);
    app.notes.truncate(MAX_NOTES);
    for t in &mut app.todos {
        clamp_bytes(&mut t.tag, MAX_TAG);
        clamp_bytes(&mut t.text, MAX_LINE);
        clamp_bytes(&mut t.desc, MAX_DESC);
    }
    for n in &mut app.notes {
        clamp_bytes(&mut n.text, MAX_NOTE);
    }
    if theme::theme_index_by_name(&store.theme).is_some() {
        app.theme_name = store.theme;
    }
    true
}

pub fn save(app: &App) {
    let mut tasks = app.todos.clone();
    for t in &mut tasks {
        if t.tag.is_empty() {
            t.tag = "none".to_string();
        }
    }
    let store = Store {
        version: 1,
        theme: app.theme_name.clone(),
        tasks,
        notes: app.notes.clone(),
    };
    if let Ok(mut json) = serde_json::to_string_pretty(&store) {
        json.push('\n');
        let _ = fs::write(&app.todo_path, json);
    }
}

// C atol(): skip whitespace, optional sign, leading digits; 0 on nothing.
fn c_atol(b: &[u8]) -> i64 {
    let mut i = 0;
    while i < b.len() && b[i].is_ascii_whitespace() {
        i += 1;
    }
    let mut neg = false;
    if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
        neg = b[i] == b'-';
        i += 1;
    }
    let start = i;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    if start == i {
        return 0;
    }
    let v: i64 = std::str::from_utf8(&b[start..i])
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    if neg {
        -v
    } else {
        v
    }
}

// one-time import of the old pipe-delimited todos.txt:
// P/x flags at [0]/[2], tag from [4..'|'], then text|created|done_at
pub fn import_legacy(app: &mut App) -> bool {
    let Ok(buf) = fs::read(&app.legacy_path) else {
        return false;
    };
    app.todos.clear();
    let now = timeutil::now();
    for line in buf.split(|&b| b == b'\n') {
        if app.todos.len() >= MAX_TODOS {
            break;
        }
        if line.len() < 5 {
            continue;
        }
        let pinned = line[0] == b'P';
        let done = line[2] == b'x';
        let Some(p1) = line[4..].iter().position(|&b| b == b'|').map(|p| p + 4) else {
            continue;
        };
        let mut t = Todo {
            pinned,
            done,
            ..Default::default()
        };
        t.tag = String::from_utf8_lossy(&line[4..p1]).into_owned();
        clamp_bytes(&mut t.tag, MAX_TAG);
        let p2 = p1 + 1;
        if let Some(rel) = line[p2..].iter().position(|&b| b == b'|') {
            let p3 = p2 + rel;
            t.text = String::from_utf8_lossy(&line[p2..p3]).into_owned();
            let rest = &line[p3 + 1..];
            if let Some(rel4) = rest.iter().position(|&b| b == b'|') {
                t.created_at = c_atol(&rest[..rel4]);
                t.done_at = c_atol(&rest[rel4 + 1..]);
            } else {
                t.created_at = c_atol(rest);
            }
        } else {
            t.text = String::from_utf8_lossy(&line[p2..]).into_owned();
            t.created_at = now;
        }
        clamp_bytes(&mut t.text, MAX_LINE);
        app.todos.push(t);
    }
    !app.todos.is_empty()
}
