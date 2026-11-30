// Multiline editor (ML_LINES x ML_COLS chars) and read-only multiline viewer.
// Input is read byte-wise from wgetch and decoded to UTF-8 chars manually
// (the C version used get_wch; behavior is identical).

use ncurses::*;

use crate::constants::*;
use crate::textutil::clamp_bytes;

struct MlEditor {
    lines: Vec<Vec<char>>,
    cur: usize,
    col: usize,
    accepted: bool,
}

impl MlEditor {
    fn new(initial: &str) -> MlEditor {
        let mut lines: Vec<Vec<char>> = vec![Vec::new()];
        let mut line = 0usize;
        let mut colc = 0usize;
        for c in initial.chars() {
            if c == '\n' {
                if line + 1 < ML_LINES {
                    line += 1;
                    colc = 0;
                    lines.push(Vec::new());
                }
                continue;
            }
            if colc < ML_COLS {
                lines[line].push(c);
                colc += 1;
            }
        }
        let col = colc.min(lines[line].len());
        MlEditor {
            lines,
            cur: line,
            col,
            accepted: false,
        }
    }

    fn serialize(&self) -> String {
        let mut out = String::new();
        for (i, line) in self.lines.iter().enumerate() {
            if i > 0 {
                out.push('\n');
            }
            for &c in line {
                out.push(c);
            }
        }
        out
    }

    fn insert(&mut self, c: char) {
        let len = self.lines[self.cur].len();
        if len >= ML_COLS {
            return;
        }
        if self.col > len {
            self.col = len;
        }
        self.lines[self.cur].insert(self.col, c);
        self.col += 1;
    }

    fn backspace(&mut self) {
        if self.col > 0 {
            self.lines[self.cur].remove(self.col - 1);
            self.col -= 1;
        } else if self.cur > 0 {
            let plen = self.lines[self.cur - 1].len();
            let tail: Vec<char> = self.lines[self.cur].clone();
            for (c, ch) in tail.iter().enumerate() {
                if plen + c < ML_COLS - 1 {
                    self.lines[self.cur - 1].push(*ch);
                }
            }
            self.lines.remove(self.cur);
            self.cur -= 1;
            self.col = plen;
        }
    }

    fn delete(&mut self) {
        let len = self.lines[self.cur].len();
        if self.col < len {
            self.lines[self.cur].remove(self.col);
        } else if self.cur + 1 < self.lines.len() {
            let nlen = self.lines[self.cur + 1].len();
            for c in 0..nlen {
                if len + c < ML_COLS - 1 {
                    let ch = self.lines[self.cur + 1][c];
                    self.lines[self.cur].push(ch);
                }
            }
            self.lines.remove(self.cur + 1);
        }
    }

    fn enter(&mut self) {
        if self.lines.len() >= ML_LINES {
            return;
        }
        let len = self.lines[self.cur].len();
        let col = self.col.min(len);
        let tail: Vec<char> = self.lines[self.cur][col..].to_vec();
        self.lines[self.cur].truncate(col);
        self.lines.insert(self.cur + 1, tail);
        self.cur += 1;
        self.col = 0;
    }

    fn move_cursor(&mut self, dline: i32, dcol: i32, to_edge: bool) {
        if dline != 0 {
            let mut n = self.cur as i32 + dline;
            if n < 0 {
                n = 0;
            }
            if n >= self.lines.len() as i32 {
                n = self.lines.len() as i32 - 1;
            }
            self.cur = n as usize;
            let len = self.lines[self.cur].len();
            if to_edge {
                self.col = if dline > 0 { 0 } else { len };
            } else if self.col > len {
                self.col = len;
            }
        } else {
            let len = self.lines[self.cur].len();
            if to_edge {
                self.col = if dcol > 0 { len } else { 0 };
            } else {
                let mut c = self.col as i32 + dcol;
                if c < 0 {
                    c = 0;
                }
                if c > len as i32 {
                    c = len as i32;
                }
                self.col = c as usize;
            }
        }
    }

    fn draw(&self, win: WINDOW, h: i32, title: &str, scroll: usize) {
        werase(win);
        wattron(win, COLOR_PAIR(C_BORDER) | A_BOLD);
        box_(win, 0, 0);
        wattroff(win, COLOR_PAIR(C_BORDER) | A_BOLD);
        wattron(win, COLOR_PAIR(C_TOPBAR) | A_BOLD);
        mvwaddstr(win, 0, 2, &format!(" {title} "));
        wattroff(win, COLOR_PAIR(C_TOPBAR) | A_BOLD);
        wattron(win, A_DIM);
        mvwaddstr(win, h - 1, 2, " Enter:new line  Ctrl-G:save  Esc:cancel ");
        wattroff(win, A_DIM);

        let text_top = 2;
        let max_visible = (h - 5).max(0) as usize;
        let mut vi = scroll;
        while vi < self.lines.len() && vi - scroll < max_visible {
            let line = &self.lines[vi];
            let len = line.len();
            wmove(win, text_top + (vi - scroll) as i32, 2);
            if vi == self.cur {
                let cur_ch = if self.col < len { line[self.col] } else { ' ' };
                if self.col > 0 {
                    let prefix: String = line[..self.col].iter().collect();
                    waddstr(win, &prefix);
                }
                wattron(win, A_REVERSE);
                waddstr(win, &cur_ch.to_string());
                wattroff(win, A_REVERSE);
                if len > self.col + 1 {
                    let suffix: String = line[self.col + 1..].iter().collect();
                    waddstr(win, &suffix);
                }
            } else if len > 0 {
                let s: String = line.iter().collect();
                waddstr(win, &s);
            }
            vi += 1;
        }
        // scroll indicator
        if self.lines.len() > max_visible {
            wattron(win, A_DIM);
            if scroll > 0 {
                mvwaddch(win, text_top, 0, '^' as chtype);
            }
            if scroll + max_visible < self.lines.len() {
                mvwaddch(win, h - 2, 0, 'v' as chtype);
            }
            wattroff(win, A_DIM);
        }
    }
}

// one input event: a special key code, a decoded UTF-8 char, or nothing (ERR)
enum EditorKey {
    None,
    Special(i32),
    Char(char),
}

fn read_editor_key(p: WINDOW) -> EditorKey {
    let b0 = wgetch(p);
    if b0 == ERR {
        return EditorKey::None;
    }
    if b0 < 0 || b0 > 0xFF {
        return EditorKey::Special(b0);
    }
    let b0 = b0 as u8;
    if b0 < 0x80 {
        return EditorKey::Char(b0 as char);
    }
    let need = if b0 >> 5 == 0b110 {
        2
    } else if b0 >> 4 == 0b1110 {
        3
    } else if b0 >> 3 == 0b11110 {
        4
    } else {
        return EditorKey::None;
    };
    let mut bytes = vec![b0];
    for _ in 1..need {
        let b = wgetch(p);
        if b == ERR || !(0x80..=0xBF).contains(&b) {
            return EditorKey::None;
        }
        bytes.push(b as u8);
    }
    match std::str::from_utf8(&bytes)
        .ok()
        .and_then(|s| s.chars().next())
    {
        Some(c) => EditorKey::Char(c),
        None => EditorKey::None,
    }
}

pub fn popup_edit_ml(title: &str, initial: &str, maxlen: usize) -> Option<String> {
    let rows = getmaxy(stdscr());
    let cols = getmaxx(stdscr());
    let pw = if cols < 74 { cols - 4 } else { 74 };
    let ph = if rows < 16 { rows - 2 } else { 14 };
    if pw < 30 || ph < 8 {
        return None;
    }
    let px = (cols - pw) / 2;
    let py = (rows - ph) / 2;
    let p = newwin(ph, pw, py, px);
    if p.is_null() {
        return None;
    }
    keypad(p, true);

    let mut ed = MlEditor::new(initial);
    let mut scroll = 0usize;
    let mut cancelled = false;

    loop {
        let max_visible = (ph - 5).max(1) as usize;
        if ed.cur < scroll {
            scroll = ed.cur;
        }
        if ed.cur >= scroll + max_visible {
            scroll = ed.cur - max_visible + 1;
        }

        ed.draw(p, ph, title, scroll);
        wmove(p, 2 + (ed.cur - scroll) as i32, 2 + ed.col as i32);
        wrefresh(p);

        match read_editor_key(p) {
            EditorKey::None => continue,
            EditorKey::Special(k) => match k {
                KEY_UP => ed.move_cursor(-1, 0, false),
                KEY_DOWN => ed.move_cursor(1, 0, false),
                KEY_LEFT => ed.move_cursor(0, -1, false),
                KEY_RIGHT => ed.move_cursor(0, 1, false),
                KEY_HOME => ed.move_cursor(0, -1, true),
                KEY_END => ed.move_cursor(0, 1, true),
                KEY_PPAGE => ed.move_cursor(-(ML_LINES as i32 / 2), 0, false),
                KEY_NPAGE => ed.move_cursor(ML_LINES as i32 / 2, 0, false),
                KEY_BACKSPACE => ed.backspace(),
                KEY_DC => ed.delete(),
                k if k == KEY_F(2) => ed.accepted = true,
                KEY_MOUSE => {
                    let mut me: MEVENT = unsafe { std::mem::zeroed() };
                    while getmouse(&mut me) == OK {}
                }
                _ => {} // KEY_RESIZE etc.
            },
            EditorKey::Char(c) => match c {
                '\u{1b}' => cancelled = true,
                '\n' | '\r' => ed.enter(),
                '\u{7}' | '\u{13}' => ed.accepted = true, // Ctrl-G / Ctrl-S
                '\u{8}' | '\u{7f}' => ed.backspace(),
                c if (c as u32) >= 32 => ed.insert(c),
                _ => {}
            },
        }
        if ed.accepted || cancelled {
            break;
        }
    }

    let result = if ed.accepted && !cancelled {
        let mut s = ed.serialize();
        clamp_bytes(&mut s, maxlen);
        Some(s)
    } else {
        None
    };
    delwin(p);
    clearok(stdscr(), true);
    touchwin(stdscr());
    refresh();
    result
}

// ------ read-only multiline viewer ------

pub fn view_multiline(title: &str, text: &str) {
    let width = ML_COLS + 7; // chars per viewer line
    let max_lines = 256usize;
    let mut lines: Vec<Vec<char>> = vec![Vec::new()];
    let mut truncated = false;
    for c in text.chars() {
        if c == '\n' {
            if lines.len() + 1 < max_lines {
                lines.push(Vec::new());
            } else {
                truncated = true;
                break;
            }
            continue;
        }
        let last = lines.last_mut().unwrap();
        if last.len() < width {
            last.push(c);
        }
    }
    if truncated && lines.len() < max_lines {
        lines.push(vec!['…']);
    }
    let nlines = lines.len().max(1);

    let rows = getmaxy(stdscr());
    let cols = getmaxx(stdscr());
    let pw = if cols < 74 { cols - 4 } else { 74 };
    let ph = if rows < 16 { rows - 2 } else { 14 };
    if pw < 30 || ph < 8 {
        return;
    }
    let px = (cols - pw) / 2;
    let py = (rows - ph) / 2;
    let w = newwin(ph, pw, py, px);
    if w.is_null() {
        return;
    }
    keypad(w, true);

    let inner_h = (ph - 3).max(1) as usize;
    let mut top = 0usize;
    loop {
        if top > nlines.saturating_sub(inner_h) {
            top = nlines.saturating_sub(inner_h);
        }

        werase(w);
        wattron(w, COLOR_PAIR(C_BORDER) | A_BOLD);
        box_(w, 0, 0);
        wattroff(w, COLOR_PAIR(C_BORDER) | A_BOLD);
        wattron(w, COLOR_PAIR(C_TOPBAR) | A_BOLD);
        mvwaddstr(w, 0, 2, &format!(" {title} (view) "));
        wattroff(w, COLOR_PAIR(C_TOPBAR) | A_BOLD);
        wattron(w, A_DIM);
        mvwaddstr(
            w,
            ph - 1,
            2,
            &format!(
                " line {}-{} of {}   j/k,PgUp/Dn  Esc close ",
                top + 1,
                (top + inner_h).min(nlines),
                nlines
            ),
        );
        wattroff(w, A_DIM);
        for i in 0..inner_h {
            if top + i >= nlines {
                break;
            }
            let s: String = lines[top + i].iter().collect();
            if !s.is_empty() {
                mvwaddstr(w, 1 + i as i32, 2, &s);
            }
        }
        if top > 0 {
            mvwaddch(w, 1, 0, '^' as chtype | A_DIM);
        }
        if top + inner_h < nlines {
            mvwaddch(w, ph - 2, 0, 'v' as chtype | A_DIM);
        }
        wrefresh(w);

        let k = wgetch(w);
        if k == ERR {
            continue;
        }
        if k == KEY_UP {
            if top > 0 {
                top -= 1;
            }
        } else if k == KEY_DOWN {
            if top + inner_h < nlines {
                top += 1;
            }
        } else if k == KEY_PPAGE {
            top = top.saturating_sub(inner_h - 1);
        } else if k == KEY_NPAGE {
            top += inner_h - 1;
        } else if k == KEY_HOME {
            top = 0;
        } else if k == KEY_END {
            top = nlines.saturating_sub(inner_h);
        } else if k == KEY_MOUSE {
            let mut me: MEVENT = unsafe { std::mem::zeroed() };
            while getmouse(&mut me) == OK {}
        } else if k == KEY_RESIZE {
            // ignore
        } else if k == 27 || k == '\n' as i32 || k == '\r' as i32 || k == 'q' as i32 {
            break;
        } else if k == 'k' as i32 {
            if top > 0 {
                top -= 1;
            }
        } else if k == 'j' as i32 {
            if top + inner_h < nlines {
                top += 1;
            }
        }
    }
    delwin(w);
    clearok(stdscr(), true);
    touchwin(stdscr());
    refresh();
}
