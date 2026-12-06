// Темы: у каждой две палитры — "ext" (256 цветов, COLORS >= 256)
// и "ansi" (запасная на 8 цветов). Приоритет: --theme > MEOW_THEME > сохранённая > meow.

#![warn(clippy::all, clippy::pedantic)]

use ncurses::{
    COLOR_BLACK as BLACK, COLOR_BLUE as BLUE, COLOR_CYAN as CYAN, COLOR_GREEN as GREEN,
    COLOR_MAGENTA as MAGENTA, COLOR_RED as RED, COLOR_WHITE as WHITE, COLOR_YELLOW as YELLOW,
    COLORS, init_pair,
};

use crate::constants::{
    C_BEAT, C_BONGO, C_BORDER, C_DONE, C_GREEN, C_HDR, C_PEND, C_PIN, C_SBAR, C_SEARCH, C_SEL,
    C_TAG1, C_TAG2, C_TAG3, C_TAG4, C_TAG5, C_TAG6, C_TAG7, C_TAG8, C_TITLE, C_TOPBAR,
};

use std::env::var;

#[derive(Clone, Copy)]
pub struct ThemeSpec {
    pub border: i16,
    pub topbar_fg: i16,
    pub topbar_bg: i16,
    pub sel_fg: i16,
    pub sel_bg: i16,
    pub done: i16,
    pub pend: i16,
    pub bongo: i16,
    pub sbar_fg: i16,
    pub sbar_bg: i16,
    pub hdr: i16,
    pub green: i16,
    pub pin: i16,
    pub search_fg: i16,
    pub search_bg: i16,
    pub beat_fg: i16,
    pub beat_bg: i16,
    pub title_fg: i16,
    pub title_bg: i16,
    pub tag: [i16; 6],
    pub tag7: i16,
    pub tag8_fg: i16,
    pub tag8_bg: i16,
}

// Позиционный конструктор keeps таблицу тем такой же компактной, как в C.
#[allow(clippy::too_many_arguments)]
const fn spec(
    border: i16,
    topbar: (i16, i16),
    sel: (i16, i16),
    done: i16,
    pend: i16,
    bongo: i16,
    sbar: (i16, i16),
    hdr: i16,
    green: i16,
    pin: i16,
    search: (i16, i16),
    beat: (i16, i16),
    title: (i16, i16),
    tag: [i16; 6],
    tag7: i16,
    tag8: (i16, i16),
) -> ThemeSpec {
    ThemeSpec {
        border,
        topbar_fg: topbar.0,
        topbar_bg: topbar.1,
        sel_fg: sel.0,
        sel_bg: sel.1,
        done,
        pend,
        bongo,
        sbar_fg: sbar.0,
        sbar_bg: sbar.1,
        hdr,
        green,
        pin,
        search_fg: search.0,
        search_bg: search.1,
        beat_fg: beat.0,
        beat_bg: beat.1,
        title_fg: title.0,
        title_bg: title.1,
        tag,
        tag7,
        tag8_fg: tag8.0,
        tag8_bg: tag8.1,
    }
}

pub struct Theme {
    pub name: &'static str,
    pub ext: ThemeSpec,
    pub ansi: ThemeSpec,
}

pub const THEMES: [Theme; 8] = [
    Theme {
        name: "meow",
        // Классическая ANSI — следует палитре терминала (любой фон).
        ext: spec(
            CYAN,
            (BLACK, MAGENTA),
            (BLACK, CYAN),
            WHITE,
            YELLOW,
            MAGENTA,
            (BLACK, BLUE),
            CYAN,
            GREEN,
            RED,
            (BLACK, YELLOW),
            (BLACK, YELLOW),
            (BLACK, CYAN),
            [GREEN, YELLOW, CYAN, MAGENTA, RED, BLUE],
            WHITE,
            (GREEN, BLUE),
        ),
        ansi: spec(
            CYAN,
            (BLACK, MAGENTA),
            (BLACK, CYAN),
            WHITE,
            YELLOW,
            MAGENTA,
            (BLACK, BLUE),
            CYAN,
            GREEN,
            RED,
            (BLACK, YELLOW),
            (BLACK, YELLOW),
            (BLACK, CYAN),
            [GREEN, YELLOW, CYAN, MAGENTA, RED, BLUE],
            WHITE,
            (GREEN, BLUE),
        ),
    },
    Theme {
        name: "midnight",
        // Высококонтрастные яркие цвета для тёмного фона.
        ext: spec(
            12,
            (15, 4),
            (0, 14),
            8,
            11,
            13,
            (15, 4),
            12,
            10,
            9,
            (0, 11),
            (0, 11),
            (0, 14),
            [10, 11, 14, 13, 9, 12],
            15,
            (10, 4),
        ),
        // Запасная на 8 цветов — синяя полоса выделения.
        ansi: spec(
            4,
            (7, 4),
            (0, 4),
            7,
            3,
            5,
            (7, 4),
            4,
            2,
            1,
            (0, 3),
            (0, 3),
            (0, 6),
            [2, 3, 6, 5, 1, 4],
            7,
            (2, 4),
        ),
    },
    Theme {
        name: "dracula",
        // Фон #282a36, розовые акценты.
        ext: spec(
            61,
            (235, 141),
            (235, 117),
            61,
            228,
            141,
            (235, 61),
            117,
            84,
            212,
            (235, 228),
            (235, 228),
            (235, 117),
            [84, 228, 117, 141, 212, 215],
            254,
            (84, 61),
        ),
        // Запасная на 8 цветов — розовые/пурпурные акценты.
        ansi: spec(
            6,
            (0, 5),
            (0, 6),
            7,
            5,
            5,
            (0, 4),
            6,
            2,
            1,
            (0, 3),
            (0, 3),
            (0, 6),
            [2, 5, 6, 3, 1, 4],
            7,
            (2, 4),
        ),
    },
    Theme {
        name: "gruvbox",
        // Фон #282828, тёплая палитра, оранжевый pin.
        ext: spec(
            109,
            (235, 208),
            (235, 142),
            245,
            214,
            175,
            (223, 237),
            214,
            142,
            208,
            (235, 214),
            (235, 214),
            (235, 142),
            [142, 214, 108, 109, 208, 175],
            223,
            (142, 237),
        ),
        ansi: spec(
            4,
            (0, 3),
            (0, 2),
            7,
            3,
            5,
            (0, 4),
            3,
            2,
            1,
            (0, 3),
            (0, 3),
            (0, 2),
            [2, 3, 6, 5, 1, 5],
            7,
            (2, 4),
        ),
    },
    Theme {
        name: "nord",
        // Фон #2e3440, палитра frost, мягкий красный pin.
        ext: spec(
            109,
            (236, 109),
            (236, 110),
            240,
            187,
            139,
            (254, 237),
            110,
            150,
            168,
            (236, 187),
            (236, 187),
            (236, 110),
            [150, 187, 108, 139, 168, 173],
            254,
            (150, 237),
        ),
        // Запасная на 8 цветов — голубые активные, синий pin.
        ansi: spec(
            4,
            (0, 4),
            (0, 6),
            7,
            6,
            5,
            (0, 4),
            4,
            2,
            4,
            (0, 3),
            (0, 3),
            (0, 6),
            [2, 6, 3, 5, 1, 4],
            7,
            (2, 4),
        ),
    },
    Theme {
        name: "solarized-light",
        // Фон #fdf6e3, оранжевый pin.
        ext: spec(
            241,
            (230, 136),
            (230, 36),
            245,
            136,
            162,
            (230, 241),
            32,
            106,
            166,
            (230, 166),
            (230, 166),
            (230, 36),
            [106, 136, 36, 162, 166, 32],
            241,
            (106, 241),
        ),
        // Запасная на 8 цветов — чёрный текст готовых задач для светлого фона.
        ansi: spec(
            4,
            (0, 3),
            (0, 6),
            0,
            3,
            5,
            (0, 4),
            4,
            2,
            1,
            (0, 3),
            (0, 3),
            (0, 6),
            [2, 3, 6, 5, 1, 4],
            0,
            (2, 4),
        ),
    },
    Theme {
        name: "white",
        // Монохромная белая — чёрно-белый вид терминала.
        ext: spec(
            245,
            (16, 231),
            (16, 245),
            239,
            231,
            231,
            (231, 236),
            250,
            231,
            231,
            (16, 231),
            (16, 231),
            (16, 245),
            [231, 250, 245, 239, 244, 252],
            231,
            (16, 231),
        ),
        // Запасная на 8 цветов — всё белое, инверсные полосы.
        ansi: spec(
            7,
            (0, 7),
            (0, 7),
            7,
            7,
            7,
            (0, 7),
            7,
            7,
            7,
            (0, 7),
            (0, 7),
            (0, 7),
            [7, 7, 7, 7, 7, 7],
            7,
            (0, 7),
        ),
    },
    Theme {
        name: "green",
        // Монохромная зелёная — классический люминофорный терминал.
        ext: spec(
            28,
            (16, 34),
            (16, 34),
            22,
            46,
            46,
            (46, 22),
            118,
            46,
            82,
            (16, 46),
            (16, 46),
            (16, 34),
            [46, 82, 118, 76, 34, 28],
            46,
            (16, 34),
        ),
        // Запасная на 8 цветов — всё зелёное, инверсные полосы.
        ansi: spec(
            2,
            (0, 2),
            (0, 2),
            2,
            2,
            2,
            (0, 2),
            2,
            2,
            2,
            (0, 2),
            (0, 2),
            (0, 2),
            [2, 2, 2, 2, 2, 2],
            2,
            (0, 2),
        ),
    },
];

#[must_use]
pub fn theme_index_by_name(name: &str) -> Option<usize> {
    THEMES.iter().position(|theme| theme.name == name)
}

fn apply_spec(theme_spec: &ThemeSpec) {
    init_pair(C_BORDER, theme_spec.border, -1);
    init_pair(C_TOPBAR, theme_spec.topbar_fg, theme_spec.topbar_bg);
    init_pair(C_SEL, theme_spec.sel_fg, theme_spec.sel_bg);
    init_pair(C_DONE, theme_spec.done, -1);
    init_pair(C_PEND, theme_spec.pend, -1);
    init_pair(C_BONGO, theme_spec.bongo, -1);
    init_pair(C_SBAR, theme_spec.sbar_fg, theme_spec.sbar_bg);
    init_pair(C_HDR, theme_spec.hdr, -1);
    init_pair(C_GREEN, theme_spec.green, -1);
    init_pair(C_PIN, theme_spec.pin, -1);
    init_pair(C_TAG1, theme_spec.tag[0], -1);
    init_pair(C_TAG2, theme_spec.tag[1], -1);
    init_pair(C_TAG3, theme_spec.tag[2], -1);
    init_pair(C_TAG4, theme_spec.tag[3], -1);
    init_pair(C_SEARCH, theme_spec.search_fg, theme_spec.search_bg);
    init_pair(C_BEAT, theme_spec.beat_fg, theme_spec.beat_bg);
    init_pair(C_TITLE, theme_spec.title_fg, theme_spec.title_bg);
    init_pair(C_TAG5, theme_spec.tag[4], -1);
    init_pair(C_TAG6, theme_spec.tag[5], -1);
    init_pair(C_TAG7, theme_spec.tag7, -1);
    init_pair(C_TAG8, theme_spec.tag8_fg, theme_spec.tag8_bg);
}

pub fn apply_theme(theme_index: usize) {
    let theme = &THEMES[theme_index];
    apply_spec(if COLORS() >= 256 {
        &theme.ext
    } else {
        &theme.ansi
    });
}

// Приоритет: --theme > MEOW_THEME > сохранённая (meow.json) > meow по умолчанию.
pub fn resolve_theme(cli_theme: &str, saved_theme: &str) -> usize {
    let env_theme = var("MEOW_THEME").unwrap_or_default();
    let requested_name = if !cli_theme.is_empty() {
        cli_theme
    } else if !env_theme.is_empty() {
        &env_theme
    } else {
        saved_theme
    };
    if let Some(theme_index) = theme_index_by_name(requested_name) {
        theme_index
    } else {
        eprint!("meow: unknown theme '{requested_name}' — available:");
        for theme in &THEMES {
            eprint!(" {}", theme.name);
        }
        eprintln!();
        0
    }
}

#[must_use]
pub fn tag_color(tag: &str) -> i16 {
    if tag.is_empty() || tag == "none" {
        return C_PEND;
    }
    let mut hash: u32 = 0;
    for byte in tag.bytes() {
        hash = hash.wrapping_mul(31).wrapping_add(u32::from(byte));
    }
    const TAG_PAIRS: [i16; 8] = [
        C_TAG1, C_TAG2, C_TAG3, C_TAG4, C_TAG5, C_TAG6, C_TAG7, C_TAG8,
    ];
    TAG_PAIRS[(hash % 8) as usize]
}
