// Однострочный попап ввода с необязательной валидацией (порт popup_impl).
// Буфер редактирования побайтовый (Vec<u8>), точно как char-буфер в C:
// getch() в ncursesw отдаёт UTF-8 по одному байту.

#![warn(clippy::all, clippy::pedantic)]

use crate::{
    constants::{C_BORDER, C_PEND, C_PIN, C_TOPBAR},
    settings::{self, Language},
    textutil::{char_width, decode_char_at, popup_needed_rows},
    timeutil,
};
use ncurses::{
    A_BOLD, A_DIM, COLOR_PAIR, CURSOR_VISIBILITY, ERR, KEY_BACKSPACE, KEY_BEG, KEY_DC, KEY_DOWN,
    KEY_END, KEY_F, KEY_HOME, KEY_LEFT, KEY_MOUSE, KEY_NPAGE, KEY_PPAGE, KEY_RIGHT, KEY_UP, MEVENT,
    OK, WINDOW, box_, clearok, curs_set, delwin, getmaxx, getmaxy, getmouse, keypad, mvwaddstr,
    newwin, nodelay, refresh, stdscr, touchwin, wattroff, wattron, werase, wgetch, wmove, wrefresh,
};
use std::mem::zeroed;

fn clamp_vec(buffer: &mut Vec<u8>, maxlen: usize) {
    if maxlen == 0 {
        buffer.clear();
        return;
    }
    let limit = maxlen - 1;
    if buffer.len() > limit {
        let mut boundary = limit;
        while boundary > 0 && (buffer[boundary] & 0xC0) == 0x80 {
            boundary -= 1;
        }
        buffer.truncate(boundary);
    }
}

// Визуальные позиции границ символов при переносе поля: (байтовое смещение, строка, колонка).
fn visual_positions(bytes: &[u8], field_width: i32) -> Vec<(usize, i32, i32)> {
    let mut positions = vec![(0usize, 0i32, 0i32)];
    let mut row = 0;
    let mut column = 0;
    let mut offset = 0;
    while offset < bytes.len() {
        match decode_char_at(bytes, offset) {
            Some((character, byte_length)) => {
                let character_width = char_width(character);
                if column + character_width > field_width {
                    row += 1;
                    column = 0;
                }
                column += character_width;
                offset += byte_length;
                positions.push((offset, row, column));
            }
            None => offset += 1,
        }
    }
    positions
}

// Двигает курсор на визуальную строку выше/ниже, сохраняя колонку по возможности.
fn move_cursor_vertical(bytes: &[u8], cursor_byte: usize, field_width: i32, upward: bool) -> usize {
    let positions = visual_positions(bytes, field_width);
    let current_index = positions
        .iter()
        .position(|&(byte_offset, _, _)| byte_offset == cursor_byte)
        .unwrap_or(positions.len() - 1);
    let (_, current_row, current_column) = positions[current_index];
    let target_row = if upward {
        current_row - 1
    } else {
        current_row + 1
    };
    if target_row < 0 {
        return 0;
    }
    let mut target_index = None;
    for (index, &(_, row, column)) in positions.iter().enumerate() {
        if row == target_row {
            target_index = Some(index);
            if column >= current_column {
                break;
            }
        } else if row > target_row {
            break;
        }
    }
    match target_index {
        Some(index) => positions[index].0,
        None => {
            if upward {
                0
            } else {
                bytes.len()
            }
        }
    }
}

// Рисует перенесённое поле редактирования; возвращает экранную позицию курсора.
fn popup_draw_field(
    window: WINDOW,
    start_row: i32,
    max_row: i32,
    field_width: i32,
    text_bytes: &[u8],
    cursor_byte: usize,
) -> (i32, i32) {
    // Чистим только допустимые строки поля — не трогаем подсказку и рамку.
    for row_index in start_row..=max_row {
        let _ = mvwaddstr(
            window,
            row_index,
            3,
            &" ".repeat((field_width + 2).max(0) as usize),
        );
    }

    wattron(window, COLOR_PAIR(C_PEND) | A_BOLD);
    let _ = mvwaddstr(window, start_row, 3, "> ");
    wattroff(window, COLOR_PAIR(C_PEND) | A_BOLD);

    let mut row = start_row;
    let mut column = 5; // колонка после "> "
    let mut column_used = 0;
    let mut offset = 0usize;
    let mut cursor_set = cursor_byte == 0;
    let mut cursor_row = row;
    let mut cursor_column = column;

    while offset < text_bytes.len() {
        let Some((character, byte_length)) = decode_char_at(text_bytes, offset) else {
            offset += 1; // пропускаем некорректные байты
            continue;
        };
        let character_width = char_width(character);

        // Перенос на следующую строку, если символ не влезает.
        if column_used + character_width > field_width {
            wattron(window, COLOR_PAIR(C_PEND) | A_BOLD);
            let _ = mvwaddstr(
                window,
                row,
                column,
                &" ".repeat((field_width - column_used).max(0) as usize),
            );
            wattroff(window, COLOR_PAIR(C_PEND) | A_BOLD);
            if row >= max_row {
                break; // места нет — прекращаем отрисовку
            }
            row += 1;
            column = 5;
            column_used = 0;
            // Строки продолжения: отступ в два пробела для выравнивания с "> ".
            wattron(window, COLOR_PAIR(C_PEND) | A_BOLD);
            let _ = mvwaddstr(window, row, 3, "  ");
            wattroff(window, COLOR_PAIR(C_PEND) | A_BOLD);
        }

        // Запоминаем экранную позицию курсора.
        if !cursor_set && offset == cursor_byte {
            cursor_row = row;
            cursor_column = column;
            cursor_set = true;
        }

        wattron(window, COLOR_PAIR(C_PEND) | A_BOLD);
        let _ = mvwaddstr(window, row, column, &character.to_string());
        wattroff(window, COLOR_PAIR(C_PEND) | A_BOLD);

        column += character_width;
        column_used += character_width;
        offset += byte_length;
    }

    // Курсор в конце текста.
    if !cursor_set {
        cursor_row = row;
        cursor_column = column;
    }
    (cursor_row, cursor_column)
}

// Валидатор: Ok(()) принимает ввод по Enter; Err(msg) оставляет попап открытым
// и показывает msg внутри него.
pub fn popup_impl(
    title: &str,
    hint: &str,
    initial: &str,
    maxlen: usize,
    mut validator: Option<&mut dyn FnMut(&str) -> Result<(), String>>,
    language: Language,
) -> Option<String> {
    let screen_rows = getmaxy(stdscr());
    let screen_cols = getmaxx(stdscr());
    let popup_width = if screen_cols < 74 {
        screen_cols - 4
    } else {
        74
    };
    if popup_width < 20 || screen_rows < 9 {
        return None;
    }
    let field_width = popup_width - 7;

    let mut buffer: Vec<u8> = initial.as_bytes().to_vec();
    clamp_vec(&mut buffer, maxlen);
    let mut cursor_byte = buffer.len();
    let mut error_message = String::new();
    let mut cancelled = false;

    let height_for_rows = |field_rows: i32| field_rows + 7;
    let clamp_height = |height: i32| {
        let mut height = height;
        if height > screen_rows - 2 {
            height = screen_rows - 2;
        }
        if height < height_for_rows(1) {
            height = height_for_rows(1);
        }
        height
    };

    let field_rows = popup_needed_rows(&buffer, field_width).max(1);
    let mut popup_height = clamp_height(height_for_rows(field_rows));
    let popup_x = (screen_cols - popup_width) / 2;
    let mut popup_y = screen_rows / 2 - popup_height / 2;
    let mut popup_window = newwin(popup_height, popup_width, popup_y, popup_x);
    if popup_window.is_null() {
        return None;
    }
    keypad(popup_window, true); // декодируем стрелки (иначе Esc закрывает попап)
    curs_set(CURSOR_VISIBILITY::CURSOR_VISIBLE);

    let mut cursor_row = 4;
    let mut cursor_column = 5;

    // Полная перерисовка: рамка + поле, нижняя полоса всегда на height-2.
    let redraw = |window: WINDOW,
                  height: i32,
                  bytes: &[u8],
                  cursor_byte: usize,
                  error_message: &str,
                  cursor_row: &mut i32,
                  cursor_column: &mut i32| {
        werase(window);
        wattron(window, COLOR_PAIR(C_BORDER) | A_BOLD);
        box_(window, 0, 0);
        wattroff(window, COLOR_PAIR(C_BORDER) | A_BOLD);
        wattron(window, COLOR_PAIR(C_TOPBAR) | A_BOLD);
        let _ = mvwaddstr(window, 0, 2, &format!(" {title} "));
        wattroff(window, COLOR_PAIR(C_TOPBAR) | A_BOLD);
        if !hint.is_empty() {
            wattron(window, A_DIM);
            let hint_text: String = hint
                .chars()
                .take((popup_width - 6).max(0) as usize)
                .collect();
            let _ = mvwaddstr(window, 2, 3, &hint_text);
            wattroff(window, A_DIM);
        }
        wattron(window, A_DIM);
        let _ = mvwaddstr(window, height - 2, 3, settings::text(language).popup_help);
        wattroff(window, A_DIM);
        let (drawn_row, drawn_column) =
            popup_draw_field(window, 4, height - 3, field_width, bytes, cursor_byte);
        *cursor_row = drawn_row;
        *cursor_column = drawn_column;
        if !error_message.is_empty() {
            let error_length = error_message.len() as i32;
            let mut error_x = (popup_width - 2 - error_length) / 2;
            if error_x < 1 {
                error_x = 1;
            }
            wattron(window, COLOR_PAIR(C_PIN) | A_BOLD);
            let _ = mvwaddstr(window, height - 3, error_x, error_message);
            wattroff(window, COLOR_PAIR(C_PIN) | A_BOLD);
        }
    };

    redraw(
        popup_window,
        popup_height,
        &buffer,
        cursor_byte,
        &error_message,
        &mut cursor_row,
        &mut cursor_column,
    );
    wmove(popup_window, cursor_row, cursor_column);
    wrefresh(popup_window);

    loop {
        let mut key_code = wgetch(popup_window);
        if key_code == KEY_F(1) {
            buffer.clear();
            cancelled = true;
            break;
        }
        if key_code == 27 {
            // Голый Esc отменяет; иначе декодируем escape-последовательность,
            // которую ncurses не распознал (например стрелки в normal-mode).
            nodelay(popup_window, true);
            let escape_first = wgetch(popup_window);
            let mut escape_second = ERR;
            let mut escape_third = ERR;
            if escape_first != ERR && (escape_first == '[' as i32 || escape_first == 'O' as i32) {
                escape_second = wgetch(popup_window);
                if escape_first == '[' as i32 && escape_second == '3' as i32 {
                    escape_third = wgetch(popup_window);
                }
            }
            nodelay(popup_window, false);
            if escape_first == ERR || escape_first == 27 {
                buffer.clear();
                cancelled = true;
                break;
            }
            if escape_first == 'O' as i32 {
                key_code = match escape_second {
                    code if code == 'C' as i32 => KEY_RIGHT,
                    code if code == 'D' as i32 => KEY_LEFT,
                    code if code == 'H' as i32 => KEY_HOME,
                    code if code == 'F' as i32 => KEY_END,
                    code if code == 'A' as i32 => KEY_UP,
                    code if code == 'B' as i32 => KEY_DOWN,
                    _ => key_code,
                };
            } else if escape_first == '[' as i32 {
                key_code = match escape_second {
                    code if code == 'C' as i32 => KEY_RIGHT,
                    code if code == 'D' as i32 => KEY_LEFT,
                    code if code == 'A' as i32 => KEY_UP,
                    code if code == 'B' as i32 => KEY_DOWN,
                    code if code == 'H' as i32 => KEY_HOME,
                    code if code == 'F' as i32 => KEY_END,
                    code if code == '3' as i32 && escape_third == '~' as i32 => KEY_DC,
                    _ => key_code,
                };
            }
            if key_code == 27 {
                // Неизвестная последовательность: игнорируем, попап остаётся открытым.
                redraw(
                    popup_window,
                    popup_height,
                    &buffer,
                    cursor_byte,
                    &error_message,
                    &mut cursor_row,
                    &mut cursor_column,
                );
                wmove(popup_window, cursor_row, cursor_column);
                wrefresh(popup_window);
                continue;
            }
            // Декодировано: переходим к обычной обработке клавиш.
        }
        if key_code == '\n' as i32 || key_code == '\r' as i32 {
            if let Some(validate) = validator.as_mut() {
                if buffer.is_empty() {
                    buffer.clear(); // пустой ввод с валидатором = отмена
                    cancelled = true;
                    break;
                }
                let input = String::from_utf8_lossy(&buffer).into_owned();
                if let Err(error) = validate(&input) {
                    error_message = error;
                    redraw(
                        popup_window,
                        popup_height,
                        &buffer,
                        cursor_byte,
                        &error_message,
                        &mut cursor_row,
                        &mut cursor_column,
                    );
                    wmove(popup_window, cursor_row, cursor_column);
                    wrefresh(popup_window);
                    continue;
                }
            }
            break; // принимаем (без валидатора пустой ввод тоже принимается)
        }

        // Движение курсора внутри поля.
        if key_code == KEY_LEFT && cursor_byte > 0 {
            cursor_byte -= 1;
            while cursor_byte > 0 && (buffer[cursor_byte] & 0xC0) == 0x80 {
                cursor_byte -= 1; // остаёмся на границах символов
            }
        } else if key_code == KEY_RIGHT && cursor_byte < buffer.len() {
            cursor_byte += 1;
            while cursor_byte < buffer.len() && (buffer[cursor_byte] & 0xC0) == 0x80 {
                cursor_byte += 1;
            }
        } else if key_code == KEY_HOME || key_code == KEY_BEG {
            cursor_byte = 0;
        } else if key_code == KEY_END {
            cursor_byte = buffer.len();
        } else if key_code == KEY_UP || key_code == KEY_DOWN {
            cursor_byte =
                move_cursor_vertical(&buffer, cursor_byte, field_width, key_code == KEY_UP);
        } else if key_code == KEY_PPAGE {
            cursor_byte = 0;
        } else if key_code == KEY_NPAGE {
            cursor_byte = buffer.len();
        } else if key_code == KEY_MOUSE {
            let mut mouse_event: MEVENT = unsafe { zeroed() };
            while getmouse(&raw mut mouse_event) == OK {} // сливаем, чтобы ввод не зависал
        } else if (key_code == KEY_BACKSPACE || key_code == 127 || key_code == '\x08' as i32)
            && cursor_byte > 0
        {
            // Удаляем символ перед курсором.
            let mut byte_index = cursor_byte - 1;
            while byte_index > 0 && (buffer[byte_index] & 0xC0) == 0x80 {
                byte_index -= 1;
            }
            buffer.drain(byte_index..cursor_byte);
            cursor_byte = byte_index;
            error_message.clear();
        } else if key_code == KEY_DC && cursor_byte < buffer.len() {
            // Удаляем символ под курсором.
            let mut byte_index = cursor_byte + 1;
            while byte_index < buffer.len() && (buffer[byte_index] & 0xC0) == 0x80 {
                byte_index += 1;
            }
            buffer.drain(cursor_byte..byte_index);
            error_message.clear();
        }
        // Принимаем печатный ASCII и байты UTF-8 строго 0x80..=0xFF
        // (специальные коды ncurses > 0xFF сюда попасть не должны).
        else if ((32..=126).contains(&key_code) || (0x80..=0xFF).contains(&key_code))
            && maxlen > 0
            && buffer.len() < maxlen - 1
        {
            buffer.insert(cursor_byte, key_code as u8);
            cursor_byte += 1;
            error_message.clear();
        }

        // Меняем размер попапа, если текст стал переноситься на другое число строк.
        let new_field_rows = popup_needed_rows(&buffer, field_width).max(1);
        let new_popup_height = clamp_height(height_for_rows(new_field_rows));
        if new_popup_height != popup_height {
            popup_height = new_popup_height;
            delwin(popup_window);
            refresh();
            popup_y = screen_rows / 2 - popup_height / 2;
            popup_window = newwin(popup_height, popup_width, popup_y, popup_x);
            if popup_window.is_null() {
                cancelled = true;
                break;
            }
            keypad(popup_window, true);
        }

        redraw(
            popup_window,
            popup_height,
            &buffer,
            cursor_byte,
            &error_message,
            &mut cursor_row,
            &mut cursor_column,
        );
        wmove(popup_window, cursor_row, cursor_column);
        wrefresh(popup_window);
    }

    curs_set(CURSOR_VISIBILITY::CURSOR_INVISIBLE);
    if !popup_window.is_null() {
        delwin(popup_window);
    }
    clearok(stdscr(), true);
    touchwin(stdscr());
    refresh();
    if cancelled {
        None
    } else {
        Some(String::from_utf8_lossy(&buffer).into_owned())
    }
}

pub fn popup(
    title: &str,
    hint: &str,
    initial: &str,
    maxlen: usize,
    language: Language,
) -> Option<String> {
    popup_impl(title, hint, initial, maxlen, None, language)
}

// Валидатор попапов времени расписания: разбирает и проверяет диапазон ввода.
pub fn validate_sched_time(input: &str, now: i64, language: Language) -> Result<i64, String> {
    let strings = settings::text(language);
    if input.is_empty() {
        return Err(strings.sched_err_empty.to_string());
    }
    match timeutil::parse_time_input(input, now) {
        None => Err(strings.sched_err_parse.to_string()),
        Some(when) if when <= now => Err(strings.sched_err_past.to_string()),
        Some(when) => Ok(when),
    }
}
