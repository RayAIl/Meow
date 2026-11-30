// Layout detection, window allocation and all pane/bar drawing.

use chrono::{Local, TimeZone};
use ncurses::*;

use crate::bongo;
use crate::constants::*;
use crate::model::View;
use crate::state::App;
use crate::textutil::{draw_wrapped, trunc_to_width};
use crate::theme;
use crate::timeutil;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    Full,
    Compact,
    TooSmall,
}

pub fn get_layout(rows: i32, cols: i32) -> Layout {
    if rows < MIN_ROWS || cols < MIN_COLS_COMPACT {
        Layout::TooSmall
    } else if cols < MIN_COLS_FULL {
        Layout::Compact
    } else {
        Layout::Full
    }
}

pub fn get_left_window_width(cols: i32) -> i32 {
    let lw = cols * 58 / 100;
    if lw < 20 { 20 } else { lw }
}

// ------ window allocation ------

pub struct Windows {
    pub top: WINDOW,
    pub left: WINDOW,
    pub rite: WINDOW,
    pub sbar: WINDOW,
}

impl Windows {
    pub fn null() -> Windows {
        Windows {
            top: std::ptr::null_mut(),
            left: std::ptr::null_mut(),
            rite: std::ptr::null_mut(),
            sbar: std::ptr::null_mut(),
        }
    }
}

pub fn free_windows(w: &mut Windows) {
    if !w.top.is_null() {
        delwin(w.top);
        w.top = std::ptr::null_mut();
    }
    if !w.left.is_null() {
        delwin(w.left);
        w.left = std::ptr::null_mut();
    }
    if !w.rite.is_null() {
        delwin(w.rite);
        w.rite = std::ptr::null_mut();
    }
    if !w.sbar.is_null() {
        delwin(w.sbar);
        w.sbar = std::ptr::null_mut();
    }
}

pub fn alloc_windows(
    w: &mut Windows,
    rows: i32,
    cols: i32,
    lw: i32,
    rw: i32,
    ch: i32,
    layout: Layout,
) -> bool {
    free_windows(w);
    w.top = newwin(1, cols, 0, 0);
    w.sbar = newwin(1, cols, rows - 1, 0);
    if layout == Layout::Full {
        w.left = newwin(ch, lw, 1, 0);
        w.rite = newwin(ch, rw, 1, lw);
        !w.top.is_null() && !w.left.is_null() && !w.rite.is_null() && !w.sbar.is_null()
    } else {
        // compact: left pane takes full width
        w.left = newwin(ch, cols, 1, 0);
        w.rite = std::ptr::null_mut();
        !w.top.is_null() && !w.left.is_null() && !w.sbar.is_null()
    }
}

// ------ draw: too small overlay ------

pub fn draw_toosmall(rows: i32, cols: i32) {
    erase();
    attron(COLOR_PAIR(C_TOPBAR) | A_BOLD);
    for r in 0..rows {
        mvhline(r, 0, ' ' as chtype, cols);
    }
    let lines = [
        "=^..^=",
        "terminal too small~",
        "please resize and bring me some coffe nya!",
    ];
    let n = lines.len() as i32;
    let mut sy = rows / 2 - n / 2;
    if sy < 0 {
        sy = 0;
    }
    for (i, line) in lines.iter().enumerate() {
        let r = sy + i as i32;
        if r >= rows {
            break;
        }
        let slen = line.len() as i32;
        let mut sx = (cols - slen) / 2;
        if sx < 0 {
            sx = 0;
        }
        mvaddstr(r, sx, line);
    }
    attroff(COLOR_PAIR(C_TOPBAR) | A_BOLD);
    refresh();
}

// ------ draw: top bar ------

pub fn draw_top(app: &mut App, w: WINDOW, cols: i32) {
    if w.is_null() {
        return;
    }
    werase(w);
    wattron(w, COLOR_PAIR(C_TOPBAR) | A_BOLD);
    mvwaddstr(w, 0, 0, &" ".repeat(cols.max(0) as usize));
    mvwaddstr(w, 0, 2, " =^..^=  meowdo ");
    wattroff(w, COLOR_PAIR(C_TOPBAR) | A_BOLD);

    // the three tab labels — order matches the Tab-key cycle
    let names = ["TASKS", "SCHED", "NOTES"];
    let counts = [app.total_vis, app.sched_c, app.notes.len()];
    let mut cx = 2 + 16 + 1;
    for i in 0..3 {
        let lab = format!(" {}({}) ", names[i], counts[i]);
        let ll = lab.len() as i32;
        app.tab_x0[i] = cx;
        app.tab_x1[i] = cx + ll - 1;
        if View::from_index(i) == app.view {
            wattron(w, COLOR_PAIR(C_SEL) | A_BOLD);
            mvwaddstr(w, 0, cx, &lab);
            wattroff(w, COLOR_PAIR(C_SEL) | A_BOLD);
        } else {
            wattron(w, COLOR_PAIR(C_TOPBAR) | A_BOLD);
            mvwaddstr(w, 0, cx, &lab);
            wattroff(w, COLOR_PAIR(C_TOPBAR) | A_BOLD);
        }
        cx += ll + 1;
    }

    if !app.filter_tag.is_empty() {
        wattron(w, COLOR_PAIR(C_TAG1) | A_BOLD);
        mvwaddstr(w, 0, cx, &format!(" #{} ", app.filter_tag));
        cx += app.filter_tag.len() as i32 + 4;
        wattron(w, COLOR_PAIR(C_TOPBAR) | A_BOLD);
    }
    if !app.search.is_empty() {
        wattron(w, COLOR_PAIR(C_SEARCH) | A_BOLD);
        mvwaddstr(w, 0, cx, &format!(" /{}/ ", app.search));
        wattron(w, COLOR_PAIR(C_TOPBAR) | A_BOLD);
    }
    let now = timeutil::now();
    if let Some(dt) = Local.timestamp_opt(now, 0).earliest() {
        let ts = dt.format("%H:%M  %a %d %b").to_string();
        if cx < cols - ts.len() as i32 - 3 {
            // only if it fits beside the tabs
            mvwaddstr(w, 0, cols - ts.len() as i32 - 2, &ts);
        }
    }
    wattroff(w, COLOR_PAIR(C_TOPBAR) | A_BOLD);
    wnoutrefresh(w);
}

// ------ draw: status bar ------

pub fn draw_sbar(app: &App, w: WINDOW, cols: i32) {
    if w.is_null() {
        return;
    }
    werase(w);
    wattron(w, COLOR_PAIR(C_SBAR) | A_BOLD);
    mvwaddstr(w, 0, 0, &" ".repeat(cols.max(0) as usize));
    let help: &str = match app.view {
        View::Sched => {
            if cols > 100 {
                " n:new  e:edit  m:desc  v:view  S:resched  u:release  d:del  D:del-all  /:search  Tab:next  q:quit"
            } else if cols > 50 {
                " n  e  m  v  S  u  d  D  /  Tab  q"
            } else {
                " n  e  S  u  d  q"
            }
        }
        View::Notes => {
            if cols > 96 {
                " n:new note  e/m:edit  Enter:open  J/K:move  d:del  D:del-all  /:search  Tab:tasks  q:quit"
            } else if cols > 60 {
                " n:new  e:edit  v:view  d:del  /:search  Tab:tasks  q:quit"
            } else {
                " n  e  v  d  D  /  Tab  q"
            }
        }
        View::Tasks => {
            if cols > 124 {
                " n:new  e:edit  m:desc  v:view  Spc:done  J/K:move  p:pin  t:tag  S:sched  d:del  D:del-all  /:search  Tab:sched  q:quit"
            } else if cols > 100 {
                " n:new  e:edit  m:desc  Spc:done  J/K:move  S:sched  d:del  /:search  Tab:sched  q:quit"
            } else if cols > 50 {
                " n:new  e:edit  m:desc  v:view  Spc:done  d:del  D:all  /:search  Tab:sched  q:quit"
            } else {
                " n  e  m  v  Spc  d  D  /  Tab  q"
            }
        }
    };
    mvwaddstr(w, 0, 1, help);
    if !app.smsg.is_empty() && app.smsg_ttl > 0 {
        let slen = app.smsg.len() as i32;
        if cols - slen - 2 > 2 {
            wattron(w, COLOR_PAIR(C_GREEN) | A_BOLD);
            mvwaddstr(w, 0, cols - slen - 2, &app.smsg);
            wattroff(w, COLOR_PAIR(C_GREEN) | A_BOLD);
        }
    }
    wattroff(w, COLOR_PAIR(C_SBAR) | A_BOLD);
    wnoutrefresh(w);
}

// ------ draw: progress bar ------

fn draw_progress(w: WINDOW, y: i32, x: i32, width: i32, app: &App) {
    if w.is_null() || app.total_vis == 0 || width < 4 {
        return;
    }
    let filled = (width as usize * app.done_c) / app.total_vis;
    let pct = (app.done_c * 100) / app.total_vis;
    wattron(w, COLOR_PAIR(C_GREEN) | A_BOLD);
    mvwaddstr(w, y, x, "[");
    for i in 0..width as usize {
        if i < filled {
            wattron(w, COLOR_PAIR(C_GREEN) | A_BOLD);
            waddch(w, '#' as chtype);
        } else {
            wattron(w, COLOR_PAIR(C_DONE) | A_DIM);
            waddch(w, '-' as chtype);
        }
    }
    wattron(w, COLOR_PAIR(C_GREEN) | A_BOLD);
    waddstr(w, &format!("] {pct}%  {}/{}", app.done_c, app.total_vis));
    wattroff(w, A_BOLD | A_DIM);
}

// ------ draw: celebration overlay ------

pub fn draw_celebrate(app: &App, rows: i32, cols: i32) {
    let cp = if app.celebrate % 2 != 0 {
        COLOR_PAIR(C_TOPBAR)
    } else {
        COLOR_PAIR(C_GREEN)
    };
    attron(cp | A_BOLD);
    for r in 1..rows - 1 {
        mvhline(r, 0, ' ' as chtype, cols);
    }
    let lines = [
        "  =^..^=  =^..^=  =^..^=  ",
        "                           ",
        "   *  ALL TASKS DONE!!  *  ",
        "    purrfect!! nya nya~    ",
        "                           ",
        "  =^..^=  =^..^=  =^..^=  ",
    ];
    let n = lines.len() as i32;
    let mut sy = (rows - 1) / 2 - n / 2;
    if sy < 1 {
        sy = 1;
    }
    let mut sx = (cols - 27) / 2;
    if sx < 0 {
        sx = 0;
    }
    for (i, line) in lines.iter().enumerate() {
        let r = sy + i as i32;
        if r >= rows - 1 {
            break;
        }
        mvaddstr(r, sx, line);
    }
    attroff(cp | A_BOLD);
    refresh();
}

// draw a detail line padded to the pane width, so a shorter redraw
// never leaves stale cells behind
fn pane_line(w: WINDOW, row: i32, pane_w: i32, text: &str) {
    let width = (pane_w - 5).max(0) as usize;
    mvwaddstr(w, row, 3, &format!("{:<width$}", text, width = width));
}

// ------ draw: left pane ------

pub fn draw_left(app: &App, w: WINDOW, h: i32, lw: i32, top: i32) {
    if w.is_null() {
        return;
    }
    let notes_view = app.view == View::Notes;
    let sched_view = app.view == View::Sched;
    let items = (if notes_view {
        app.note_vis.len()
    } else if sched_view {
        app.sched_vis.len()
    } else {
        app.vis.len()
    }) as i32;
    let cursel = (if notes_view {
        app.sel_note
    } else if sched_view {
        app.sel_sched
    } else {
        app.sel
    }) as i32;

    werase(w);
    wattron(w, COLOR_PAIR(C_BORDER) | A_BOLD);
    box_(w, 0, 0);
    wattroff(w, COLOR_PAIR(C_BORDER) | A_BOLD);
    wattron(w, COLOR_PAIR(C_HDR) | A_BOLD);
    mvwaddstr(
        w,
        0,
        2,
        if sched_view {
            "[ SCHEDULED ]"
        } else if notes_view {
            "[ NOTES ]"
        } else {
            "[ TODO ]"
        },
    );
    wattroff(w, COLOR_PAIR(C_HDR) | A_BOLD);

    if sched_view {
        // " N waiting " label
        let slabel = format!(" {} waiting ", app.sched_c);
        let slen = slabel.len() as i32;
        if lw > slen + 12 {
            wattron(w, COLOR_PAIR(C_PIN) | A_BOLD);
            mvwaddstr(w, 0, lw - slen - 1, &slabel);
            wattroff(w, COLOR_PAIR(C_PIN) | A_BOLD);
        }
        if lw > 20 {
            wattron(w, A_DIM);
            mvwaddstr(w, 2, 2, "  due          task");
            wattroff(w, A_DIM);
        }
    } else if notes_view {
        // " N notes " label
        let nlabel = format!(" {} notes ", app.notes.len());
        let nlen = nlabel.len() as i32;
        if lw > nlen + 12 {
            wattron(w, COLOR_PAIR(C_PIN) | A_BOLD);
            mvwaddstr(w, 0, lw - nlen - 1, &nlabel);
            wattroff(w, COLOR_PAIR(C_PIN) | A_BOLD);
        }
    } else {
        // " N left" label — only if it fits
        let leftlabel = format!(" {} left ", app.pend);
        let llen = leftlabel.len() as i32;
        if lw > llen + 12 {
            wattron(w, COLOR_PAIR(C_PIN) | A_BOLD);
            mvwaddstr(w, 0, lw - llen - 1, &leftlabel);
            wattroff(w, COLOR_PAIR(C_PIN) | A_BOLD);
        }
        // progress bar — only if enough width
        let pbw = lw - 22;
        if pbw >= 4 {
            draw_progress(w, 1, 2, pbw, app);
        }
        // column header — only if wide enough
        if lw > 20 {
            wattron(w, A_DIM);
            mvwaddstr(w, 2, 2, "  [/] #tag        task");
            wattroff(w, A_DIM);
        }
    }
    if notes_view && lw > 20 {
        wattron(w, A_DIM);
        mvwaddstr(w, 2, 2, "  notes                       ");
        wattroff(w, A_DIM);
    }
    wattron(w, COLOR_PAIR(C_BORDER) | A_DIM);
    mvwhline(w, 3, 1, ACS_HLINE(), lw - 2);
    wattroff(w, COLOR_PAIR(C_BORDER) | A_DIM);

    let mut area = h - LIST_Y0 - 1;
    if area < 1 {
        area = 1;
    }

    if items == 0 {
        wattron(w, COLOR_PAIR(C_BONGO) | A_DIM);
        let ey = h / 2;
        let (l1, l2) = if sched_view {
            if !app.search.is_empty() {
                (
                    "  nothing scheduled~ try again?",
                    "  press Esc to clear /     ",
                )
            } else {
                (
                    "  nothing scheduled! press n :3",
                    "  press S on a task to schedule it~",
                )
            }
        } else if notes_view {
            if !app.search.is_empty() {
                (
                    "  no notes match~ try again?",
                    "  press Esc to clear /      ",
                )
            } else {
                ("  no notes yet! press n :3", "  jot something down nya~  ")
            }
        } else if !app.search.is_empty() {
            ("  no matches~ try again?", "  press Esc to clear /   ")
        } else {
            ("  nothing yet! press n :3", "  meowdo is waiting nya~ ")
        };
        mvwaddstr(w, ey, 3, l1);
        mvwaddstr(w, ey + 1, 3, l2);
        wattroff(w, COLOR_PAIR(C_BONGO) | A_DIM);
        wnoutrefresh(w);
        return;
    }

    // scroll arrows
    if top > 0 {
        wattron(w, COLOR_PAIR(C_SEARCH) | A_BOLD);
        mvwaddstr(w, LIST_Y0 - 1, lw - 5, "(^)");
        wattroff(w, COLOR_PAIR(C_SEARCH) | A_BOLD);
    }
    if top + area < items {
        wattron(w, COLOR_PAIR(C_SEARCH) | A_BOLD);
        mvwaddstr(w, h - 1, lw - 5, "(v)");
        wattroff(w, COLOR_PAIR(C_SEARCH) | A_BOLD);
    }

    for i in 0..area {
        let vi = top + i;
        let row = LIST_Y0 + i;
        if vi >= items {
            mvwaddstr(w, row, 1, &" ".repeat((lw - 2).max(0) as usize));
            continue;
        }
        let is_sel = vi == cursel;

        if sched_view {
            let t = &app.todos[app.sched_vis[vi as usize]];
            wattrset(w, A_NORMAL);
            if is_sel {
                wattron(w, COLOR_PAIR(C_SEL) | A_BOLD);
                mvwaddstr(w, row, 1, &" ".repeat((lw - 2).max(0) as usize));
            }
            wattron(
                w,
                if is_sel {
                    COLOR_PAIR(C_SEL) | A_BOLD
                } else {
                    COLOR_PAIR(C_BONGO) | A_BOLD
                },
            );
            let cd = timeutil::fmt_in(t.sched_at, timeutil::now());
            mvwaddstr(w, row, 2, &format!("{:>9} ", cd));
            let mut avail = lw - 14;
            if avail < 1 {
                avail = 1;
            }
            wattron(
                w,
                if is_sel {
                    COLOR_PAIR(C_SEL) | A_BOLD
                } else {
                    COLOR_PAIR(C_PEND) | A_BOLD
                },
            );
            let (clipped, w_used) = trunc_to_width(&t.text, avail);
            waddstr(w, &clipped);
            for _ in 0..(avail - w_used) {
                waddch(w, ' ' as chtype);
            }
            wattrset(w, A_NORMAL);
            continue;
        }

        if notes_view {
            let n = &app.notes[app.note_vis[vi as usize]];
            wattrset(w, A_NORMAL);
            if is_sel {
                wattron(w, COLOR_PAIR(C_SEL) | A_BOLD);
                mvwaddstr(w, row, 1, &" ".repeat((lw - 2).max(0) as usize));
            }
            // only the first line of a multiline note — a raw '\n' would
            // spill over the pane border
            let (title, more) = match n.text.find('\n') {
                Some(pos) => (&n.text[..pos], true),
                None => (n.text.as_str(), false),
            };
            let mut avail = lw - 8;
            if avail < 1 {
                avail = 1;
            }
            wattron(
                w,
                if is_sel {
                    COLOR_PAIR(C_SEL) | A_BOLD
                } else {
                    COLOR_PAIR(C_PEND) | A_BOLD
                },
            );
            mvwaddstr(w, row, 2, "  ");
            let (clipped, w_used) = trunc_to_width(title, avail - if more { 2 } else { 0 });
            waddstr(w, &clipped);
            if more {
                waddstr(w, " …");
            }
            for _ in 0..(avail - w_used - if more { 2 } else { 0 }) {
                waddch(w, ' ' as chtype);
            }
            wattrset(w, A_NORMAL);
            continue;
        }

        let ti = app.vis[vi as usize];
        let t = &app.todos[ti];

        wattrset(w, A_NORMAL);
        if is_sel {
            wattron(w, COLOR_PAIR(C_SEL) | A_BOLD);
            mvwaddstr(w, row, 1, &" ".repeat((lw - 2).max(0) as usize));
        }

        let mark = if t.pinned && !t.done { '*' } else { ' ' };
        let box_ch = if t.done { 'x' } else { ' ' };
        let dmark = if !t.desc.is_empty() { '|' } else { ' ' };
        let col_attr = if is_sel {
            COLOR_PAIR(C_SEL) | A_BOLD
        } else if t.done {
            COLOR_PAIR(C_DONE) | A_DIM
        } else if t.pinned {
            COLOR_PAIR(C_PIN) | A_BOLD
        } else {
            COLOR_PAIR(C_PEND) | A_BOLD
        };
        wattron(w, col_attr);
        mvwaddstr(w, row, 2, &format!("{mark} [{box_ch}]"));

        // tag pill — only if enough room
        let mut tx = 8;
        if !t.tag.is_empty() && t.tag != "none" && lw > tx + 12 {
            let tc = theme::tag_color(&t.tag);
            let tcnt = app.tag_cnt_for[ti];
            if !is_sel {
                wattrset(w, A_NORMAL);
                wattron(w, COLOR_PAIR(tc) | A_BOLD);
            }
            let tag5: String = t.tag.chars().take(5).collect();
            mvwaddstr(w, row, tx, &format!("#{tag5}({tcnt})"));
            tx += 9;
        }

        // description indicator
        if !t.desc.is_empty() && lw > tx + 2 {
            wattron(
                w,
                if is_sel {
                    COLOR_PAIR(C_SEL) | A_BOLD
                } else {
                    COLOR_PAIR(C_BONGO) | A_DIM
                },
            );
            mvwaddstr(w, row, tx, &dmark.to_string());
            tx += 2;
        }

        let mut avail = lw - tx - 4;
        if avail < 1 {
            avail = 1;
        }
        if is_sel {
            wattron(w, COLOR_PAIR(C_SEL) | A_BOLD);
        } else if t.done {
            wattrset(w, A_NORMAL);
            wattron(w, COLOR_PAIR(C_DONE) | A_DIM);
        } else if t.pinned {
            wattrset(w, A_NORMAL);
            wattron(w, COLOR_PAIR(C_PIN));
        } else {
            wattrset(w, A_NORMAL);
            wattron(w, COLOR_PAIR(C_PEND));
        }
        // safely truncate multibyte text to display width
        let (clipped, w_used) = trunc_to_width(&t.text, avail);
        mvwaddch(w, row, tx, ' ' as chtype);
        waddstr(w, &clipped);
        // pad remaining space
        for _ in 0..(avail - w_used) {
            waddch(w, ' ' as chtype);
        }
        wattrset(w, A_NORMAL);
    }
    wnoutrefresh(w);
}

// ------ draw: right pane ------

pub fn draw_right(app: &App, w: WINDOW, h: i32, rw: i32) {
    if w.is_null() {
        return;
    }
    werase(w);
    wattron(w, COLOR_PAIR(C_BORDER) | A_DIM);
    box_(w, 0, 0);
    wattroff(w, COLOR_PAIR(C_BORDER) | A_DIM);
    let ww = getmaxx(w);

    // bongo cat — only draw if right pane is wide enough
    let bx = ww - 20;
    let art = bongo::bongo_art(app.utf8);
    if bx >= 1 && rw >= 22 {
        wattron(w, COLOR_PAIR(C_BONGO) | A_BOLD);
        for i in 0..BC_H {
            if i as i32 + 1 < h - 2 {
                mvwaddstr(w, i as i32 + 1, bx, art[i]);
            }
        }
        wattroff(w, COLOR_PAIR(C_BONGO) | A_BOLD);
    }

    let ca = if bx >= 1 && rw >= 22 { bx - 3 } else { ww - 4 };
    if ca < 4 {
        wnoutrefresh(w);
        return;
    }

    wattron(w, COLOR_PAIR(C_HDR) | A_BOLD);
    mvwaddstr(w, 0, 2, "[ MEOWDO ]");
    wattroff(w, COLOR_PAIR(C_HDR) | A_BOLD);

    // stats
    wattron(w, COLOR_PAIR(C_PEND) | A_BOLD);
    mvwaddstr(w, 2, 2, &format!(" * pending : {}", app.pend));
    wattroff(w, COLOR_PAIR(C_PEND) | A_BOLD);
    wattron(w, COLOR_PAIR(C_GREEN) | A_BOLD);
    mvwaddstr(w, 3, 2, &format!(" x done    : {}", app.done_c));
    wattroff(w, COLOR_PAIR(C_GREEN) | A_BOLD);
    wattron(w, COLOR_PAIR(C_PIN) | A_BOLD);
    mvwaddstr(w, 4, 2, &format!(" ^ pinned  : {}", app.pin_c));
    wattroff(w, COLOR_PAIR(C_PIN) | A_BOLD);
    wattron(w, A_DIM);
    mvwaddstr(w, 5, 2, &format!(" # total   : {}", app.total_vis));
    wattroff(w, A_DIM);

    // mini progress
    if app.total_vis > 0 {
        let mut bw = ca - 8;
        if bw > 20 {
            bw = 20;
        }
        if bw < 4 {
            bw = 4;
        }
        wattron(w, COLOR_PAIR(C_BORDER) | A_DIM);
        mvwhline(w, 6, 2, ACS_HLINE(), ca);
        wattroff(w, COLOR_PAIR(C_BORDER) | A_DIM);
        let filled = (bw as usize * app.done_c) / app.total_vis;
        wattron(w, COLOR_PAIR(C_GREEN) | A_BOLD);
        mvwaddstr(w, 7, 2, "[");
        for i in 0..bw as usize {
            if i < filled {
                wattron(w, COLOR_PAIR(C_GREEN) | A_BOLD);
                waddch(w, '#' as chtype);
            } else {
                wattron(w, COLOR_PAIR(C_DONE) | A_DIM);
                waddch(w, '.' as chtype);
            }
        }
        wattron(w, COLOR_PAIR(C_GREEN) | A_BOLD);
        waddstr(w, &format!("] {}%", (app.done_c * 100) / app.total_vis));
        wattroff(w, A_BOLD | A_DIM);
    }

    // tags
    let mut ty = 9;
    if !app.utags.is_empty() {
        wattron(w, COLOR_PAIR(C_BORDER) | A_DIM);
        mvwhline(w, ty, 2, ACS_HLINE(), ca);
        wattroff(w, COLOR_PAIR(C_BORDER) | A_DIM);
        ty += 1;
        wattron(w, COLOR_PAIR(C_HDR) | A_BOLD);
        mvwaddstr(w, ty, 2, "[ TAGS  (1-6) ]");
        wattroff(w, COLOR_PAIR(C_HDR) | A_BOLD);
        ty += 1;
        let mut i = 0;
        while i < app.utags.len() && i < 6 && ty < h - 5 {
            let tc = theme::tag_color(&app.utags[i]);
            let active = !app.filter_tag.is_empty() && app.utags[i] == app.filter_tag;
            let tag8: String = app.utags[i].chars().take(8).collect();
            if active {
                wattron(w, COLOR_PAIR(C_SEL) | A_BOLD);
                mvwaddstr(
                    w,
                    ty,
                    2,
                    &format!(" {} > #{:<8} {:>3}", i + 1, tag8, app.utag_counts[i]),
                );
                wattroff(w, COLOR_PAIR(C_SEL) | A_BOLD);
            } else {
                wattron(w, COLOR_PAIR(tc) | A_DIM);
                mvwaddstr(
                    w,
                    ty,
                    2,
                    &format!(" {}   #{:<8} {:>3}", i + 1, tag8, app.utag_counts[i]),
                );
                wattroff(w, COLOR_PAIR(tc) | A_DIM);
            }
            ty += 1;
            i += 1;
        }
        ty += 1;
    }

    // selected task detail / note detail
    let now = timeutil::now();
    if app.view == View::Sched {
        let svis = app.sched_vis.len();
        if svis > 0 && app.sel_sched < svis && ty < h - 3 {
            let t = &app.todos[app.sched_vis[app.sel_sched]];
            wattron(w, COLOR_PAIR(C_BORDER) | A_DIM);
            mvwhline(w, ty, 2, ACS_HLINE(), ca);
            wattroff(w, COLOR_PAIR(C_BORDER) | A_DIM);
            ty += 1;
            wattron(w, COLOR_PAIR(C_HDR) | A_BOLD);
            mvwaddstr(w, ty, 2, "[ SCHEDULED ]");
            wattroff(w, COLOR_PAIR(C_HDR) | A_BOLD);
            ty += 1;

            wattron(w, COLOR_PAIR(C_PEND) | A_BOLD);
            let (r, _trunc) = draw_wrapped(w, ty, h - 4, ca - 2, 3, &t.text);
            ty = r + 1;
            wattroff(w, COLOR_PAIR(C_PEND) | A_BOLD);

            // description preview
            if !t.desc.is_empty() && ty < h - 3 {
                wattron(w, COLOR_PAIR(C_HDR) | A_BOLD);
                mvwaddstr(w, ty, 2, "[ DESC ]");
                wattroff(w, COLOR_PAIR(C_HDR) | A_BOLD);
                ty += 1;
                wattron(w, COLOR_PAIR(C_PEND) | A_DIM);
                let (r, dtrunc) = draw_wrapped(w, ty, h - 4, ca - 2, 3, &t.desc);
                ty = r;
                wattroff(w, COLOR_PAIR(C_PEND) | A_DIM);
                if dtrunc && ty < h - 2 {
                    wattron(w, A_DIM);
                    mvwaddstr(w, ty, 3, "… v: view full");
                    wattroff(w, A_DIM);
                    ty += 1;
                } else if !dtrunc && ty < h - 2 {
                    ty += 1;
                }
            }

            let tsbuf = timeutil::fmt_ts(t.sched_at);
            let cdbuf = timeutil::fmt_in(t.sched_at, now);
            if ty < h - 2 {
                let linebuf = format!("-> {tsbuf}  (in {cdbuf})");
                wattron(w, COLOR_PAIR(C_PIN) | A_BOLD);
                pane_line(w, ty, ww, &linebuf);
                ty += 1;
                wattroff(w, COLOR_PAIR(C_PIN) | A_BOLD);
            }
            let tsbuf = timeutil::fmt_ts(t.created_at);
            if ty < h - 2 {
                wattron(w, A_DIM);
                pane_line(w, ty, ww, &format!("+ {tsbuf}"));
                ty += 1;
                wattroff(w, A_DIM);
            }
            if ty < h - 2 {
                wattron(w, A_DIM);
                pane_line(w, ty, ww, "u: release now");
                ty += 1;
                wattroff(w, A_DIM);
            }
        }
    } else if app.view == View::Notes {
        let nvis = app.note_vis.len();
        if nvis > 0 && app.sel_note < nvis && ty < h - 3 {
            let n = &app.notes[app.note_vis[app.sel_note]];
            wattron(w, COLOR_PAIR(C_BORDER) | A_DIM);
            mvwhline(w, ty, 2, ACS_HLINE(), ca);
            wattroff(w, COLOR_PAIR(C_BORDER) | A_DIM);
            ty += 1;
            wattron(w, COLOR_PAIR(C_HDR) | A_BOLD);
            mvwaddstr(w, ty, 2, "[ NOTE ]");
            wattroff(w, COLOR_PAIR(C_HDR) | A_BOLD);
            ty += 1;

            wattron(w, COLOR_PAIR(C_PEND) | A_BOLD);
            let (r, trunc) = draw_wrapped(w, ty, h - 4, ca - 2, 3, &n.text);
            ty = r + 1;
            wattroff(w, COLOR_PAIR(C_PEND) | A_BOLD);
            if trunc && ty < h - 2 {
                wattron(w, A_DIM);
                pane_line(w, ty, ww, "… v: view full");
                ty += 1;
                wattroff(w, A_DIM);
            }
            let tsbuf = timeutil::fmt_ts(n.created_at);
            if ty < h - 2 {
                wattron(w, A_DIM);
                pane_line(w, ty, ww, &format!("+ {tsbuf}"));
                ty += 1;
                wattroff(w, A_DIM);
            }
        }
    } else if !app.vis.is_empty() && app.sel < app.vis.len() && ty < h - 3 {
        let t = &app.todos[app.vis[app.sel]];
        wattron(w, COLOR_PAIR(C_BORDER) | A_DIM);
        mvwhline(w, ty, 2, ACS_HLINE(), ca);
        wattroff(w, COLOR_PAIR(C_BORDER) | A_DIM);
        ty += 1;
        wattron(w, COLOR_PAIR(C_HDR) | A_BOLD);
        mvwaddstr(w, ty, 2, "[ SELECTED ]");
        wattroff(w, COLOR_PAIR(C_HDR) | A_BOLD);
        ty += 1;

        // word-wrap with multibyte safety and ellipsis for truncation
        wattron(w, COLOR_PAIR(C_PEND) | A_BOLD);
        let (r, _trunc) = draw_wrapped(w, ty, h - 4, ca - 2, 3, &t.text);
        ty = r + 1;
        wattroff(w, COLOR_PAIR(C_PEND) | A_BOLD);

        // description preview
        if !t.desc.is_empty() && ty < h - 3 {
            wattron(w, COLOR_PAIR(C_BORDER) | A_DIM);
            mvwhline(w, ty, 2, ACS_HLINE(), ca);
            wattroff(w, COLOR_PAIR(C_BORDER) | A_DIM);
            ty += 1;
            wattron(w, COLOR_PAIR(C_HDR) | A_BOLD);
            mvwaddstr(w, ty, 2, "[ DESC ]");
            wattroff(w, COLOR_PAIR(C_HDR) | A_BOLD);
            ty += 1;
            wattron(w, COLOR_PAIR(C_PEND) | A_DIM);
            let (r, dtrunc) = draw_wrapped(w, ty, h - 4, ca - 2, 3, &t.desc);
            ty = r;
            wattroff(w, COLOR_PAIR(C_PEND) | A_DIM);
            if dtrunc && ty < h - 2 {
                wattron(w, A_DIM);
                mvwaddstr(w, ty, 3, "… v: view full");
                wattroff(w, A_DIM);
                ty += 1;
            } else if !dtrunc && ty < h - 2 {
                ty += 1; // blank separator
            }
        }

        if t.pinned && ty < h - 3 {
            wattron(w, COLOR_PAIR(C_PIN) | A_DIM);
            pane_line(w, ty, ww, "* pinned");
            ty += 1;
            wattroff(w, COLOR_PAIR(C_PIN) | A_DIM);
        }
        let tsbuf = timeutil::fmt_ts(t.created_at);
        if ty < h - 2 {
            wattron(w, A_DIM);
            pane_line(w, ty, ww, &format!("+ {tsbuf}"));
            ty += 1;
            wattroff(w, A_DIM);
        }
        if t.done_at != 0 && ty < h - 2 {
            let tsbuf = timeutil::fmt_ts(t.done_at);
            wattron(w, COLOR_PAIR(C_GREEN) | A_DIM);
            pane_line(w, ty, ww, &format!("v {tsbuf}"));
            ty += 1;
            wattroff(w, COLOR_PAIR(C_GREEN) | A_DIM);
        }
    }

    // mood pinned to bottom
    {
        let mood = bongo::bongo_mood(app.pend, app.todos.len());
        let mlen = mood.len() as i32;
        let mut mx = ww - mlen - 1;
        if mx < 1 {
            mx = 1;
        }
        wattron(w, COLOR_PAIR(C_BONGO) | A_BOLD);
        mvwaddstr(w, h - 1, mx, mood);
        wattroff(w, COLOR_PAIR(C_BONGO) | A_BOLD);
    }
    wnoutrefresh(w);
}
