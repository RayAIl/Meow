// Переназначаемые горячие клавиши. Каждое действие -> код клавиши (как в ncurses).
// Значения по умолчанию совпадают с изначальной раскладкой meowdo.
// Сохраняются в meowdo.json alongside theme/language.

#![warn(clippy::all, clippy::pedantic)]

use serde::{Deserialize, Serialize};

// Специальные клавиши, которые НЕ переназначаются (всегда активны):
// KEY_UP/DOWN/LEFT/RIGHT, KEY_HOME/END, KEY_NPAGE/PPAGE, KEY_BTAB, KEY_DC,
// KEY_ENTER, '\n'/'\r', Esc(27), Tab('\t'). Переназначаются только буквенные/
// символьные действия ниже.

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyBindings {
    #[serde(default = "d_quit")]
    pub quit: i32,
    #[serde(default = "d_down")]
    pub down: i32,
    #[serde(default = "d_up")]
    pub up: i32,
    #[serde(default = "d_top")]
    pub top: i32,
    #[serde(default = "d_bottom")]
    pub bottom: i32,
    #[serde(default = "d_move_down")]
    pub move_down: i32,
    #[serde(default = "d_move_up")]
    pub move_up: i32,
    #[serde(default = "d_new")]
    pub new: i32,
    #[serde(default = "d_edit")]
    pub edit: i32,
    #[serde(default = "d_edit_desc")]
    pub edit_desc: i32,
    #[serde(default = "d_view_desc")]
    pub view_desc: i32,
    #[serde(default = "d_toggle_done")]
    pub toggle_done: i32,
    #[serde(default = "d_pin")]
    pub pin: i32,
    #[serde(default = "d_tag")]
    pub tag: i32,
    #[serde(default = "d_schedule")]
    pub schedule: i32,
    #[serde(default = "d_unschedule")]
    pub unschedule: i32,
    #[serde(default = "d_delete")]
    pub delete: i32,
    #[serde(default = "d_delete_all")]
    pub delete_all: i32,
    #[serde(default = "d_search")]
    pub search: i32,
    #[serde(default = "d_show_all")]
    pub show_all: i32,
    #[serde(default = "d_theme")]
    pub theme: i32,
    #[serde(default = "d_settings")]
    pub settings: i32,
}

fn d_quit() -> i32 {
    'q' as i32
}
fn d_down() -> i32 {
    'j' as i32
}
fn d_up() -> i32 {
    'k' as i32
}
fn d_top() -> i32 {
    'g' as i32
}
fn d_bottom() -> i32 {
    'G' as i32
}
fn d_move_down() -> i32 {
    'J' as i32
}
fn d_move_up() -> i32 {
    'K' as i32
}
fn d_new() -> i32 {
    'n' as i32
}
fn d_edit() -> i32 {
    'e' as i32
}
fn d_edit_desc() -> i32 {
    'm' as i32
}
fn d_view_desc() -> i32 {
    'v' as i32
}
fn d_toggle_done() -> i32 {
    ' ' as i32
}
fn d_pin() -> i32 {
    'p' as i32
}
fn d_tag() -> i32 {
    't' as i32
}
fn d_schedule() -> i32 {
    'S' as i32
}
fn d_unschedule() -> i32 {
    'u' as i32
}
fn d_delete() -> i32 {
    'd' as i32
}
fn d_delete_all() -> i32 {
    'D' as i32
}
fn d_search() -> i32 {
    '/' as i32
}
fn d_show_all() -> i32 {
    '0' as i32
}
fn d_theme() -> i32 {
    'T' as i32
}
fn d_settings() -> i32 {
    ',' as i32
}

impl Default for KeyBindings {
    fn default() -> Self {
        Self {
            quit: d_quit(),
            down: d_down(),
            up: d_up(),
            top: d_top(),
            bottom: d_bottom(),
            move_down: d_move_down(),
            move_up: d_move_up(),
            new: d_new(),
            edit: d_edit(),
            edit_desc: d_edit_desc(),
            view_desc: d_view_desc(),
            toggle_done: d_toggle_done(),
            pin: d_pin(),
            tag: d_tag(),
            schedule: d_schedule(),
            unschedule: d_unschedule(),
            delete: d_delete(),
            delete_all: d_delete_all(),
            search: d_search(),
            show_all: d_show_all(),
            theme: d_theme(),
            settings: d_settings(),
        }
    }
}

// Пары (действие, текущая клавиша) для отображения в редакторе раскладки.
// Порядок = порядок строк в меню.
#[must_use]
pub fn editable_bindings(keys: &KeyBindings) -> Vec<(&'static str, i32)> {
    vec![
        ("quit", keys.quit),
        ("down", keys.down),
        ("up", keys.up),
        ("top", keys.top),
        ("bottom", keys.bottom),
        ("move_down", keys.move_down),
        ("move_up", keys.move_up),
        ("new", keys.new),
        ("edit", keys.edit),
        ("edit_desc", keys.edit_desc),
        ("view_desc", keys.view_desc),
        ("toggle_done", keys.toggle_done),
        ("pin", keys.pin),
        ("tag", keys.tag),
        ("schedule", keys.schedule),
        ("unschedule", keys.unschedule),
        ("delete", keys.delete),
        ("delete_all", keys.delete_all),
        ("search", keys.search),
        ("show_all", keys.show_all),
        ("theme", keys.theme),
        ("settings", keys.settings),
    ]
}

// Применяет новую клавишу к действию; возвращает true, если действие известно.
pub fn rebind(keys: &mut KeyBindings, action: &str, code: i32) -> bool {
    match action {
        "quit" => keys.quit = code,
        "down" => keys.down = code,
        "up" => keys.up = code,
        "top" => keys.top = code,
        "bottom" => keys.bottom = code,
        "move_down" => keys.move_down = code,
        "move_up" => keys.move_up = code,
        "new" => keys.new = code,
        "edit" => keys.edit = code,
        "edit_desc" => keys.edit_desc = code,
        "view_desc" => keys.view_desc = code,
        "toggle_done" => keys.toggle_done = code,
        "pin" => keys.pin = code,
        "tag" => keys.tag = code,
        "schedule" => keys.schedule = code,
        "unschedule" => keys.unschedule = code,
        "delete" => keys.delete = code,
        "delete_all" => keys.delete_all = code,
        "search" => keys.search = code,
        "show_all" => keys.show_all = code,
        "theme" => keys.theme = code,
        "settings" => keys.settings = code,
        _ => return false,
    }
    true
}

// Сбрасывает все действия к дефолтной раскладке.
pub fn reset_to_default(keys: &mut KeyBindings) {
    *keys = KeyBindings::default();
}
