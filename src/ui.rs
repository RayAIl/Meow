// Определение раскладки, выделение окон и отрисовка всех панелей/полос.

#![warn(clippy::all, clippy::pedantic)]

use chrono::{Local, TimeZone};
use ncurses::{
    A_BOLD, A_DIM, A_NORMAL, ACS_HLINE, COLOR_PAIR, WINDOW, attroff, attron, box_, chtype, delwin,
    erase, getmaxx, mvaddstr, mvhline, mvwaddch, mvwaddstr, mvwhline, newwin, refresh, waddch,
    waddstr, wattroff, wattron, wattrset, werase, wnoutrefresh,
};
use std::ptr::null_mut;

use crate::{
    bongo,
    constants::{
        C_BONGO, C_BORDER, C_DONE, C_GREEN, C_HDR, C_PEND, C_PIN, C_SBAR, C_SEARCH, C_SEL, C_TAG1,
        C_TOPBAR, LIST_Y0, MIN_COLS_COMPACT, MIN_COLS_FULL, MIN_ROWS,
    },
    model::View,
    settings,
    state::App,
    textutil::{draw_wrapped, trunc_to_width},
    theme, timeutil,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    Full,
    Compact,
    TooSmall,
}

#[must_use]
pub fn get_layout(rows: i32, cols: i32) -> Layout {
    if rows < MIN_ROWS || cols < MIN_COLS_COMPACT {
        Layout::TooSmall
    } else if cols < MIN_COLS_FULL {
        Layout::Compact
    } else {
        Layout::Full
    }
}

#[must_use]
pub fn get_left_window_width(columns: i32) -> i32 {
    let left_width = columns * 58 / 100;
    if left_width < 20 { 20 } else { left_width }
}

// ------ Выделение окон ------

pub struct Windows {
    pub top: WINDOW,
    pub left: WINDOW,
    pub right: WINDOW,
    pub sbar: WINDOW,
}

impl Windows {
    #[must_use]
    pub fn null() -> Windows {
        Windows {
            top: null_mut(),
            left: null_mut(),
            right: null_mut(),
            sbar: null_mut(),
        }
    }
}

pub fn free_windows(windows: &mut Windows) {
    if !windows.top.is_null() {
        delwin(windows.top);
        windows.top = null_mut();
    }
    if !windows.left.is_null() {
        delwin(windows.left);
        windows.left = null_mut();
    }
    if !windows.right.is_null() {
        delwin(windows.right);
        windows.right = null_mut();
    }
    if !windows.sbar.is_null() {
        delwin(windows.sbar);
        windows.sbar = null_mut();
    }
}

pub fn alloc_windows(
    windows: &mut Windows,
    rows: i32,
    cols: i32,
    left_width: i32,
    right_width: i32,
    content_height: i32,
    layout: Layout,
) -> bool {
    free_windows(windows);
    windows.top = newwin(1, cols, 0, 0);
    windows.sbar = newwin(1, cols, rows - 1, 0);
    if layout == Layout::Full {
        windows.left = newwin(content_height, left_width, 1, 0);
        windows.right = newwin(content_height, right_width, 1, left_width);
        !windows.top.is_null()
            && !windows.left.is_null()
            && !windows.right.is_null()
            && !windows.sbar.is_null()
    } else {
        // Компактная раскладка: левая панель на всю ширину.
        windows.left = newwin(content_height, cols, 1, 0);
        windows.right = null_mut();
        !windows.top.is_null() && !windows.left.is_null() && !windows.sbar.is_null()
    }
}

// ------ Отрисовка: оверлей «too small» ------

pub fn draw_toosmall(rows: i32, cols: i32, language: settings::Language) {
    erase();
    attron(COLOR_PAIR(C_TOPBAR) | A_BOLD);
    for row in 0..rows {
        mvhline(row, 0, ' ' as chtype, cols);
    }
    let strings = settings::text(language);
    let message_lines = ["=^..^=", strings.too_small_1, strings.too_small_2];
    let line_count = message_lines.len() as i32;
    let mut start_y = rows / 2 - line_count / 2;
    if start_y < 0 {
        start_y = 0;
    }
    for (line_index, line_text) in message_lines.iter().enumerate() {
        let row = start_y + line_index as i32;
        if row >= rows {
            break;
        }
        let line_length = line_text.len() as i32;
        let mut start_x = (cols - line_length) / 2;
        if start_x < 0 {
            start_x = 0;
        }
        let _ = mvaddstr(row, start_x, line_text);
    }
    attroff(COLOR_PAIR(C_TOPBAR) | A_BOLD);
    refresh();
}

// ------ Отрисовка: верхняя полоса ------

pub fn draw_top(app: &mut App, window: WINDOW, columns: i32) {
    if window.is_null() {
        return;
    }
    werase(window);
    wattron(window, COLOR_PAIR(C_TOPBAR) | A_BOLD);
    let _ = mvwaddstr(window, 0, 0, &" ".repeat(columns.max(0) as usize));
    let _ = mvwaddstr(window, 0, 2, " =^..^=  meow ");
    wattroff(window, COLOR_PAIR(C_TOPBAR) | A_BOLD);

    // Три ярлыка вкладок — порядок совпадает с циклом по Tab.
    let strings = settings::text(app.language);
    let tab_names = [strings.tab_tasks, strings.tab_sched, strings.tab_notes];
    let tab_counts = [app.total_vis, app.sched_c, app.notes.len()];
    let mut current_x = 2 + 16 + 1;
    for tab_index in 0..3 {
        let tab_label = format!(" {}({}) ", tab_names[tab_index], tab_counts[tab_index]);
        let label_length = tab_label.len() as i32;
        app.tab_x0[tab_index] = current_x;
        app.tab_x1[tab_index] = current_x + label_length - 1;
        if View::from_index(tab_index) == app.view {
            wattron(window, COLOR_PAIR(C_SEL) | A_BOLD);
            let _ = mvwaddstr(window, 0, current_x, &tab_label);
            wattroff(window, COLOR_PAIR(C_SEL) | A_BOLD);
        } else {
            wattron(window, COLOR_PAIR(C_TOPBAR) | A_BOLD);
            let _ = mvwaddstr(window, 0, current_x, &tab_label);
            wattroff(window, COLOR_PAIR(C_TOPBAR) | A_BOLD);
        }
        current_x += label_length + 1;
    }

    if !app.filter_tag.is_empty() {
        wattron(window, COLOR_PAIR(C_TAG1) | A_BOLD);
        let _ = mvwaddstr(window, 0, current_x, &format!(" #{} ", app.filter_tag));
        current_x += app.filter_tag.len() as i32 + 4;
        wattron(window, COLOR_PAIR(C_TOPBAR) | A_BOLD);
    }
    if !app.search.is_empty() {
        wattron(window, COLOR_PAIR(C_SEARCH) | A_BOLD);
        let _ = mvwaddstr(window, 0, current_x, &format!(" /{}/ ", app.search));
        wattron(window, COLOR_PAIR(C_TOPBAR) | A_BOLD);
    }
    let current_time = timeutil::now();
    if let Some(date_time) = Local.timestamp_opt(current_time, 0).earliest() {
        let time_string = date_time.format("%H:%M  %a %d %b").to_string();
        if current_x < columns - time_string.len() as i32 - 3 {
            // Только если помещается рядом с вкладками.
            let _ = mvwaddstr(
                window,
                0,
                columns - time_string.len() as i32 - 2,
                &time_string,
            );
        }
    }
    wattroff(window, COLOR_PAIR(C_TOPBAR) | A_BOLD);
    wnoutrefresh(window);
}

// ------ Отрисовка: строка состояния ------

pub fn draw_sbar(app: &App, window: WINDOW, columns: i32) {
    if window.is_null() {
        return;
    }
    werase(window);
    wattron(window, COLOR_PAIR(C_SBAR) | A_BOLD);
    let _ = mvwaddstr(window, 0, 0, &" ".repeat(columns.max(0) as usize));
    let strings = settings::text(app.language);
    let help_text: &str = match app.view {
        View::Sched => {
            if columns > 100 {
                strings.help_sched
            } else if columns > 50 {
                " n  e  m  v  S  u  d  D  /  Tab  q"
            } else {
                " n  e  S  u  d  q"
            }
        }
        View::Notes => {
            if columns > 96 {
                strings.help_notes
            } else if columns > 60 {
                " n:new  e:edit  v:view  d:del  /:search  Tab:tasks  q:quit"
            } else {
                " n  e  v  d  D  /  Tab  q"
            }
        }
        View::Tasks => {
            if columns > 124 {
                strings.help_tasks
            } else if columns > 100 {
                " n:new  e:edit  m:desc  Spc:done  J/K:move  S:sched  d:del  /:search  Tab:sched  q:quit"
            } else if columns > 50 {
                " n:new  e:edit  m:desc  v:view  Spc:done  d:del  D:all  /:search  Tab:sched  q:quit"
            } else {
                " n  e  m  v  Spc  d  D  /  Tab  q"
            }
        }
    };
    let _ = mvwaddstr(window, 0, 1, help_text);
    if !app.smsg.is_empty() && app.smsg_ttl > 0 {
        let status_length = app.smsg.len() as i32;
        if columns - status_length - 2 > 2 {
            wattron(window, COLOR_PAIR(C_GREEN) | A_BOLD);
            let _ = mvwaddstr(window, 0, columns - status_length - 2, &app.smsg);
            wattroff(window, COLOR_PAIR(C_GREEN) | A_BOLD);
        }
    }
    wattroff(window, COLOR_PAIR(C_SBAR) | A_BOLD);
    wnoutrefresh(window);
}

// ------ Отрисовка: полоса прогресса ------

fn draw_progress(window: WINDOW, row: i32, col: i32, bar_width: i32, app: &App) {
    if window.is_null() || app.total_vis == 0 || bar_width < 4 {
        return;
    }
    let filled_width = (bar_width as usize * app.done_c) / app.total_vis;
    let percentage = (app.done_c * 100) / app.total_vis;
    wattron(window, COLOR_PAIR(C_GREEN) | A_BOLD);
    let _ = mvwaddstr(window, row, col, "[");
    for bar_index in 0..bar_width as usize {
        if bar_index < filled_width {
            wattron(window, COLOR_PAIR(C_GREEN) | A_BOLD);
            waddch(window, '#' as chtype);
        } else {
            wattron(window, COLOR_PAIR(C_DONE) | A_DIM);
            waddch(window, '-' as chtype);
        }
    }
    wattron(window, COLOR_PAIR(C_GREEN) | A_BOLD);
    let _ = waddstr(
        window,
        &format!("] {percentage}%  {}/{}", app.done_c, app.total_vis),
    );
    wattroff(window, A_BOLD | A_DIM);
}

// ------ Отрисовка: праздничный оверлей ------

pub fn draw_celebrate(app: &App, rows: i32, cols: i32) {
    let celebration_color_pair = if app.celebrate % 2 != 0 {
        COLOR_PAIR(C_TOPBAR)
    } else {
        COLOR_PAIR(C_GREEN)
    };
    attron(celebration_color_pair | A_BOLD);
    for clear_row in 1..rows - 1 {
        mvhline(clear_row, 0, ' ' as chtype, cols);
    }
    let strings = settings::text(app.language);
    let celebration_lines = [
        "  =^..^=  =^..^=  =^..^=  ",
        "                           ",
        strings.celebrate_1,
        strings.celebrate_2,
        "                           ",
        "  =^..^=  =^..^=  =^..^=  ",
    ];
    let celebration_line_count = celebration_lines.len() as i32;
    let mut celebration_start_y = (rows - 1) / 2 - celebration_line_count / 2;
    if celebration_start_y < 1 {
        celebration_start_y = 1;
    }
    let mut celebration_start_x = (cols - 27) / 2;
    if celebration_start_x < 0 {
        celebration_start_x = 0;
    }
    for (celebration_line_index, celebration_line_text) in celebration_lines.iter().enumerate() {
        let celebration_row = celebration_start_y + celebration_line_index as i32;
        if celebration_row >= rows - 1 {
            break;
        }
        let _ = mvaddstr(celebration_row, celebration_start_x, celebration_line_text);
    }
    attroff(celebration_color_pair | A_BOLD);
    refresh();
}

// Строка деталей, дополненная пробелами до ширины панели, чтобы при
// перерисовке более короткого текста не оставались старые символы.
fn pane_line(window: WINDOW, row: i32, pane_width: i32, line_text: &str) {
    let line_width = (pane_width - 5).max(0) as usize;
    let _ = mvwaddstr(window, row, 3, &format!("{line_text:<line_width$}"));
}

// ------ Отрисовка: левая панель ------

pub fn draw_left(app: &App, window: WINDOW, height: i32, left_width: i32, list_top: usize) {
    if window.is_null() {
        return;
    }
    let strings = settings::text(app.language);
    let is_notes_view = app.view == View::Notes;
    let is_sched_view = app.view == View::Sched;
    let items_count = if is_notes_view {
        app.note_vis.len()
    } else if is_sched_view {
        app.sched_vis.len()
    } else {
        app.vis.len()
    };
    let current_selection = if is_notes_view {
        app.sel_note
    } else if is_sched_view {
        app.sel_sched
    } else {
        app.sel
    };

    werase(window);
    wattron(window, COLOR_PAIR(C_BORDER) | A_BOLD);
    box_(window, 0, 0);
    wattroff(window, COLOR_PAIR(C_BORDER) | A_BOLD);
    wattron(window, COLOR_PAIR(C_HDR) | A_BOLD);
    let _ = mvwaddstr(
        window,
        0,
        2,
        if is_sched_view {
            strings.hdr_scheduled
        } else if is_notes_view {
            strings.hdr_notes
        } else {
            strings.hdr_todo
        },
    );
    wattroff(window, COLOR_PAIR(C_HDR) | A_BOLD);

    if is_sched_view {
        // Ярлык " N waiting ".
        let sched_label = strings
            .label_waiting
            .replace("{}", &app.sched_c.to_string());
        let sched_label_length = sched_label.len() as i32;
        if left_width > sched_label_length + 12 {
            wattron(window, COLOR_PAIR(C_PIN) | A_BOLD);
            let _ = mvwaddstr(window, 0, left_width - sched_label_length - 1, &sched_label);
            wattroff(window, COLOR_PAIR(C_PIN) | A_BOLD);
        }
        if left_width > 20 {
            wattron(window, A_DIM);
            let _ = mvwaddstr(window, 2, 2, strings.col_due);
            wattroff(window, A_DIM);
        }
    } else if is_notes_view {
        // Ярлык " N notes ".
        let notes_label = strings
            .label_notes
            .replace("{}", &app.notes.len().to_string());
        let notes_label_length = notes_label.len() as i32;
        if left_width > notes_label_length + 12 {
            wattron(window, COLOR_PAIR(C_PIN) | A_BOLD);
            let _ = mvwaddstr(window, 0, left_width - notes_label_length - 1, &notes_label);
            wattroff(window, COLOR_PAIR(C_PIN) | A_BOLD);
        }
    } else {
        // Ярлык " N left" — только если помещается.
        let left_label = strings.label_left.replace("{}", &app.pend.to_string());
        let left_label_length = left_label.len() as i32;
        if left_width > left_label_length + 12 {
            wattron(window, COLOR_PAIR(C_PIN) | A_BOLD);
            let _ = mvwaddstr(window, 0, left_width - left_label_length - 1, &left_label);
            wattroff(window, COLOR_PAIR(C_PIN) | A_BOLD);
        }
        // Полоса прогресса — только при достаточной ширине.
        let progress_bar_width = left_width - 22;
        if progress_bar_width >= 4 {
            draw_progress(window, 1, 2, progress_bar_width, app);
        }
        // Заголовок колонок — только при достаточной ширине.
        if left_width > 20 {
            wattron(window, A_DIM);
            let _ = mvwaddstr(window, 2, 2, strings.col_tag);
            wattroff(window, A_DIM);
        }
    }
    if is_notes_view && left_width > 20 {
        wattron(window, A_DIM);
        let _ = mvwaddstr(window, 2, 2, strings.col_notes);
        wattroff(window, A_DIM);
    }
    wattron(window, COLOR_PAIR(C_BORDER) | A_DIM);
    mvwhline(window, 3, 1, ACS_HLINE(), left_width - 2);
    wattroff(window, COLOR_PAIR(C_BORDER) | A_DIM);

    let visible_rows = (height - LIST_Y0 - 1).max(1) as usize;

    if items_count == 0 {
        wattron(window, COLOR_PAIR(C_BONGO) | A_DIM);
        let empty_y = height / 2;
        let (empty_line1, empty_line2) = if is_sched_view {
            if app.search.is_empty() {
                (strings.empty_sched_1, strings.empty_sched_2)
            } else {
                (strings.empty_sched_search_1, strings.empty_sched_search_2)
            }
        } else if is_notes_view {
            if app.search.is_empty() {
                (strings.empty_notes_1, strings.empty_notes_2)
            } else {
                (strings.empty_notes_search_1, strings.empty_notes_search_2)
            }
        } else if !app.search.is_empty() {
            (strings.empty_tasks_search_1, strings.empty_tasks_search_2)
        } else {
            (strings.empty_tasks_1, strings.empty_tasks_2)
        };
        let _ = mvwaddstr(window, empty_y, 3, empty_line1);
        let _ = mvwaddstr(window, empty_y + 1, 3, empty_line2);
        wattroff(window, COLOR_PAIR(C_BONGO) | A_DIM);
        wnoutrefresh(window);
        return;
    }

    // Стрелки прокрутки.
    if list_top > 0 {
        wattron(window, COLOR_PAIR(C_SEARCH) | A_BOLD);
        let _ = mvwaddstr(window, LIST_Y0 - 1, left_width - 5, "(^)");
        wattroff(window, COLOR_PAIR(C_SEARCH) | A_BOLD);
    }
    if list_top + visible_rows < items_count {
        wattron(window, COLOR_PAIR(C_SEARCH) | A_BOLD);
        let _ = mvwaddstr(window, height - 1, left_width - 5, "(v)");
        wattroff(window, COLOR_PAIR(C_SEARCH) | A_BOLD);
    }

    for row_offset in 0..visible_rows {
        let visible_index = list_top + row_offset;
        let row = LIST_Y0 + row_offset as i32;
        if visible_index >= items_count {
            let _ = mvwaddstr(
                window,
                row,
                1,
                &" ".repeat((left_width - 2).max(0) as usize),
            );
            continue;
        }
        let is_selected = visible_index == current_selection;

        if is_sched_view {
            let todo = &app.todos[app.sched_vis[visible_index]];
            wattrset(window, A_NORMAL);
            if is_selected {
                wattron(window, COLOR_PAIR(C_SEL) | A_BOLD);
                let _ = mvwaddstr(
                    window,
                    row,
                    1,
                    &" ".repeat((left_width - 2).max(0) as usize),
                );
            }
            wattron(
                window,
                if is_selected {
                    COLOR_PAIR(C_SEL) | A_BOLD
                } else {
                    COLOR_PAIR(C_BONGO) | A_BOLD
                },
            );
            let countdown = timeutil::fmt_in(todo.sched_at, timeutil::now());
            let _ = mvwaddstr(window, row, 2, &format!("{countdown:>9} "));
            let available_width = (left_width - 14).max(1);
            wattron(
                window,
                if is_selected {
                    COLOR_PAIR(C_SEL) | A_BOLD
                } else {
                    COLOR_PAIR(C_PEND) | A_BOLD
                },
            );
            let (clipped_text, width_used) = trunc_to_width(&todo.text, available_width);
            let _ = waddstr(window, &clipped_text);
            for _ in 0..(available_width - width_used) {
                waddch(window, ' ' as chtype);
            }
            wattrset(window, A_NORMAL);
            continue;
        }

        if is_notes_view {
            let note = &app.notes[app.note_vis[visible_index]];
            wattrset(window, A_NORMAL);
            if is_selected {
                wattron(window, COLOR_PAIR(C_SEL) | A_BOLD);
                let _ = mvwaddstr(
                    window,
                    row,
                    1,
                    &" ".repeat((left_width - 2).max(0) as usize),
                );
            }
            // Только первая строка многострочной заметки — сырой '\n'
            // вылез бы за рамку панели.
            let (note_title, has_more) = match note.text.find('\n') {
                Some(position) => (&note.text[..position], true),
                None => (note.text.as_str(), false),
            };
            let available_width = (left_width - 8).max(1);
            let title_width = (available_width - if has_more { 2 } else { 0 }).max(1);
            wattron(
                window,
                if is_selected {
                    COLOR_PAIR(C_SEL) | A_BOLD
                } else {
                    COLOR_PAIR(C_PEND) | A_BOLD
                },
            );
            let _ = mvwaddstr(window, row, 2, "  ");
            let (clipped_text, width_used) = trunc_to_width(note_title, title_width);
            let _ = waddstr(window, &clipped_text);
            if has_more {
                let _ = waddstr(window, " …");
            }
            for _ in 0..(available_width - width_used - if has_more { 2 } else { 0 }) {
                waddch(window, ' ' as chtype);
            }
            wattrset(window, A_NORMAL);
            continue;
        }

        let task_index = app.vis[visible_index];
        let todo = &app.todos[task_index];

        wattrset(window, A_NORMAL);
        if is_selected {
            wattron(window, COLOR_PAIR(C_SEL) | A_BOLD);
            let _ = mvwaddstr(
                window,
                row,
                1,
                &" ".repeat((left_width - 2).max(0) as usize),
            );
        }

        let pin_mark = if todo.pinned && !todo.done { '*' } else { ' ' };
        let done_box_char = if todo.done { 'x' } else { ' ' };
        let column_attribute = if is_selected {
            COLOR_PAIR(C_SEL) | A_BOLD
        } else if todo.done {
            COLOR_PAIR(C_DONE) | A_DIM
        } else if todo.pinned {
            COLOR_PAIR(C_PIN) | A_BOLD
        } else {
            COLOR_PAIR(C_PEND) | A_BOLD
        };
        wattron(window, column_attribute);
        let _ = mvwaddstr(window, row, 2, &format!("{pin_mark} [{done_box_char}]"));

        // Таблетка тега — только если хватает места.
        let mut tag_x = 8;
        if !todo.tag.is_empty() && todo.tag != "none" && left_width > tag_x + 12 {
            let tag_color_pair = theme::tag_color(&todo.tag);
            let tag_count = app.tag_cnt_for[task_index];
            if !is_selected {
                wattrset(window, A_NORMAL);
                wattron(window, COLOR_PAIR(tag_color_pair) | A_BOLD);
            }
            let tag_short: String = todo.tag.chars().take(5).collect();
            let tag_pill = format!("#{tag_short}({tag_count})");
            let _ = mvwaddstr(window, row, tag_x, &tag_pill);
            tag_x += tag_pill.chars().count() as i32;
        }

        // Индикатор описания.
        if !todo.desc.is_empty() && left_width > tag_x + 2 {
            wattron(
                window,
                if is_selected {
                    COLOR_PAIR(C_SEL) | A_BOLD
                } else {
                    COLOR_PAIR(C_BONGO) | A_DIM
                },
            );
            let _ = mvwaddstr(window, row, tag_x, "|");
            tag_x += 2;
        }

        let available_width = (left_width - tag_x - 4).max(1);
        if is_selected {
            wattron(window, COLOR_PAIR(C_SEL) | A_BOLD);
        } else if todo.done {
            wattrset(window, A_NORMAL);
            wattron(window, COLOR_PAIR(C_DONE) | A_DIM);
        } else if todo.pinned {
            wattrset(window, A_NORMAL);
            wattron(window, COLOR_PAIR(C_PIN));
        } else {
            wattrset(window, A_NORMAL);
            wattron(window, COLOR_PAIR(C_PEND));
        }
        // Безопасно обрезаем многобайтовый текст по ширине отображения.
        let (clipped_text, width_used) = trunc_to_width(&todo.text, available_width);
        mvwaddch(window, row, tag_x, ' ' as chtype);
        let _ = waddstr(window, &clipped_text);
        // Дополняем оставшееся место пробелами.
        for _ in 0..(available_width - width_used) {
            waddch(window, ' ' as chtype);
        }
        wattrset(window, A_NORMAL);
    }
    wnoutrefresh(window);
}

// ------ Отрисовка: правая панель ------

pub fn draw_right(app: &App, window: WINDOW, height: i32, right_width: i32) {
    if window.is_null() {
        return;
    }
    let strings = settings::text(app.language);
    werase(window);
    wattron(window, COLOR_PAIR(C_BORDER) | A_DIM);
    box_(window, 0, 0);
    wattroff(window, COLOR_PAIR(C_BORDER) | A_DIM);
    let window_width = getmaxx(window);

    // Bongo-кот — рисуем, только если правая панель достаточно широкая.
    // Ширина берётся из самого арта: braille уже ASCII-варианта.
    let cat_art = bongo::bongo_art(app.utf8);
    let cat_width = cat_art
        .iter()
        .map(|line| line.chars().count())
        .max()
        .unwrap_or(0) as i32;
    let cat_x = window_width - cat_width - 2;
    let show_cat = cat_x >= 1 && right_width >= cat_width + 4;
    if show_cat {
        wattron(window, COLOR_PAIR(C_BONGO) | A_BOLD);
        for (art_line_index, art_line) in cat_art.iter().enumerate() {
            if art_line_index as i32 + 1 < height - 2 {
                let _ = mvwaddstr(window, art_line_index as i32 + 1, cat_x, art_line);
            }
        }
        wattroff(window, COLOR_PAIR(C_BONGO) | A_BOLD);
    }

    let content_area = if show_cat {
        cat_x - 3
    } else {
        window_width - 4
    };
    if content_area < 4 {
        wnoutrefresh(window);
        return;
    }

    wattron(window, COLOR_PAIR(C_HDR) | A_BOLD);
    let _ = mvwaddstr(window, 0, 2, strings.hdr_meowdo);
    wattroff(window, COLOR_PAIR(C_HDR) | A_BOLD);

    // Статистика.
    wattron(window, COLOR_PAIR(C_PEND) | A_BOLD);
    let _ = mvwaddstr(
        window,
        2,
        2,
        &format!(" * {:<8}: {}", strings.stat_pending, app.pend),
    );
    wattroff(window, COLOR_PAIR(C_PEND) | A_BOLD);
    wattron(window, COLOR_PAIR(C_GREEN) | A_BOLD);
    let _ = mvwaddstr(
        window,
        3,
        2,
        &format!(" x {:<8}: {}", strings.stat_done, app.done_c),
    );
    wattroff(window, COLOR_PAIR(C_GREEN) | A_BOLD);
    wattron(window, COLOR_PAIR(C_PIN) | A_BOLD);
    let _ = mvwaddstr(
        window,
        4,
        2,
        &format!(" ^ {:<8}: {}", strings.stat_pinned, app.pin_c),
    );
    wattroff(window, COLOR_PAIR(C_PIN) | A_BOLD);
    wattron(window, A_DIM);
    let _ = mvwaddstr(
        window,
        5,
        2,
        &format!(" # {:<8}: {}", strings.stat_total, app.total_vis),
    );
    wattroff(window, A_DIM);

    // Мини-прогресс.
    if app.total_vis > 0 {
        let bar_width = (content_area - 8).clamp(4, 20);
        wattron(window, COLOR_PAIR(C_BORDER) | A_DIM);
        mvwhline(window, 6, 2, ACS_HLINE(), content_area);
        wattroff(window, COLOR_PAIR(C_BORDER) | A_DIM);
        let filled_width = (bar_width as usize * app.done_c) / app.total_vis;
        wattron(window, COLOR_PAIR(C_GREEN) | A_BOLD);
        let _ = mvwaddstr(window, 7, 2, "[");
        for bar_index in 0..bar_width as usize {
            if bar_index < filled_width {
                wattron(window, COLOR_PAIR(C_GREEN) | A_BOLD);
                waddch(window, '#' as chtype);
            } else {
                wattron(window, COLOR_PAIR(C_DONE) | A_DIM);
                waddch(window, '.' as chtype);
            }
        }
        wattron(window, COLOR_PAIR(C_GREEN) | A_BOLD);
        let _ = waddstr(
            window,
            &format!("] {}%", (app.done_c * 100) / app.total_vis),
        );
        wattroff(window, A_BOLD | A_DIM);
    }

    // Теги.
    let mut tag_y = 9;
    if !app.utags.is_empty() {
        wattron(window, COLOR_PAIR(C_BORDER) | A_DIM);
        mvwhline(window, tag_y, 2, ACS_HLINE(), content_area);
        wattroff(window, COLOR_PAIR(C_BORDER) | A_DIM);
        tag_y += 1;
        wattron(window, COLOR_PAIR(C_HDR) | A_BOLD);
        let _ = mvwaddstr(window, tag_y, 2, strings.hdr_tags);
        wattroff(window, COLOR_PAIR(C_HDR) | A_BOLD);
        tag_y += 1;
        let mut tag_index = 0;
        while tag_index < app.utags.len() && tag_index < 6 && tag_y < height - 5 {
            let tag_color_pair = theme::tag_color(&app.utags[tag_index]);
            let is_active = !app.filter_tag.is_empty() && app.utags[tag_index] == app.filter_tag;
            let tag_short: String = app.utags[tag_index].chars().take(8).collect();
            if is_active {
                wattron(window, COLOR_PAIR(C_SEL) | A_BOLD);
                let _ = mvwaddstr(
                    window,
                    tag_y,
                    2,
                    &format!(
                        " {} > #{:<8} {:>3}",
                        tag_index + 1,
                        tag_short,
                        app.utag_counts[tag_index]
                    ),
                );
                wattroff(window, COLOR_PAIR(C_SEL) | A_BOLD);
            } else {
                wattron(window, COLOR_PAIR(tag_color_pair) | A_DIM);
                let _ = mvwaddstr(
                    window,
                    tag_y,
                    2,
                    &format!(
                        " {}   #{:<8} {:>3}",
                        tag_index + 1,
                        tag_short,
                        app.utag_counts[tag_index]
                    ),
                );
                wattroff(window, COLOR_PAIR(tag_color_pair) | A_DIM);
            }
            tag_y += 1;
            tag_index += 1;
        }
        tag_y += 1;
    }

    // Детали выбранной задачи / заметки.
    let current_time = timeutil::now();
    if app.view == View::Sched {
        let sched_visible_count = app.sched_vis.len();
        if sched_visible_count > 0 && app.sel_sched < sched_visible_count && tag_y < height - 3 {
            let todo = &app.todos[app.sched_vis[app.sel_sched]];
            wattron(window, COLOR_PAIR(C_BORDER) | A_DIM);
            mvwhline(window, tag_y, 2, ACS_HLINE(), content_area);
            wattroff(window, COLOR_PAIR(C_BORDER) | A_DIM);
            tag_y += 1;
            wattron(window, COLOR_PAIR(C_HDR) | A_BOLD);
            let _ = mvwaddstr(window, tag_y, 2, strings.hdr_scheduled);
            wattroff(window, COLOR_PAIR(C_HDR) | A_BOLD);
            tag_y += 1;

            wattron(window, COLOR_PAIR(C_PEND) | A_BOLD);
            let (result_row, _is_truncated) =
                draw_wrapped(window, tag_y, height - 4, content_area - 2, 3, &todo.text);
            tag_y = result_row + 1;
            wattroff(window, COLOR_PAIR(C_PEND) | A_BOLD);

            // Предпросмотр описания.
            if !todo.desc.is_empty() && tag_y < height - 3 {
                wattron(window, COLOR_PAIR(C_HDR) | A_BOLD);
                let _ = mvwaddstr(window, tag_y, 2, strings.hdr_desc);
                wattroff(window, COLOR_PAIR(C_HDR) | A_BOLD);
                tag_y += 1;
                wattron(window, COLOR_PAIR(C_PEND) | A_DIM);
                let (result_row, desc_truncated) =
                    draw_wrapped(window, tag_y, height - 4, content_area - 2, 3, &todo.desc);
                tag_y = result_row;
                wattroff(window, COLOR_PAIR(C_PEND) | A_DIM);
                if desc_truncated && tag_y < height - 2 {
                    wattron(window, A_DIM);
                    let _ = mvwaddstr(window, tag_y, 3, strings.view_full);
                    wattroff(window, A_DIM);
                    tag_y += 1;
                } else if !desc_truncated && tag_y < height - 2 {
                    tag_y += 1;
                }
            }

            let scheduled_timestamp = timeutil::fmt_ts(todo.sched_at);
            let countdown_text = timeutil::fmt_in(todo.sched_at, current_time);
            if tag_y < height - 2 {
                let line_buffer = format!("-> {scheduled_timestamp}  (in {countdown_text})");
                wattron(window, COLOR_PAIR(C_PIN) | A_BOLD);
                pane_line(window, tag_y, window_width, &line_buffer);
                tag_y += 1;
                wattroff(window, COLOR_PAIR(C_PIN) | A_BOLD);
            }
            let created_timestamp = timeutil::fmt_ts(todo.created_at);
            if tag_y < height - 2 {
                wattron(window, A_DIM);
                pane_line(
                    window,
                    tag_y,
                    window_width,
                    &format!("+ {created_timestamp}"),
                );
                tag_y += 1;
                wattroff(window, A_DIM);
            }
            if tag_y < height - 2 {
                wattron(window, A_DIM);
                pane_line(window, tag_y, window_width, strings.release_now);
                wattroff(window, A_DIM);
            }
        }
    } else if app.view == View::Notes {
        let note_visible_count = app.note_vis.len();
        if note_visible_count > 0 && app.sel_note < note_visible_count && tag_y < height - 3 {
            let note = &app.notes[app.note_vis[app.sel_note]];
            wattron(window, COLOR_PAIR(C_BORDER) | A_DIM);
            mvwhline(window, tag_y, 2, ACS_HLINE(), content_area);
            wattroff(window, COLOR_PAIR(C_BORDER) | A_DIM);
            tag_y += 1;
            wattron(window, COLOR_PAIR(C_HDR) | A_BOLD);
            let _ = mvwaddstr(window, tag_y, 2, strings.hdr_note);
            wattroff(window, COLOR_PAIR(C_HDR) | A_BOLD);
            tag_y += 1;

            wattron(window, COLOR_PAIR(C_PEND) | A_BOLD);
            let (result_row, is_truncated) =
                draw_wrapped(window, tag_y, height - 4, content_area - 2, 3, &note.text);
            tag_y = result_row + 1;
            wattroff(window, COLOR_PAIR(C_PEND) | A_BOLD);
            if is_truncated && tag_y < height - 2 {
                wattron(window, A_DIM);
                pane_line(window, tag_y, window_width, strings.view_full);
                tag_y += 1;
                wattroff(window, A_DIM);
            }
            let created_timestamp = timeutil::fmt_ts(note.created_at);
            if tag_y < height - 2 {
                wattron(window, A_DIM);
                pane_line(
                    window,
                    tag_y,
                    window_width,
                    &format!("+ {created_timestamp}"),
                );
                wattroff(window, A_DIM);
            }
        }
    } else if !app.vis.is_empty() && app.sel < app.vis.len() && tag_y < height - 3 {
        let todo = &app.todos[app.vis[app.sel]];
        wattron(window, COLOR_PAIR(C_BORDER) | A_DIM);
        mvwhline(window, tag_y, 2, ACS_HLINE(), content_area);
        wattroff(window, COLOR_PAIR(C_BORDER) | A_DIM);
        tag_y += 1;
        wattron(window, COLOR_PAIR(C_HDR) | A_BOLD);
        let _ = mvwaddstr(window, tag_y, 2, strings.hdr_selected);
        wattroff(window, COLOR_PAIR(C_HDR) | A_BOLD);
        tag_y += 1;

        // Перенос по словам с безопасностью многобайтовых символов и многоточием.
        wattron(window, COLOR_PAIR(C_PEND) | A_BOLD);
        let (result_row, _is_truncated) =
            draw_wrapped(window, tag_y, height - 4, content_area - 2, 3, &todo.text);
        tag_y = result_row + 1;
        wattroff(window, COLOR_PAIR(C_PEND) | A_BOLD);

        // Предпросмотр описания.
        if !todo.desc.is_empty() && tag_y < height - 3 {
            wattron(window, COLOR_PAIR(C_BORDER) | A_DIM);
            mvwhline(window, tag_y, 2, ACS_HLINE(), content_area);
            wattroff(window, COLOR_PAIR(C_BORDER) | A_DIM);
            tag_y += 1;
            wattron(window, COLOR_PAIR(C_HDR) | A_BOLD);
            let _ = mvwaddstr(window, tag_y, 2, strings.hdr_desc);
            wattroff(window, COLOR_PAIR(C_HDR) | A_BOLD);
            tag_y += 1;
            wattron(window, COLOR_PAIR(C_PEND) | A_DIM);
            let (result_row, desc_truncated) =
                draw_wrapped(window, tag_y, height - 4, content_area - 2, 3, &todo.desc);
            tag_y = result_row;
            wattroff(window, COLOR_PAIR(C_PEND) | A_DIM);
            if desc_truncated && tag_y < height - 2 {
                wattron(window, A_DIM);
                let _ = mvwaddstr(window, tag_y, 3, strings.view_full);
                wattroff(window, A_DIM);
                tag_y += 1;
            } else if !desc_truncated && tag_y < height - 2 {
                tag_y += 1; // пустой разделитель
            }
        }

        if todo.pinned && tag_y < height - 3 {
            wattron(window, COLOR_PAIR(C_PIN) | A_DIM);
            pane_line(window, tag_y, window_width, strings.pinned_mark);
            tag_y += 1;
            wattroff(window, COLOR_PAIR(C_PIN) | A_DIM);
        }
        let created_timestamp = timeutil::fmt_ts(todo.created_at);
        if tag_y < height - 2 {
            wattron(window, A_DIM);
            pane_line(
                window,
                tag_y,
                window_width,
                &format!("+ {created_timestamp}"),
            );
            tag_y += 1;
            wattroff(window, A_DIM);
        }
        if todo.done_at != 0 && tag_y < height - 2 {
            let done_timestamp = timeutil::fmt_ts(todo.done_at);
            wattron(window, COLOR_PAIR(C_GREEN) | A_DIM);
            pane_line(window, tag_y, window_width, &format!("v {done_timestamp}"));
            wattroff(window, COLOR_PAIR(C_GREEN) | A_DIM);
        }
    }

    // Настроение прижато к низу.
    {
        let cat_mood = bongo::bongo_mood(app.pend, app.todos.len(), app.language.next());
        let mood_length = cat_mood.len() as i32;
        let mood_x = (window_width - mood_length - 1).max(1);
        wattron(window, COLOR_PAIR(C_BONGO) | A_BOLD);
        let _ = mvwaddstr(window, height - 1, mood_x, cat_mood);
        wattroff(window, COLOR_PAIR(C_BONGO) | A_BOLD);
    }
    wnoutrefresh(window);
}
