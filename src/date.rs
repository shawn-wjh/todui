//! Smart, dependency-light parsing of human due-date input.
//!
//! Understands things like `today`, `tmw`, `fri`, `next fri`, `next week fri`,
//! `in 3 days`, `2w`, `22 jun`, `jun 22 2027`, `22/06`, `2026-06-22` and a bare
//! day-of-month like `22`.

use chrono::{Datelike, Duration, NaiveDate};

const MONTHS: [&str; 12] = [
    "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
];

/// Map a token to a weekday index (0 = Monday .. 6 = Sunday).
fn weekday_from(tok: &str) -> Option<i64> {
    Some(match tok {
        "mon" | "monday" => 0,
        "tue" | "tues" | "tuesday" => 1,
        "wed" | "weds" | "wednesday" => 2,
        "thu" | "thur" | "thurs" | "thursday" => 3,
        "fri" | "friday" => 4,
        "sat" | "saturday" => 5,
        "sun" | "sunday" => 6,
        _ => return None,
    })
}

/// Map a (possibly long) month name to 1..=12.
fn month_from(tok: &str) -> Option<u32> {
    if tok.len() < 3 {
        return None;
    }
    MONTHS
        .iter()
        .position(|m| tok.starts_with(m))
        .map(|i| i as u32 + 1)
}

/// The next date with the given weekday. If `allow_today` is false the result
/// is always strictly in the future.
fn coming_weekday(today: NaiveDate, target: i64, allow_today: bool) -> NaiveDate {
    let cur = today.weekday().num_days_from_monday() as i64;
    let mut diff = (target - cur).rem_euclid(7);
    if diff == 0 && !allow_today {
        diff = 7;
    }
    today + Duration::days(diff)
}

/// Build a date from day + month, picking the year so the date is not in the
/// past (unless an explicit year is given).
fn resolve_ymd(day: u32, month: u32, today: NaiveDate, year: Option<i32>) -> Option<NaiveDate> {
    if let Some(mut y) = year {
        if y < 100 {
            y += 2000;
        }
        return NaiveDate::from_ymd_opt(y, month, day);
    }
    let candidate = NaiveDate::from_ymd_opt(today.year(), month, day)?;
    if candidate < today {
        NaiveDate::from_ymd_opt(today.year() + 1, month, day)
    } else {
        Some(candidate)
    }
}

/// Parse a "in N units" / "Nd" style relative offset.
fn parse_offset(s: &str, today: NaiveDate) -> Option<NaiveDate> {
    let s = s.strip_prefix("in ").unwrap_or(s).trim();
    // split leading digits from trailing unit
    let split = s.find(|c: char| !c.is_ascii_digit())?;
    if split == 0 {
        return None;
    }
    let n: i64 = s[..split].parse().ok()?;
    let unit = s[split..].trim();
    match unit {
        "d" | "day" | "days" => Some(today + Duration::days(n)),
        "w" | "wk" | "wks" | "week" | "weeks" => Some(today + Duration::weeks(n)),
        "m" | "mo" | "mon" | "month" | "months" => {
            let total = today.month0() as i64 + n;
            let year = today.year() + (total / 12) as i32;
            let month = (total % 12) as u32 + 1;
            // clamp day to month length
            let mut day = today.day();
            while NaiveDate::from_ymd_opt(year, month, day).is_none() && day > 28 {
                day -= 1;
            }
            NaiveDate::from_ymd_opt(year, month, day)
        }
        _ => None,
    }
}

/// Parse a user-typed due date.
///
/// Returns `Ok(None)` for empty input (meaning "clear the due date"),
/// `Ok(Some(date))` on success, and `Err(message)` when it cannot be parsed.
pub fn parse_due(input: &str, today: NaiveDate) -> Result<Option<NaiveDate>, String> {
    let s = input.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
    if s.is_empty() {
        return Ok(None);
    }

    let ok = |d: NaiveDate| Ok(Some(d));

    match s.as_str() {
        "today" | "tod" | "tdy" | "now" => return ok(today),
        "tomorrow" | "tomorow" | "tmrw" | "tmw" | "tmr" | "tom" | "tomo" => {
            return ok(today + Duration::days(1))
        }
        "yesterday" | "yest" | "yda" | "yd" => return ok(today - Duration::days(1)),
        _ => {}
    }

    // in N days / weeks / months  (or "3d", "2w", "1mo")
    if let Some(d) = parse_offset(&s, today) {
        return ok(d);
    }

    let words: Vec<&str> = s.split(' ').collect();
    let next_monday = today + Duration::days(7 - today.weekday().num_days_from_monday() as i64);

    // "next week [weekday]"
    if words.first() == Some(&"next") && words.get(1) == Some(&"week") {
        match words.get(2) {
            None => return ok(next_monday),
            Some(w) => {
                if let Some(wd) = weekday_from(w) {
                    return ok(next_monday + Duration::days(wd));
                }
                return Err(format!("unknown weekday: {w}"));
            }
        }
    }

    // "next <weekday>" -> the same weekday in next calendar week
    if words.len() == 2 && words[0] == "next" {
        if let Some(wd) = weekday_from(words[1]) {
            return ok(next_monday + Duration::days(wd));
        }
    }

    // bare weekday
    if words.len() == 1 {
        if let Some(wd) = weekday_from(words[0]) {
            return ok(coming_weekday(today, wd, true));
        }
    }

    // ISO yyyy-mm-dd
    if let Ok(d) = NaiveDate::parse_from_str(&s, "%Y-%m-%d") {
        return ok(d);
    }

    // "D month [year]" or "month D [year]"
    if words.len() == 2 || words.len() == 3 {
        let year = words.get(2).and_then(|w| w.parse::<i32>().ok());
        if let (Ok(day), Some(month)) = (words[0].trim_end_matches(|c: char| !c.is_ascii_digit()).parse::<u32>(), month_from(words[1])) {
            if let Some(d) = resolve_ymd(day, month, today, year) {
                return ok(d);
            }
        }
        if let (Some(month), Ok(day)) = (month_from(words[0]), words[1].parse::<u32>()) {
            if let Some(d) = resolve_ymd(day, month, today, year) {
                return ok(d);
            }
        }
    }

    // dd/mm[/yy]  dd-mm  dd.mm  (day first)
    if words.len() == 1 {
        let parts: Vec<&str> = words[0].split(['/', '.', '-']).collect();
        if parts.len() >= 2 && parts.len() <= 3 {
            if let (Ok(day), Ok(month)) = (parts[0].parse::<u32>(), parts[1].parse::<u32>()) {
                let year = parts.get(2).and_then(|p| p.parse::<i32>().ok());
                if let Some(d) = resolve_ymd(day, month, today, year) {
                    return ok(d);
                }
            }
        }
    }

    // bare day-of-month
    if words.len() == 1 {
        let digits = words[0].trim_end_matches(|c: char| !c.is_ascii_digit());
        if let Ok(day) = digits.parse::<u32>() {
            if (1..=31).contains(&day) {
                if day >= today.day() {
                    if let Some(d) = resolve_ymd(day, today.month(), today, Some(today.year())) {
                        return ok(d);
                    }
                }
                // roll to next month
                let (year, month) = if today.month() == 12 {
                    (today.year() + 1, 1)
                } else {
                    (today.year(), today.month() + 1)
                };
                if let Some(d) = NaiveDate::from_ymd_opt(year, month, day) {
                    return ok(d);
                }
            }
        }
    }

    Err(format!("can't read date: \"{input}\""))
}

/// A compact relative description of a due date for display.
pub fn humanize(due: NaiveDate, today: NaiveDate) -> String {
    let delta = (due - today).num_days();
    match delta {
        d if d < 0 => format!("{}d overdue", -d),
        0 => "today".into(),
        1 => "tmw".into(),
        2..=6 => due.format("%a").to_string(),
        _ if due.year() == today.year() => due.format("%-d %b").to_string(),
        _ => due.format("%-d %b %y").to_string(),
    }
}

/// A compact relative description of a date in the past (added / completed).
pub fn humanize_past(date: NaiveDate, today: NaiveDate) -> String {
    let delta = (today - date).num_days();
    match delta {
        d if d <= 0 => "today".into(),
        1 => "yesterday".into(),
        2..=6 => format!("{delta}d ago"),
        _ if date.year() == today.year() => date.format("%-d %b").to_string(),
        _ => date.format("%-d %b %y").to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    // Reference "today" is Monday 2026-06-15.
    fn today() -> NaiveDate {
        d(2026, 6, 15)
    }

    fn p(s: &str) -> NaiveDate {
        parse_due(s, today()).unwrap().unwrap()
    }

    #[test]
    fn relative_words() {
        assert_eq!(p("today"), d(2026, 6, 15));
        assert_eq!(p("tmw"), d(2026, 6, 16));
        assert_eq!(p("tomorrow"), d(2026, 6, 16));
    }

    #[test]
    fn weekdays() {
        // Monday 15th -> coming Friday is the 19th.
        assert_eq!(p("fri"), d(2026, 6, 19));
        assert_eq!(p("friday"), d(2026, 6, 19));
        // next friday -> Friday of the following calendar week.
        assert_eq!(p("next fri"), d(2026, 6, 26));
        assert_eq!(p("next week fri"), d(2026, 6, 26));
        assert_eq!(p("next week"), d(2026, 6, 22)); // Monday of next week
    }

    #[test]
    fn offsets() {
        assert_eq!(p("in 3 days"), d(2026, 6, 18));
        assert_eq!(p("3d"), d(2026, 6, 18));
        assert_eq!(p("2w"), d(2026, 6, 29));
        assert_eq!(p("in 1 month"), d(2026, 7, 15));
    }

    #[test]
    fn calendar_dates() {
        assert_eq!(p("22 jun"), d(2026, 6, 22));
        assert_eq!(p("jun 22"), d(2026, 6, 22));
        assert_eq!(p("22 june 2027"), d(2027, 6, 22));
        assert_eq!(p("2026-06-22"), d(2026, 6, 22));
        assert_eq!(p("22/06"), d(2026, 6, 22));
        // A month already past this year rolls to next year.
        assert_eq!(p("5 jan"), d(2027, 1, 5));
    }

    #[test]
    fn bare_day() {
        assert_eq!(p("22"), d(2026, 6, 22));
        assert_eq!(p("5"), d(2026, 7, 5)); // already past the 15th
    }

    #[test]
    fn empty_clears() {
        assert_eq!(parse_due("", today()).unwrap(), None);
        assert_eq!(parse_due("   ", today()).unwrap(), None);
    }

    #[test]
    fn errors() {
        assert!(parse_due("wat", today()).is_err());
    }

    #[test]
    fn humanize_basic() {
        assert_eq!(humanize(d(2026, 6, 15), today()), "today");
        assert_eq!(humanize(d(2026, 6, 16), today()), "tmw");
        assert_eq!(humanize(d(2026, 6, 13), today()), "2d overdue");
    }
}
