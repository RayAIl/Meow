// Панель настроек и локализация интерфейса (английский / русский).

#![warn(clippy::all, clippy::pedantic)]

use crate::{
    constants::{C_BORDER, C_HDR, C_PEND, C_SEL, C_TOPBAR},
    keybinds,
    state::App,
    storage, theme,
};
use ncurses::{
    A_BOLD, A_DIM, COLOR_PAIR, CURSOR_VISIBILITY, ERR, KEY_DOWN, KEY_ENTER, KEY_LEFT, KEY_MOUSE,
    KEY_RIGHT, KEY_UP, MEVENT, OK, WINDOW, box_, clearok, curs_set, delwin, getmaxx, getmaxy,
    getmouse, keypad, mvwaddstr, newwin, refresh, stdscr, touchwin, wattroff, wattron, werase,
    wgetch, wrefresh,
};
use std::mem::zeroed;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Language {
    English,
    Russian,
}

impl Language {
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Language::English => "en",
            Language::Russian => "ru",
        }
    }

    #[must_use]
    pub fn from_code(code: &str) -> Option<Language> {
        match code {
            "en" => Some(Language::English),
            "ru" => Some(Language::Russian),
            _ => None,
        }
    }

    #[must_use]
    pub fn index(self) -> usize {
        match self {
            Language::English => 0,
            Language::Russian => 1,
        }
    }

    #[must_use]
    pub fn from_index(index: usize) -> Language {
        if index % 2 == 0 {
            Language::English
        } else {
            Language::Russian
        }
    }

    #[must_use]
    pub fn next(self) -> Language {
        Language::from_index(self.index() + 1)
    }
}

// Все строки интерфейса в одном месте.
pub struct UiText {
    pub tab_tasks: &'static str,
    pub tab_sched: &'static str,
    pub tab_notes: &'static str,
    pub hdr_todo: &'static str,
    pub hdr_scheduled: &'static str,
    pub hdr_notes: &'static str,
    pub label_left: &'static str,
    pub label_waiting: &'static str,
    pub label_notes: &'static str,
    pub col_due: &'static str,
    pub col_tag: &'static str,
    pub col_notes: &'static str,
    pub empty_tasks_1: &'static str,
    pub empty_tasks_2: &'static str,
    pub empty_tasks_search_1: &'static str,
    pub empty_tasks_search_2: &'static str,
    pub empty_sched_1: &'static str,
    pub empty_sched_2: &'static str,
    pub empty_sched_search_1: &'static str,
    pub empty_sched_search_2: &'static str,
    pub empty_notes_1: &'static str,
    pub empty_notes_2: &'static str,
    pub empty_notes_search_1: &'static str,
    pub empty_notes_search_2: &'static str,
    pub hdr_meowdo: &'static str,
    pub hdr_selected: &'static str,
    pub hdr_desc: &'static str,
    pub hdr_note: &'static str,
    pub hdr_tags: &'static str,
    pub stat_pending: &'static str,
    pub stat_done: &'static str,
    pub stat_pinned: &'static str,
    pub stat_total: &'static str,
    pub pinned_mark: &'static str,
    pub release_now: &'static str,
    pub view_full: &'static str,
    pub help_tasks: &'static str,
    pub help_sched: &'static str,
    pub help_notes: &'static str,
    pub mood_all_done: &'static str,
    pub mood_add_task: &'static str,
    pub mood_one_more: &'static str,
    pub mood_almost: &'static str,
    pub mood_productive: &'static str,
    pub mood_many: &'static str,
    pub too_small_1: &'static str,
    pub too_small_2: &'static str,
    pub celebrate_1: &'static str,
    pub celebrate_2: &'static str,
    pub settings_title: &'static str,
    pub settings_language: &'static str,
    pub settings_theme: &'static str,
    pub settings_hint: &'static str,
    pub settings_lang_en: &'static str,
    pub settings_lang_ru: &'static str,
    pub settings_keybindings: &'static str,
    pub keys_title: &'static str,
    pub keys_hint: &'static str,
    pub keys_capture: &'static str,
    pub keys_conflict: &'static str,
    pub keys_reset: &'static str,
    pub msg_tasks_tab: &'static str,
    pub msg_sched_tab: &'static str,
    pub msg_notes_tab: &'static str,
    pub msg_task_added: &'static str,
    pub msg_task_desc_added: &'static str,
    pub msg_note_added: &'static str,
    pub msg_note_updated: &'static str,
    pub msg_desc_saved: &'static str,
    pub msg_task_updated: &'static str,
    pub msg_deleted: &'static str,
    pub msg_clean_slate: &'static str,
    pub msg_tag_set: &'static str,
    pub msg_tag_cleared: &'static str,
    pub msg_pinned: &'static str,
    pub msg_unpinned: &'static str,
    pub msg_done: &'static str,
    pub msg_back_pending: &'static str,
    pub msg_all_done: &'static str,
    pub msg_moved_down: &'static str,
    pub msg_moved_up: &'static str,
    pub msg_cant_move: &'static str,
    pub msg_filters_cleared: &'static str,
    pub msg_showing_all: &'static str,
    pub msg_filter_prefix: &'static str,
    pub msg_theme_prefix: &'static str,
    pub msg_language_prefix: &'static str,
    pub msg_scheduled_arrived: &'static str,
    pub msg_released: &'static str,
    pub msg_will_appear: &'static str,
    pub msg_will_appear_desc: &'static str,
    pub msg_empty_note: &'static str,
    pub msg_no_desc: &'static str,
    pub title_new_task: &'static str,
    pub hint_new_task: &'static str,
    pub title_new_scheduled: &'static str,
    pub title_edit_task: &'static str,
    pub hint_edit_task: &'static str,
    pub title_new_note: &'static str,
    pub title_edit_note: &'static str,
    pub title_task_desc: &'static str,
    pub title_set_tag: &'static str,
    pub hint_set_tag: &'static str,
    pub hint_tag_existing: &'static str,
    pub title_search: &'static str,
    pub hint_search: &'static str,
    pub delete_prompt: &'static str,
    pub delete_sched_prompt: &'static str,
    pub delete_note_prompt: &'static str,
    pub delete_all_tasks: &'static str,
    pub delete_all_notes: &'static str,
    pub delete_all_sched: &'static str,
    pub hint_cannot_undo: &'static str,
    pub title_schedule: &'static str,
    pub title_reschedule: &'static str,
    pub title_schedule_task: &'static str,
    pub hint_schedule: &'static str,
    pub title_note_view: &'static str,
    pub title_desc_view: &'static str,
    pub editor_help: &'static str,
    pub viewer_help: &'static str,
    pub popup_help: &'static str,
    pub sched_err_empty: &'static str,
    pub sched_err_parse: &'static str,
    pub sched_err_past: &'static str,
}

const ENGLISH: UiText = UiText {
    tab_tasks: "TASKS",
    tab_sched: "SCHED",
    tab_notes: "NOTES",
    hdr_todo: "[ TODO ]",
    hdr_scheduled: "[ SCHEDULED ]",
    hdr_notes: "[ NOTES ]",
    label_left: " {} left ",
    label_waiting: " {} waiting ",
    label_notes: " {} notes ",
    col_due: "  due          task",
    col_tag: "  [/] #tag        task",
    col_notes: "  notes                       ",
    empty_tasks_1: "  nothing yet! press n :3",
    empty_tasks_2: "  meowdo is waiting nya~ ",
    empty_tasks_search_1: "  no matches~ try again?",
    empty_tasks_search_2: "  press Esc to clear /   ",
    empty_sched_1: "  nothing scheduled! press n :3",
    empty_sched_2: "  press S on a task to schedule it~",
    empty_sched_search_1: "  nothing scheduled~ try again?",
    empty_sched_search_2: "  press Esc to clear /     ",
    empty_notes_1: "  no notes yet! press n :3",
    empty_notes_2: "  jot something down nya~  ",
    empty_notes_search_1: "  no notes match~ try again?",
    empty_notes_search_2: "  press Esc to clear /      ",
    hdr_meowdo: "[ MEOWDO ]",
    hdr_selected: "[ SELECTED ]",
    hdr_desc: "[ DESC ]",
    hdr_note: "[ NOTE ]",
    hdr_tags: "[ TAGS  (1-6) ]",
    stat_pending: "pending",
    stat_done: "done",
    stat_pinned: "pinned",
    stat_total: "total",
    pinned_mark: "* pinned",
    release_now: "u: release now",
    view_full: "… v: view full",
    help_tasks: " n:new  e:edit  m:desc  v:view  Spc:done  J/K:move  p:pin  t:tag  S:sched  d:del  D:del-all  /:search  ,:settings  Tab:sched  q:quit",
    help_sched: " n:new  e:edit  m:desc  v:view  S:resched  u:release  d:del  D:del-all  /:search  ,:settings  Tab:next  q:quit",
    help_notes: " n:new note  e/m:edit  Enter:open  J/K:move  d:del  D:del-all  /:search  ,:settings  Tab:tasks  q:quit",
    mood_all_done: "  purrfect!! all done~ ",
    mood_add_task: "  add a task nya~",
    mood_one_more: "  one more! you got it!",
    mood_almost: "  almost there, meow~",
    mood_productive: "  *meow meow! you productive nya~*",
    mood_many: "  !!so many tasks hiss! ",
    too_small_1: "terminal too small~",
    too_small_2: "please resize and bring me some coffe nya!",
    celebrate_1: "   *  ALL TASKS DONE!!  *  ",
    celebrate_2: "    purrfect!! nya nya~    ",
    settings_title: "SETTINGS",
    settings_language: "Language",
    settings_theme: "Theme",
    settings_hint: " j/k:move  Enter/Space:change  Esc:close ",
    settings_lang_en: "English",
    settings_lang_ru: "Russian",
    settings_keybindings: "Keybindings",
    keys_title: "KEYBINDINGS",
    keys_hint: " Enter:assign  r:reset  Esc:back ",
    keys_capture: " press key (Esc=cancel) ",
    keys_conflict: " in use: {action} — replace? y/N ",
    keys_reset: "keybindings reset",
    msg_tasks_tab: "tasks tab",
    msg_sched_tab: "scheduled tab",
    msg_notes_tab: "notes tab",
    msg_task_added: "task added! nya~",
    msg_task_desc_added: "task + description saved! nya~",
    msg_note_added: "note added! nya~",
    msg_note_updated: "note updated! nya~",
    msg_desc_saved: "description saved! nya~",
    msg_task_updated: "task updated! nya~",
    msg_deleted: "deleted! poof~",
    msg_clean_slate: "clean slate! fresh start nya~",
    msg_tag_set: "tag set!",
    msg_tag_cleared: "tag cleared",
    msg_pinned: "pinned! *",
    msg_unpinned: "unpinned~",
    msg_done: "done! good job :3",
    msg_back_pending: "back to pending~",
    msg_all_done: "ALL DONE!! purrfect!! =^..^=",
    msg_moved_down: "moved down~",
    msg_moved_up: "moved up!",
    msg_cant_move: "can't move past pinned/done~",
    msg_filters_cleared: "filters cleared~",
    msg_showing_all: "showing all tasks",
    msg_filter_prefix: "filter: #",
    msg_theme_prefix: "theme: ",
    msg_language_prefix: "language: ",
    msg_scheduled_arrived: "scheduled task arrived! nya~",
    msg_released: "released to tasks! nya~",
    msg_will_appear: "will appear {}~",
    msg_will_appear_desc: "will appear {}, description saved! nya~",
    msg_empty_note: "empty note (press e to write)",
    msg_no_desc: "no description (press m to add)",
    title_new_task: "New task",
    hint_new_task: "what needs doing?",
    title_new_scheduled: "New scheduled task",
    title_edit_task: "Edit task",
    hint_edit_task: "edit text  (Esc=cancel)",
    title_new_note: "New note",
    title_edit_note: "Edit note",
    title_task_desc: "Task description",
    title_set_tag: "Set tag",
    hint_set_tag: "enter tag (blank=clear)",
    hint_tag_existing: "existing: ",
    title_search: "Search",
    hint_search: "type to filter~",
    delete_prompt: "delete \"{}\"? y/N",
    delete_sched_prompt: "delete scheduled \"{}\"? y/N",
    delete_note_prompt: "delete this note? y/N",
    delete_all_tasks: "delete ALL {} tasks? y/N",
    delete_all_notes: "delete ALL {} notes? y/N",
    delete_all_sched: "delete ALL {} scheduled tasks? y/N",
    hint_cannot_undo: "!! THIS CANNOT BE UNDONE !!",
    title_schedule: "Schedule",
    title_reschedule: "Reschedule",
    title_schedule_task: "Schedule task",
    hint_schedule: "now {} | e.g. +2h | 09:00 | tomorrow 09:00",
    title_note_view: "NOTE",
    title_desc_view: "DESCRIPTION",
    editor_help: " Enter:new line  Ctrl-G:save  Esc:cancel ",
    viewer_help: " line {0}-{1} of {2}   j/k,PgUp/Dn  Esc close ",
    popup_help: " Enter:confirm   Esc:cancel ",
    sched_err_empty: "! enter a time (Esc cancels)",
    sched_err_parse: "! can't parse that time",
    sched_err_past: "! that time already passed",
};

const RUSSIAN: UiText = UiText {
    tab_tasks: "ЗАДАЧИ",
    tab_sched: "ПЛАН",
    tab_notes: "ЗАМЕТКИ",
    hdr_todo: "[ ЗАДАЧИ ]",
    hdr_scheduled: "[ РАСПИСАНИЕ ]",
    hdr_notes: "[ ЗАМЕТКИ ]",
    label_left: " {} осталось ",
    label_waiting: " {} ждут ",
    label_notes: " {} заметок ",
    col_due: "  срок         задача",
    col_tag: "  [/] #тег        задача",
    col_notes: "  заметки                     ",
    empty_tasks_1: "  пока пусто! нажмите n :3",
    empty_tasks_2: "  meowdo ждёт ня~ ",
    empty_tasks_search_1: "  нет совпадений~ ещё раз?",
    empty_tasks_search_2: "  Esc сбросит поиск /   ",
    empty_sched_1: "  ничего не запланировано! нажмите n :3",
    empty_sched_2: "  нажмите S на задаче, чтобы запланировать~",
    empty_sched_search_1: "  ничего не запланировано~ ещё раз?",
    empty_sched_search_2: "  Esc сбросит поиск /     ",
    empty_notes_1: "  заметок нет! нажмите n :3",
    empty_notes_2: "  запишите что-нибудь ня~  ",
    empty_notes_search_1: "  нет совпадений~ ещё раз?",
    empty_notes_search_2: "  Esc сбросит поиск /      ",
    hdr_meowdo: "[ MEOWDO ]",
    hdr_selected: "[ ВЫБРАНО ]",
    hdr_desc: "[ ОПИСАНИЕ ]",
    hdr_note: "[ ЗАМЕТКА ]",
    hdr_tags: "[ ТЕГИ  (1-6) ]",
    stat_pending: "активные",
    stat_done: "готовые",
    stat_pinned: "закрепл.",
    stat_total: "всего",
    pinned_mark: "* закреплено",
    release_now: "u: вернуть сейчас",
    view_full: "… v: смотреть целиком",
    help_tasks: " n:новая  e:править  m:опис  v:просм  Пробел:готово  J/K:двиг  p:закр  t:тег  S:план  d:удал  D:все  /:поиск  ,:настр  Tab:план  q:выход",
    help_sched: " n:новая  e:править  m:опис  v:просм  S:перенос  u:вернуть  d:удал  D:все  /:поиск  ,:настр  Tab:далее  q:выход",
    help_notes: " n:новая  e/m:править  Enter:открыть  J/K:двиг  d:удал  D:все  /:поиск  ,:настр  Tab:задачи  q:выход",
    mood_all_done: "  мурр!! всё готово~ ",
    mood_add_task: "  добавьте задачу ня~",
    mood_one_more: "  ещё одна! вы справитесь!",
    mood_almost: "  почти всё, мяу~",
    mood_productive: "  *мяу мяу! вы продуктивны ня~*",
    mood_many: "  !!сколько задач шип! ",
    too_small_1: "терминал слишком мал~",
    too_small_2: "увеличьте окно и принесите кофе ня!",
    celebrate_1: "   *  ВСЕ ЗАДАЧИ ГОТОВЫ!!  *  ",
    celebrate_2: "    мурр!! ня ня~    ",
    settings_title: "НАСТРОЙКИ",
    settings_language: "Язык",
    settings_theme: "Тема",
    settings_hint: " j/k:выбор  Enter/Пробел:сменить  Esc:закрыть ",
    settings_lang_en: "Английский",
    settings_lang_ru: "Русский",
    settings_keybindings: "Раскладка клавиш",
    keys_title: "ГОРЯЧИЕ КЛАВИШИ",
    keys_hint: " Enter:назначить  r:сброс  Esc:назад ",
    keys_capture: " нажми клавишу (Esc=отмена) ",
    keys_conflict: " занята: {action} — заменить? y/N ",
    keys_reset: "раскладка сброшена",
    msg_tasks_tab: "вкладка задач",
    msg_sched_tab: "вкладка расписания",
    msg_notes_tab: "вкладка заметок",
    msg_task_added: "задача добавлена! ня~",
    msg_task_desc_added: "задача + описание сохранены! ня~",
    msg_note_added: "заметка добавлена! ня~",
    msg_note_updated: "заметка обновлена! ня~",
    msg_desc_saved: "описание сохранено! ня~",
    msg_task_updated: "задача обновлена! ня~",
    msg_deleted: "удалено! пуф~",
    msg_clean_slate: "чистый лист! начнём заново ня~",
    msg_tag_set: "тег задан!",
    msg_tag_cleared: "тег сброшен",
    msg_pinned: "закреплено! *",
    msg_unpinned: "откреплено~",
    msg_done: "готово! молодец :3",
    msg_back_pending: "снова в активных~",
    msg_all_done: "ВСЁ ГОТОВО!! мурр!! =^..^=",
    msg_moved_down: "сдвинуто вниз~",
    msg_moved_up: "сдвинуто вверх!",
    msg_cant_move: "нельзя двигать через закреплённые/готовые~",
    msg_filters_cleared: "фильтры сброшены~",
    msg_showing_all: "показаны все задачи",
    msg_filter_prefix: "фильтр: #",
    msg_theme_prefix: "тема: ",
    msg_language_prefix: "язык: ",
    msg_scheduled_arrived: "запланированная задача пришла! ня~",
    msg_released: "возвращено в задачи! ня~",
    msg_will_appear: "появится {}~",
    msg_will_appear_desc: "появится {}, описание сохранено! ня~",
    msg_empty_note: "пустая заметка (нажмите e, чтобы написать)",
    msg_no_desc: "нет описания (нажмите m, чтобы добавить)",
    title_new_task: "Новая задача",
    hint_new_task: "что нужно сделать?",
    title_new_scheduled: "Новая задача по расписанию",
    title_edit_task: "Правка задачи",
    hint_edit_task: "правьте текст  (Esc=отмена)",
    title_new_note: "Новая заметка",
    title_edit_note: "Правка заметки",
    title_task_desc: "Описание задачи",
    title_set_tag: "Задать тег",
    hint_set_tag: "введите тег (пусто=сброс)",
    hint_tag_existing: "есть: ",
    title_search: "Поиск",
    hint_search: "введите для фильтра~",
    delete_prompt: "удалить \"{}\"? y/N",
    delete_sched_prompt: "удалить запланированную \"{}\"? y/N",
    delete_note_prompt: "удалить эту заметку? y/N",
    delete_all_tasks: "удалить ВСЕ {} задач? y/N",
    delete_all_notes: "удалить ВСЕ {} заметок? y/N",
    delete_all_sched: "удалить ВСЕ {} запланированных задач? y/N",
    hint_cannot_undo: "!! ЭТО НЕЛЬЗЯ ОТМЕНИТЬ !!",
    title_schedule: "Расписание",
    title_reschedule: "Перенос",
    title_schedule_task: "Запланировать задачу",
    hint_schedule: "сейчас {} | напр. +2h | 09:00 | tomorrow 09:00",
    title_note_view: "ЗАМЕТКА",
    title_desc_view: "ОПИСАНИЕ",
    editor_help: " Enter:новая строка  Ctrl-G:сохранить  Esc:отмена ",
    viewer_help: " строка {0}-{1} из {2}   j/k,PgUp/Dn  Esc закрыть ",
    popup_help: " Enter:подтвердить   Esc:отмена ",
    sched_err_empty: "! введите время (Esc отменяет)",
    sched_err_parse: "! не удалось разобрать время",
    sched_err_past: "! это время уже прошло",
};

#[must_use]
pub fn text(language: Language) -> &'static UiText {
    match language {
        Language::English => &ENGLISH,
        Language::Russian => &RUSSIAN,
    }
}

// Панель настроек, меню из трёх пунктов (язык, тема, раскладка клавиш) с собственным циклом ввода.
pub fn popup_settings(app: &mut App) {
    let screen_rows = getmaxy(stdscr());
    let screen_cols = getmaxx(stdscr());
    let popup_width = if screen_cols < 60 {
        screen_cols - 4
    } else {
        56
    };
    let popup_height = 11;
    if popup_width < 30 || screen_rows < popup_height + 2 {
        return;
    }
    let popup_x = (screen_cols - popup_width) / 2;
    let popup_y = (screen_rows - popup_height) / 2;
    let settings_window = newwin(popup_height, popup_width, popup_y, popup_x);
    if settings_window.is_null() {
        return;
    }
    keypad(settings_window, true);
    curs_set(CURSOR_VISIBILITY::CURSOR_INVISIBLE);

    let mut selection = 0usize;
    loop {
        let strings = text(app.language);
        werase(settings_window);
        wattron(settings_window, COLOR_PAIR(C_BORDER) | A_BOLD);
        box_(settings_window, 0, 0);
        wattroff(settings_window, COLOR_PAIR(C_BORDER) | A_BOLD);
        wattron(settings_window, COLOR_PAIR(C_TOPBAR) | A_BOLD);
        let _ = mvwaddstr(
            settings_window,
            0,
            2,
            &format!(" {} ", strings.settings_title),
        );
        wattroff(settings_window, COLOR_PAIR(C_TOPBAR) | A_BOLD);

        let language_value = match app.language {
            Language::English => strings.settings_lang_en,
            Language::Russian => strings.settings_lang_ru,
        };
        draw_menu_row(
            settings_window,
            2,
            selection == 0,
            strings.settings_language,
            language_value,
            popup_width,
        );
        draw_menu_row(
            settings_window,
            4,
            selection == 1,
            strings.settings_theme,
            &app.theme_name,
            popup_width,
        );
        draw_menu_row(
            settings_window,
            6,
            selection == 2,
            strings.settings_keybindings,
            "",
            popup_width,
        );

        wattron(settings_window, A_DIM);
        let _ = mvwaddstr(settings_window, popup_height - 2, 2, strings.settings_hint);
        wattroff(settings_window, A_DIM);
        wrefresh(settings_window);

        let key_code = wgetch(settings_window);
        if key_code == ERR {
            continue;
        }
        match key_code {
            code if code == KEY_UP || code == 'k' as i32 => {
                selection = selection.saturating_sub(1);
            }
            code if code == KEY_DOWN || code == 'j' as i32 => {
                if selection + 1 < 3 {
                    selection += 1;
                }
            }
            code if code == KEY_LEFT => apply_setting(app, selection, -1),
            code if code == KEY_RIGHT
                || code == KEY_ENTER
                || code == '\n' as i32
                || code == '\r' as i32
                || code == ' ' as i32 =>
            {
                apply_setting(app, selection, 1);
            }
            code if code == 27 || code == 'q' as i32 => break,
            KEY_MOUSE => {
                let mut mouse_event: MEVENT = unsafe { zeroed() };
                while getmouse(&raw mut mouse_event) == OK {}
            }
            _ => {}
        }
    }

    delwin(settings_window);
    clearok(stdscr(), true);
    touchwin(stdscr());
    refresh();
}

fn draw_menu_row(window: WINDOW, row: i32, selected: bool, label: &str, value: &str, width: i32) {
    if selected {
        wattron(window, COLOR_PAIR(C_SEL) | A_BOLD);
        let _ = mvwaddstr(window, row, 1, &" ".repeat((width - 2).max(0) as usize));
    } else {
        wattron(window, COLOR_PAIR(C_PEND) | A_BOLD);
    }
    let _ = mvwaddstr(window, row, 3, label);
    wattron(
        window,
        COLOR_PAIR(if selected { C_SEL } else { C_HDR }) | A_BOLD,
    );
    let value_x = (width - value.chars().count() as i32 - 3).max(12);
    let _ = mvwaddstr(window, row, value_x, value);
    wattroff(window, COLOR_PAIR(C_SEL) | COLOR_PAIR(C_HDR) | A_BOLD);
}

// Меняет выбранный пункт: 0 — язык, 1 — тема, 2 — раскладка клавиш; сохраняет результат.
fn apply_setting(app: &mut App, selection: usize, direction: i32) {
    match selection {
        0 => {
            app.language = app.language.next();
            app.set_smsg(&format!(
                "{}{}",
                text(app.language).msg_language_prefix,
                language_name(app.language)
            ));
        }
        1 => {
            let theme_count = theme::THEMES.len();
            app.theme_idx =
                (app.theme_idx as i32 + theme_count as i32 + direction) as usize % theme_count;
            app.theme_name = theme::THEMES[app.theme_idx].name.to_string();
            theme::apply_theme(app.theme_idx);
            app.set_smsg(&format!(
                "{}{}",
                text(app.language).msg_theme_prefix,
                app.theme_name
            ));
        }
        _ => popup_keybindings(app),
    }
    storage::save(app);
}

#[must_use]
pub fn language_name(language: Language) -> &'static str {
    match language {
        Language::English => text(language).settings_lang_en,
        Language::Russian => text(language).settings_lang_ru,
    }
}

// Редактор раскладки клавиш: список из 22 действий с текущими клавишами,
// переназначение с подтверждением конфликта и полный сброс к умолчанию.
pub fn popup_keybindings(app: &mut App) {
    let screen_rows = getmaxy(stdscr());
    let screen_cols = getmaxx(stdscr());
    if screen_cols < 40 || screen_rows < 16 {
        return;
    }
    let popup_width = if screen_cols < 64 {
        screen_cols - 4
    } else {
        60
    };
    let popup_height = (screen_rows - 6).clamp(12, 26);
    let popup_x = (screen_cols - popup_width) / 2;
    let popup_y = (screen_rows - popup_height) / 2;
    let win = newwin(popup_height, popup_width, popup_y, popup_x);
    if win.is_null() {
        return;
    }
    keypad(win, true);
    curs_set(CURSOR_VISIBILITY::CURSOR_INVISIBLE);

    let mut bindings = keybinds::editable_bindings(&app.keys);
    let mut selection = 0usize;
    let mut scroll_top = 0usize;
    let mut capturing = false;
    let mut conflict: Option<(&'static str, i32)> = None;

    loop {
        let strings = text(app.language);
        let visible_rows = (popup_height - 4) as usize;
        if selection < scroll_top {
            scroll_top = selection;
        }
        if selection >= scroll_top + visible_rows {
            scroll_top = selection + 1 - visible_rows;
        }

        werase(win);
        wattron(win, COLOR_PAIR(C_BORDER) | A_BOLD);
        box_(win, 0, 0);
        wattroff(win, COLOR_PAIR(C_BORDER) | A_BOLD);
        wattron(win, COLOR_PAIR(C_TOPBAR) | A_BOLD);
        let _ = mvwaddstr(win, 0, 2, &format!(" {} ", strings.keys_title));
        wattroff(win, COLOR_PAIR(C_TOPBAR) | A_BOLD);

        for (row, (name, code)) in bindings
            .iter()
            .enumerate()
            .skip(scroll_top)
            .take(visible_rows)
        {
            let label = format!("{:<12} {}", *name, key_label(*code));
            let pair = if row == selection { C_SEL } else { C_PEND };
            wattron(win, COLOR_PAIR(pair) | A_BOLD);
            let _ = mvwaddstr(win, (row - scroll_top + 2) as i32, 2, &label);
            wattroff(win, COLOR_PAIR(pair) | A_BOLD);
        }

        let hint = match &conflict {
            Some((owner, _)) => strings.keys_conflict.replace("{action}", owner),
            None if capturing => strings.keys_capture.to_string(),
            None => strings.keys_hint.to_string(),
        };
        wattron(win, A_DIM);
        let _ = mvwaddstr(win, popup_height - 2, 2, &hint);
        wattroff(win, A_DIM);
        wrefresh(win);

        let key = wgetch(win);
        if key == ERR {
            continue;
        }
        if let Some((_, code)) = conflict {
            if key == 'y' as i32 || key == 'Y' as i32 {
                keybinds::rebind(&mut app.keys, bindings[selection].0, code);
                bindings = keybinds::editable_bindings(&app.keys);
                conflict = None;
                capturing = false;
            } else if key == 'n' as i32 || key == 'N' as i32 || key == 27 || key == 'q' as i32 {
                conflict = None;
                capturing = false;
            }
            continue;
        }
        if capturing {
            if key == 27 {
                capturing = false;
            } else {
                let name = bindings[selection].0;
                match binding_owner(&bindings, key, name) {
                    Some(owner) => conflict = Some((owner, key)),
                    None => {
                        keybinds::rebind(&mut app.keys, name, key);
                        bindings = keybinds::editable_bindings(&app.keys);
                        capturing = false;
                    }
                }
            }
            continue;
        }
        match key {
            code if code == KEY_UP || code == 'k' as i32 => {
                selection = selection.saturating_sub(1);
            }
            code if code == KEY_DOWN || code == 'j' as i32 => {
                if selection + 1 < bindings.len() {
                    selection += 1;
                }
            }
            code if code == '\n' as i32
                || code == '\r' as i32
                || code == ' ' as i32
                || code == KEY_ENTER =>
            {
                capturing = true;
            }
            code if code == 'r' as i32 => {
                keybinds::reset_to_default(&mut app.keys);
                bindings = keybinds::editable_bindings(&app.keys);
                selection = 0;
                scroll_top = 0;
                app.set_smsg(strings.keys_reset);
            }
            code if code == 27 || code == 'q' as i32 => break,
            KEY_MOUSE => {
                let mut mouse_event: MEVENT = unsafe { zeroed() };
                while getmouse(&raw mut mouse_event) == OK {}
            }
            _ => {}
        }
    }

    delwin(win);
    clearok(stdscr(), true);
    touchwin(stdscr());
    refresh();
}

// Ищет другое действие, уже использующее этот код (кроме редактируемого).
fn binding_owner(
    bindings: &[(&'static str, i32)],
    code: i32,
    skip: &'static str,
) -> Option<&'static str> {
    bindings
        .iter()
        .find(|(name, key)| *name != skip && *key == code)
        .map(|(name, _)| *name)
}

// Рисует код клавиши текстом для списка: печатаемый символ или имя специальной.
fn key_label(code: i32) -> String {
    match code {
        c if (33..127).contains(&c) => (c as u8 as char).to_string(),
        c if c == ' ' as i32 => "Space".to_string(),
        c if c == '\t' as i32 => "Tab".to_string(),
        c if c == '\n' as i32 || c == '\r' as i32 => "Enter".to_string(),
        27 => "Esc".to_string(),
        other => format!("<{other}>"),
    }
}
