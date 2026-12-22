use std::fmt;
use std::str::FromStr;

use crate::{DocumentError, mod11, normalize};

const LEN: usize = 14;
const WEIGHTS: [u32; 13] = [6, 5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2];

/// CNPJ de um Estabelecimento, numérico ou alfanumérico.
///
/// Os 12 primeiros caracteres aceitam dígitos e letras maiúsculas; os dois
/// últimos são os dígitos verificadores, sempre numéricos. Cada caractere
/// vale o seu código ASCII menos 48, o que mantém o cálculo dos CNPJs
/// numéricos inalterado.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Cnpj([u8; LEN]);

impl Cnpj {
    /// Os 14 caracteres, sem máscara.
    #[must_use]
    pub fn as_str(&self) -> &str {
        // Só caracteres ASCII entram no array.
        std::str::from_utf8(&self.0).unwrap_or_default()
    }

    /// A raiz: os 8 primeiros caracteres, comuns à matriz e às filiais.
    #[must_use]
    pub fn root(&self) -> &str {
        &self.as_str()[..8]
    }

    /// Indica se é a matriz (ordem `0001`).
    #[must_use]
    pub fn is_head_office(&self) -> bool {
        &self.as_str()[8..12] == "0001"
    }
}

pub(crate) fn check_digits(base: &[u8]) -> [u8; 2] {
    let value = |c: &u8| u32::from(*c) - 48;
    let first = mod11(base.iter().map(value), &WEIGHTS[1..]);
    let second = mod11(
        base.iter()
            .map(value)
            .chain(std::iter::once(u32::from(first))),
        &WEIGHTS,
    );
    [b'0' + first, b'0' + second]
}

impl FromStr for Cnpj {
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
        for (i, c) in s.chars().enumerate() {
            let ok = if i < 12 {
                c.is_ascii_digit() || c.is_ascii_uppercase()
            } else {
                c.is_ascii_digit()
            };
            if !ok {
                return Err(DocumentError::Character {
                    position: i + 1,
                    found: c,
                });
            }
        }
        let bytes: [u8; LEN] =
            s.as_bytes().try_into().map_err(|_| DocumentError::Length {
                expected: LEN,
                found,
            })?;
        if bytes.iter().all(|b| *b == bytes[0]) {
            return Err(DocumentError::Repeated);
        }
        if check_digits(&bytes[..12]) != bytes[12..] {
            return Err(DocumentError::CheckDigits);
        }
        Ok(Self(bytes))
    }
}

impl fmt::Display for Cnpj {
    /// Formata com máscara: `12.ABC.345/01DE-35`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = self.as_str();
        write!(
            f,
            "{}.{}.{}/{}-{}",
            &s[..2],
            &s[2..5],
            &s[5..8],
            &s[8..12],
            &s[12..]
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_alphanumeric_example_from_receita_federal() {
        let cnpj: Cnpj = "12.ABC.345/01DE-35".parse().unwrap();
        assert_eq!(cnpj.as_str(), "12ABC34501DE35");
        assert_eq!(cnpj.to_string(), "12.ABC.345/01DE-35");
        assert_eq!(cnpj.root(), "12ABC345");
        assert!(!cnpj.is_head_office());
    }

    #[test]
    fn accepts_numeric_with_or_without_mask() {
        let a: Cnpj = "11.222.333/0001-81".parse().unwrap();
        let b: Cnpj = "11222333000181".parse().unwrap();
        assert_eq!(a, b);
        assert!(a.is_head_office());
    }

    #[test]
    fn accepts_lowercase_letters() {
        assert!("12abc34501de35".parse::<Cnpj>().is_ok());
    }

    #[test]
    fn rejects_wrong_check_digits() {
        assert_eq!(
            "11222333000182".parse::<Cnpj>(),
            Err(DocumentError::CheckDigits)
        );
        assert_eq!(
            "12ABC34501DE36".parse::<Cnpj>(),
            Err(DocumentError::CheckDigits)
        );
    }

    #[test]
    fn rejects_letter_in_check_digits() {
        assert_eq!(
            "12ABC34501DE3A".parse::<Cnpj>(),
            Err(DocumentError::Character {
                position: 14,
                found: 'A'
            })
        );
    }

    #[test]
    fn rejects_wrong_length_and_repeated() {
        assert_eq!(
            "1122233300018".parse::<Cnpj>(),
            Err(DocumentError::Length {
                expected: 14,
                found: 13
            })
        );
        assert_eq!(
            "00000000000000".parse::<Cnpj>(),
            Err(DocumentError::Repeated)
        );
    }
}
