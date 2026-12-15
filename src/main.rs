// meow — милый todo-лист с bongo-котом.
#![warn(clippy::all, clippy::pedantic)]

mod bongo;
mod constants;
mod editor;
mod keybinds;
mod model;
mod popup;
mod settings;
mod state;
mod storage;
mod textutil;
mod theme;
mod timeutil;
mod ui;

use ncurses::{
    BUTTON1_CLICKED, BUTTON1_DOUBLE_CLICKED, BUTTON4_PRESSED, BUTTON5_PRESSED, CURSOR_VISIBILITY,
    ERR, KEY_BTAB, KEY_DC, KEY_DOWN, KEY_END, KEY_ENTER, KEY_HOME, KEY_LEFT, KEY_MOUSE, KEY_NPAGE,
    KEY_PPAGE, KEY_RIGHT, KEY_UP, LcCategory, MEVENT, OK, cbreak, curs_set, doupdate, endwin,
    erase, getch, getmaxyx, getmouse, has_colors, initscr, keypad, mmask_t, mousemask, nodelay,
    noecho, refresh, set_escdelay, setlocale, start_color, stdscr, timeout, use_default_colors,
};

use crate::{
    constants::{LIST_Y0, MAX_DESC, MAX_LINE, MAX_NOTE, MAX_NOTES, MAX_TAG, MAX_TODOS},
    model::{Note, Todo, View, is_hidden, todo_class},
    state::App,
    ui::Layout,
};
use std::{
    env::{args, var_os},
    mem::zeroed,
};

const CLICK_MASK: mmask_t = (BUTTON1_CLICKED | BUTTON1_DOUBLE_CLICKED) as mmask_t;
const WHEEL_UP: mmask_t = BUTTON4_PRESSED as mmask_t;
const WHEEL_DOWN: mmask_t = BUTTON5_PRESSED as mmask_t;

fn print_version() {
    println!("meow version 1.5.0");
    println!("thanks for using meow :3");
    println!(" =^..^=  =^..^=  =^..^=");
}

fn print_help() {
    println!("meow  ---  a cute bongo cat todo list  =^..^=\n");
    println!("Usage: meow [OPTIONS]\n");
    println!("Options:");
    println!("  --version    Show version information");
    println!("  --help       Show this help message");
    println!("  --theme NAME Start with a color theme:");
    println!("               meow, midnight, dracula, gruvbox, nord, solarized-light,");
    println!("               white, green\n");
    println!("Keys:");
    println!("  Tab          Cycle TASKS / SCHEDULED / NOTES (Shift-Tab back)");
    println!("  Left/Right   Previous / next tab");
    println!("  j/k          Navigate up/down");
    println!("  J/K          Move selected task/note down/up");
    println!("  g/G          Jump to top/bottom");
    println!("  PgUp/PgDn    Move half a page up/down");
    println!("  n            New task / new note / new scheduled task");
    println!("  e            Edit selected task / note");
    println!("  m            Edit task description; edit note in NOTES tab");
    println!("  Enter        Open memo (edit if empty, view otherwise)");
    println!("  v            View description / note full-screen");
    println!("  Space        Toggle done/not done");
    println!("  p            Toggle pin");
    println!("  t            Set/clear tag");
    println!("  T            Cycle color theme");
    println!("  S            Schedule task (hidden until then)");
    println!("  u            Release scheduled task now");
    println!("  d / Del      Delete selected task / note");
    println!("  D            Delete ALL tasks / notes / scheduled");
    println!("  /            Search");
    println!("  Esc          Clear search + filter");
    println!("  1-6          Filter by tag");
    println!("  0            Show all");
    println!("  q            Quit\n");
    println!("Mouse:");
    println!("  Click a row  Select task / note");
    println!("  Double-click Open memo (edit if empty, view otherwise)");
    println!("  Wheel        Move selection up/down");
    println!("  Click tab    Switch tab (top bar labels)");
}

// Возвращает true, если программа должна завершиться после вывода информации.
fn parse_args(arguments: &[String]) -> bool {
    let mut arg_index = 1;
    while arg_index < arguments.len() {
        let argument = &arguments[arg_index];
        if argument == "--version" || argument == "-v" {
            print_version();
            return true;
        } else if argument == "--help" || argument == "-h" {
            print_help();
            return true;
        } else if argument == "--theme" {
            if arg_index + 1 >= arguments.len() {
                println!("meow: --theme requires a name");
                println!("Try 'meow --help' for more information.");
                return true;
            }
            arg_index += 1; // пропускаем имя темы (читается отдельно в cli_theme_arg)
        } else {
            println!("Unknown option: {argument}");
            println!("Try 'meow --help' for more information.");
            return true;
        }
        arg_index += 1;
    }
    false
}

fn cli_theme_arg(arguments: &[String]) -> String {
    for argument_pair in arguments.windows(2) {
        if argument_pair[0] == "--theme" {
            return argument_pair[1].clone();
        }
    }
    String::new()
}

/*
Открыть мемо выбранного элемента (Enter / двойной клик):
если содержимое есть — просмотр, иначе редактор.
*/
fn open_selected_memo(app: &mut App) {
    match app.view {
        View::Notes => {
            let Some(note_index) = app.selected_note_index() else {
                return;
            };
            if app.notes[note_index].text.is_empty() {
                if let Some(new_text) = editor::popup_edit_ml(
                    settings::text(app.language).title_edit_note,
                    &app.notes[note_index].text,
                    MAX_NOTE,
                    app.language,
                ) {
                    app.notes[note_index].text = new_text;
                    storage::save(app);
                    app.rebuild_note_vis();
                    app.set_smsg(settings::text(app.language).msg_note_updated);
                }
            } else {
                editor::view_multiline(
                    settings::text(app.language).title_note_view,
                    &app.notes[note_index].text,
                    app.language,
                );
            }
        }
        View::Sched | View::Tasks => {
            let Some(task_index) = app.selected_todo_index() else {
                return;
            };
            if app.todos[task_index].desc.is_empty() {
                if let Some(new_description) = editor::popup_edit_ml(
                    settings::text(app.language).title_task_desc,
                    &app.todos[task_index].desc,
                    MAX_DESC,
                    app.language,
                ) {
                    app.todos[task_index].desc = new_description;
                    storage::save(app);
                    app.set_smsg(settings::text(app.language).msg_desc_saved);
                }
            } else {
                editor::view_multiline(
                    settings::text(app.language).title_desc_view,
                    &app.todos[task_index].desc,
                    app.language,
                );
            }
        }
    }
    flush_input();
}

fn edit_selected_note(app: &mut App) {
    let Some(note_index) = app.selected_note_index() else {
        return;
    };
    if let Some(new_text) = editor::popup_edit_ml(
        settings::text(app.language).title_edit_note,
        &app.notes[note_index].text,
        MAX_NOTE,
        app.language,
    ) {
        app.notes[note_index].text = new_text;
        storage::save(app);
        app.rebuild_note_vis();
        app.set_smsg(settings::text(app.language).msg_note_updated);
    }
    flush_input();
}

// Сбросить накопленный ввод после попапа/редактора.
fn flush_input() {
    timeout(0);
    while getch() != ERR {}
    timeout(-1);
}

fn main() {
    let arguments: Vec<String> = args().collect();
    if parse_args(&arguments) {
        return;
    }
    let cli_theme = cli_theme_arg(&arguments);

    // setlocale(LC_ALL, "") — поддержка широких символов.
    let _ = setlocale(LcCategory::all, "");
    // Быстрое распознавание Esc.
    if var_os("ESCDELAY").is_none() {
        set_escdelay(25);
    }

    let mut app = App::new();
    app.utf8 = bongo::detect_utf8();

    if !storage::load(&mut app) && storage::import_legacy(&mut app) {
        storage::save(&app);
    }

    app.theme_idx = theme::resolve_theme(&cli_theme, &app.theme_name);
    app.theme_name = theme::THEMES[app.theme_idx].name.to_string();

    if initscr().is_null() {
        return;
    }
    cbreak();
    noecho();
    curs_set(CURSOR_VISIBILITY::CURSOR_INVISIBLE);
    keypad(stdscr(), true);
    mousemask(CLICK_MASK | WHEEL_UP | WHEEL_DOWN, None);
    if !has_colors() {
        endwin();
        println!("need color terminal");
        return;
    }
    start_color();
    use_default_colors();
    theme::apply_theme(app.theme_idx);

    let now = timeutil::now();
    if app.process_reveals(now) {
        storage::save(&app);
    }
    app.rebuild_vis(now);
    app.rebuild_note_vis();
    app.rebuild_sched_vis(now);
    app.rebuild_tag_cache(now);
    erase();
    refresh();

    let (mut rows, mut cols) = {
        let mut screen_rows = 0;
        let mut screen_cols = 0;
        getmaxyx(stdscr(), &mut screen_rows, &mut screen_cols);
        (screen_rows, screen_cols)
    };
    let mut layout = ui::get_layout(rows, cols);
    let mut left_width = ui::get_left_window_width(cols);
    let mut right_width = cols - left_width;
    let mut content_height = rows - 2;

    let mut windows = ui::Windows::null();
    if layout != Layout::TooSmall
        && !ui::alloc_windows(
            &mut windows,
            rows,
            cols,
            left_width,
            right_width,
            content_height,
            layout,
        )
    {
        ui::free_windows(&mut windows);
    }

    let mut running = true;

    while running {
        let (new_rows, new_cols) = {
            let mut screen_rows = 0;
            let mut screen_cols = 0;
            getmaxyx(stdscr(), &mut screen_rows, &mut screen_cols);
            (screen_rows, screen_cols)
        };
        let new_layout = ui::get_layout(new_rows, new_cols);
        if new_rows != rows || new_cols != cols || new_layout != layout {
            rows = new_rows;
            cols = new_cols;
            layout = new_layout;
            left_width = ui::get_left_window_width(cols);
            right_width = cols - left_width;
            content_height = (rows - 2).max(1);
            ui::free_windows(&mut windows);
            erase();
            refresh();
            if layout != Layout::TooSmall
                && !ui::alloc_windows(
                    &mut windows,
                    rows,
                    cols,
                    left_width,
                    right_width,
                    content_height,
                    layout,
                )
            {
                ui::free_windows(&mut windows);
            }
        }

        if layout == Layout::TooSmall {
            ui::draw_toosmall(rows, cols, app.language);
            timeout(200);
            let key_code = getch();
            if key_code == 'q' as i32 {
                running = false;
            }
            continue;
        }

        let now = timeutil::now();
        if app.tags_dirty {
            app.rebuild_tag_cache(now);
        }
        if app.process_reveals(now) {
            storage::save(&app);
            app.rebuild_vis(now);
            app.rebuild_sched_vis(now);
            app.set_smsg(settings::text(app.language).msg_scheduled_arrived);
        }
        app.recount(now);

        let pane_width = if layout == Layout::Full {
            left_width
        } else {
            cols
        };
        let visible_rows = (content_height - LIST_Y0 - 1).max(1) as usize;
        let page_step = (visible_rows / 2).max(1);

        let current_selection = app.active_sel();
        if current_selection < app.active_top() {
            app.set_active_top(current_selection);
        }
        if current_selection >= app.active_top() + visible_rows {
            app.set_active_top(current_selection + 1 - visible_rows);
        }
        let list_top = app.active_top();

        ui::draw_top(&mut app, windows.top, cols);
        ui::draw_left(&app, windows.left, content_height, pane_width, list_top);
        if layout == Layout::Full && !windows.right.is_null() {
            ui::draw_right(&app, windows.right, content_height, right_width);
        }
        ui::draw_sbar(&app, windows.sbar, cols);

        if app.celebrate > 0 {
            ui::draw_celebrate(&app, rows, cols);
            app.celebrate -= 1;
        }

        doupdate();

        timeout(if app.celebrate > 0 { 150 } else { 30000 });
        if app.smsg_ttl > 0 {
            app.smsg_ttl -= 1;
        }

        let key_code = getch();
        if key_code == ERR {
            continue;
        }
        app.smsg.clear();

        // Декодируем голый Esc и escape-последовательности, дошедшие до главного цикла.
        let mut decoded_key = key_code;
        if key_code == 27 {
            nodelay(stdscr(), true);
            let escape_first = getch();
            let mut escape_second = ERR;
            let mut escape_third = ERR;
            if escape_first != ERR && (escape_first == '[' as i32 || escape_first == 'O' as i32) {
                escape_second = getch();
                if escape_first == '[' as i32 && escape_second == '3' as i32 {
                    escape_third = getch();
                }
            }
            nodelay(stdscr(), false);
            if escape_first == ERR || escape_first == 27 {
                app.search.clear();
                app.filter_tag.clear();
                app.sel = 0;
                app.list_top = 0;
                app.sel_note = 0;
                app.note_top = 0;
                app.sel_sched = 0;
                app.sched_top = 0;
                let now = timeutil::now();
                app.rebuild_vis(now);
                app.rebuild_note_vis();
                app.rebuild_sched_vis(now);
                app.set_smsg(settings::text(app.language).msg_filters_cleared);
                continue;
            }
            decoded_key = if escape_first == 'O' as i32 {
                match escape_second {
                    code if code == 'C' as i32 => KEY_RIGHT,
                    code if code == 'D' as i32 => KEY_LEFT,
                    code if code == 'H' as i32 => KEY_HOME,
                    code if code == 'F' as i32 => KEY_END,
                    code if code == 'A' as i32 => KEY_UP,
                    code if code == 'B' as i32 => KEY_DOWN,
                    _ => 27,
                }
            } else if escape_first == '[' as i32 {
                match escape_second {
                    code if code == 'C' as i32 => KEY_RIGHT,
                    code if code == 'D' as i32 => KEY_LEFT,
                    code if code == 'A' as i32 => KEY_UP,
                    code if code == 'B' as i32 => KEY_DOWN,
                    code if code == 'H' as i32 => KEY_HOME,
                    code if code == 'F' as i32 => KEY_END,
                    code if code == '3' as i32 && escape_third == '~' as i32 => KEY_DC,
                    _ => 27,
                }
            } else {
                27
            };
            if decoded_key == 27 {
                continue; // неизвестная последовательность — игнорируем
            }
        }

        match decoded_key {
            code if code == app.keys.quit => running = false,

            code if code == '\t' as i32 || code == KEY_BTAB => {
                let next_view = if code == '\t' as i32 {
                    app.view.next()
                } else {
                    app.view.prev()
                };
                app.switch_view(next_view, timeutil::now());
            }

            KEY_RIGHT => app.switch_view(app.view.next(), timeutil::now()),
            KEY_LEFT => app.switch_view(app.view.prev(), timeutil::now()),

            code if code == KEY_UP || code == app.keys.up => match app.view {
                View::Sched => {
                    if app.sel_sched > 0 {
                        app.sel_sched -= 1;
                    }
                }
                View::Notes => {
                    if app.sel_note > 0 {
                        app.sel_note -= 1;
                    }
                }
                View::Tasks => {
                    if app.sel > 0 {
                        app.sel -= 1;
                    }
                }
            },
            code if code == KEY_DOWN || code == app.keys.down => match app.view {
                View::Sched => {
                    if app.sel_sched < app.sched_vis.len().saturating_sub(1) {
                        app.sel_sched += 1;
                    }
                }
                View::Notes => {
                    if app.sel_note < app.note_vis.len().saturating_sub(1) {
                        app.sel_note += 1;
                    }
                }
                View::Tasks => {
                    if app.sel < app.vis.len().saturating_sub(1) {
                        app.sel += 1;
                    }
                }
            },
            code if code == app.keys.top || code == KEY_HOME => match app.view {
                View::Sched => app.sel_sched = 0,
                View::Notes => app.sel_note = 0,
                View::Tasks => app.sel = 0,
            },
            code if code == app.keys.bottom || code == KEY_END => match app.view {
                View::Sched => app.sel_sched = app.sched_vis.len().saturating_sub(1),
                View::Notes => app.sel_note = app.note_vis.len().saturating_sub(1),
                View::Tasks => app.sel = app.vis.len().saturating_sub(1),
            },
            KEY_NPAGE => match app.view {
                View::Sched => {
                    app.sel_sched =
                        (app.sel_sched + page_step).min(app.sched_vis.len().saturating_sub(1));
                }
                View::Notes => {
                    app.sel_note =
                        (app.sel_note + page_step).min(app.note_vis.len().saturating_sub(1));
                }
                View::Tasks => {
                    app.sel = (app.sel + page_step).min(app.vis.len().saturating_sub(1));
                }
            },
            KEY_PPAGE => match app.view {
                View::Sched => app.sel_sched = app.sel_sched.saturating_sub(page_step),
                View::Notes => app.sel_note = app.sel_note.saturating_sub(page_step),
                View::Tasks => app.sel = app.sel.saturating_sub(page_step),
            },

            code if code == app.keys.move_down || code == app.keys.move_up => {
                let direction: i32 = if code == app.keys.move_down { 1 } else { -1 };
                match app.view {
                    View::Sched => {} // список расписания упорядочен по времени
                    View::Notes => {
                        if app.note_vis.len() >= 2 {
                            let current_index = app.sel_note;
                            let next_index_signed = current_index as i32 + direction;
                            if next_index_signed >= 0
                                && (next_index_signed as usize) < app.note_vis.len()
                            {
                                let next_index = next_index_signed as usize;
                                let note_a = app.note_vis[current_index];
                                let note_b = app.note_vis[next_index];
                                app.notes.swap(note_a, note_b);
                                storage::save(&app);
                                app.rebuild_note_vis();
                                app.sel_note = next_index;
                                app.set_smsg(if direction > 0 {
                                    settings::text(app.language).msg_moved_down
                                } else {
                                    settings::text(app.language).msg_moved_up
                                });
                            }
                        }
                    }
                    View::Tasks => {
                        if app.vis.len() >= 2 {
                            let current_index = app.sel;
                            let next_index_signed = current_index as i32 + direction;
                            if next_index_signed >= 0
                                && (next_index_signed as usize) < app.vis.len()
                            {
                                let next_index = next_index_signed as usize;
                                let task_a = app.vis[current_index];
                                let task_b = app.vis[next_index];
                                if todo_class(&app.todos[task_a]) == todo_class(&app.todos[task_b])
                                {
                                    app.todos.swap(task_a, task_b);
                                    storage::save(&app);
                                    app.rebuild_vis(timeutil::now());
                                    app.sel = next_index;
                                    app.set_smsg(if direction > 0 {
                                        settings::text(app.language).msg_moved_down
                                    } else {
                                        settings::text(app.language).msg_moved_up
                                    });
                                } else {
                                    app.set_smsg(settings::text(app.language).msg_cant_move);
                                }
                            }
                        }
                    }
                }
            }

            code if code == app.keys.new => {
                match app.view {
                    View::Sched => {
                        if let Some(text) = popup::popup(
                            settings::text(app.language).title_new_scheduled,
                            settings::text(app.language).hint_new_task,
                            "",
                            MAX_LINE,
                            app.language,
                        ) && !text.is_empty()
                        {
                            let hint = timeutil::sched_hint(timeutil::now(), app.language);
                            let mut scheduled_when = 0i64;
                            let schedule_result = popup::popup_impl(
                                settings::text(app.language).title_schedule,
                                &hint,
                                "",
                                MAX_LINE,
                                Some(&mut |input: &str| match popup::validate_sched_time(
                                    input,
                                    timeutil::now(),
                                    app.language,
                                ) {
                                    Ok(when) => {
                                        scheduled_when = when;
                                        Ok(())
                                    }
                                    Err(error) => Err(error),
                                }),
                                app.language,
                            );
                            if schedule_result.is_some() && app.todos.len() < MAX_TODOS {
                                let mut todo = Todo::default();
                                todo.tag = "none".to_string();
                                todo.text = text;
                                todo.created_at = timeutil::now();
                                todo.sched_at = scheduled_when;
                                app.todos.push(todo);
                                let task_index = app.todos.len() - 1;
                                let memo = editor::popup_edit_ml(
                                    settings::text(app.language).title_task_desc,
                                    "",
                                    MAX_DESC,
                                    app.language,
                                );
                                let memo_saved = memo.is_some();
                                if let Some(description) = memo {
                                    app.todos[task_index].desc = description;
                                }
                                let created_at = app.todos[task_index].created_at;
                                let task_text = app.todos[task_index].text.clone();
                                storage::save(&app);
                                let now = timeutil::now();
                                app.rebuild_vis(now);
                                app.rebuild_sched_vis(now);
                                for (visible_index, &todo_index) in app.sched_vis.iter().enumerate()
                                {
                                    if app.todos[todo_index].created_at == created_at
                                        && app.todos[todo_index].text == task_text
                                    {
                                        app.sel_sched = visible_index;
                                        break;
                                    }
                                }
                                let timestamp_text = timeutil::fmt_ts(scheduled_when);
                                let schedule_message = if memo_saved {
                                    settings::text(app.language)
                                        .msg_will_appear_desc
                                        .replace("{}", &timestamp_text)
                                } else {
                                    settings::text(app.language)
                                        .msg_will_appear
                                        .replace("{}", &timestamp_text)
                                };
                                app.set_smsg(&schedule_message);
                            }
                        }
                    }
                    View::Notes => {
                        if let Some(note_text) = editor::popup_edit_ml(
                            settings::text(app.language).title_new_note,
                            "",
                            MAX_NOTE,
                            app.language,
                        ) && app.notes.len() < MAX_NOTES
                        {
                            app.notes.push(Note {
                                text: note_text,
                                created_at: timeutil::now(),
                            });
                            storage::save(&app);
                            app.rebuild_note_vis();
                            app.sel_note = app.note_vis.len().saturating_sub(1);
                            app.set_smsg(settings::text(app.language).msg_note_added);
                        }
                    }
                    View::Tasks => {
                        if let Some(text) = popup::popup(
                            settings::text(app.language).title_new_task,
                            settings::text(app.language).hint_new_task,
                            "",
                            MAX_LINE,
                            app.language,
                        ) && !text.is_empty()
                            && app.todos.len() < MAX_TODOS
                        {
                            let mut todo = Todo::default();
                            todo.created_at = timeutil::now();
                            todo.tag = if app.filter_tag.is_empty() {
                                "none".to_string()
                            } else {
                                app.filter_tag.clone()
                            };
                            todo.text = text;
                            app.todos.push(todo);
                            let task_index = app.todos.len() - 1;
                            let memo = editor::popup_edit_ml(
                                settings::text(app.language).title_task_desc,
                                "",
                                MAX_DESC,
                                app.language,
                            );
                            let memo_saved = memo.is_some();
                            if let Some(description) = memo {
                                app.todos[task_index].desc = description;
                            }
                            let created_at = app.todos[task_index].created_at;
                            let task_text = app.todos[task_index].text.clone();
                            storage::save(&app);
                            app.rebuild_vis(timeutil::now());
                            app.tags_dirty = true;
                            for (visible_index, &todo_index) in app.vis.iter().enumerate() {
                                if app.todos[todo_index].created_at == created_at
                                    && app.todos[todo_index].text == task_text
                                {
                                    app.sel = visible_index;
                                    break;
                                }
                            }
                            app.set_smsg(if memo_saved {
                                settings::text(app.language).msg_task_desc_added
                            } else {
                                settings::text(app.language).msg_task_added
                            });
                        }
                    }
                }
                flush_input();
            }

            code if code == app.keys.edit => {
                if app.view == View::Notes {
                    edit_selected_note(&mut app);
                } else if let Some(task_index) = app.selected_todo_index() {
                    if let Some(new_text) = popup::popup(
                        settings::text(app.language).title_edit_task,
                        settings::text(app.language).hint_edit_task,
                        &app.todos[task_index].text,
                        MAX_LINE,
                        app.language,
                    ) && !new_text.is_empty()
                    {
                        app.todos[task_index].text = new_text;
                        storage::save(&app);
                        let now = timeutil::now();
                        if app.view == View::Sched {
                            app.rebuild_sched_vis(now);
                        } else {
                            app.rebuild_vis(now);
                        }
                        app.set_smsg(settings::text(app.language).msg_task_updated);
                    }
                }
                flush_input();
            }

            code if code == app.keys.view_desc => {
                if app.view == View::Notes {
                    if let Some(note_index) = app.selected_note_index() {
                        let note_empty = app.notes[note_index].text.is_empty();
                        if note_empty {
                            app.set_smsg(settings::text(app.language).msg_empty_note);
                        } else {
                            editor::view_multiline(
                                settings::text(app.language).title_note_view,
                                &app.notes[note_index].text,
                                app.language,
                            );
                        }
                    }
                } else if let Some(task_index) = app.selected_todo_index() {
                    let desc_empty = app.todos[task_index].desc.is_empty();
                    if desc_empty {
                        app.set_smsg(settings::text(app.language).msg_no_desc);
                    } else {
                        editor::view_multiline(
                            settings::text(app.language).title_desc_view,
                            &app.todos[task_index].desc,
                            app.language,
                        );
                    }
                }
                flush_input();
            }

            code if code == app.keys.edit_desc => {
                if app.view == View::Notes {
                    edit_selected_note(&mut app);
                } else if let Some(task_index) = app.selected_todo_index() {
                    if let Some(new_description) = editor::popup_edit_ml(
                        settings::text(app.language).title_task_desc,
                        &app.todos[task_index].desc,
                        MAX_DESC,
                        app.language,
                    ) {
                        app.todos[task_index].desc = new_description;
                        storage::save(&app);
                        app.set_smsg(settings::text(app.language).msg_desc_saved);
                    }
                }
                flush_input();
            }

            code if code == '\n' as i32 || code == '\r' as i32 || code == KEY_ENTER => {
                open_selected_memo(&mut app);
            }

            KEY_MOUSE => {
                let mut mouse_event: MEVENT = unsafe { zeroed() };
                if getmouse(&raw mut mouse_event) == OK {
                    if (mouse_event.bstate & CLICK_MASK) != 0 {
                        if mouse_event.y == 0 {
                            for tab_index in 0..3 {
                                if mouse_event.x >= app.tab_x0[tab_index]
                                    && mouse_event.x <= app.tab_x1[tab_index]
                                {
                                    if View::from_index(tab_index) != app.view {
                                        app.switch_view(
                                            View::from_index(tab_index),
                                            timeutil::now(),
                                        );
                                    }
                                    break;
                                }
                            }
                        } else if mouse_event.y >= 1 && mouse_event.y <= content_height {
                            let row_index = mouse_event.y - 1 - LIST_Y0;
                            if row_index >= 0
                                && (row_index as usize) < visible_rows
                                && mouse_event.x < pane_width
                            {
                                let visible_index = app.active_top() + row_index as usize;
                                let active_count = app.active_len();
                                if visible_index < active_count {
                                    app.set_active_sel(visible_index);
                                    if (mouse_event.bstate & (BUTTON1_DOUBLE_CLICKED as mmask_t))
                                        != 0
                                    {
                                        open_selected_memo(&mut app);
                                    }
                                }
                            }
                        }
                    } else if (mouse_event.bstate & WHEEL_UP) != 0 {
                        match app.view {
                            View::Sched => {
                                if app.sel_sched > 0 {
                                    app.sel_sched -= 1;
                                }
                            }
                            View::Notes => {
                                if app.sel_note > 0 {
                                    app.sel_note -= 1;
                                }
                            }
                            View::Tasks => {
                                if app.sel > 0 {
                                    app.sel -= 1;
                                }
                            }
                        }
                    } else if (mouse_event.bstate & WHEEL_DOWN) != 0 {
                        match app.view {
                            View::Sched => {
                                if app.sel_sched < app.sched_vis.len().saturating_sub(1) {
                                    app.sel_sched += 1;
                                }
                            }
                            View::Notes => {
                                if app.sel_note < app.note_vis.len().saturating_sub(1) {
                                    app.sel_note += 1;
                                }
                            }
                            View::Tasks => {
                                if app.sel < app.vis.len().saturating_sub(1) {
                                    app.sel += 1;
                                }
                            }
                        }
                    }
                }
            }

            code if code == app.keys.toggle_done => {
                if app.view == View::Tasks && !app.vis.is_empty() {
                    let task_index = app.vis[app.sel];
                    app.todos[task_index].done = !app.todos[task_index].done;
                    app.todos[task_index].done_at = if app.todos[task_index].done {
                        timeutil::now()
                    } else {
                        0
                    };
                    storage::save(&app);
                    app.rebuild_vis(timeutil::now());
                    app.sel = app.sel.min(app.vis.len().saturating_sub(1));
                    app.tags_dirty = true;
                    let all_done = app.todos.iter().all(|todo| todo.done);
                    if all_done && !app.todos.is_empty() {
                        app.celebrate = 10;
                        app.set_smsg(settings::text(app.language).msg_all_done);
                    } else if app.todos[task_index].done {
                        app.set_smsg(settings::text(app.language).msg_done);
                    } else {
                        app.set_smsg(settings::text(app.language).msg_back_pending);
                    }
                }
            }

            code if code == app.keys.pin => {
                if app.view == View::Tasks && !app.vis.is_empty() {
                    let task_index = app.vis[app.sel];
                    app.todos[task_index].pinned = !app.todos[task_index].pinned;
                    storage::save(&app);
                    app.rebuild_vis(timeutil::now());
                    app.sel = app.sel.min(app.vis.len().saturating_sub(1));
                    app.set_smsg(if app.todos[task_index].pinned {
                        settings::text(app.language).msg_pinned
                    } else {
                        settings::text(app.language).msg_unpinned
                    });
                }
            }

            code if code == app.keys.tag => {
                if app.view == View::Tasks && !app.vis.is_empty() {
                    let mut hint = String::from(settings::text(app.language).hint_set_tag);
                    if !app.utags.is_empty() {
                        hint = String::from(settings::text(app.language).hint_tag_existing);
                        for unique_tag in app.utags.iter().take(6) {
                            hint.push('#');
                            hint.push_str(unique_tag);
                            hint.push(' ');
                        }
                    }
                    // Esc в попапе — отмена: тег не трогаем.
                    if let Some(tag_input) = popup::popup(
                        settings::text(app.language).title_set_tag,
                        &hint,
                        "",
                        MAX_TAG,
                        app.language,
                    ) {
                        let task_index = app.vis[app.sel];
                        if tag_input.is_empty() {
                            app.todos[task_index].tag = "none".to_string();
                            app.set_smsg(settings::text(app.language).msg_tag_cleared);
                        } else {
                            let mut clean_tag = String::new();
                            for character in tag_input.chars() {
                                if clean_tag.len() >= MAX_TAG - 1 {
                                    break;
                                }
                                if !character.is_ascii_whitespace() {
                                    clean_tag.push(character.to_ascii_lowercase());
                                }
                            }
                            app.todos[task_index].tag = clean_tag;
                            app.set_smsg(settings::text(app.language).msg_tag_set);
                        }
                        storage::save(&app);
                        app.rebuild_vis(timeutil::now());
                        app.tags_dirty = true;
                    }
                }
                flush_input();
            }

            code if code == app.keys.delete || code == KEY_DC => {
                match app.view {
                    View::Sched => {
                        if !app.sched_vis.is_empty() {
                            let task_index = app.sched_vis[app.sel_sched];
                            let label: String =
                                app.todos[task_index].text.chars().take(40).collect();
                            let prompt = settings::text(app.language)
                                .delete_sched_prompt
                                .replace("{}", &label);
                            let answer =
                                popup::popup(&prompt, "", "", 8, app.language).unwrap_or_default();
                            if answer.starts_with('y') || answer.starts_with('Y') {
                                app.todos.remove(task_index);
                                storage::save(&app);
                                let now = timeutil::now();
                                app.rebuild_vis(now);
                                app.rebuild_sched_vis(now);
                                app.sel_sched =
                                    app.sel_sched.min(app.sched_vis.len().saturating_sub(1));
                                app.tags_dirty = true;
                                app.set_smsg(settings::text(app.language).msg_deleted);
                            }
                        }
                    }
                    View::Notes => {
                        if !app.note_vis.is_empty() {
                            let answer = popup::popup(
                                settings::text(app.language).delete_note_prompt,
                                "",
                                "",
                                8,
                                app.language,
                            )
                            .unwrap_or_default();
                            if answer.starts_with('y') || answer.starts_with('Y') {
                                let note_index = app.note_vis[app.sel_note];
                                app.notes.remove(note_index);
                                storage::save(&app);
                                app.rebuild_note_vis();
                                app.sel_note =
                                    app.sel_note.min(app.note_vis.len().saturating_sub(1));
                                app.set_smsg(settings::text(app.language).msg_deleted);
                            }
                        }
                    }
                    View::Tasks => {
                        if !app.vis.is_empty() {
                            let task_index = app.vis[app.sel];
                            let label: String =
                                app.todos[task_index].text.chars().take(40).collect();
                            let prompt = settings::text(app.language)
                                .delete_prompt
                                .replace("{}", &label);
                            let answer =
                                popup::popup(&prompt, "", "", 8, app.language).unwrap_or_default();
                            if answer.starts_with('y') || answer.starts_with('Y') {
                                app.todos.remove(task_index);
                                storage::save(&app);
                                app.rebuild_vis(timeutil::now());
                                app.sel = app.sel.min(app.vis.len().saturating_sub(1));
                                app.tags_dirty = true;
                                app.set_smsg(settings::text(app.language).msg_deleted);
                            }
                        }
                    }
                }
                flush_input();
            }

            code if code == app.keys.delete_all => {
                match app.view {
                    View::Sched => {
                        if !app.sched_vis.is_empty() {
                            let prompt = settings::text(app.language)
                                .delete_all_sched
                                .replace("{}", &app.sched_vis.len().to_string());
                            let answer = popup::popup(
                                &prompt,
                                settings::text(app.language).hint_cannot_undo,
                                "",
                                8,
                                app.language,
                            )
                            .unwrap_or_default();
                            if answer.starts_with('y') || answer.starts_with('Y') {
                                let now = timeutil::now();
                                app.todos.retain(|todo| !is_hidden(todo, now));
                                app.sel_sched = 0;
                                app.sched_top = 0;
                                storage::save(&app);
                                app.rebuild_vis(now);
                                app.rebuild_sched_vis(now);
                                app.tags_dirty = true;
                                app.set_smsg(settings::text(app.language).msg_clean_slate);
                            }
                        }
                    }
                    View::Notes => {
                        if !app.notes.is_empty() {
                            let prompt = settings::text(app.language)
                                .delete_all_notes
                                .replace("{}", &app.notes.len().to_string());
                            let answer = popup::popup(
                                &prompt,
                                settings::text(app.language).hint_cannot_undo,
                                "",
                                8,
                                app.language,
                            )
                            .unwrap_or_default();
                            if answer.starts_with('y') || answer.starts_with('Y') {
                                app.notes.clear();
                                app.sel_note = 0;
                                app.note_top = 0;
                                storage::save(&app);
                                app.rebuild_note_vis();
                                app.set_smsg(settings::text(app.language).msg_clean_slate);
                            }
                        }
                    }
                    View::Tasks => {
                        if !app.todos.is_empty() {
                            let prompt = settings::text(app.language)
                                .delete_all_tasks
                                .replace("{}", &app.todos.len().to_string());
                            let answer = popup::popup(
                                &prompt,
                                settings::text(app.language).hint_cannot_undo,
                                "",
                                8,
                                app.language,
                            )
                            .unwrap_or_default();
                            if answer.starts_with('y') || answer.starts_with('Y') {
                                app.todos.clear();
                                app.sel = 0;
                                app.list_top = 0;
                                storage::save(&app);
                                app.rebuild_vis(timeutil::now());
                                app.tags_dirty = true;
                                app.set_smsg(settings::text(app.language).msg_clean_slate);
                            }
                        }
                    }
                }
                flush_input();
            }

            code if code == app.keys.theme => {
                app.theme_idx = (app.theme_idx + 1) % theme::THEMES.len();
                app.theme_name = theme::THEMES[app.theme_idx].name.to_string();
                theme::apply_theme(app.theme_idx);
                app.set_smsg(&format!("theme: {} nya~", app.theme_name));
                storage::save(&app);
            }

            code if code == app.keys.schedule => {
                match app.view {
                    View::Sched => {
                        if !app.sched_vis.is_empty() {
                            let task_index = app.sched_vis[app.sel_sched];
                            let current_schedule =
                                timeutil::fmt_ymd(app.todos[task_index].sched_at);
                            let hint = timeutil::sched_hint(timeutil::now(), app.language);
                            let mut scheduled_when = 0i64;
                            let schedule_result = popup::popup_impl(
                                settings::text(app.language).title_reschedule,
                                &hint,
                                &current_schedule,
                                MAX_LINE,
                                Some(&mut |input: &str| match popup::validate_sched_time(
                                    input,
                                    timeutil::now(),
                                    app.language,
                                ) {
                                    Ok(when) => {
                                        scheduled_when = when;
                                        Ok(())
                                    }
                                    Err(error) => Err(error),
                                }),
                                app.language,
                            );
                            if schedule_result.is_some() {
                                app.todos[task_index].sched_at = scheduled_when;
                                storage::save(&app);
                                let now = timeutil::now();
                                app.rebuild_vis(now);
                                app.rebuild_sched_vis(now);
                                app.tags_dirty = true;
                                app.set_smsg(&format!(
                                    "will appear {}~",
                                    timeutil::fmt_ts(scheduled_when)
                                ));
                            }
                        }
                    }
                    View::Tasks if !app.vis.is_empty() => {
                        let task_index = app.vis[app.sel];
                        let hint = timeutil::sched_hint(timeutil::now(), app.language);
                        let mut scheduled_when = 0i64;
                        let schedule_result = popup::popup_impl(
                            settings::text(app.language).title_schedule_task,
                            &hint,
                            "",
                            MAX_LINE,
                            Some(&mut |input: &str| match popup::validate_sched_time(
                                input,
                                timeutil::now(),
                                app.language,
                            ) {
                                Ok(when) => {
                                    scheduled_when = when;
                                    Ok(())
                                }
                                Err(error) => Err(error),
                            }),
                            app.language,
                        );
                        if schedule_result.is_some() {
                            app.todos[task_index].sched_at = scheduled_when;
                            storage::save(&app);
                            let now = timeutil::now();
                            app.rebuild_vis(now);
                            app.rebuild_sched_vis(now);
                            app.tags_dirty = true;
                            app.set_smsg(&format!(
                                "will appear {}~",
                                timeutil::fmt_ts(scheduled_when)
                            ));
                        }
                    }
                    _ => {}
                }
                flush_input();
            }

            code if code == app.keys.unschedule => {
                if app.view == View::Sched && !app.sched_vis.is_empty() {
                    let task_index = app.sched_vis[app.sel_sched];
                    app.move_to_front(task_index);
                    app.todos[0].sched_at = 0;
                    storage::save(&app);
                    let now = timeutil::now();
                    app.rebuild_vis(now);
                    app.rebuild_sched_vis(now);
                    app.tags_dirty = true;
                    app.set_smsg(settings::text(app.language).msg_released);
                }
            }

            code if code == app.keys.search => {
                // Esc в попапе — отмена: прежний поиск сохраняем.
                if let Some(search_text) = popup::popup(
                    settings::text(app.language).title_search,
                    settings::text(app.language).hint_search,
                    "",
                    MAX_LINE,
                    app.language,
                ) {
                    app.search = search_text;
                    app.sel = 0;
                    app.list_top = 0;
                    app.sel_note = 0;
                    app.note_top = 0;
                    app.sel_sched = 0;
                    app.sched_top = 0;
                    let now = timeutil::now();
                    app.rebuild_vis(now);
                    app.rebuild_note_vis();
                    app.rebuild_sched_vis(now);
                }
                flush_input();
            }

            code if code == app.keys.show_all => {
                if app.view == View::Tasks {
                    app.filter_tag.clear();
                    app.sel = 0;
                    app.list_top = 0;
                    app.rebuild_vis(timeutil::now());
                    app.set_smsg(settings::text(app.language).msg_showing_all);
                }
            }

            code if ('1' as i32..='6' as i32).contains(&code) && app.view == View::Tasks => {
                let tag_index = (code - '1' as i32) as usize;
                if tag_index < app.utags.len() {
                    let mut filter_tag = app.utags[tag_index].clone();
                    textutil::clamp_bytes(&mut filter_tag, MAX_TAG);
                    app.filter_tag = filter_tag;
                    app.sel = 0;
                    app.list_top = 0;
                    app.rebuild_vis(timeutil::now());
                    app.set_smsg(&format!(
                        "{}{}",
                        settings::text(app.language).msg_filter_prefix,
                        app.filter_tag
                    ));
                }
            }

            code if code == app.keys.settings => {
                settings::popup_settings(&mut app);
                flush_input();
            }

            // KEY_RESIZE игнорируем: размеры перечитываются в начале цикла
            _ => {}
        }
    }

    ui::free_windows(&mut windows);
    endwin();
    println!("bye bye~ =^..^=");
}
