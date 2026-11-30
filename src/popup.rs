// Single-line input popup with optional validation (port of popup_impl).
// The edit buffer is byte-based (Vec<u8>) exactly like the C char buffer:
// getch() in ncursesw delivers UTF-8 one byte at a time.

use ncurses::*;

use crate::constants::*;
use crate::textutil::char_width;
use crate::timeutil;

// decode one complete UTF-8 char starting at off; None for invalid/incomplete
fn decode_char_at(s: &[u8], off: usize) -> Option<(char, usize)> {
    let b0 = *s.get(off)?;
    let len = if b0 < 0x80 {
        1
    } else if b0 >> 5 == 0b110 {
        2
    } else if b0 >> 4 == 0b1110 {
        3
    } else if b0 >> 3 == 0b11110 {
        4
    } else {
        return None;
    };
    let slice = s.get(off..off + len)?;
    let st = std::str::from_utf8(slice).ok()?;
    st.chars().next().map(|c| (c, len))
}

// number of rows the field needs (character wrap, byte-based like the C code)
fn needed_rows_bytes(s: &[u8], field_w: i32) -> i32 {
    if s.is_empty() || field_w < 1 {
        return 1;
    }
    let mut rows = 1;
    let mut col = 0;
    let mut off = 0;
    while off < s.len() {
        match decode_char_at(s, off) {
            Some((c, mb)) => {
                let w = char_width(c);
                if col + w > field_w {
                    rows += 1;
                    col = 0;
                }
                col += w;
                off += mb;
            }
            None => off += 1,
        }
    }
    rows
}

fn clamp_vec(buf: &mut Vec<u8>, maxlen: usize) {
    if maxlen == 0 {
        buf.clear();
        return;
    }
    let limit = maxlen - 1;
    if buf.len() > limit {
        let mut end = limit;
        while end > 0 && (buf[end] & 0xC0) == 0x80 {
            end -= 1;
        }
        buf.truncate(end);
    }
}

// draw the wrapped edit field; returns the screen position of the text cursor
fn popup_draw_field(win: WINDOW, start_row: i32, max_row: i32, field_w: i32, s: &[u8], cur_byte: usize) -> (i32, i32) {
    // clear only the valid field rows — never touch hint bar or border
    for r in start_row..=max_row {
        mvwaddstr(win, r, 3, &" ".repeat((field_w + 2).max(0) as usize));
    }

    wattron(win, COLOR_PAIR(C_PEND) | A_BOLD);
    mvwaddstr(win, start_row, 3, "> ");
    wattroff(win, COLOR_PAIR(C_PEND) | A_BOLD);

    let mut row = start_row;
    let mut col = 5; // column after "> "
    let mut col_used = 0;
    let mut off = 0usize;
    let mut cursor_set = cur_byte == 0;
    let mut crow = row;
    let mut ccol = col;

    while off < s.len() {
        let Some((c, mb)) = decode_char_at(s, off) else {
            off += 1; // skip invalid bytes
            continue;
        };
        let wcw = char_width(c);

        // wrap to next line if this char doesn't fit
        if col_used + wcw > field_w {
            wattron(win, COLOR_PAIR(C_PEND) | A_BOLD);
            mvwaddstr(win, row, col, &" ".repeat((field_w - col_used).max(0) as usize));
            wattroff(win, COLOR_PAIR(C_PEND) | A_BOLD);
            if row >= max_row {
                break; // no room — stop drawing
            }
            row += 1;
            col = 5;
            col_used = 0;
            // continuation lines: two-space indent to align with "> "
            wattron(win, COLOR_PAIR(C_PEND) | A_BOLD);
            mvwaddstr(win, row, 3, "  ");
            wattroff(win, COLOR_PAIR(C_PEND) | A_BOLD);
        }

        // record the screen position of the text cursor
        if !cursor_set && off == cur_byte {
            crow = row;
            ccol = col;
            cursor_set = true;
        }

        wattron(win, COLOR_PAIR(C_PEND) | A_BOLD);
        mvwaddstr(win, row, col, &c.to_string());
        wattroff(win, COLOR_PAIR(C_PEND) | A_BOLD);

        col += wcw;
        col_used += wcw;
        off += mb;
    }

    // cursor at end of text
    if !cursor_set {
        crow = row;
        ccol = col;
    }
    (crow, ccol)
}

// validator: Ok(()) accepts the input on Enter; Err(msg) keeps the popup
// open and shows msg inside it.
pub fn popup_impl(
    title: &str,
    hint: &str,
    initial: &str,
    maxlen: usize,
    mut validator: Option<&mut dyn FnMut(&str) -> Result<(), String>>,
) -> Option<String> {
    let rows = getmaxy(stdscr());
    let cols = getmaxx(stdscr());
    let pw = if cols < 74 { cols - 4 } else { 74 };
    if pw < 20 || rows < 9 {
        return None;
    }
    let field_w = pw - 7;

    let mut buf: Vec<u8> = initial.as_bytes().to_vec();
    clamp_vec(&mut buf, maxlen);
    let mut len = buf.len();
    let mut cur_byte = len;
    let mut errbuf = String::new();
    let mut cancelled = false;

    let ph_for = |fr: i32| fr + 7;
    let clamp_ph = |ph: i32| {
        let mut ph = ph;
        if ph > rows - 2 {
            ph = rows - 2;
        }
        if ph < ph_for(1) {
            ph = ph_for(1);
        }
        ph
    };

    let field_rows = needed_rows_bytes(&buf, field_w).max(1);
    let mut ph = clamp_ph(ph_for(field_rows));
    let px = (cols - pw) / 2;
    let mut py = rows / 2 - ph / 2;
    let mut p = newwin(ph, pw, py, px);
    if p.is_null() {
        return None;
    }
    keypad(p, true); // decode arrow keys (else ESC closes the popup)
    curs_set(CURSOR_VISIBILITY::CURSOR_VISIBLE);

    let mut cur_row = 4;
    let mut cur_col = 5;

    // full redraw: chrome + field, bottom bar always at ph-2 (inside border)
    let redraw = |p: WINDOW, ph: i32, buf: &[u8], cur_byte: usize, errbuf: &str, cur_row: &mut i32, cur_col: &mut i32| {
        werase(p);
        wattron(p, COLOR_PAIR(C_BORDER) | A_BOLD);
        box_(p, 0, 0);
        wattroff(p, COLOR_PAIR(C_BORDER) | A_BOLD);
        wattron(p, COLOR_PAIR(C_TOPBAR) | A_BOLD);
        mvwaddstr(p, 0, 2, &format!(" {title} "));
        wattroff(p, COLOR_PAIR(C_TOPBAR) | A_BOLD);
        if !hint.is_empty() {
            wattron(p, A_DIM);
            let h: String = hint.chars().take((pw - 6).max(0) as usize).collect();
            mvwaddstr(p, 2, 3, &h);
            wattroff(p, A_DIM);
        }
        wattron(p, A_DIM);
        mvwaddstr(p, ph - 2, 3, " Enter:confirm   Esc:cancel ");
        wattroff(p, A_DIM);
        let (r, c) = popup_draw_field(p, 4, ph - 3, field_w, buf, cur_byte);
        *cur_row = r;
        *cur_col = c;
        if !errbuf.is_empty() {
            let elen = errbuf.len() as i32;
            let mut ex = (pw - 2 - elen) / 2;
            if ex < 1 {
                ex = 1;
            }
            wattron(p, COLOR_PAIR(C_PIN) | A_BOLD);
            mvwaddstr(p, ph - 3, ex, errbuf);
            wattroff(p, COLOR_PAIR(C_PIN) | A_BOLD);
        }
    };

    redraw(p, ph, &buf, cur_byte, &errbuf, &mut cur_row, &mut cur_col);
    wmove(p, cur_row, cur_col);
    wrefresh(p);

    loop {
        let mut ch = wgetch(p);
        if ch == KEY_F(1) {
            buf.clear();
            len = 0;
            cancelled = true;
            break;
        }
        if ch == 27 {
            // bare Esc cancels; otherwise decode an escape sequence that
            // ncurses didn't match (e.g. normal-mode arrow keys)
            nodelay(p, true);
            let c1 = wgetch(p);
            let mut c2 = ERR;
            let mut c3 = ERR;
            if c1 != ERR && (c1 == '[' as i32 || c1 == 'O' as i32) {
                c2 = wgetch(p);
                if c1 == '[' as i32 && c2 == '3' as i32 {
                    c3 = wgetch(p);
                }
            }
            nodelay(p, false);
            if c1 == ERR || c1 == 27 {
                buf.clear();
                len = 0;
                cancelled = true;
                break;
            }
            if c1 == 'O' as i32 {
                ch = match c2 {
                    x if x == 'C' as i32 => KEY_RIGHT,
                    x if x == 'D' as i32 => KEY_LEFT,
                    x if x == 'H' as i32 => KEY_HOME,
                    x if x == 'F' as i32 => KEY_END,
                    x if x == 'A' as i32 => KEY_UP,
                    x if x == 'B' as i32 => KEY_DOWN,
                    _ => ch,
                };
            } else if c1 == '[' as i32 {
                ch = match c2 {
                    x if x == 'C' as i32 => KEY_RIGHT,
                    x if x == 'D' as i32 => KEY_LEFT,
                    x if x == 'A' as i32 => KEY_UP,
                    x if x == 'B' as i32 => KEY_DOWN,
                    x if x == 'H' as i32 => KEY_HOME,
                    x if x == 'F' as i32 => KEY_END,
                    x if x == '3' as i32 && c3 == '~' as i32 => KEY_DC,
                    _ => ch,
                };
            }
            if ch == 27 {
                // unknown sequence: ignore and keep the popup open
                redraw(p, ph, &buf, cur_byte, &errbuf, &mut cur_row, &mut cur_col);
                wmove(p, cur_row, cur_col);
                wrefresh(p);
                continue;
            }
            // decoded: fall through to normal key handling
        }
        if ch == '\n' as i32 || ch == '\r' as i32 {
            if let Some(val) = validator.as_mut() {
                if len == 0 {
                    buf.clear(); // blank = cancel
                    cancelled = true;
                    break;
                }
                let input = String::from_utf8_lossy(&buf).into_owned();
                if let Err(e) = val(&input) {
                    errbuf = e;
                    redraw(p, ph, &buf, cur_byte, &errbuf, &mut cur_row, &mut cur_col);
                    wmove(p, cur_row, cur_col);
                    wrefresh(p);
                    continue;
                }
            }
            break; // accept
        }

        // cursor movement within the field
        if ch == KEY_LEFT && cur_byte > 0 {
            cur_byte -= 1;
            while cur_byte > 0 && (buf[cur_byte] & 0xC0) == 0x80 {
                cur_byte -= 1; // stay on char boundaries
            }
        } else if ch == KEY_RIGHT && cur_byte < len {
            cur_byte += 1;
            while cur_byte < len && (buf[cur_byte] & 0xC0) == 0x80 {
                cur_byte += 1;
            }
        } else if ch == KEY_HOME || ch == KEY_BEG {
            cur_byte = 0;
        } else if ch == KEY_END {
            cur_byte = len;
        }

        // ignore ONLY actual key codes (not ASCII chars) to prevent leaking to main loop
        if ch == KEY_MOUSE {
            let mut me: MEVENT = unsafe { std::mem::zeroed() };
            while getmouse(&mut me) == OK {} // drain so input never stalls
        } else if ch == KEY_UP || ch == KEY_DOWN || ch == KEY_PPAGE || ch == KEY_NPAGE {
            // just redraw and keep waiting for valid input
            redraw(p, ph, &buf, cur_byte, &errbuf, &mut cur_row, &mut cur_col);
            wmove(p, cur_row, cur_col);
            wrefresh(p);
            continue;
        } else if (ch == KEY_BACKSPACE || ch == 127 || ch == '\x08' as i32) && cur_byte > 0 {
            // delete the character before the cursor
            let mut i = cur_byte - 1;
            while i > 0 && (buf[i] & 0xC0) == 0x80 {
                i -= 1;
            }
            buf.drain(i..cur_byte);
            len -= cur_byte - i;
            cur_byte = i;
            errbuf.clear(); // new input: clear error
        } else if ch == KEY_DC && cur_byte < len {
            // delete the character under the cursor
            let mut i = cur_byte + 1;
            while i < len && (buf[i] & 0xC0) == 0x80 {
                i += 1;
            }
            buf.drain(cur_byte..i);
            len -= i - cur_byte;
            errbuf.clear();
        }
        // accept printable ASCII and all UTF-8 continuation bytes (0x80+)
        else if (32..=126).contains(&ch) || (ch & 0x80) != 0 {
            if maxlen > 0 && len < maxlen - 1 {
                // insert at the cursor, shifting the rest right
                buf.insert(cur_byte, ch as u8);
                cur_byte += 1;
                len += 1;
                errbuf.clear();
            }
        }

        // resize popup if text now wraps to a different number of lines
        let new_fr = needed_rows_bytes(&buf, field_w).max(1);
        let new_ph = clamp_ph(ph_for(new_fr));
        if new_ph != ph {
            ph = new_ph;
            delwin(p);
            py = rows / 2 - ph / 2;
            p = newwin(ph, pw, py, px);
            if p.is_null() {
                break;
            }
            keypad(p, true);
        }

        redraw(p, ph, &buf, cur_byte, &errbuf, &mut cur_row, &mut cur_col);
        wmove(p, cur_row, cur_col);
        wrefresh(p);
    }

    curs_set(CURSOR_VISIBILITY::CURSOR_INVISIBLE);
    if !p.is_null() {
        delwin(p);
    }
    clearok(stdscr(), true);
    touchwin(stdscr());
    refresh();
    if !cancelled && len > 0 {
        Some(String::from_utf8_lossy(&buf).into_owned())
    } else {
        None
    }
}

pub fn popup(title: &str, hint: &str, initial: &str, maxlen: usize) -> Option<String> {
    popup_impl(title, hint, initial, maxlen, None)
}

// validator for schedule-time popups: parses and range-checks the input
pub fn validate_sched_time(input: &str, now: i64) -> Result<i64, String> {
    if input.is_empty() {
        return Err("! enter a time (Esc cancels)".to_string());
    }
    match timeutil::parse_time_input(input, now) {
        None => Err("! can't parse that time".to_string()),
        Some(when) if when <= now => Err("! that time already passed".to_string()),
        Some(when) => Ok(when),
    }
}
