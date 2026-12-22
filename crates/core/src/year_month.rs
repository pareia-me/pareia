//! Mês de vigência: ano e mês, sem dia.

use std::fmt;
use std::str::FromStr;

use jiff::civil::Date;

/// Um mês do calendário, como `2026-05`: a unidade das vigências.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct YearMonth {
    year: i16,
    month: i8,
}

/// Texto que não é um mês no formato `AAAA-MM`, ou mês fora de 1900 a 2100.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("mês inválido: {0:?}; use AAAA-MM entre 1900-01 e 2100-12")]
pub struct InvalidYearMonth(pub String);

impl YearMonth {
    /// O primeiro mês aceito.
    pub const MIN: Self = Self {
        year: 1900,
        month: 1,
    };
    /// O último mês aceito.
    pub const MAX: Self = Self {
        year: 2100,
        month: 12,
    };

    /// O mês de uma data.
    ///
    /// # Errors
    ///
    /// Se a data estiver fora de 1900 a 2100.
    pub fn of(date: Date) -> Result<Self, InvalidYearMonth> {
        let value = Self {
            year: date.year(),
            month: date.month(),
        };
        if (Self::MIN..=Self::MAX).contains(&value) {
            Ok(value)
        } else {
            Err(InvalidYearMonth(date.to_string()))
        }
    }

    /// O primeiro dia do mês.
    #[must_use]
    pub fn first_day(self) -> Date {
        jiff::civil::date(self.year, self.month, 1)
    }

    /// O mês anterior; `None` antes de [`YearMonth::MIN`].
    #[must_use]
    pub fn previous(self) -> Option<Self> {
        let value = if self.month == 1 {
            Self {
                year: self.year - 1,
                month: 12,
            }
        } else {
            Self {
                year: self.year,
                month: self.month - 1,
            }
        };
        (value >= Self::MIN).then_some(value)
    }
}

impl FromStr for YearMonth {
    type Err = InvalidYearMonth;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let invalid = || InvalidYearMonth(s.to_owned());
        let (year, month) = s.split_once('-').ok_or_else(invalid)?;
        if year.len() != 4
            || month.len() != 2
            || !year
                .bytes()
                .chain(month.bytes())
                .all(|b| b.is_ascii_digit())
        {
            return Err(invalid());
        }
        let value = Self {
            year: year.parse().map_err(|_| invalid())?,
            month: month.parse().map_err(|_| invalid())?,
        };
        if !(1..=12).contains(&value.month)
            || !(Self::MIN..=Self::MAX).contains(&value)
        {
            return Err(invalid());
        }
        Ok(value)
    }
}

impl fmt::Display for YearMonth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}", self.year, self.month)
    }
}

#[cfg(test)]
mod tests {
    use jiff::civil::date;

    use super::*;

    #[test]
    fn parses_and_prints() {
        let m: YearMonth = "2026-05".parse().unwrap();
        assert_eq!(m.to_string(), "2026-05");
        assert_eq!(m.first_day(), date(2026, 5, 1));
        assert_eq!(YearMonth::of(date(2026, 5, 31)), Ok(m));
    }

    #[test]
    fn refuses_malformed_and_out_of_range() {
        for s in [
            "2026-5",
            "2026-13",
            "2026-00",
            "26-05",
            "2026/05",
            "0101-01",
            "2101-01",
            "2026-05-01",
            "",
        ] {
            assert!(s.parse::<YearMonth>().is_err(), "{s}");
        }
        assert!(YearMonth::of(date(101, 1, 1)).is_err());
    }

    #[test]
    fn previous_crosses_the_year() {
        let m: YearMonth = "2026-01".parse().unwrap();
        assert_eq!(m.previous().unwrap().to_string(), "2025-12");
        assert_eq!(YearMonth::MIN.previous(), None);
    }

    #[test]
    fn orders_by_time() {
        let a: YearMonth = "2025-12".parse().unwrap();
        let b: YearMonth = "2026-01".parse().unwrap();
        assert!(a < b);
    }
}
