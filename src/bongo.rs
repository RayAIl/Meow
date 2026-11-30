// Bongo cat art (braille + ASCII fallback), mood lines, UTF-8 detection.

use crate::constants::BC_H;

pub const BONGO_UTF8: [&str; BC_H] = [
    "⠀⠀⠀⠀⠀⠀⢀⣿⡀⠀⠀⠀⠀⠀⠀⠀⠀",
    "⠀⠀⠀⠀⠀⢀⣾⣿⡇⠀⠀⠀⠀⠀⢀⣼⡇",
    "⠀⠀⠀⠀⠀⣸⣿⣿⡇⠀⠀⠀⠀⣴⣿⣿⠃",
    "⠀⠀⠀⠀⢠⣿⣿⣿⣇⠀⠀⢀⣾⣿⣿⣿⠀",
    "⠀⠀⠀⣴⣿⣿⣿⣿⣿⣿⣷⣿⣿⣿⣿⡟⠀",
    "⠀⠀⢰⡿⠉⠀⡜⣿⣿⣿⡿⠿⢿⣿⣿⠃⠀",
    "⠒⠒⠸⣿⣄⡘⣃⣿⣿⡟⢰⠃⠀⢹⣿⡇⠀",
    "⠚⠉⠀⠈⠻⣿⣿⣿⣿⣿⣮⣤⣤⣿⡟⠁⠀",
    "⠀⠀⠀⠀⠀⠀⠈⠙⠛⠛⠛⠛⠛⠁⠀⠒⠤",
    "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠑⠀⠀",
];

pub const BONGO_ASCII: [&str; BC_H] = [
    "        .       .        ",
    "        |\\_---_/|        ",
    "       /   o_o   \\       ",
    "       |    U    |       ",
    "      \\  ._I_.  /       ",
    "        `-_____-'        ",
    "                         ",
    "                         ",
    "                         ",
    "",
];

pub fn bongo_art(utf8: bool) -> &'static [&'static str; BC_H] {
    if utf8 {
        &BONGO_UTF8
    } else {
        &BONGO_ASCII
    }
}

pub fn bongo_mood(pending: usize, todo_count: usize) -> &'static str {
    if pending == 0 && todo_count > 0 {
        "  purrfect!! all done~ "
    } else if pending == 0 {
        "  add a task nya~"
    } else if pending == 1 {
        "  one more! you got it!"
    } else if pending <= 3 {
        "  almost there, meow~"
    } else if pending <= 7 {
        "  *meow meow! you productive nya~*"
    } else {
        "  !!so many tasks hiss! "
    }
}

// UTF-8 detection: check LC_ALL / LC_CTYPE / LANG for UTF-8.
pub fn detect_utf8() -> bool {
    for key in ["LC_ALL", "LC_CTYPE", "LANG"] {
        if let Ok(v) = std::env::var(key) {
            if !v.is_empty() && v.to_ascii_lowercase().contains("utf") {
                return true;
            }
        }
    }
    false
}
