//! Formatting helpers used by the file components.
//!
//! These are the small, locale-independent pieces of `ely-core`'s typography
//! formatters that the file views need: byte sizes, durations and relative
//! times. They stay inside `files` so the file components do not depend on an
//! application's formatting layer.

use std::sync::OnceLock;

use jiff::{Timestamp, fmt::strtime, tz::TimeZone};

/// How long a span of seconds reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DurationStyle {
    /// `1h 23m`, `4m 5s`.
    Compact,
}

/// `seconds` written in `style`.
pub(crate) fn duration(seconds: u64, style: DurationStyle) -> String {
    let (days, hours, minutes, secs) = (
        seconds / 86_400,
        seconds / 3_600,
        seconds / 60 % 60,
        seconds % 60,
    );
    match style {
        DurationStyle::Compact if days > 0 => format!("{days}d {}h", hours % 24),
        DurationStyle::Compact if hours > 0 => format!("{hours}h {minutes}m"),
        DurationStyle::Compact if minutes > 0 => format!("{minutes}m {secs}s"),
        DurationStyle::Compact => format!("{secs}s"),
    }
}

/// Decimal units (KB = 1000) or binary (KiB = 1024).
pub(crate) fn file_size(bytes: u64, binary: bool) -> String {
    let (base, units) = if binary {
        (1024.0, ["B", "KiB", "MiB", "GiB", "TiB", "PiB"])
    } else {
        (1000.0, ["B", "KB", "MB", "GB", "TB", "PB"])
    };
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= base && unit < units.len() - 1 {
        value /= base;
        unit += 1;
    }
    if unit == 0 {
        return format!("{bytes} B");
    }
    let decimals = if value < 10.0 { 1 } else { 0 };
    let shown = format!("{value:.decimals$}");
    if shown.parse::<f64>().is_ok_and(|rounded| rounded >= base) && unit < units.len() - 1 {
        return format!("1.0 {}", units[unit + 1]);
    }
    format!("{shown} {}", units[unit])
}

/// "just now", "3 minutes ago", "in 2 days".
pub(crate) fn relative(then: Timestamp, now: Timestamp) -> String {
    let Some((count, unit, future)) = span(then, now) else {
        return "just now".to_string();
    };
    let word = if count == 1 {
        unit.to_string()
    } else {
        unit_dual(unit)
    };
    let label = format!("{count} {word}");
    if future {
        format!("in {label}")
    } else {
        format!("{label} ago")
    }
}

fn unit_dual(unit: &str) -> String {
    format!("{unit}s")
}

/// The rounded distance: count, unit, and whether ahead; none under 45 s.
fn span(then: Timestamp, now: Timestamp) -> Option<(u64, &'static str, bool)> {
    let delta = now.as_second() - then.as_second();
    let seconds = delta.unsigned_abs();
    if seconds < 45 {
        return None;
    }
    let round = |unit: u64| (seconds + unit / 2) / unit;
    let (count, unit) = match seconds {
        s if s < 90 => (1, "minute"),
        s if s < 45 * 60 => (round(60), "minute"),
        s if s < 90 * 60 => (1, "hour"),
        s if s < 22 * 3_600 => (round(3_600), "hour"),
        s if s < 36 * 3_600 => (1, "day"),
        s if s < 26 * 86_400 => (round(86_400), "day"),
        s if s < 45 * 86_400 => (1, "month"),
        s if s < 320 * 86_400 => (round(30 * 86_400), "month"),
        s if s < 548 * 86_400 => (1, "year"),
        _ => (round(365 * 86_400), "year"),
    };
    Some((count, unit, delta < 0))
}

static FROZEN: OnceLock<Timestamp> = OnceLock::new();

/// The current moment.
pub(crate) fn now() -> Timestamp {
    FROZEN.get().copied().unwrap_or_else(Timestamp::now)
}

/// The system's zone; an unknown one reads as jiff's unknown zone.
pub(crate) fn system_zone(user: &str) -> TimeZone {
    TimeZone::try_system().unwrap_or_else(|error| {
        log::error!("{user}: the system time zone is unknown ({error}); times show in UTC");
        TimeZone::unknown()
    })
}

/// strftime in `zone`; the unknown zone says UTC.
pub(crate) fn datetime(
    at: Timestamp,
    zone: &TimeZone,
    pattern: &str,
) -> Result<String, jiff::Error> {
    let text = strtime::format(pattern, &at.to_zoned_datetime(zone.clone()))?;
    Ok(match zone.is_unknown() && !text.contains("UTC") {
        true => format!("{text} UTC"),
        false => text,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_size_picks_units_and_carries() {
        assert_eq!(file_size(512, false), "512 B");
        assert_eq!(file_size(1536, false), "1.5 KB");
        assert_eq!(file_size(15_360, false), "15 KB");
        assert_eq!(file_size(999_999, false), "1.0 MB");
        assert_eq!(file_size(1536, true), "1.5 KiB");
    }

    #[test]
    fn duration_in_compact_style() {
        assert_eq!(duration(5_025, DurationStyle::Compact), "1h 23m");
        assert_eq!(duration(245, DurationStyle::Compact), "4m 5s");
        assert_eq!(duration(183_600, DurationStyle::Compact), "2d 3h");
        assert_eq!(duration(12, DurationStyle::Compact), "12s");
    }

    #[test]
    fn relative_reads_both_directions() {
        let now = Timestamp::from_second(1_000_000_000).unwrap();
        let ago = |s: i64| relative(Timestamp::from_second(1_000_000_000 - s).unwrap(), now);
        assert_eq!(ago(10), "just now");
        assert_eq!(ago(60), "1 minute ago");
        assert_eq!(ago(7_200), "2 hours ago");
        assert_eq!(ago(-120), "in 2 minutes");
    }
}
