// UTF-8 display-width helpers and word-wrapped drawing (wcwidth/mbtowc port).

use ncurses::{mvwaddstr, WINDOW};
use unicode_width::UnicodeWidthChar;

pub fn char_width(c: char) -> i32 {
    UnicodeWidthChar::width(c).unwrap_or(0) as i32
}

// safely truncate text to fit display width; returns (string, display cols used)
pub fn trunc_to_width(src: &str, max_width: i32) -> (String, i32) {
    let mut out = String::new();
    let mut used = 0;
    for c in src.chars() {
        let w = char_width(c);
        if used + w > max_width {
            break;
        }
        out.push(c);
        used += w;
    }
    (out, used)
}

// display width of the word starting at s (runs until space/tab/newline)
pub fn measure_word(s: &str) -> i32 {
    s.chars()
        .take_while(|&c| c != ' ' && c != '\t' && c != '\n')
        .map(char_width)
        .sum()
}

// truncate a String to at most max-1 bytes on a char boundary
// (C kept max-1 bytes + NUL; we never split a UTF-8 sequence)
pub fn clamp_bytes(s: &mut String, max: usize) {
    if max == 0 {
        s.clear();
        return;
    }
    let limit = max - 1;
    if s.len() > limit {
        let mut end = limit;
        while end > 0 && !s.is_char_boundary(end) {
            end -= 1;
        }
        s.truncate(end);
    }
}

// number of rows the popup field needs (character wrap, like the C version)
pub fn popup_needed_rows(s: &str, field_w: i32) -> i32 {
    if s.is_empty() || field_w < 1 {
        return 1;
    }
    let mut rows = 1;
    let mut col_used = 0;
    for c in s.chars() {
        let w = char_width(c);
        if col_used + w > field_w {
            rows += 1;
            col_used = 0;
        }
        col_used += w;
    }
    rows
}

// word-wrap UTF-8 text (with \n paragraphs). Breaks at word boundaries when
// possible; words longer than a whole line are hard-broken. Every emitted line
// is padded to the full width so a shorter redraw never leaves stale cells.
// Returns (next free row, truncated).
pub fn draw_wrapped(
    w: WINDOW,
    mut row: i32,
    max_row: i32,
    width: i32,
    x: i32,
    src: &str,
) -> (i32, bool) {
    let mut col = 0;
    let mut trunc = false;
    let pad = |row: i32, col: i32| {
        if col < width && row <= max_row {
            mvwaddstr(w, row, x + col, &" ".repeat((width - col) as usize));
        }
    };
    let mut it = src.chars().peekable();
    while let Some(&c) = it.peek() {
        if row > max_row {
            trunc = true;
            break;
        }
        if c == '\n' {
            it.next();
            pad(row, col);
            row += 1;
            col = 0;
            continue;
        }
        if c == ' ' || c == '\t' {
            it.next();
            // collapse space runs; break here if the next word won't fit
            let mut look = it.clone();
            while matches!(look.peek(), Some(' ') | Some('\t')) {
                look.next();
            }
            let wwid: i32 = look
                .clone()
                .take_while(|&ch| ch != ' ' && ch != '\t' && ch != '\n')
                .map(char_width)
                .sum();
            if col > 0 && col + 1 + wwid > width {
                pad(row, col);
                row += 1;
                col = 0;
                it = look; // line break consumes the spaces
                continue;
            }
            if col > 0 {
                mvwaddstr(w, row, x + col, " ");
                col += 1;
            }
            continue;
        }
        let wcw = char_width(c);
        if col + wcw > width {
            // hard break inside a long word; reprocess the same char
            pad(row, col);
            row += 1;
            col = 0;
            continue;
        }
        it.next();
        mvwaddstr(w, row, x + col, &c.to_string());
        col += wcw;
    }
    pad(row, col);
    (row, trunc)
}
