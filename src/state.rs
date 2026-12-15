// Состояние приложения, сортировка/фильтрация/раскрытие.

#![warn(clippy::all, clippy::pedantic)]

use crate::{
    constants::MAX_UTAGS,
    keybinds::KeyBindings,
    model::{Note, Todo, View, is_hidden, todo_class},
    settings::Language,
    storage,
};
use std::path::PathBuf;

pub struct App {
    pub todos: Vec<Todo>,
    pub notes: Vec<Note>,
    pub sel: usize,
    pub sel_note: usize,
    pub sel_sched: usize,
    pub view: View,
    pub search: String,
    pub filter_tag: String,
    pub vis: Vec<usize>,
    pub note_vis: Vec<usize>,
    pub sched_vis: Vec<usize>,
    pub list_top: usize,
    pub note_top: usize,
    pub sched_top: usize,
    pub smsg: String,
    pub smsg_ttl: i32,
    pub celebrate: i32,
    pub utags: Vec<String>,
    pub utag_counts: Vec<usize>,
    pub tag_cnt_for: Vec<usize>,
    pub tags_dirty: bool,
    pub pend: usize,
    pub done_c: usize,
    pub pin_c: usize,
    pub sched_c: usize,
    pub total_vis: usize,
    pub theme_idx: usize,
    pub theme_name: String,
    pub language: Language,
    pub keys: KeyBindings,
    pub todo_path: PathBuf,
    pub legacy_path: PathBuf,
    pub tab_x0: [i32; 3],
    pub tab_x1: [i32; 3],
    pub utf8: bool,
}

impl App {
    #[must_use]
    pub fn new() -> App {
        let (todo_path, legacy_path) = storage::build_paths();
        App {
            todos: Vec::new(),
            notes: Vec::new(),
            sel: 0,
            sel_note: 0,
            sel_sched: 0,
            view: View::Tasks,
            search: String::new(),
            filter_tag: String::new(),
            vis: Vec::new(),
            note_vis: Vec::new(),
            sched_vis: Vec::new(),
            list_top: 0,
            note_top: 0,
            sched_top: 0,
            smsg: String::new(),
            smsg_ttl: 0,
            celebrate: 0,
            utags: Vec::new(),
            utag_counts: Vec::new(),
            tag_cnt_for: Vec::new(),
            tags_dirty: true,
            pend: 0,
            done_c: 0,
            pin_c: 0,
            sched_c: 0,
            total_vis: 0,
            theme_idx: 0,
            theme_name: "meow".to_string(),
            language: Language::English,
            keys: KeyBindings::default(),
            todo_path,
            legacy_path,
            tab_x0: [-1; 3],
            tab_x1: [-1; 3],
            utf8: false,
        }
    }

    pub fn set_smsg(&mut self, message: &str) {
        self.smsg = message.to_string();
        self.smsg_ttl = 5;
    }

    pub fn rebuild_tag_cache(&mut self, now: i64) {
        self.utags.clear();
        self.utag_counts.clear();
        for todo in &self.todos {
            if todo.tag.is_empty() || todo.tag == "none" {
                continue;
            }
            if is_hidden(todo, now) {
                continue;
            }
            if let Some(utag_index) = self.utags.iter().position(|utag| utag == &todo.tag) {
                self.utag_counts[utag_index] += 1;
            } else if self.utags.len() < MAX_UTAGS {
                self.utags.push(todo.tag.clone());
                self.utag_counts.push(1);
            }
        }
        self.tag_cnt_for = vec![0; self.todos.len()];
        for (task_index, todo) in self.todos.iter().enumerate() {
            if let Some(utag_index) = self.utags.iter().position(|utag| utag == &todo.tag) {
                self.tag_cnt_for[task_index] = self.utag_counts[utag_index];
            }
        }
        self.tags_dirty = false;
    }

    pub fn recount(&mut self, now: i64) {
        self.pend = 0;
        self.done_c = 0;
        self.pin_c = 0;
        self.sched_c = 0;
        for todo in &self.todos {
            if is_hidden(todo, now) {
                self.sched_c += 1;
                continue;
            }
            if todo.done {
                self.done_c += 1;
            } else {
                self.pend += 1;
            }
            if todo.pinned {
                self.pin_c += 1;
            }
        }
        self.total_vis = self.pend + self.done_c;
    }

    pub fn rebuild_vis(&mut self, now: i64) {
        self.todos.sort_by_key(todo_class);
        self.vis.clear();
        let search_lower = self.search.to_lowercase();
        for (task_index, todo) in self.todos.iter().enumerate() {
            if is_hidden(todo, now) {
                continue;
            }
            if !self.filter_tag.is_empty() && todo.tag != self.filter_tag {
                continue;
            }
            if !self.search.is_empty() && !todo.text.to_lowercase().contains(&search_lower) {
                continue;
            }
            self.vis.push(task_index);
        }
        if self.sel >= self.vis.len() {
            self.sel = self.vis.len().saturating_sub(1);
        }
        self.tags_dirty = true;
    }

    pub fn rebuild_note_vis(&mut self) {
        self.note_vis.clear();
        let search_lower = self.search.to_lowercase();
        for (note_index, note) in self.notes.iter().enumerate() {
            if !self.search.is_empty() && !note.text.to_lowercase().contains(&search_lower) {
                continue;
            }
            self.note_vis.push(note_index);
        }
        if self.sel_note >= self.note_vis.len() {
            self.sel_note = self.note_vis.len().saturating_sub(1);
        }
    }

    pub fn rebuild_sched_vis(&mut self, now: i64) {
        self.sched_vis.clear();
        let search_lower = self.search.to_lowercase();
        for (task_index, todo) in self.todos.iter().enumerate() {
            if !is_hidden(todo, now) {
                continue;
            }
            if !self.search.is_empty() && !todo.text.to_lowercase().contains(&search_lower) {
                continue;
            }
            self.sched_vis.push(task_index);
        }
        let todos = &self.todos;
        self.sched_vis
            .sort_by_key(|&task_index| todos[task_index].sched_at);
        if self.sel_sched >= self.sched_vis.len() {
            self.sel_sched = self.sched_vis.len().saturating_sub(1);
        }
    }

    pub fn move_to_front(&mut self, task_index: usize) {
        let todo = self.todos.remove(task_index);
        self.todos.insert(0, todo);
    }

    pub fn process_reveals(&mut self, now: i64) -> bool {
        let mut revealed_indices: Vec<usize> = Vec::new();
        for (task_index, todo) in self.todos.iter().enumerate() {
            if todo.sched_at != 0 && todo.sched_at <= now {
                revealed_indices.push(task_index);
            }
        }
        if revealed_indices.is_empty() {
            return false;
        }
        let todos = &self.todos;
        revealed_indices.sort_by(|&left_index, &right_index| {
            todos[right_index].sched_at.cmp(&todos[left_index].sched_at)
        });
        let mut revealed_set = vec![false; self.todos.len()];
        for &task_index in &revealed_indices {
            revealed_set[task_index] = true;
        }
        let mut reordered_todos: Vec<Todo> = Vec::with_capacity(self.todos.len());
        for &task_index in revealed_indices.iter().rev() {
            let mut todo = self.todos[task_index].clone();
            todo.sched_at = 0;
            reordered_todos.push(todo);
        }
        for index in 0..self.todos.len() {
            if !revealed_set[index] {
                reordered_todos.push(self.todos[index].clone());
            }
        }
        self.todos = reordered_todos;
        true
    }

    pub fn switch_view(&mut self, view: View, now: i64) {
        self.view = view;
        match view {
            View::Tasks => self.rebuild_vis(now),
            View::Sched => self.rebuild_sched_vis(now),
            View::Notes => self.rebuild_note_vis(),
        }
        self.list_top = 0;
        self.note_top = 0;
        self.sched_top = 0;
        let strings = crate::settings::text(self.language);
        self.set_smsg(match view {
            View::Tasks => strings.msg_tasks_tab,
            View::Sched => strings.msg_sched_tab,
            View::Notes => strings.msg_notes_tab,
        });
    }

    #[must_use]
    pub fn active_len(&self) -> usize {
        match self.view {
            View::Tasks => self.vis.len(),
            View::Sched => self.sched_vis.len(),
            View::Notes => self.note_vis.len(),
        }
    }

    #[must_use]
    pub fn active_sel(&self) -> usize {
        match self.view {
            View::Tasks => self.sel,
            View::Sched => self.sel_sched,
            View::Notes => self.sel_note,
        }
    }

    pub fn set_active_sel(&mut self, selection: usize) {
        match self.view {
            View::Tasks => self.sel = selection,
            View::Sched => self.sel_sched = selection,
            View::Notes => self.sel_note = selection,
        }
    }

    #[must_use]
    pub fn active_top(&self) -> usize {
        match self.view {
            View::Tasks => self.list_top,
            View::Sched => self.sched_top,
            View::Notes => self.note_top,
        }
    }

    pub fn set_active_top(&mut self, top: usize) {
        match self.view {
            View::Tasks => self.list_top = top,
            View::Sched => self.sched_top = top,
            View::Notes => self.note_top = top,
        }
    }

    #[must_use]
    pub fn selected_todo_index(&self) -> Option<usize> {
        match self.view {
            View::Tasks => self.vis.get(self.sel).copied(),
            View::Sched => self.sched_vis.get(self.sel_sched).copied(),
            View::Notes => None,
        }
    }

    #[must_use]
    pub fn selected_note_index(&self) -> Option<usize> {
        match self.view {
            View::Notes => self.note_vis.get(self.sel_note).copied(),
            _ => None,
        }
    }
}
