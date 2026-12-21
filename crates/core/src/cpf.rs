use std::fmt;
use std::str::FromStr;

use crate::{DocumentError, mod11, normalize};

const LEN: usize = 11;
const WEIGHTS: [u32; 10] = [11, 10, 9, 8, 7, 6, 5, 4, 3, 2];

/// CPF de uma pessoa física.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Cpf([u8; LEN]);

impl Cpf {
    /// Os 11 dígitos, sem máscara.
    #[must_use]
    pub fn as_str(&self) -> &str {
        // Só dígitos ASCII entram no array.
        std::str::from_utf8(&self.0).unwrap_or_default()
    }
}

impl FromStr for Cpf {
    type Err = DocumentError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let s = normalize(input);
        let found = s.chars().count();
        if found != LEN {
            return Err(DocumentError::Length {
                expected: LEN,
                found,
            });
        }
        if let Some((i, c)) =
            s.chars().enumerate().find(|(_, c)| !c.is_ascii_digit())
        {
            return Err(DocumentError::Character {
                position: i + 1,
                found: c,
            });
        }
        let bytes: [u8; LEN] =
            s.as_bytes().try_into().map_err(|_| DocumentError::Length {
                expected: LEN,
                found,
            })?;
        if bytes.iter().all(|b| *b == bytes[0]) {
            return Err(DocumentError::Repeated);
        }
        let value = |c: &u8| u32::from(*c) - 48;
        let first = mod11(bytes[..9].iter().map(value), &WEIGHTS[1..]);
        let second = mod11(bytes[..10].iter().map(value), &WEIGHTS);
        if [b'0' + first, b'0' + second] != bytes[9..] {
            return Err(DocumentError::CheckDigits);
        }
        Ok(Self(bytes))
    }
}

impl fmt::Display for Cpf {
    /// Formata com máscara: `123.456.789-09`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = self.as_str();
        write!(f, "{}.{}.{}-{}", &s[..3], &s[3..6], &s[6..9], &s[9..])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_with_or_without_mask() {
        let a: Cpf = "123.456.789-09".parse().unwrap();
        let b: Cpf = "12345678909".parse().unwrap();
        assert_eq!(a, b);
        assert_eq!(a.to_string(), "123.456.789-09");
    }

    #[test]
    fn rejects_wrong_check_digits() {
        assert_eq!(
            "12345678900".parse::<Cpf>(),
            Err(DocumentError::CheckDigits)
        );
    }

    #[test]
    fn rejects_letters_length_and_repeated() {
        assert_eq!(
            "1234567890A".parse::<Cpf>(),
            Err(DocumentError::Character {
                position: 11,
                found: 'A'
            })
        );
        assert_eq!(
            "1234567890".parse::<Cpf>(),
            Err(DocumentError::Length {
                expected: 11,
                found: 10
            })
        );
        assert_eq!(
            "111.111.111-11".parse::<Cpf>(),
            Err(DocumentError::Repeated)
        );
    }
}
