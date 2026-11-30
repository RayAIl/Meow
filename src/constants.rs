// Limits, layout breakpoints and color-pair ids (from meowdo.c).

pub const MAX_TODOS: usize = 1024;
pub const MAX_LINE: usize = 256;
pub const MAX_TAG: usize = 32;
pub const MAX_UTAGS: usize = 64;
pub const LIST_Y0: i32 = 4;
pub const BC_H: usize = 10;
pub const MAX_DESC: usize = 4096;
pub const MAX_NOTE: usize = 4096;
pub const MAX_NOTES: usize = 512;

// multiline editor limits (chars per line x lines)
pub const ML_LINES: usize = 8;
pub const ML_COLS: usize = 64;

// layout breakpoints
pub const MIN_COLS_FULL: i32 = 80; // below this: hide right pane
pub const MIN_COLS_COMPACT: i32 = 20; // below this: too small overlay
pub const MIN_ROWS: i32 = 8; // below this: too small overlay

// color pairs
pub const C_BORDER: i16 = 1;
pub const C_TOPBAR: i16 = 2;
pub const C_SEL: i16 = 3;
pub const C_DONE: i16 = 4;
pub const C_PEND: i16 = 5;
pub const C_BONGO: i16 = 6;
pub const C_SBAR: i16 = 7;
pub const C_HDR: i16 = 8;
pub const C_GREEN: i16 = 9;
pub const C_PIN: i16 = 10;
pub const C_TAG1: i16 = 11;
pub const C_TAG2: i16 = 12;
pub const C_TAG3: i16 = 13;
pub const C_TAG4: i16 = 14;
pub const C_SEARCH: i16 = 15;
pub const C_BEAT: i16 = 16;
pub const C_TITLE: i16 = 17;
pub const C_TAG5: i16 = 20;
pub const C_TAG6: i16 = 21;
pub const C_TAG7: i16 = 22;
pub const C_TAG8: i16 = 23;
