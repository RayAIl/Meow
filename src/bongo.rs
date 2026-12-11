// Арт bongo-кота (braille + ASCII-запасной вариант), строки настроения, определение UTF-8.

#![warn(clippy::all, clippy::pedantic)]

use crate::{
    constants::BC_H,
    settings::{self, Language},
};
use std::env::var;

pub const BONGO_UTF8: [&str; BC_H] = [
    "⠀⠀⠀⠀⠀⠀⢀⣿⡀⠀⠀⠀⠀⠀⠀⠀⠀",
    "⠀⠀⠀⠀⠀⢀⣾⣿⡇⠀⠀⠀⠀⠀⢀⣼⡇",
    "⠀⠀⠀⠀⠀⣸⣿⣿⡇⠀⠀⠀⠀⣴⣿⣿⠃",
    "⠀⠀⠀⠀⢠⣿⣿⣿⣇⠀⠀⢀⣾⣿⣿⣿⠀",
    "⠀⠀⠀⣴⣿⣿⣿⣿⣿⣿⣷⣿⣿⣿⣿⡟⠀",
    "⠀⠀⢰⡿⣭⠀⠘⣿⣿⣿⠿⠿⠿⣿⣿⠃⠀",
    "⠒⠒⠸⣿⣛⡀⣀⣿⣿⡟⣿⠀⠀⢹⣿⡇⠀",
    "⠚⠉⠀⠈⠻⣿⣿⣿⣿⣿⣭⣤⣤⣿⡟⠁⠀",
    "⠀⠀⠀⠀⠀⠀⠈⠙⠛⠛⠛⠛⠛⠁⠀⠒⠤",
    "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠑⠀⠀",
];

pub const BONGO_ASCII: [&str; BC_H] = [
    "        .       .        ",
    "        |\\_---_/|       ",
    "       /   o_o   \\      ",
    "       |    U    |       ",
    "      \\  ._I_.  /       ",
    "        `-_____-'        ",
    "                         ",
    "                         ",
    "                         ",
    "",
];

#[must_use]
pub fn bongo_art(utf8: bool) -> &'static [&'static str; BC_H] {
    if utf8 { &BONGO_UTF8 } else { &BONGO_ASCII }
}

#[must_use]
pub fn bongo_mood(pending: usize, todo_count: usize, language: Language) -> &'static str {
    let strings = settings::text(language);
    if pending == 0 && todo_count > 0 {
        strings.mood_all_done
    } else if pending == 0 {
        strings.mood_add_task
    } else if pending == 1 {
        strings.mood_one_more
    } else if pending <= 3 {
        strings.mood_almost
    } else if pending <= 7 {
        strings.mood_productive
    } else {
        strings.mood_many
    }
}

// Определение UTF-8: проверяем LC_ALL / LC_CTYPE / LANG на подстроку "utf".
#[must_use]
pub fn detect_utf8() -> bool {
    for locale_key in ["LC_ALL", "LC_CTYPE", "LANG"] {
        if let Ok(locale_value) = var(locale_key)
            && !locale_value.is_empty()
            && locale_value.to_ascii_lowercase().contains("utf")
        {
            return true;
        }
    }
    false
}
