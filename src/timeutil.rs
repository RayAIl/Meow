// Timestamps and schedule-time parsing (port of the C time helpers).

use chrono::{Local, NaiveDate, NaiveTime, TimeZone, Utc};

pub fn now() -> i64 {
    Utc::now().timestamp()
}

fn local_dt(ts: i64) -> Option<chrono::DateTime<Local>> {
    Local.timestamp_opt(ts, 0).earliest()
}

// "25 Nov 09:00"; "-" for 0, "?" on failure.
// Note: chrono's %b/%a are always English (C strftime used the locale).
pub fn fmt_ts(ts: i64) -> String {
    if ts == 0 {
        return "-".to_string();
    }
    match local_dt(ts) {
        Some(dt) => dt.format("%d %b %H:%M").to_string(),
        None => "?".to_string(),
    }
}

// short countdown until a future time: "2d 3h" / "3h 20m" / "45m"
pub fn fmt_in(when: i64, now: i64) -> String {
    let mut d = (when - now).max(0);
    let days = d / 86400;
    d %= 86400;
    let h = d / 3600;
    d %= 3600;
    let m = d / 60;
    if days > 0 {
        format!("{days}d {h}h")
    } else if h > 0 {
        format!("{h}h {m}m")
    } else {
        format!("{m}m")
    }
}

// parseable date+time, "2026-11-25 09:00" (used for schedule popups)
pub fn fmt_ymd(ts: i64) -> String {
    match local_dt(ts) {
        Some(dt) => dt.format("%Y-%m-%d %H:%M").to_string(),
        None => "?".to_string(),
    }
}

// schedule popup hint showing the current date+time
pub fn sched_hint(now: i64) -> String {
    format!("now {} | e.g. +2h | 09:00 | tomorrow 09:00", fmt_ymd(now))
}

// strict "YYYY-MM-DD" prefix (10 bytes), rejects non-existent dates
fn parse_ymd_prefix(p: &str) -> Option<NaiveDate> {
    let b = p.as_bytes();
    if b.len() < 10 {
        return None;
    }
    if !(b[0..4].iter().all(u8::is_ascii_digit)
        && b[4] == b'-'
        && b[5..7].iter().all(u8::is_ascii_digit)
        && b[7] == b'-'
        && b[8..10].iter().all(u8::is_ascii_digit))
    {
        return None;
    }
    let y: i32 = p.get(0..4)?.parse().ok()?;
    let mo: u32 = p.get(5..7)?.parse().ok()?;
    let dd: u32 = p.get(8..10)?.parse().ok()?;
    NaiveDate::from_ymd_opt(y, mo, dd)
}

// accepts:  +30m  +2h  +3d  +1w   (combinable: "+1d 2h")
//           HH:MM                 (today, or tomorrow if already past)
//           [today|tomorrow] HH:MM
//           YYYY-MM-DD [HH:MM]
// returns None on anything else.
pub fn parse_time_input(s: &str, now: i64) -> Option<i64> {
    let s = s.trim_start_matches([' ', '\t']);
    if s.is_empty() {
        return None;
    }

    // relative offsets: +N(m|h|d|w), tokens combinable
    if let Some(rest) = s.strip_prefix('+') {
        let mut total: i64 = 0;
        let mut p = rest;
        loop {
            let t = p.trim_start_matches([' ', '\t']);
            let (neg, t) = match t.strip_prefix('-') {
                Some(r) => (true, r),
                None => (false, t.strip_prefix('+').unwrap_or(t)),
            };
            let dend = t.find(|c: char| !c.is_ascii_digit()).unwrap_or(t.len());
            if dend == 0 {
                return None;
            }
            let n: i64 = t[..dend].parse().ok()?;
            let n = if neg { -n } else { n };
            if n <= 0 {
                return None;
            }
            let after = &t[dend..];
            let unit = after.chars().next()?;
            let mult: i64 = match unit.to_ascii_lowercase() {
                'm' => 60,
                'h' => 3600,
                'd' => 86400,
                'w' => 604800,
                _ => return None,
            };
            total = total.checked_add(n.checked_mul(mult)?)?;
            p = after[unit.len_utf8()..].trim_start_matches([' ', '\t']);
            if p.is_empty() {
                return now.checked_add(total);
            }
        }
    }

    let now_dt = local_dt(now)?;
    let mut base_date = now_dt.date_naive();
    let mut have_date = false;
    let mut p = s;

    if p.get(..5).is_some_and(|x| x.eq_ignore_ascii_case("today")) {
        p = &p[5..];
        have_date = true;
    } else if p
        .get(..8)
        .is_some_and(|x| x.eq_ignore_ascii_case("tomorrow"))
    {
        p = &p[8..];
        base_date = base_date.succ_opt()?;
        have_date = true;
    } else if let Some(d) = parse_ymd_prefix(p) {
        base_date = d;
        have_date = true;
        p = &p[10..];
    }

    let p = p.trim_start_matches([' ', '\t']);
    let mut hh: u32 = 0;
    let mut mm: u32 = 0;
    if !p.is_empty() {
        // HH:MM part (1-2 digits each, like sscanf "%2d:%2d")
        let b = p.as_bytes();
        let mut i = 0;
        while i < b.len() && i < 2 && b[i].is_ascii_digit() {
            i += 1;
        }
        if i == 0 || i >= b.len() || b[i] != b':' {
            return None;
        }
        hh = p[..i].parse().ok()?;
        i += 1;
        let mstart = i;
        while i < b.len() && i - mstart < 2 && b[i].is_ascii_digit() {
            i += 1;
        }
        if i == mstart {
            return None;
        }
        mm = p[mstart..i].parse().ok()?;
        let tail = p[i..].trim_start_matches([' ', '\t']);
        if !tail.is_empty() {
            return None; // trailing junk
        }
    }
    if hh > 23 || mm > 59 {
        return None;
    }
    let time = NaiveTime::from_hms_opt(hh, mm, 0)?;

    let mut date = base_date;
    if !have_date {
        // bare HH:MM in the past -> tomorrow
        let dt = Local.from_local_datetime(&date.and_time(time)).earliest()?;
        if dt.timestamp() <= now {
            date = date.succ_opt()?;
        }
    }
    let dt = Local.from_local_datetime(&date.and_time(time)).earliest()?;
    Some(dt.timestamp())
}
