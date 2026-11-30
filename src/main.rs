// meowdo — a cute bongo cat todo list (Rust port of meowdo.c 1.5.0)
#![allow(unused_must_use)]

mod bongo;
mod constants;
mod editor;
mod model;
mod popup;
mod state;
mod storage;
mod textutil;
mod theme;
mod timeutil;
mod ui;

use ncurses::*;

use crate::constants::*;
use crate::model::{Note, Todo, View, is_hidden, todo_class};
use crate::state::App;
use crate::ui::Layout;

const CLICK_MASK: mmask_t =
    (BUTTON1_CLICKED | BUTTON1_DOUBLE_CLICKED) as mmask_t;
const WHEEL_UP: mmask_t = BUTTON4_PRESSED as mmask_t;
const WHEEL_DOWN: mmask_t = BUTTON5_PRESSED as mmask_t;

fn print_version() {
    println!("meowdo version 1.5.0");
    println!("thanks for using meowdo :3");
    println!(" =^..^=  =^..^=  =^..^=");
}

fn print_help() {
    println!("meowdo  ---  a cute bongo cat todo list  =^..^=\n");
    println!("Usage: meowdo [OPTIONS]\n");
    println!("Options:");
    println!("  --version    Show version information");
    println!("  --help       Show this help message");
    println!("  --theme NAME Start with a color theme:");
    println!("               meowdo, midnight, dracula, gruvbox, nord, solarized-light,");
    println!("               white, green\n");
    println!("Keys:");
    println!("  Tab          Cycle TASKS / SCHEDULED / NOTES (Shift-Tab back)");
    println!("  j/k          Navigate up/down");
    println!("  J/K          Move selected task/note down/up");
    println!("  g/G          Jump to top/bottom");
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
    println!("  d            Delete selected task / note");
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

// returns true if the program should exit after printing info
fn parse_args(args: &[String]) -> bool {
    let mut i = 1;
    while i < args.len() {
        let a = &args[i];
        if a == "--version" || a == "-v" {
            print_version();
            return true;
        } else if a == "--help" || a == "-h" {
            print_help();
            return true;
        } else if a == "--theme" {
            if i + 1 >= args.len() {
                println!("meowdo: --theme requires a name");
                println!("Try 'meowdo --help' for more information.");
                return true;
            }
            i += 1; // skip the theme name (read separately by cli_theme_arg)
        } else {
            println!("Unknown option: {a}");
            println!("Try 'meowdo --help' for more information.");
            return true;
        }
        i += 1;
    }
    false
}

fn cli_theme_arg(args: &[String]) -> String {
    for w in args.windows(2) {
        if w[0] == "--theme" {
            return w[1].clone();
        }
    }
    String::new()
}

// open the memo for the selected item (Enter / double-click):
// view full-screen if it has content, otherwise open the editor
fn open_selected_memo(app: &mut App) {
    match app.view {
        View::Notes => {
            if app.note_vis.is_empty() {
                return;
            }
            let idx = app.note_vis[app.sel_note];
            let text = app.notes[idx].text.clone();
            if !text.is_empty() {
                editor::view_multiline("NOTE", &text);
            } else if let Some(s) = editor::popup_edit_ml("Edit note", &text, MAX_NOTE) {
                app.notes[idx].text = s;
                storage::save(app);
                app.rebuild_note_vis();
                app.set_smsg("note updated! nya~");
            }
        }
        View::Sched => {
            if app.sched_vis.is_empty() {
                return;
            }
            let idx = app.sched_vis[app.sel_sched];
            let desc = app.todos[idx].desc.clone();
            if !desc.is_empty() {
                editor::view_multiline("DESCRIPTION", &desc);
            } else if let Some(s) = editor::popup_edit_ml("Task description", &desc, MAX_DESC) {
                app.todos[idx].desc = s;
                storage::save(app);
                app.set_smsg("description saved! nya~");
            }
        }
        View::Tasks => {
            if app.vis.is_empty() {
                return;
            }
            let idx = app.vis[app.sel];
            let desc = app.todos[idx].desc.clone();
            if !desc.is_empty() {
                editor::view_multiline("DESCRIPTION", &desc);
            } else if let Some(s) = editor::popup_edit_ml("Task description", &desc, MAX_DESC) {
                app.todos[idx].desc = s;
                storage::save(app);
                app.set_smsg("description saved! nya~");
            }
        }
    }
    flush_input();
}

fn edit_selected_note(app: &mut App) {
    if app.note_vis.is_empty() {
        return;
    }
    let idx = app.note_vis[app.sel_note];
    let text = app.notes[idx].text.clone();
    if let Some(s) = editor::popup_edit_ml("Edit note", &text, MAX_NOTE) {
        app.notes[idx].text = s;
        storage::save(app);
        app.rebuild_note_vis();
        app.set_smsg("note updated! nya~");
    }
    flush_input();
}

// flush any queued input from popup/editor interaction
fn flush_input() {
    timeout(0);
    while getch() != ERR {}
    timeout(-1);
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if parse_args(&args) {
        return;
    }
    let cli_theme = cli_theme_arg(&args);

    // setlocale(LC_ALL, "") — wide-char support
    let _ = setlocale(LcCategory::all, "");
    // snappy Esc detection (respects user env); no unsafe set_var needed
    if std::env::var_os("ESCDELAY").is_none() {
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
        let mut r = 0;
        let mut c = 0;
        getmaxyx(stdscr(), &mut r, &mut c);
        (r, c)
    };
    let mut layout = ui::get_layout(rows, cols);
    let mut lw = ui::get_left_window_width(cols);
    let mut rw = cols - lw;
    let mut ch = rows - 2;

    let mut win = ui::Windows::null();
    if layout != Layout::TooSmall {
        ui::alloc_windows(&mut win, rows, cols, lw, rw, ch, layout);
    }

    let mut running = true;

    while running {
        let (nr, nc) = {
            let mut r = 0;
            let mut c = 0;
            getmaxyx(stdscr(), &mut r, &mut c);
            (r, c)
        };
        let new_layout = ui::get_layout(nr, nc);
        if nr != rows || nc != cols || new_layout != layout {
            rows = nr;
            cols = nc;
            layout = new_layout;
            lw = ui::get_left_window_width(cols);
            rw = cols - lw;
            ch = rows - 2;
            if ch < 1 {
                ch = 1;
            }
            ui::free_windows(&mut win);
            erase();
            refresh();
            if layout != Layout::TooSmall {
                ui::alloc_windows(&mut win, rows, cols, lw, rw, ch, layout);
            }
        }

        if layout == Layout::TooSmall {
            ui::draw_toosmall(rows, cols);
            timeout(200);
            let k = getch();
            if k == 'q' as i32 {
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
            app.set_smsg("scheduled task arrived! nya~");
        }
        app.recount(now);

        let pane_w = if layout == Layout::Full { lw } else { cols };
        let area = (ch - LIST_Y0 - 1).max(1) as usize;

        let cursel = app.active_sel();
        if cursel < app.active_top() {
            app.set_active_top(cursel);
        }
        if cursel >= app.active_top() + area {
            app.set_active_top(cursel + 1 - area);
        }
        let top = app.active_top();

        ui::draw_top(&mut app, win.top, cols);
        ui::draw_left(&app, win.left, ch, pane_w, top as i32);
        if layout == Layout::Full && !win.rite.is_null() {
            ui::draw_right(&app, win.rite, ch, rw);
        }
        ui::draw_sbar(&app, win.sbar, cols);

        if app.celebrate > 0 {
            ui::draw_celebrate(&app, rows, cols);
            app.celebrate -= 1;
        }

        doupdate();

        timeout(if app.celebrate > 0 { 150 } else { 30000 });
        if app.smsg_ttl > 0 {
            app.smsg_ttl -= 1;
        }

        let key = getch();
        if key == ERR {
            continue;
        }
        app.smsg.clear();

        // decode bare Esc and escape sequences the main loop might see
        let mut key = key;
        if key == 27 {
            nodelay(stdscr(), true);
            let c1 = getch();
            let mut c2 = ERR;
            let mut c3 = ERR;
            if c1 != ERR && (c1 == '[' as i32 || c1 == 'O' as i32) {
                c2 = getch();
                if c1 == '[' as i32 && c2 == '3' as i32 {
                    c3 = getch();
                }
            }
            nodelay(stdscr(), false);
            if c1 == ERR || c1 == 27 {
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
                app.set_smsg("filters cleared~");
                continue;
            }
            key = if c1 == 'O' as i32 {
                match c2 {
                    x if x == 'C' as i32 => KEY_RIGHT,
                    x if x == 'D' as i32 => KEY_LEFT,
                    x if x == 'H' as i32 => KEY_HOME,
                    x if x == 'F' as i32 => KEY_END,
                    x if x == 'A' as i32 => KEY_UP,
                    x if x == 'B' as i32 => KEY_DOWN,
                    _ => 27,
                }
            } else if c1 == '[' as i32 {
                match c2 {
                    x if x == 'C' as i32 => KEY_RIGHT,
                    x if x == 'D' as i32 => KEY_LEFT,
                    x if x == 'A' as i32 => KEY_UP,
                    x if x == 'B' as i32 => KEY_DOWN,
                    x if x == 'H' as i32 => KEY_HOME,
                    x if x == 'F' as i32 => KEY_END,
                    x if x == '3' as i32 && c3 == '~' as i32 => KEY_DC,
                    _ => 27,
                }
            } else {
                27
            };
            if key == 27 {
                continue; // unknown sequence: ignore
            }
        }

        match key {
            k if k == 'q' as i32 => running = false,

            k if k == '\t' as i32 || k == KEY_BTAB => {
                let next = if k == '\t' as i32 {
                    app.view.next()
                } else {
                    app.view.prev()
                };
                app.switch_view(next, timeutil::now());
            }

            k if k == KEY_UP || k == 'k' as i32 => match app.view {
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
            k if k == KEY_DOWN || k == 'j' as i32 => match app.view {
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
            k if k == 'g' as i32 || k == KEY_HOME => match app.view {
                View::Sched => app.sel_sched = 0,
                View::Notes => app.sel_note = 0,
                View::Tasks => app.sel = 0,
            },
            k if k == 'G' as i32 || k == KEY_END => match app.view {
                View::Sched => app.sel_sched = app.sched_vis.len().saturating_sub(1),
                View::Notes => app.sel_note = app.note_vis.len().saturating_sub(1),
                View::Tasks => app.sel = app.vis.len().saturating_sub(1),
            },
            KEY_NPAGE => match app.view {
                View::Sched => {
                    app.sel_sched += area / 2;
                    if app.sel_sched >= app.sched_vis.len() {
                        app.sel_sched = app.sched_vis.len().saturating_sub(1);
                    }
                }
                View::Notes => {
                    app.sel_note += area / 2;
                    if app.sel_note >= app.note_vis.len() {
                        app.sel_note = app.note_vis.len().saturating_sub(1);
                    }
                }
                View::Tasks => {
                    app.sel += area / 2;
                    if app.sel >= app.vis.len() {
                        app.sel = app.vis.len().saturating_sub(1);
                    }
                }
            },
            KEY_PPAGE => match app.view {
                View::Sched => app.sel_sched = app.sel_sched.saturating_sub(area / 2),
                View::Notes => app.sel_note = app.sel_note.saturating_sub(area / 2),
                View::Tasks => app.sel = app.sel.saturating_sub(area / 2),
            },

            k if k == 'J' as i32 || k == 'K' as i32 => {
                let dir: i32 = if k == 'J' as i32 { 1 } else { -1 };
                match app.view {
                    View::Sched => {} // scheduled list is time-ordered
                    View::Notes => {
                        if app.note_vis.len() >= 2 {
                            let cur = app.sel_note;
                            let nxt_i = cur as i32 + dir;
                            if nxt_i >= 0 && (nxt_i as usize) < app.note_vis.len() {
                                let nxt = nxt_i as usize;
                                let a = app.note_vis[cur];
                                let b = app.note_vis[nxt];
                                app.notes.swap(a, b);
                                storage::save(&app);
                                app.rebuild_note_vis();
                                app.sel_note = nxt;
                                app.set_smsg(if dir > 0 { "moved down~" } else { "moved up!" });
                            }
                        }
                    }
                    View::Tasks => {
                        if app.vis.len() >= 2 {
                            let cur = app.sel;
                            let nxt_i = cur as i32 + dir;
                            if nxt_i >= 0 && (nxt_i as usize) < app.vis.len() {
                                let nxt = nxt_i as usize;
                                let a = app.vis[cur];
                                let b = app.vis[nxt];
                                if todo_class(&app.todos[a]) == todo_class(&app.todos[b]) {
                                    app.todos.swap(a, b);
                                    storage::save(&app);
                                    app.rebuild_vis(timeutil::now());
                                    app.sel = nxt;
                                    app.set_smsg(if dir > 0 { "moved down~" } else { "moved up!" });
                                } else {
                                    app.set_smsg("can't move past pinned/done~");
                                }
                            }
                        }
                    }
                }
            }

            k if k == 'n' as i32 => {
                match app.view {
                    View::Sched => {
                        if let Some(text) =
                            popup::popup("New scheduled task", "what needs doing?", "", MAX_LINE)
                        {
                            let hint = timeutil::sched_hint(timeutil::now());
                            let mut ok_when = 0i64;
                            let ok = popup::popup_impl(
                                "Schedule",
                                &hint,
                                "",
                                MAX_LINE,
                                Some(&mut |input: &str| match popup::validate_sched_time(
                                    input,
                                    timeutil::now(),
                                ) {
                                    Ok(w) => {
                                        ok_when = w;
                                        Ok(())
                                    }
                                    Err(e) => Err(e),
                                }),
                            );
                            if ok.is_some() && app.todos.len() < MAX_TODOS {
                                let mut t = Todo::default();
                                t.tag = "none".to_string();
                                t.text = text;
                                t.created_at = timeutil::now();
                                t.sched_at = ok_when;
                                app.todos.push(t);
                                let ti = app.todos.len() - 1;
                                let desc = app.todos[ti].desc.clone();
                                let memo =
                                    editor::popup_edit_ml("Task description", &desc, MAX_DESC);
                                let memo_saved = memo.is_some();
                                if let Some(s) = memo {
                                    app.todos[ti].desc = s;
                                }
                                let nc = app.todos[ti].created_at;
                                let ntext = app.todos[ti].text.clone();
                                storage::save(&app);
                                let now = timeutil::now();
                                app.rebuild_vis(now);
                                app.rebuild_sched_vis(now);
                                for (i, &vi) in app.sched_vis.iter().enumerate() {
                                    if app.todos[vi].created_at == nc && app.todos[vi].text == ntext
                                    {
                                        app.sel_sched = i;
                                        break;
                                    }
                                }
                                let tsbuf = timeutil::fmt_ts(ok_when);
                                let m = if memo_saved {
                                    format!("will appear {tsbuf}, description saved! nya~")
                                } else {
                                    format!("will appear {tsbuf}~")
                                };
                                app.set_smsg(&m);
                            }
                        }
                    }
                    View::Notes => {
                        if let Some(buf) = editor::popup_edit_ml("New note", "", MAX_NOTE) {
                            if app.notes.len() < MAX_NOTES {
                                app.notes.push(Note {
                                    text: buf,
                                    created_at: timeutil::now(),
                                });
                                storage::save(&app);
                                app.rebuild_note_vis();
                                app.sel_note = app.note_vis.len().saturating_sub(1);
                                app.set_smsg("note added! nya~");
                            }
                        }
                    }
                    View::Tasks => {
                        if let Some(text) =
                            popup::popup("New task", "what needs doing?", "", MAX_LINE)
                        {
                            if app.todos.len() < MAX_TODOS {
                                let mut t = Todo::default();
                                t.created_at = timeutil::now();
                                t.tag = if app.filter_tag.is_empty() {
                                    "none".to_string()
                                } else {
                                    app.filter_tag.clone()
                                };
                                t.text = text;
                                app.todos.push(t);
                                let ti = app.todos.len() - 1;
                                let desc = app.todos[ti].desc.clone();
                                let memo =
                                    editor::popup_edit_ml("Task description", &desc, MAX_DESC);
                                let memo_saved = memo.is_some();
                                if let Some(s) = memo {
                                    app.todos[ti].desc = s;
                                }
                                let nc = app.todos[ti].created_at;
                                let ntext = app.todos[ti].text.clone();
                                storage::save(&app);
                                app.rebuild_vis(timeutil::now());
                                for (i, &vi) in app.vis.iter().enumerate() {
                                    if app.todos[vi].created_at == nc && app.todos[vi].text == ntext
                                    {
                                        app.sel = i;
                                        break;
                                    }
                                }
                                app.set_smsg(if memo_saved {
                                    "task + description saved! nya~"
                                } else {
                                    "task added! nya~"
                                });
                            }
                        }
                    }
                }
                flush_input();
            }

            k if k == 'e' as i32 => {
                match app.view {
                    View::Notes => edit_selected_note(&mut app),
                    _ => {
                        let len = if app.view == View::Sched {
                            app.sched_vis.len()
                        } else {
                            app.vis.len()
                        };
                        if len > 0 {
                            let ti = if app.view == View::Sched {
                                app.sched_vis[app.sel_sched]
                            } else {
                                app.vis[app.sel]
                            };
                            let text = app.todos[ti].text.clone();
                            if let Some(s) = popup::popup(
                                "Edit task",
                                "edit text  (Esc=cancel)",
                                &text,
                                MAX_LINE,
                            ) {
                                app.todos[ti].text = s;
                                storage::save(&app);
                                let now = timeutil::now();
                                if app.view == View::Sched {
                                    app.rebuild_sched_vis(now);
                                } else {
                                    app.rebuild_vis(now);
                                }
                                app.set_smsg("task updated! nya~");
                            }
                        }
                    }
                }
                flush_input();
            }

            k if k == 'v' as i32 => {
                match app.view {
                    View::Notes => {
                        if !app.note_vis.is_empty() {
                            let text = app.notes[app.note_vis[app.sel_note]].text.clone();
                            if text.is_empty() {
                                app.set_smsg("empty note (press e to write)");
                            } else {
                                editor::view_multiline("NOTE", &text);
                            }
                        }
                    }
                    View::Sched => {
                        if !app.sched_vis.is_empty() {
                            let desc = app.todos[app.sched_vis[app.sel_sched]].desc.clone();
                            if desc.is_empty() {
                                app.set_smsg("no description (press m to add)");
                            } else {
                                editor::view_multiline("DESCRIPTION", &desc);
                            }
                        }
                    }
                    View::Tasks => {
                        if !app.vis.is_empty() {
                            let desc = app.todos[app.vis[app.sel]].desc.clone();
                            if desc.is_empty() {
                                app.set_smsg("no description (press m to add)");
                            } else {
                                editor::view_multiline("DESCRIPTION", &desc);
                            }
                        }
                    }
                }
                flush_input();
            }

            k if k == 'm' as i32 => {
                match app.view {
                    View::Notes => edit_selected_note(&mut app),
                    View::Sched => {
                        if !app.sched_vis.is_empty() {
                            let ti = app.sched_vis[app.sel_sched];
                            let desc = app.todos[ti].desc.clone();
                            if let Some(s) =
                                editor::popup_edit_ml("Task description", &desc, MAX_DESC)
                            {
                                app.todos[ti].desc = s;
                                storage::save(&app);
                                app.set_smsg("description saved! nya~");
                            }
                        }
                    }
                    View::Tasks => {
                        if !app.vis.is_empty() {
                            let ti = app.vis[app.sel];
                            let desc = app.todos[ti].desc.clone();
                            if let Some(s) =
                                editor::popup_edit_ml("Task description", &desc, MAX_DESC)
                            {
                                app.todos[ti].desc = s;
                                storage::save(&app);
                                app.set_smsg("description saved! nya~");
                            }
                        }
                    }
                }
                flush_input();
            }

            k if k == '\n' as i32 || k == '\r' as i32 || k == KEY_ENTER => {
                open_selected_memo(&mut app);
            }

            KEY_MOUSE => {
                let mut ev: MEVENT = unsafe { std::mem::zeroed() };
                if getmouse(&mut ev) == OK {
                    if (ev.bstate & CLICK_MASK) != 0 {
                        if ev.y == 0 {
                            for i in 0..3 {
                                if ev.x >= app.tab_x0[i] && ev.x <= app.tab_x1[i] {
                                    if View::from_index(i) != app.view {
                                        app.switch_view(View::from_index(i), timeutil::now());
                                    }
                                    break;
                                }
                            }
                        } else if ev.y >= 1 && ev.y <= ch {
                            let row_i = ev.y - 1 - LIST_Y0;
                            if row_i >= 0 && (row_i as usize) < area && ev.x < pane_w {
                                let vi = app.active_top() + row_i as usize;
                                let len = app.active_len();
                                if vi < len {
                                    app.set_active_sel(vi);
                                    if (ev.bstate & (BUTTON1_DOUBLE_CLICKED as mmask_t))
                                        != 0
                                    {
                                        open_selected_memo(&mut app);
                                    }
                                }
                            }
                        }
                    } else if (ev.bstate & WHEEL_UP) != 0 {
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
                    } else if (ev.bstate & WHEEL_DOWN) != 0 {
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

            k if k == ' ' as i32 => {
                if app.view == View::Tasks && !app.vis.is_empty() {
                    let ti = app.vis[app.sel];
                    app.todos[ti].done = !app.todos[ti].done;
                    app.todos[ti].done_at = if app.todos[ti].done {
                        timeutil::now()
                    } else {
                        0
                    };
                    storage::save(&app);
                    app.rebuild_vis(timeutil::now());
                    let all_done = app.todos.iter().all(|t| t.done);
                    if all_done && !app.todos.is_empty() {
                        app.celebrate = 10;
                        app.set_smsg("ALL DONE!! purrfect!! =^..^=");
                    } else if app.todos[ti].done {
                        app.set_smsg("done! good job :3");
                    } else {
                        app.set_smsg("back to pending~");
                    }
                }
            }

            k if k == 'p' as i32 => {
                if app.view == View::Tasks && !app.vis.is_empty() {
                    let ti = app.vis[app.sel];
                    app.todos[ti].pinned = !app.todos[ti].pinned;
                    storage::save(&app);
                    app.rebuild_vis(timeutil::now());
                    app.set_smsg(if app.todos[ti].pinned {
                        "pinned! *"
                    } else {
                        "unpinned~"
                    });
                }
            }

            k if k == 't' as i32 => {
                if app.view == View::Tasks && !app.vis.is_empty() {
                    let mut hint = String::from("enter tag (blank=clear)");
                    if !app.utags.is_empty() {
                        hint = String::from("existing: ");
                        for u in app.utags.iter().take(6) {
                            hint.push('#');
                            hint.push_str(u);
                            hint.push(' ');
                        }
                    }
                    let tag = popup::popup("Set tag", &hint, "", MAX_TAG).unwrap_or_default();
                    let ti = app.vis[app.sel];
                    if !tag.is_empty() {
                        let mut clean = String::new();
                        for c in tag.chars() {
                            if clean.len() >= MAX_TAG - 1 {
                                break;
                            }
                            if !c.is_ascii_whitespace() {
                                clean.push(c.to_ascii_lowercase());
                            }
                        }
                        app.todos[ti].tag = clean;
                        app.set_smsg("tag set!");
                    } else {
                        app.todos[ti].tag = "none".to_string();
                        app.set_smsg("tag cleared");
                    }
                    storage::save(&app);
                    app.rebuild_vis(timeutil::now());
                    app.tags_dirty = true;
                }
                flush_input();
            }

            k if k == 'd' as i32 => {
                match app.view {
                    View::Sched => {
                        if !app.sched_vis.is_empty() {
                            let ti = app.sched_vis[app.sel_sched];
                            let label: String = app.todos[ti].text.chars().take(40).collect();
                            let pr = format!("delete scheduled \"{label}\"? y/N");
                            let buf = popup::popup(&pr, "", "", 8).unwrap_or_default();
                            if buf.starts_with('y') || buf.starts_with('Y') {
                                app.todos.remove(ti);
                                storage::save(&app);
                                let now = timeutil::now();
                                app.rebuild_vis(now);
                                app.rebuild_sched_vis(now);
                                app.set_smsg("deleted! poof~");
                            }
                        }
                    }
                    View::Notes => {
                        if !app.note_vis.is_empty() {
                            let buf = popup::popup("delete this note? y/N", "", "", 8)
                                .unwrap_or_default();
                            if buf.starts_with('y') || buf.starts_with('Y') {
                                let ti = app.note_vis[app.sel_note];
                                app.notes.remove(ti);
                                storage::save(&app);
                                app.rebuild_note_vis();
                                app.set_smsg("deleted! poof~");
                            }
                        }
                    }
                    View::Tasks => {
                        if !app.vis.is_empty() {
                            let ti = app.vis[app.sel];
                            let label: String = app.todos[ti].text.chars().take(40).collect();
                            let pr = format!("delete \"{label}\"? y/N");
                            let buf = popup::popup(&pr, "", "", 8).unwrap_or_default();
                            if buf.starts_with('y') || buf.starts_with('Y') {
                                app.todos.remove(ti);
                                storage::save(&app);
                                app.rebuild_vis(timeutil::now());
                                app.set_smsg("deleted! poof~");
                            }
                        }
                    }
                }
                flush_input();
            }

            k if k == 'D' as i32 => {
                match app.view {
                    View::Sched => {
                        if !app.sched_vis.is_empty() {
                            let pr =
                                format!("delete ALL {} scheduled tasks? y/N", app.sched_vis.len());
                            let buf = popup::popup(&pr, "!! THIS CANNOT BE UNDONE !!", "", 8)
                                .unwrap_or_default();
                            if buf.starts_with('y') || buf.starts_with('Y') {
                                let now = timeutil::now();
                                app.todos.retain(|t| !is_hidden(t, now));
                                app.sel_sched = 0;
                                app.sched_top = 0;
                                storage::save(&app);
                                app.rebuild_vis(now);
                                app.rebuild_sched_vis(now);
                                app.set_smsg("clean slate! fresh start nya~");
                            }
                        }
                    }
                    View::Notes => {
                        if !app.notes.is_empty() {
                            let pr = format!("delete ALL {} notes? y/N", app.notes.len());
                            let buf = popup::popup(&pr, "!! THIS CANNOT BE UNDONE !!", "", 8)
                                .unwrap_or_default();
                            if buf.starts_with('y') || buf.starts_with('Y') {
                                app.notes.clear();
                                app.sel_note = 0;
                                app.note_top = 0;
                                storage::save(&app);
                                app.rebuild_note_vis();
                                app.set_smsg("clean slate! fresh start nya~");
                            }
                        }
                    }
                    View::Tasks => {
                        if !app.todos.is_empty() {
                            let pr = format!("delete ALL {} tasks? y/N", app.todos.len());
                            let buf = popup::popup(&pr, "!! THIS CANNOT BE UNDONE !!", "", 8)
                                .unwrap_or_default();
                            if buf.starts_with('y') || buf.starts_with('Y') {
                                app.todos.clear();
                                app.sel = 0;
                                app.list_top = 0;
                                storage::save(&app);
                                app.rebuild_vis(timeutil::now());
                                app.tags_dirty = true;
                                app.set_smsg("clean slate! fresh start nya~");
                            }
                        }
                    }
                }
                flush_input();
            }

            k if k == 'T' as i32 => {
                app.theme_idx = (app.theme_idx + 1) % theme::THEMES.len();
                app.theme_name = theme::THEMES[app.theme_idx].name.to_string();
                theme::apply_theme(app.theme_idx);
                app.set_smsg(&format!("theme: {} nya~", app.theme_name));
                storage::save(&app);
            }

            k if k == 'S' as i32 => {
                match app.view {
                    View::Sched => {
                        if !app.sched_vis.is_empty() {
                            let ti = app.sched_vis[app.sel_sched];
                            let buf = timeutil::fmt_ymd(app.todos[ti].sched_at);
                            let hint = timeutil::sched_hint(timeutil::now());
                            let mut ok_when = 0i64;
                            let ok = popup::popup_impl(
                                "Reschedule",
                                &hint,
                                &buf,
                                MAX_LINE,
                                Some(&mut |input: &str| match popup::validate_sched_time(
                                    input,
                                    timeutil::now(),
                                ) {
                                    Ok(w) => {
                                        ok_when = w;
                                        Ok(())
                                    }
                                    Err(e) => Err(e),
                                }),
                            );
                            if ok.is_some() {
                                app.todos[ti].sched_at = ok_when;
                                storage::save(&app);
                                let now = timeutil::now();
                                app.rebuild_vis(now);
                                app.rebuild_sched_vis(now);
                                app.set_smsg(&format!(
                                    "will appear {}~",
                                    timeutil::fmt_ts(ok_when)
                                ));
                            }
                        }
                    }
                    View::Tasks => {
                        if !app.vis.is_empty() {
                            let ti = app.vis[app.sel];
                            let hint = timeutil::sched_hint(timeutil::now());
                            let mut ok_when = 0i64;
                            let ok = popup::popup_impl(
                                "Schedule task",
                                &hint,
                                "",
                                MAX_LINE,
                                Some(&mut |input: &str| match popup::validate_sched_time(
                                    input,
                                    timeutil::now(),
                                ) {
                                    Ok(w) => {
                                        ok_when = w;
                                        Ok(())
                                    }
                                    Err(e) => Err(e),
                                }),
                            );
                            if ok.is_some() {
                                app.todos[ti].sched_at = ok_when;
                                storage::save(&app);
                                let now = timeutil::now();
                                app.rebuild_vis(now);
                                app.rebuild_sched_vis(now);
                                app.set_smsg(&format!(
                                    "will appear {}~",
                                    timeutil::fmt_ts(ok_when)
                                ));
                            }
                        }
                    }
                    _ => {}
                }
                flush_input();
            }

            k if k == 'u' as i32 => {
                if app.view == View::Sched && !app.sched_vis.is_empty() {
                    let ti = app.sched_vis[app.sel_sched];
                    app.move_to_front(ti);
                    app.todos[0].sched_at = 0;
                    storage::save(&app);
                    let now = timeutil::now();
                    app.rebuild_vis(now);
                    app.rebuild_sched_vis(now);
                    app.set_smsg("released to tasks! nya~");
                }
            }

            k if k == '/' as i32 => {
                if let Some(buf) = popup::popup("Search", "type to filter~", "", MAX_LINE) {
                    app.search = buf;
                } else {
                    app.search.clear();
                }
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
                flush_input();
            }

            k if k == '0' as i32 => {
                if app.view == View::Tasks {
                    app.filter_tag.clear();
                    app.sel = 0;
                    app.list_top = 0;
                    app.rebuild_vis(timeutil::now());
                    app.set_smsg("showing all tasks");
                }
            }

            k if ('1' as i32..='6' as i32).contains(&k) => {
                if app.view == View::Tasks {
                    let ti = (k - '1' as i32) as usize;
                    if ti < app.utags.len() {
                        let mut tag = app.utags[ti].clone();
                        textutil::clamp_bytes(&mut tag, MAX_TAG);
                        app.filter_tag = tag;
                        app.sel = 0;
                        app.list_top = 0;
                        app.rebuild_vis(timeutil::now());
                        app.set_smsg(&format!("filter: #{}", app.filter_tag));
                    }
                }
            }

            KEY_RESIZE => {}
            _ => {}
        }
    }

    ui::free_windows(&mut win);
    endwin();
    println!("bye bye~ =^..^=");
}
