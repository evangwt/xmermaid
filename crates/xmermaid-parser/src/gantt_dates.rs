use crate::gantt_validation::{valid_civil_date, valid_unix_ms, DAY_MS};

#[derive(Clone, Copy)]
enum Field {
    Year,
    Month,
    Day,
}

impl Field {
    fn token(input: &[u8]) -> Option<(Self, &[u8])> {
        [
            (b"YYYY".as_slice(), Self::Year),
            (b"MM".as_slice(), Self::Month),
            (b"DD".as_slice(), Self::Day),
        ]
        .into_iter()
        .find_map(|(token, field)| input.strip_prefix(token).map(|rest| (field, rest)))
    }

    fn width(self) -> usize {
        match self {
            Self::Year => 4,
            Self::Month | Self::Day => 2,
        }
    }

    fn index(self) -> usize {
        match self {
            Self::Year => 0,
            Self::Month => 1,
            Self::Day => 2,
        }
    }
}

#[derive(Clone, Copy)]
struct CivilPattern {
    fields: [Field; 3],
    separator: Option<u8>,
}

impl CivilPattern {
    const ISO: Self = Self {
        fields: [Field::Year, Field::Month, Field::Day],
        separator: Some(b'-'),
    };

    fn parse(format: &str) -> Option<Self> {
        let mut rest = format.as_bytes();
        let separator = rest
            .iter()
            .copied()
            .find(|b| matches!(b, b'-' | b'/' | b'.'));
        let mut fields = [Field::Year; 3];
        let mut seen = 0_u8;
        for (i, field) in fields.iter_mut().enumerate() {
            if i > 0 {
                if let Some(sep) = separator {
                    rest = rest.strip_prefix(&[sep])?;
                }
            }
            let (next, after) = Field::token(rest)?;
            let bit = 1 << next.index();
            if seen & bit != 0 {
                return None;
            }
            seen |= bit;
            *field = next;
            rest = after;
        }
        rest.is_empty().then_some(Self { fields, separator })
    }

    fn date(self, value: &str) -> Option<String> {
        let mut rest = value.trim().as_bytes();
        let mut numbers = [0_u32; 3];
        for (i, field) in self.fields.into_iter().enumerate() {
            if i > 0 {
                if let Some(sep) = self.separator {
                    rest = rest.strip_prefix(&[sep])?;
                }
            }
            let digits = rest.get(..field.width())?;
            if !digits.iter().all(u8::is_ascii_digit) {
                return None;
            }
            numbers[field.index()] = digits.iter().fold(0, |v, d| v * 10 + (d - b'0') as u32);
            rest = &rest[field.width()..];
        }
        let [year, month, day] = numbers;
        (rest.is_empty() && valid_civil_date(year, month, day))
            .then(|| format!("{year:04}-{month:02}-{day:02}"))
    }
}

/// The date grammar retains punctuation and field order, but the AST
/// exposes validated ISO calendar dates regardless of input spelling.
#[derive(Clone, Copy)]
pub(crate) struct GanttDateFormat(DateFormat);

#[derive(Clone, Copy)]
enum DateFormat {
    Civil(CivilPattern),
    UnixSeconds,
    UnixMilliseconds,
    Clock,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum GanttInputScale {
    Civil,
    Unix,
    Clock,
}

impl GanttDateFormat {
    pub(crate) const ISO: Self = Self(DateFormat::Civil(CivilPattern::ISO));

    pub(crate) fn parse(format: &str) -> Option<Self> {
        let format = match format {
            "X" | "unix" => DateFormat::UnixSeconds,
            "x" => DateFormat::UnixMilliseconds,
            "HH:mm" => DateFormat::Clock,
            _ => DateFormat::Civil(CivilPattern::parse(format)?),
        };
        Some(Self(format))
    }

    pub(crate) fn scale(self) -> GanttInputScale {
        match self.0 {
            DateFormat::Civil(_) => GanttInputScale::Civil,
            DateFormat::UnixSeconds | DateFormat::UnixMilliseconds => GanttInputScale::Unix,
            DateFormat::Clock => GanttInputScale::Clock,
        }
    }

    pub(crate) fn clock_ms(self, value: &str) -> Option<i64> {
        if self.scale() != GanttInputScale::Clock {
            return None;
        }
        let [a, b, b':', c, d] = value.trim().as_bytes() else {
            return None;
        };
        if ![a, b, c, d].into_iter().all(u8::is_ascii_digit) {
            return None;
        }
        let numeric = |hi: &u8, lo: &u8| ((hi - b'0') as i64) * 10 + (lo - b'0') as i64;
        let (hour, minute) = (numeric(a, b), numeric(c, d));
        (hour < 24 && minute < 60).then_some((hour * 60 + minute) * 60_000)
    }

    pub(crate) fn date(self, value: &str) -> Option<String> {
        match self.0 {
            DateFormat::Civil(pattern) => pattern.date(value),
            _ => Some(epoch_days_to_iso_date(
                self.unix_ms(value)?.div_euclid(DAY_MS),
            )),
        }
    }

    pub(crate) fn unix_ms(self, value: &str) -> Option<i64> {
        let multiplier = match self.0 {
            DateFormat::UnixSeconds => 1000.0,
            DateFormat::UnixMilliseconds => 1.0,
            DateFormat::Civil(_) | DateFormat::Clock => return None,
        };
        let ms = (value.trim().parse::<f64>().ok()? * multiplier).round();
        if !ms.is_finite() {
            return None;
        }
        let ms = ms as i64;
        valid_unix_ms(ms).then_some(ms)
    }
}

/// Convert days since the Unix epoch to an ISO `yyyy-mm-dd` (UTC civil date).
pub(crate) fn epoch_days_to_iso_date(days: i64) -> String {
    // Howard Hinnant's civil-from-days algorithm.
    let shifted = days + 719_468;
    let era = if shifted >= 0 {
        shifted
    } else {
        shifted - 146_096
    } / 146_097;
    let day_of_era = shifted - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_prime + 2) / 5 + 1;
    let month = if month_prime < 10 {
        month_prime + 3
    } else {
        month_prime - 9
    };
    let year = if month <= 2 { year + 1 } else { year };
    format!("{:04}-{:02}-{:02}", year, month, day)
}
