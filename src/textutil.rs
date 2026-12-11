// Помощники ширины отображения UTF-8 и отрисовка с переносом по словам.

#![warn(clippy::all, clippy::pedantic)]

use ncurses::{WINDOW, mvwaddstr};
use std::str::from_utf8;
use unicode_width::UnicodeWidthChar;

#[must_use]
pub fn char_width(character: char) -> i32 {
    UnicodeWidthChar::width(character).unwrap_or(0) as i32
}

// Декодирует один полный UTF-8-символ, начиная с offset;
// None для некорректной или неполной последовательности.
#[must_use]
pub fn decode_char_at(bytes: &[u8], offset: usize) -> Option<(char, usize)> {
    let lead_byte = *bytes.get(offset)?;
    let sequence_length = if lead_byte < 0x80 {
        1
    } else if lead_byte >> 5 == 0b110 {
        2
    } else if lead_byte >> 4 == 0b1110 {
        3
    } else if lead_byte >> 3 == 0b11110 {
        4
    } else {
        return None;
    };
    let sequence = bytes.get(offset..offset + sequence_length)?;
    let text = from_utf8(sequence).ok()?;
    text.chars()
        .next()
        .map(|character| (character, sequence_length))
}

// Безопасно обрезает текст по ширине отображения; возвращает (строка, занятые колонки).
#[must_use]
pub fn trunc_to_width(text: &str, max_width: i32) -> (String, i32) {
    let mut result = String::new();
    let mut width_used = 0;
    for character in text.chars() {
        let character_width = char_width(character);
        if width_used + character_width > max_width {
            break;
        }
        result.push(character);
        width_used += character_width;
    }
    (result, width_used)
}

// Ширина отображения слова с текущей позиции итератора (до пробела/таба/переноса).
#[must_use]
pub fn measure_word<I: Iterator<Item = char>>(characters: I) -> i32 {
    characters
        .take_while(|&character| character != ' ' && character != '\t' && character != '\n')
        .map(char_width)
        .sum()
}

// Обрезает String максимум до max-1 байт по границе символа
// (в C хранилось max-1 байт + NUL; UTF-8-последовательность никогда не рвём).
pub fn clamp_bytes(text: &mut String, max_bytes: usize) {
    if max_bytes == 0 {
        text.clear();
        return;
    }
    let limit = max_bytes - 1;
    if text.len() > limit {
        let mut boundary = limit;
        while boundary > 0 && !text.is_char_boundary(boundary) {
            boundary -= 1;
        }
        text.truncate(boundary);
    }
}

// Сколько строк нужно полю попапа (перенос по символам, побайтово как в C).
#[must_use]
pub fn popup_needed_rows(bytes: &[u8], field_width: i32) -> i32 {
    if bytes.is_empty() || field_width < 1 {
        return 1;
    }
    let mut rows = 1;
    let mut column_used = 0;
    let mut offset = 0;
    while offset < bytes.len() {
        match decode_char_at(bytes, offset) {
            Some((character, byte_length)) => {
                let character_width = char_width(character);
                if column_used + character_width > field_width {
                    rows += 1;
                    column_used = 0;
                }
                column_used += character_width;
                offset += byte_length;
            }
            None => offset += 1,
        }
    }
    rows
}

// Перенос UTF-8-текста по словам (с абзацами \n). Рвёт по границам слов, когда
// возможно; слова длиннее строки рвутся жёстко. Каждая строка дополняется
// пробелами до полной ширины, чтобы короткая перерисовка не оставляла мусор.
// Возвращает (следующая свободная строка, был ли обрезан текст).
#[must_use]
pub fn draw_wrapped(
    window: WINDOW,
    mut row: i32,
    max_row: i32,
    width: i32,
    start_column: i32,
    text: &str,
) -> (i32, bool) {
    let mut column_used = 0;
    let mut truncated = false;
    let pad = |row: i32, column_used: i32| {
        if column_used < width && row <= max_row {
            let _ = mvwaddstr(
                window,
                row,
                start_column + column_used,
                &" ".repeat((width - column_used) as usize),
            );
        }
    };
    let mut characters = text.chars().peekable();
    while let Some(&character) = characters.peek() {
        if row > max_row {
            truncated = true;
            break;
        }
        if character == '\n' {
            characters.next();
            pad(row, column_used);
            row += 1;
            column_used = 0;
            continue;
        }
        if character == ' ' || character == '\t' {
            characters.next();
            // Схлопываем серии пробелов; переносим, если следующее слово не влезает.
            let mut lookahead = characters.clone();
            while matches!(lookahead.peek(), Some(' ' | '\t')) {
                lookahead.next();
            }
            let next_word_width = measure_word(lookahead.clone());
            if column_used > 0 && column_used + 1 + next_word_width > width {
                pad(row, column_used);
                row += 1;
                column_used = 0;
                characters = lookahead; // перенос строки съедает пробелы
                continue;
            }
            if column_used > 0 {
                let _ = mvwaddstr(window, row, start_column + column_used, " ");
                column_used += 1;
            }
            characters = lookahead;
            continue;
        }
        let character_width = char_width(character);
        if column_used + character_width > width {
            // Жёсткий перенос внутри длинного слова; символ обрабатывается заново.
            pad(row, column_used);
            row += 1;
            column_used = 0;
            continue;
        }
        characters.next();
        let _ = mvwaddstr(
            window,
            row,
            start_column + column_used,
            &character.to_string(),
        );
        column_used += character_width;
    }
    pad(row, column_used);
    (row, truncated)
}
