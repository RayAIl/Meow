// Многострочный редактор (ML_LINES x ML_COLS символов) и многострочный просмотрщик.
// Ввод читается побайтово через wgetch и вручную декодируется в UTF-8
// (в версии на C использовался get_wch; поведение идентичное).

#![warn(clippy::all, clippy::pedantic)]

use crate::{
    constants::{C_BORDER, C_TOPBAR, ML_COLS, ML_LINES},
    settings::{self, Language},
    textutil::clamp_bytes,
};

use ncurses::{
    A_BOLD, A_DIM, A_REVERSE, COLOR_PAIR, ERR, KEY_BACKSPACE, KEY_DC, KEY_DOWN, KEY_END, KEY_F,
    KEY_HOME, KEY_LEFT, KEY_MOUSE, KEY_NPAGE, KEY_PPAGE, KEY_RIGHT, KEY_UP, MEVENT, OK, WINDOW,
    box_, chtype, clearok, delwin, getmaxx, getmaxy, getmouse, keypad, mvwaddch, mvwaddstr, newwin,
    refresh, stdscr, touchwin, waddstr, wattroff, wattron, werase, wgetch, wmove, wrefresh,
};
use std::{mem::zeroed, str::from_utf8};

struct MlEditor {
    lines: Vec<Vec<char>>,
    cursor_line: usize,
    cursor_column: usize,
    accepted: bool,
}

impl MlEditor {
    fn new(initial: &str) -> MlEditor {
        let mut lines: Vec<Vec<char>> = vec![Vec::new()];
        let mut line_index = 0usize;
        let mut column_count = 0usize;
        for character in initial.chars() {
            if character == '\n' {
                if lines.len() >= ML_LINES {
                    break; // дальше лимита строк текст отбрасываем
                }
                lines.push(Vec::new());
                line_index += 1;
                column_count = 0;
                continue;
            }
            if column_count < ML_COLS {
                lines[line_index].push(character);
                column_count += 1;
            }
        }
        let cursor_column = column_count.min(lines[line_index].len());
        MlEditor {
            lines,
            cursor_line: line_index,
            cursor_column,
            accepted: false,
        }
    }

    fn serialize(&self) -> String {
        let mut output = String::new();
        for (line_index, line) in self.lines.iter().enumerate() {
            if line_index > 0 {
                output.push('\n');
            }
            for &character in line {
                output.push(character);
            }
        }
        output
    }

    fn insert(&mut self, character: char) {
        let line_length = self.lines[self.cursor_line].len();
        if line_length >= ML_COLS {
            return;
        }
        if self.cursor_column > line_length {
            self.cursor_column = line_length;
        }
        self.lines[self.cursor_line].insert(self.cursor_column, character);
        self.cursor_column += 1;
    }

    fn backspace(&mut self) {
        if self.cursor_column > 0 {
            self.lines[self.cursor_line].remove(self.cursor_column - 1);
            self.cursor_column -= 1;
        } else if self.cursor_line > 0 {
            let previous_length = self.lines[self.cursor_line - 1].len();
            let tail: Vec<char> = self.lines[self.cursor_line].clone();
            for (offset, &character) in tail.iter().enumerate() {
                if previous_length + offset < ML_COLS {
                    self.lines[self.cursor_line - 1].push(character);
                }
            }
            self.lines.remove(self.cursor_line);
            self.cursor_line -= 1;
            self.cursor_column = previous_length;
        }
    }

    fn delete(&mut self) {
        let line_length = self.lines[self.cursor_line].len();
        if self.cursor_column < line_length {
            self.lines[self.cursor_line].remove(self.cursor_column);
        } else if self.cursor_line + 1 < self.lines.len() {
            let next_length = self.lines[self.cursor_line + 1].len();
            for offset in 0..next_length {
                if line_length + offset < ML_COLS {
                    let character = self.lines[self.cursor_line + 1][offset];
                    self.lines[self.cursor_line].push(character);
                }
            }
            self.lines.remove(self.cursor_line + 1);
        }
    }

    fn enter(&mut self) {
        if self.lines.len() >= ML_LINES {
            return;
        }
        let line_length = self.lines[self.cursor_line].len();
        let split_column = self.cursor_column.min(line_length);
        let tail: Vec<char> = self.lines[self.cursor_line][split_column..].to_vec();
        self.lines[self.cursor_line].truncate(split_column);
        self.lines.insert(self.cursor_line + 1, tail);
        self.cursor_line += 1;
        self.cursor_column = 0;
    }

    fn move_cursor(&mut self, line_delta: i32, column_delta: i32, to_edge: bool) {
        if line_delta != 0 {
            let line_count = self.lines.len() as i32;
            let new_line = (self.cursor_line as i32 + line_delta).clamp(0, line_count - 1);
            self.cursor_line = new_line as usize;
            let line_length = self.lines[self.cursor_line].len();
            if self.cursor_column > line_length {
                self.cursor_column = line_length;
            }
        } else {
            let line_length = self.lines[self.cursor_line].len();
            if to_edge {
                self.cursor_column = if column_delta > 0 { line_length } else { 0 };
            } else {
                let new_column =
                    (self.cursor_column as i32 + column_delta).clamp(0, line_length as i32);
                self.cursor_column = new_column as usize;
            }
        }
    }

    fn draw(
        &self,
        window: WINDOW,
        height: i32,
        title: &str,
        scroll_top: usize,
        language: Language,
    ) {
        werase(window);
        wattron(window, COLOR_PAIR(C_BORDER) | A_BOLD);
        box_(window, 0, 0);
        wattroff(window, COLOR_PAIR(C_BORDER) | A_BOLD);
        wattron(window, COLOR_PAIR(C_TOPBAR) | A_BOLD);
        let _ = mvwaddstr(window, 0, 2, &format!(" {title} "));
        wattroff(window, COLOR_PAIR(C_TOPBAR) | A_BOLD);
        wattron(window, A_DIM);
        let _ = mvwaddstr(window, height - 1, 2, settings::text(language).editor_help);
        wattroff(window, A_DIM);

        let text_top = 2;
        let max_visible = (height - 5).max(1) as usize;
        let mut line_index = scroll_top;
        while line_index < self.lines.len() && line_index - scroll_top < max_visible {
            let line = &self.lines[line_index];
            let line_length = line.len();
            wmove(window, text_top + (line_index - scroll_top) as i32, 2);
            if line_index == self.cursor_line {
                let cursor_character = if self.cursor_column < line_length {
                    line[self.cursor_column]
                } else {
                    ' '
                };
                if self.cursor_column > 0 {
                    let prefix: String = line[..self.cursor_column].iter().collect();
                    let _ = waddstr(window, &prefix);
                }
                wattron(window, A_REVERSE);
                let _ = waddstr(window, &cursor_character.to_string());
                wattroff(window, A_REVERSE);
                if line_length > self.cursor_column + 1 {
                    let suffix: String = line[self.cursor_column + 1..].iter().collect();
                    let _ = waddstr(window, &suffix);
                }
            } else if line_length > 0 {
                let line_text: String = line.iter().collect();
                let _ = waddstr(window, &line_text);
            }
            line_index += 1;
        }
        // Индикаторы прокрутки.
        if self.lines.len() > max_visible {
            wattron(window, A_DIM);
            if scroll_top > 0 {
                mvwaddch(window, text_top, 0, '^' as chtype);
            }
            if scroll_top + max_visible < self.lines.len() {
                mvwaddch(window, height - 2, 0, 'v' as chtype);
            }
            wattroff(window, A_DIM);
        }
    }
}

// Одно событие ввода: код специальной клавиши, декодированный UTF-8-символ или ничего (ERR).
enum EditorKey {
    None,
    Special(i32),
    Char(char),
}

fn read_editor_key(window: WINDOW) -> EditorKey {
    let first_byte = wgetch(window);
    if first_byte == ERR {
        return EditorKey::None;
    }
    if !(0..=0xFF).contains(&first_byte) {
        return EditorKey::Special(first_byte);
    }
    let first_byte = first_byte as u8;
    if first_byte < 0x80 {
        return EditorKey::Char(first_byte as char);
    }
    let bytes_needed = if first_byte >> 5 == 0b110 {
        2
    } else if first_byte >> 4 == 0b1110 {
        3
    } else if first_byte >> 3 == 0b11110 {
        4
    } else {
        return EditorKey::None;
    };
    let mut utf8_bytes = vec![first_byte];
    for _ in 1..bytes_needed {
        let next_byte = wgetch(window);
        if next_byte == ERR || !(0x80..=0xBF).contains(&next_byte) {
            return EditorKey::None;
        }
        utf8_bytes.push(next_byte as u8);
    }
    match from_utf8(&utf8_bytes)
        .ok()
        .and_then(|text| text.chars().next())
    {
        Some(character) => EditorKey::Char(character),
        None => EditorKey::None,
    }
}

pub fn popup_edit_ml(
    title: &str,
    initial: &str,
    maxlen: usize,
    language: Language,
) -> Option<String> {
    let screen_rows = getmaxy(stdscr());
    let screen_cols = getmaxx(stdscr());
    let popup_width = if screen_cols < 74 {
        screen_cols - 4
    } else {
        74
    };
    let popup_height = if screen_rows < 16 {
        screen_rows - 2
    } else {
        14
    };
    if popup_width < 30 || popup_height < 8 {
        return None;
    }
    let popup_x = (screen_cols - popup_width) / 2;
    let popup_y = (screen_rows - popup_height) / 2;
    let popup_window = newwin(popup_height, popup_width, popup_y, popup_x);
    if popup_window.is_null() {
        return None;
    }
    keypad(popup_window, true);

    let mut editor = MlEditor::new(initial);
    let mut scroll_top = 0usize;
    let mut cancelled = false;

    loop {
        let max_visible = (popup_height - 5).max(1) as usize;
        if editor.cursor_line < scroll_top {
            scroll_top = editor.cursor_line;
        }
        if editor.cursor_line >= scroll_top + max_visible {
            scroll_top = editor.cursor_line - max_visible + 1;
        }

        editor.draw(popup_window, popup_height, title, scroll_top, language);
        wmove(
            popup_window,
            2 + (editor.cursor_line - scroll_top) as i32,
            2 + editor.cursor_column as i32,
        );
        wrefresh(popup_window);

        match read_editor_key(popup_window) {
            EditorKey::None => continue,
            EditorKey::Special(key_code) => match key_code {
                KEY_UP => editor.move_cursor(-1, 0, false),
                KEY_DOWN => editor.move_cursor(1, 0, false),
                KEY_LEFT => editor.move_cursor(0, -1, false),
                KEY_RIGHT => editor.move_cursor(0, 1, false),
                KEY_HOME => editor.move_cursor(0, -1, true),
                KEY_END => editor.move_cursor(0, 1, true),
                KEY_PPAGE => editor.move_cursor(-(ML_LINES as i32 / 2), 0, false),
                KEY_NPAGE => editor.move_cursor(ML_LINES as i32 / 2, 0, false),
                KEY_BACKSPACE => editor.backspace(),
                KEY_DC => editor.delete(),
                key_code if key_code == KEY_F(2) => editor.accepted = true,
                KEY_MOUSE => {
                    let mut mouse_event: MEVENT = unsafe { zeroed() };
                    while getmouse(&raw mut mouse_event) == OK {}
                }
                _ => {} // KEY_RESIZE и прочие — игнорируем
            },
            EditorKey::Char(character) => match character {
                '\u{1b}' => cancelled = true,
                '\n' | '\r' => editor.enter(),
                '\u{7}' | '\u{13}' => editor.accepted = true, // Ctrl-G / Ctrl-S
                '\u{8}' | '\u{7f}' => editor.backspace(),
                character if !character.is_control() => editor.insert(character),
                _ => {}
            },
        }
        if editor.accepted || cancelled {
            break;
        }
    }

    let result = if editor.accepted && !cancelled {
        let mut text = editor.serialize();
        clamp_bytes(&mut text, maxlen);
        Some(text)
    } else {
        None
    };
    delwin(popup_window);
    clearok(stdscr(), true);
    touchwin(stdscr());
    refresh();
    result
}

// ------ Многострочный просмотрщик (только чтение) ------

pub fn view_multiline(title: &str, text: &str, language: Language) {
    let line_width = ML_COLS + 7; // символов в строке просмотрщика
    let max_lines = 256usize;
    let mut lines: Vec<Vec<char>> = vec![Vec::new()];
    let mut truncated = false;
    for character in text.chars() {
        if character == '\n' {
            if lines.len() + 1 < max_lines {
                lines.push(Vec::new());
            } else {
                truncated = true;
                break;
            }
            continue;
        }
        let last_line = lines.last_mut().unwrap();
        if last_line.len() < line_width {
            last_line.push(character);
        }
    }
    if truncated && lines.len() < max_lines {
        lines.push(vec!['…']);
    }
    let total_lines = lines.len().max(1);

    let screen_rows = getmaxy(stdscr());
    let screen_cols = getmaxx(stdscr());
    let popup_width = if screen_cols < 74 {
        screen_cols - 4
    } else {
        74
    };
    let popup_height = if screen_rows < 16 {
        screen_rows - 2
    } else {
        14
    };
    if popup_width < 30 || popup_height < 8 {
        return;
    }
    let popup_x = (screen_cols - popup_width) / 2;
    let popup_y = (screen_rows - popup_height) / 2;
    let viewer_window = newwin(popup_height, popup_width, popup_y, popup_x);
    if viewer_window.is_null() {
        return;
    }
    keypad(viewer_window, true);

    let inner_height = (popup_height - 3).max(1) as usize;
    let mut scroll_top = 0usize;
    loop {
        if scroll_top > total_lines.saturating_sub(inner_height) {
            scroll_top = total_lines.saturating_sub(inner_height);
        }

        werase(viewer_window);
        wattron(viewer_window, COLOR_PAIR(C_BORDER) | A_BOLD);
        box_(viewer_window, 0, 0);
        wattroff(viewer_window, COLOR_PAIR(C_BORDER) | A_BOLD);
        wattron(viewer_window, COLOR_PAIR(C_TOPBAR) | A_BOLD);
        let _ = mvwaddstr(viewer_window, 0, 2, &format!(" {title} (view) "));
        wattroff(viewer_window, COLOR_PAIR(C_TOPBAR) | A_BOLD);
        wattron(viewer_window, A_DIM);
        let help_line = settings::text(language)
            .viewer_help
            .replace("{0}", &(scroll_top + 1).to_string())
            .replace(
                "{1}",
                &(scroll_top + inner_height).min(total_lines).to_string(),
            )
            .replace("{2}", &total_lines.to_string());
        let _ = mvwaddstr(viewer_window, popup_height - 1, 2, &help_line);
        wattroff(viewer_window, A_DIM);
        for line_offset in 0..inner_height {
            if scroll_top + line_offset >= total_lines {
                break;
            }
            let line_text: String = lines[scroll_top + line_offset].iter().collect();
            if !line_text.is_empty() {
                let _ = mvwaddstr(viewer_window, 1 + line_offset as i32, 2, &line_text);
            }
        }
        if scroll_top > 0 {
            mvwaddch(viewer_window, 1, 0, '^' as chtype | A_DIM);
        }
        if scroll_top + inner_height < total_lines {
            mvwaddch(viewer_window, popup_height - 2, 0, 'v' as chtype | A_DIM);
        }
        wrefresh(viewer_window);

        let key_code = wgetch(viewer_window);
        if key_code == ERR {
            continue;
        }
        if key_code == KEY_UP || key_code == 'k' as i32 {
            scroll_top = scroll_top.saturating_sub(1);
        } else if key_code == KEY_DOWN || key_code == 'j' as i32 {
            if scroll_top + inner_height < total_lines {
                scroll_top += 1;
            }
        } else if key_code == KEY_PPAGE {
            scroll_top = scroll_top.saturating_sub(inner_height - 1);
        } else if key_code == KEY_NPAGE {
            scroll_top += inner_height - 1;
        } else if key_code == KEY_HOME {
            scroll_top = 0;
        } else if key_code == KEY_END {
            scroll_top = total_lines.saturating_sub(inner_height);
        } else if key_code == KEY_MOUSE {
            let mut mouse_event: MEVENT = unsafe { zeroed() };
            while getmouse(&raw mut mouse_event) == OK {}
        } else if key_code == 27
            || key_code == '\n' as i32
            || key_code == '\r' as i32
            || key_code == 'q' as i32
        {
            break;
        }
    }
    delwin(viewer_window);
    clearok(stdscr(), true);
    touchwin(stdscr());
    refresh();
}
