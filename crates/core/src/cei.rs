use std::fmt;
use std::str::FromStr;

use crate::{DocumentError, digits};

const LEN: usize = 12;
const WEIGHTS: [u32; 11] = [7, 4, 1, 8, 5, 2, 1, 6, 3, 7, 4];

/// CEI: matrícula de obra ou de empregador sem CNPJ no INSS.
///
/// O dígito verificador soma os 11 primeiros dígitos multiplicados pelos
/// pesos, soma a unidade e a dezena desse total e subtrai a unidade do
/// resultado de 10.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Cei([u8; LEN]);

impl Cei {
    /// Os 12 dígitos, sem máscara.
    #[must_use]
    pub fn as_str(&self) -> &str {
        // Só dígitos ASCII entram no array.
        std::str::from_utf8(&self.0).unwrap_or_default()
    }
}

impl FromStr for Cei {
    type Err = DocumentError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let bytes: [u8; LEN] = digits(input)?;
        let sum: u32 = bytes[..11]
            .iter()
            .zip(WEIGHTS)
            .map(|(c, w)| (u32::from(*c) - 48) * w)
            .sum();
        let check = (10 - (sum % 10 + sum / 10 % 10) % 10) % 10;
        if u32::from(bytes[11]) - 48 != check {
            return Err(DocumentError::CheckDigits);
        }
        Ok(Self(bytes))
    }
}

impl fmt::Display for Cei {
    /// Formata com máscara: `12.345.67890/12`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = self.as_str();
        write!(f, "{}.{}.{}/{}", &s[..2], &s[2..5], &s[5..10], &s[10..])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_with_or_without_mask() {
        let a: Cei = "11.111.11111/18".parse().unwrap();
        let b: Cei = "111111111118".parse().unwrap();
        assert_eq!(a, b);
        assert_eq!(a.to_string(), "11.111.11111/18");
    }

    #[test]
    fn rejects_wrong_check_digit_and_length() {
        assert_eq!(
            "111111111117".parse::<Cei>(),
            Err(DocumentError::CheckDigits)
        );
        assert_eq!(
            "11111111111".parse::<Cei>(),
            Err(DocumentError::Length {
                expected: 12,
                found: 11
            })
        );
    }
}
