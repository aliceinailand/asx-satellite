//! Minimal civil-date helpers (YYYY-MM-DD). No chrono dependency.

use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct DateYmd {
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum DateError {
    #[error("empty date")]
    Empty,
    #[error("invalid date format (want YYYY-MM-DD): {0}")]
    BadFormat(String),
    #[error("invalid calendar date: {0}")]
    Invalid(String),
}

impl DateYmd {
    pub fn new(year: i32, month: u32, day: u32) -> Result<Self, DateError> {
        if !(1..=12).contains(&month) || day == 0 || day > days_in_month(year, month) {
            return Err(DateError::Invalid(format!("{year:04}-{month:02}-{day:02}")));
        }
        Ok(Self { year, month, day })
    }

    /// Days since a fixed epoch (0000-03-01 style civil algorithm).
    pub fn to_days(self) -> i64 {
        let y = self.year as i64;
        let m = self.month as i64;
        let d = self.day as i64;
        // Shift so March = 0 … February = 11 (Howard Hinnant civil_from_days inverse).
        let (y, m) = if m <= 2 { (y - 1, m + 9) } else { (y, m - 3) };
        let era = y.div_euclid(400);
        let yoe = y - era * 400;
        let doy = (153 * m + 2) / 5 + d - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146097 + doe - 719468
    }
}

pub fn parse_ymd(s: &str) -> Result<DateYmd, DateError> {
    let s = s.trim();
    if s.is_empty() {
        return Err(DateError::Empty);
    }
    let parts: Vec<_> = s.split('-').collect();
    if parts.len() != 3 {
        return Err(DateError::BadFormat(s.into()));
    }
    let year: i32 = parts[0]
        .parse()
        .map_err(|_| DateError::BadFormat(s.into()))?;
    let month: u32 = parts[1]
        .parse()
        .map_err(|_| DateError::BadFormat(s.into()))?;
    let day: u32 = parts[2]
        .parse()
        .map_err(|_| DateError::BadFormat(s.into()))?;
    DateYmd::new(year, month, day)
}

pub fn days_between(a: DateYmd, b: DateYmd) -> i64 {
    b.to_days() - a.to_days()
}

fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap(year) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

fn is_leap(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_and_order() {
        let a = parse_ymd("2025-03-21").unwrap();
        let b = parse_ymd("2025-03-10").unwrap();
        assert!(a > b);
        assert_eq!(days_between(b, a), 11);
    }
}
