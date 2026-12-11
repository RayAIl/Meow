// Метки времени и разбор времени расписания.

#![warn(clippy::all, clippy::pedantic)]

use crate::settings::{self, Language};
use chrono::{Local, NaiveDate, NaiveTime, TimeZone, Utc};

#[must_use]
pub fn now() -> i64 {
    Utc::now().timestamp()
}

fn local_dt(timestamp: i64) -> Option<chrono::DateTime<Local>> {
    Local.timestamp_opt(timestamp, 0).earliest()
}

// "25 Nov 09:00"; "-" для 0, "?" при ошибке.
// Примечание: %b/%a у chrono всегда английские (C strftime использовал локаль).
#[must_use]
pub fn fmt_ts(timestamp: i64) -> String {
    if timestamp == 0 {
        return "-".to_string();
    }
    match local_dt(timestamp) {
        Some(date_time) => date_time.format("%d %b %H:%M").to_string(),
        None => "?".to_string(),
    }
}

// Короткий обратный отсчёт до будущего момента: "2d 3h" / "3h 20m" / "45m".
#[must_use]
pub fn fmt_in(target_time: i64, now: i64) -> String {
    let mut remaining_seconds = (target_time - now).max(0);
    let days = remaining_seconds / 86400;
    remaining_seconds %= 86400;
    let hours = remaining_seconds / 3600;
    remaining_seconds %= 3600;
    let minutes = remaining_seconds / 60;
    if days > 0 {
        format!("{days}d {hours}h")
    } else if hours > 0 {
        format!("{hours}h {minutes}m")
    } else {
        format!("{minutes}m")
    }
}

// Разбираемая дата+время "2026-11-25 09:00" (для попапов расписания).
#[must_use]
pub fn fmt_ymd(timestamp: i64) -> String {
    match local_dt(timestamp) {
        Some(date_time) => date_time.format("%Y-%m-%d %H:%M").to_string(),
        None => "?".to_string(),
    }
}

// Подсказка попапа расписания с текущими датой+временем.
#[must_use]
pub fn sched_hint(now: i64, language: Language) -> String {
    settings::text(language)
        .hint_schedule
        .replace("{}", &fmt_ymd(now))
}

// Строгий префикс "YYYY-MM-DD" (10 байт), отвергает несуществующие даты.
fn parse_ymd_prefix(input: &str) -> Option<NaiveDate> {
    let bytes = input.as_bytes();
    if bytes.len() < 10 {
        return None;
    }
    if !(bytes[0..4].iter().all(u8::is_ascii_digit)
        && bytes[4] == b'-'
        && bytes[5..7].iter().all(u8::is_ascii_digit)
        && bytes[7] == b'-'
        && bytes[8..10].iter().all(u8::is_ascii_digit))
    {
        return None;
    }
    let year: i32 = input.get(0..4)?.parse().ok()?;
    let month: u32 = input.get(5..7)?.parse().ok()?;
    let day: u32 = input.get(8..10)?.parse().ok()?;
    NaiveDate::from_ymd_opt(year, month, day)
}

// Принимает: +30m +2h +3d +1w (комбинируются: "+1d 2h"),
//           HH:MM (сегодня, или завтра если уже прошло),
//           [today|tomorrow] HH:MM, YYYY-MM-DD [HH:MM].
// Возвращает None на всё остальное.
#[must_use]
pub fn parse_time_input(input: &str, now: i64) -> Option<i64> {
    let input = input.trim_start_matches([' ', '\t']);
    if input.is_empty() {
        return None;
    }

    // Относительные смещения: +N(m|h|d|w), токены комбинируются.
    if let Some(rest) = input.strip_prefix('+') {
        let mut total: i64 = 0;
        let mut remaining = rest;
        loop {
            let token = remaining.trim_start_matches([' ', '\t']);
            let token = token.strip_prefix('+').unwrap_or(token);
            let digit_end = token
                .find(|character: char| !character.is_ascii_digit())
                .unwrap_or(token.len());
            if digit_end == 0 {
                return None;
            }
            let amount: i64 = token[..digit_end].parse().ok()?;
            if amount <= 0 {
                return None;
            }
            let after_digits = &token[digit_end..];
            let unit = after_digits.chars().next()?;
            let multiplier: i64 = match unit.to_ascii_lowercase() {
                'm' => 60,
                'h' => 3600,
                'd' => 86400,
                'w' => 604800,
                _ => return None,
            };
            total = total.checked_add(amount.checked_mul(multiplier)?)?;
            remaining = after_digits[unit.len_utf8()..].trim_start_matches([' ', '\t']);
            if remaining.is_empty() {
                return now.checked_add(total);
            }
        }
    }

    let now_dt = local_dt(now)?;
    let mut base_date = now_dt.date_naive();
    let mut have_date = false;
    let mut remaining = input;

    if remaining
        .get(..5)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("today"))
    {
        remaining = &remaining[5..];
        have_date = true;
    } else if remaining
        .get(..8)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("tomorrow"))
    {
        remaining = &remaining[8..];
        base_date = base_date.succ_opt()?;
        have_date = true;
    } else if let Some(parsed_date) = parse_ymd_prefix(remaining) {
        base_date = parsed_date;
        have_date = true;
        remaining = &remaining[10..];
    }

    let remaining = remaining.trim_start_matches([' ', '\t']);
    let mut hours: u32 = 0;
    let mut minutes: u32 = 0;
    if !remaining.is_empty() {
        // Часть HH:MM (1-2 цифры каждая, как sscanf "%2d:%2d").
        let bytes = remaining.as_bytes();
        let mut byte_index = 0;
        while byte_index < bytes.len() && byte_index < 2 && bytes[byte_index].is_ascii_digit() {
            byte_index += 1;
        }
        if byte_index == 0 || byte_index >= bytes.len() || bytes[byte_index] != b':' {
            return None;
        }
        hours = remaining[..byte_index].parse().ok()?;
        byte_index += 1;
        let minute_start = byte_index;
        while byte_index < bytes.len()
            && byte_index - minute_start < 2
            && bytes[byte_index].is_ascii_digit()
        {
            byte_index += 1;
        }
        if byte_index == minute_start {
            return None;
        }
        minutes = remaining[minute_start..byte_index].parse().ok()?;
        let tail = remaining[byte_index..].trim_start_matches([' ', '\t']);
        if !tail.is_empty() {
            return None; // мусор в хвосте
        }
    }
    if hours > 23 || minutes > 59 {
        return None;
    }
    let time = NaiveTime::from_hms_opt(hours, minutes, 0)?;

    let mut date = base_date;
    if !have_date {
        // Голый HH:MM в прошлом -> завтра.
        let date_time = Local.from_local_datetime(&date.and_time(time)).earliest()?;
        if date_time.timestamp() <= now {
            date = date.succ_opt()?;
        }
    }
    let date_time = Local.from_local_datetime(&date.and_time(time)).earliest()?;
    Some(date_time.timestamp())
}
