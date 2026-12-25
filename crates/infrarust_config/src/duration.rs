//! Human-readable durations such as `30s`, `2h 30m` or `1y`, and their serde support.
//!
//! Use `#[serde(with = "crate::duration")]` on a [`Duration`] and
//! `#[serde(with = "crate::duration::option")]` on an `Option<Duration>`.

use std::fmt;
use std::time::Duration;

use serde::{Deserialize, Deserializer, Serializer};

const NANOS_PER_SEC: u128 = 1_000_000_000;
const MINUTE: u64 = 60;
const HOUR: u64 = 60 * MINUTE;
const DAY: u64 = 24 * HOUR;
const WEEK: u64 = 7 * DAY;
/// 30.44 days.
const MONTH: u64 = 2_630_016;
/// 365.25 days.
const YEAR: u64 = 31_557_600;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum ParseDurationError {
    #[error("value was empty")]
    Empty,
    #[error("expected a number at {0:?}")]
    NumberExpected(String),
    #[error("time unit needed, for example {0}sec or {0}ms")]
    MissingUnit(String),
    #[error(
        "unknown time unit {0:?}, supported units: ns, us/µs, ms, sec, min, hours, days, \
         weeks, months, years (and few variations)"
    )]
    UnknownUnit(String),
    #[error("number is too large or more precise than 1ns")]
    OutOfRange,
}

/// Parses a sum of `<number><unit>` terms, spaces being optional.
///
/// A month is 30.44 days and a year 365.25 days. `M` is a month, `m` a minute.
pub fn parse_duration(input: &str) -> Result<Duration, ParseDurationError> {
    if input == "0" {
        return Ok(Duration::ZERO);
    }
    let mut rest = input.trim();
    if rest.is_empty() {
        return Err(ParseDurationError::Empty);
    }

    let mut total = Duration::ZERO;
    while !rest.is_empty() {
        let (number, tail) = split_while(rest, |c| {
            c.is_ascii_digit() || c == '.' || c.is_whitespace()
        });
        let (unit, tail) = split_while(tail, char::is_alphabetic);
        total = total
            .checked_add(parse_term(number, unit, rest)?)
            .ok_or(ParseDurationError::OutOfRange)?;
        rest = tail.trim_start();
    }
    Ok(total)
}

fn split_while(s: &str, matches: impl Fn(char) -> bool) -> (&str, &str) {
    s.split_at(s.find(|c| !matches(c)).unwrap_or(s.len()))
}

fn parse_term(number: &str, unit: &str, rest: &str) -> Result<Duration, ParseDurationError> {
    let number: String = number.split_whitespace().collect();
    let (whole, fraction) = number.split_once('.').unwrap_or((&number, "0"));
    let is_digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    if !is_digits(whole) || !is_digits(fraction) {
        return Err(ParseDurationError::NumberExpected(rest.to_owned()));
    }
    if unit.is_empty() {
        return Err(ParseDurationError::MissingUnit(number));
    }
    let unit = unit_nanos(unit).ok_or_else(|| ParseDurationError::UnknownUnit(unit.to_owned()))?;

    term_nanos(whole, fraction, unit)
        .and_then(|nanos| {
            let secs = u64::try_from(nanos / NANOS_PER_SEC).ok()?;
            let subsec = u32::try_from(nanos % NANOS_PER_SEC).ok()?;
            Some(Duration::new(secs, subsec))
        })
        .ok_or(ParseDurationError::OutOfRange)
}

fn term_nanos(whole: &str, fraction: &str, unit: u128) -> Option<u128> {
    let whole = u128::from(whole.parse::<u64>().ok()?) * unit;
    let scale = 10u128.checked_pow(u32::try_from(fraction.len()).ok()?)?;
    let fraction = u128::from(fraction.parse::<u64>().ok()?) * unit;
    fraction
        .is_multiple_of(scale)
        .then(|| whole + fraction / scale)
}

fn unit_nanos(unit: &str) -> Option<u128> {
    let secs = match unit {
        "nanos" | "nsec" | "ns" => return Some(1),
        "usec" | "us" | "µs" => return Some(1_000),
        "millis" | "msec" | "ms" => return Some(1_000_000),
        "seconds" | "second" | "secs" | "sec" | "s" => 1,
        "minutes" | "minute" | "mins" | "min" | "m" => MINUTE,
        "hours" | "hour" | "hrs" | "hr" | "h" => HOUR,
        "days" | "day" | "d" => DAY,
        "weeks" | "week" | "wks" | "wk" | "w" => WEEK,
        "months" | "month" | "M" => MONTH,
        "years" | "year" | "yrs" | "yr" | "y" => YEAR,
        _ => return None,
    };
    Some(u128::from(secs) * NANOS_PER_SEC)
}

/// Displays a duration in the form [`parse_duration`] reads, such as `1day 2h 30m`.
#[must_use]
pub const fn format_duration(duration: Duration) -> FormattedDuration {
    FormattedDuration(duration)
}

#[derive(Debug, Clone, Copy)]
pub struct FormattedDuration(Duration);

impl fmt::Display for FormattedDuration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.0.is_zero() {
            return f.write_str("0s");
        }
        let secs = self.0.as_secs();
        let in_year = secs % YEAR;
        let in_month = in_year % MONTH;
        let nanos = u64::from(self.0.subsec_nanos());
        let terms = [
            (secs / YEAR, "year", "years"),
            (in_year / MONTH, "month", "months"),
            (in_month / DAY, "day", "days"),
            (in_month % DAY / HOUR, "h", "h"),
            (in_month % HOUR / MINUTE, "m", "m"),
            (in_month % MINUTE, "s", "s"),
            (nanos / 1_000_000, "ms", "ms"),
            (nanos / 1_000 % 1_000, "us", "us"),
            (nanos % 1_000, "ns", "ns"),
        ];

        let mut separator = "";
        for (value, singular, plural) in terms.into_iter().filter(|(value, ..)| *value > 0) {
            let unit = if value == 1 { singular } else { plural };
            write!(f, "{separator}{value}{unit}")?;
            separator = " ";
        }
        Ok(())
    }
}

pub fn serialize<S: Serializer>(duration: &Duration, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.collect_str(&format_duration(*duration))
}

pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Duration, D::Error> {
    from_text(&String::deserialize(deserializer)?)
}

fn from_text<E: serde::de::Error>(text: &str) -> Result<Duration, E> {
    parse_duration(text).map_err(|e| E::custom(format_args!("invalid duration {text:?}: {e}")))
}

pub mod option {
    use super::{Deserialize, Deserializer, Duration, Serializer, from_text};

    pub fn serialize<S: Serializer>(
        duration: &Option<Duration>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        match duration {
            Some(duration) => super::serialize(duration, serializer),
            None => serializer.serialize_none(),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<Duration>, D::Error> {
        Option::<String>::deserialize(deserializer)?
            .map(|text| from_text(&text))
            .transpose()
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn parses_every_documented_form() {
        for (input, expected) in [
            ("0", Duration::ZERO),
            ("0s", Duration::ZERO),
            ("500ms", Duration::from_millis(500)),
            ("7µs 3ns", Duration::from_nanos(7_003)),
            ("4.2s", Duration::from_millis(4_200)),
            ("1.5 hours", Duration::from_secs(5_400)),
            ("2m30s", Duration::from_secs(150)),
            (" 2h 37min ", Duration::from_secs(9_420)),
            ("30s 1h", Duration::from_secs(3_630)),
            ("7d", Duration::from_secs(7 * DAY)),
            ("2w", Duration::from_secs(14 * DAY)),
            ("1m", Duration::from_secs(MINUTE)),
            ("1M", Duration::from_secs(MONTH)),
            ("1y", Duration::from_secs(YEAR)),
        ] {
            assert_eq!(parse_duration(input), Ok(expected), "{input:?}");
        }
    }

    #[test]
    fn refuses_malformed_input() {
        use ParseDurationError::{Empty, MissingUnit, NumberExpected, OutOfRange, UnknownUnit};
        for (input, expected) in [
            ("", Empty),
            ("  ", Empty),
            ("5", MissingUnit("5".into())),
            ("soon", NumberExpected("soon".into())),
            ("-5s", NumberExpected("-5s".into())),
            ("5s, 3m", NumberExpected(", 3m".into())),
            ("1.s", NumberExpected("1.s".into())),
            ("1.2.3s", NumberExpected("1.2.3s".into())),
            ("5parsecs", UnknownUnit("parsecs".into())),
            ("0.5ns", OutOfRange),
            ("99999999999999999999s", OutOfRange),
            ("18446744073709551615y", OutOfRange),
            ("18446744073709551615s 1s", OutOfRange),
        ] {
            assert_eq!(parse_duration(input), Err(expected), "{input:?}");
        }
    }

    #[test]
    fn formatted_durations_parse_back() {
        for (duration, text) in [
            (Duration::ZERO, "0s"),
            (Duration::from_millis(1_500), "1s 500ms"),
            (Duration::from_secs(9_420), "2h 37m"),
            (Duration::from_secs(DAY), "1day"),
            (Duration::from_secs(7 * DAY), "7days"),
            (
                Duration::new(2 * YEAR + MONTH + DAY + 1, 1_002_003),
                "2years 1month 1day 1s 1ms 2us 3ns",
            ),
        ] {
            assert_eq!(format_duration(duration).to_string(), text);
            assert_eq!(parse_duration(text), Ok(duration));
        }
    }
}
