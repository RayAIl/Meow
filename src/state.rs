// Application state: replaces all C globals, plus sort/filter/reveal logic.

use std::path::PathBuf;

use crate::constants::*;
use crate::model::{is_hidden, todo_class, Note, Todo, View};
use crate::storage;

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
    // tag cache
    pub utags: Vec<String>,
    pub utag_counts: Vec<usize>,
    pub tag_cnt_for: Vec<usize>,
    pub tags_dirty: bool,
    // frame-cached counts
    pub pend: usize,
    pub done_c: usize,
    pub pin_c: usize,
    pub sched_c: usize,
    pub total_vis: usize,
    // theme
    pub theme_idx: usize,
    pub theme_name: String,
    // paths
    pub todo_path: PathBuf,
    pub legacy_path: PathBuf,
    // clickable tab label rectangles (screen columns), set each frame by ui::draw_top
    pub tab_x0: [i32; 3],
    pub tab_x1: [i32; 3],
    pub utf8: bool,
}

impl App {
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
            theme_name: "meowdo".to_string(),
            todo_path,
            legacy_path,
            tab_x0: [-1; 3],
            tab_x1: [-1; 3],
            utf8: false,
        }
    }

    pub fn set_smsg(&mut self, m: &str) {
        self.smsg = m.to_string();
        self.smsg_ttl = 5;
    }

    pub fn rebuild_tag_cache(&mut self, now: i64) {
        self.utags.clear();
        self.utag_counts.clear();
        for t in &self.todos {
            if t.tag.is_empty() || t.tag == "none" {
                continue;
            }
            if is_hidden(t, now) {
                continue;
            }
            if let Some(j) = self.utags.iter().position(|u| u == &t.tag) {
                self.utag_counts[j] += 1;
            } else if self.utags.len() < MAX_UTAGS {
                self.utags.push(t.tag.clone());
                self.utag_counts.push(1);
            }
        }
        self.tag_cnt_for = vec![0; self.todos.len()];
        for (i, t) in self.todos.iter().enumerate() {
            if let Some(j) = self.utags.iter().position(|u| u == &t.tag) {
                self.tag_cnt_for[i] = self.utag_counts[j];
            }
        }
        self.tags_dirty = false;
    }

    // one pass to count pending/done/pinned/scheduled
    pub fn recount(&mut self, now: i64) {
        self.pend = 0;
        self.done_c = 0;
        self.pin_c = 0;
        self.sched_c = 0;
        for t in &self.todos {
            if is_hidden(t, now) {
                self.sched_c += 1;
                continue;
            }
            if t.done {
                self.done_c += 1;
            } else {
                self.pend += 1;
            }
            if t.pinned {
                self.pin_c += 1;
            }
        }
        self.total_vis = self.pend + self.done_c; // tasks visible in the TASKS tab
    }

    pub fn rebuild_vis(&mut self, now: i64) {
        // stable class sort — preserves manual (J/K) order within groups
        self.todos.sort_by_key(todo_class);
        self.vis.clear();
        let ndl = self.search.to_lowercase();
        for (i, t) in self.todos.iter().enumerate() {
            if is_hidden(t, now) {
                continue;
            }
            if !self.filter_tag.is_empty() && t.tag != self.filter_tag {
                continue;
            }
            if !self.search.is_empty() && !t.text.to_lowercase().contains(&ndl) {
                continue;
            }
            self.vis.push(i);
        }
        if self.sel >= self.vis.len() {
            self.sel = self.vis.len().saturating_sub(1);
        }
        self.tags_dirty = true;
    }

    pub fn rebuild_note_vis(&mut self) {
        self.note_vis.clear();
        let ndl = self.search.to_lowercase();
        for (i, n) in self.notes.iter().enumerate() {
            if !self.search.is_empty() && !n.text.to_lowercase().contains(&ndl) {
                continue;
            }
            self.note_vis.push(i);
        }
        if self.sel_note >= self.note_vis.len() {
            self.sel_note = self.note_vis.len().saturating_sub(1);
        }
    }

    pub fn rebuild_sched_vis(&mut self, now: i64) {
        self.sched_vis.clear();
        let ndl = self.search.to_lowercase();
        for (i, t) in self.todos.iter().enumerate() {
            if !is_hidden(t, now) {
                continue;
            }
            if !self.search.is_empty() && !t.text.to_lowercase().contains(&ndl) {
                continue;
            }
            self.sched_vis.push(i);
        }
        // soonest first (stable, like the C insertion sort)
        let todos = &self.todos;
        self.sched_vis.sort_by_key(|&i| todos[i].sched_at);
        if self.sel_sched >= self.sched_vis.len() {
            self.sel_sched = self.sched_vis.len().saturating_sub(1);
        }
    }

    // move task to array position 0 (displayed at top of its sort group)
    pub fn move_to_front(&mut self, i: usize) {
        let t = self.todos.remove(i);
        self.todos.insert(0, t);
    }

    // reveal every task whose schedule time has arrived: move to the top of the
    // list (below pinned, which the class sort keeps above) and clear sched_at.
    pub fn process_reveals(&mut self, now: i64) -> bool {
        let mut idx: Vec<usize> = Vec::new();
        for (i, t) in self.todos.iter().enumerate() {
            if t.sched_at != 0 && t.sched_at <= now {
                idx.push(i);
            }
        }
        if idx.is_empty() {
            return false;
        }
        // sort revealed indices newest-first so that, when each is moved to
        // the front, the oldest ends up on top
        let todos = &self.todos;
        idx.sort_by(|&a, &b| todos[b].sched_at.cmp(&todos[a].sched_at));

        let mut taken = vec![false; self.todos.len()];
        for &i in &idx {
            taken[i] = true;
        }
        let mut scratch: Vec<Todo> = Vec::with_capacity(self.todos.len());
        for &i in idx.iter().rev() {
            // oldest first at the top
            let mut t = self.todos[i].clone();
            t.sched_at = 0;
            scratch.push(t);
        }
        for i in 0..self.todos.len() {
            if !taken[i] {
                scratch.push(self.todos[i].clone());
            }
        }
        self.todos = scratch;
        true
    }

    // switch the active tab (Tab key and mouse clicks); resets scroll positions
    pub fn switch_view(&mut self, v: View, now: i64) {
        self.view = v;
        match v {
            View::Tasks => self.rebuild_vis(now),
            View::Sched => self.rebuild_sched_vis(now),
            View::Notes => self.rebuild_note_vis(),
        }
        self.list_top = 0;
        self.note_top = 0;
        self.sched_top = 0;
        self.set_smsg(match v {
            View::Tasks => "tasks tab",
            View::Sched => "scheduled tab",
            View::Notes => "notes tab",
        });
    }

    // helpers for the active tab (used by the main loop and mouse handler)
    pub fn active_len(&self) -> usize {
        match self.view {
            View::Tasks => self.vis.len(),
            View::Sched => self.sched_vis.len(),
            View::Notes => self.note_vis.len(),
        }
    }

    pub fn active_sel(&self) -> usize {
        match self.view {
            View::Tasks => self.sel,
            View::Sched => self.sel_sched,
            View::Notes => self.sel_note,
        }
    }

    pub fn set_active_sel(&mut self, v: usize) {
        match self.view {
            View::Tasks => self.sel = v,
            View::Sched => self.sel_sched = v,
            View::Notes => self.sel_note = v,
        }
    }

    pub fn active_top(&self) -> usize {
        match self.view {
            View::Tasks => self.list_top,
            View::Sched => self.sched_top,
            View::Notes => self.note_top,
        }
    }

    pub fn set_active_top(&mut self, v: usize) {
        match self.view {
            View::Tasks => self.list_top = v,
            View::Sched => self.sched_top = v,
            View::Notes => self.note_top = v,
        }
    }

    pub fn selected_todo_index(&self) -> Option<usize> {
        match self.view {
            View::Tasks => self.vis.get(self.sel).copied(),
            View::Sched => self.sched_vis.get(self.sel_sched).copied(),
            View::Notes => None,
        }
    }

    pub fn selected_note_index(&self) -> Option<usize> {
        match self.view {
            View::Notes => self.note_vis.get(self.sel_note).copied(),
            _ => None,
        }
    }
}
