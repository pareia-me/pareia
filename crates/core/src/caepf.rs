use std::fmt;
use std::str::FromStr;

use crate::{DocumentError, cnpj, digits};

const LEN: usize = 14;

/// CAEPF: cadastro de atividade econômica de pessoa física.
///
/// São 9 dígitos do CPF, 3 de sequência e 2 verificadores. Os verificadores
/// são os do CNPJ calculados sobre os 12 primeiros dígitos, somados a 12,
/// módulo 100.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Caepf([u8; LEN]);

impl Caepf {
    /// Os 14 dígitos, sem máscara.
    #[must_use]
    pub fn as_str(&self) -> &str {
        // Só dígitos ASCII entram no array.
        std::str::from_utf8(&self.0).unwrap_or_default()
    }
}

impl FromStr for Caepf {
    type Err = DocumentError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let bytes: [u8; LEN] = digits(input)?;
        let [a, b] = cnpj::check_digits(&bytes[..12]);
        let check = ((u32::from(a) - 48) * 10 + u32::from(b) - 48 + 12) % 100;
        let found =
            (u32::from(bytes[12]) - 48) * 10 + u32::from(bytes[13]) - 48;
        if found != check {
            return Err(DocumentError::CheckDigits);
        }
        Ok(Self(bytes))
    }
}

impl fmt::Display for Caepf {
    /// Formata com máscara: `123.456.789/001-23`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = self.as_str();
        write!(
            f,
            "{}.{}.{}/{}-{}",
            &s[..3],
            &s[3..6],
            &s[6..9],
            &s[9..12],
            &s[12..]
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_digits_are_cnpj_plus_twelve() {
        // CNPJ sobre 123456789001 dá 88; 88 + 12 = 100, o CAEPF termina em 00.
        assert_eq!(cnpj::check_digits(b"123456789001"), *b"88");
        let caepf: Caepf = "123.456.789/001-00".parse().unwrap();
        assert_eq!(caepf.as_str(), "12345678900100");
        assert_eq!(caepf.to_string(), "123.456.789/001-00");
    }

    #[test]
    fn rejects_plain_cnpj_digits() {
        assert_eq!(
            "12345678900188".parse::<Caepf>(),
            Err(DocumentError::CheckDigits)
        );
    }
}
