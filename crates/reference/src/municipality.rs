use std::sync::LazyLock;

use crate::state::{State, state, state_by_code};
use crate::{normalize, rows};

/// Municípios do IBGE (API de localidades, `v1/localidades/municipios`),
/// baixados em 2026-12-21: 5.571 municípios, em ordem de código.
const DATA: &str = include_str!("../data/municipalities.tsv");

static MUNICIPALITIES: LazyLock<Vec<Municipality>> = LazyLock::new(|| {
    let mut all: Vec<Municipality> = rows::<2>(DATA)
        .filter_map(|[code, name]| {
            let uf = code.get(..2)?.parse().ok()?;
            (code.len() == 7 && code.bytes().all(|b| b.is_ascii_digit()))
                .then_some(Municipality {
                    code,
                    name,
                    state: state_by_code(uf)?,
                })
        })
        .collect();
    all.sort_by_key(|m| m.code);
    all
});

/// Município do IBGE.
///
/// O sétimo dígito do código é um dígito verificador (módulo 10, pesos
/// 1 e 2), mas nove códigos oficiais não seguem a regra (por exemplo,
/// `2201919` Bom Princípio do Piauí). Por isso um código só é válido se
/// estiver na tabela; o dígito não é conferido à parte.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Municipality {
    code: &'static str,
    name: &'static str,
    state: &'static State,
}

impl Municipality {
    /// Código do IBGE, 7 dígitos: `3524303`.
    #[must_use]
    pub fn code(&self) -> &'static str {
        self.code
    }

    /// Nome oficial, com acentos: `Jaboticabal`.
    #[must_use]
    pub fn name(&self) -> &'static str {
        self.name
    }

    /// UF do município.
    #[must_use]
    pub fn state(&self) -> &'static State {
        self.state
    }
}

/// Todos os municípios, em ordem de código (e, portanto, agrupados por UF).
#[must_use]
pub fn municipalities() -> &'static [Municipality] {
    &MUNICIPALITIES
}

/// O município pelo código do IBGE de 7 dígitos.
#[must_use]
pub fn municipality(code: &str) -> Option<&'static Municipality> {
    let code = normalize(code);
    MUNICIPALITIES
        .binary_search_by(|m| m.code.cmp(code.as_str()))
        .ok()
        .map(|i| &MUNICIPALITIES[i])
}

/// Os municípios de uma UF, pela sigla, em ordem de código; vazio se a
/// sigla não for de uma UF.
#[must_use]
pub fn municipalities_in(abbreviation: &str) -> &'static [Municipality] {
    let Some(uf) = state(abbreviation) else {
        return &[];
    };
    let prefix = format!("{:02}", uf.code());
    let all = municipalities();
    let start = all.partition_point(|m| m.code[..2] < *prefix);
    let end = all.partition_point(|m| m.code[..2] <= *prefix);
    &all[start..end]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Dígito verificador do código do município: módulo 10 com pesos
    /// 1, 2, 1, 2, 1, 2 e soma dos algarismos de cada produto.
    fn check_digit(code: &str) -> u8 {
        let sum: u32 = code
            .bytes()
            .take(6)
            .zip([1, 2, 1, 2, 1, 2])
            .map(|(b, w)| {
                let p = u32::from(b - b'0') * w;
                p / 10 + p % 10
            })
            .sum();
        u8::try_from((10 - sum % 10) % 10).unwrap_or_default()
    }

    #[test]
    fn finds_by_code() {
        let m = municipality("3524303").unwrap();
        assert_eq!(m.name(), "Jaboticabal");
        assert_eq!(m.state().abbreviation(), "SP");
        assert_eq!(municipality(" 3550308 ").unwrap().name(), "São Paulo");
        assert!(municipality("3524300").is_none());
        assert!(municipality("9999999").is_none());
        assert!(municipality("").is_none());
    }

    #[test]
    fn has_every_municipality_once() {
        let all = municipalities();
        assert_eq!(all.len(), 5571);
        assert!(all.windows(2).all(|w| w[0].code < w[1].code));
        let per_state: usize = crate::states()
            .iter()
            .map(|s| municipalities_in(s.abbreviation()).len())
            .sum();
        assert_eq!(per_state, 5571);
    }

    #[test]
    fn lists_by_state() {
        assert_eq!(municipalities_in("sp").len(), 645);
        let df = municipalities_in("DF");
        assert_eq!(df.len(), 1);
        assert_eq!(df[0].name(), "Brasília");
        assert_eq!(municipalities_in("EX"), []);
    }

    #[test]
    fn check_digit_has_official_exceptions() {
        let exceptions: Vec<_> = municipalities()
            .iter()
            .filter(|m| m.code.as_bytes()[6] - b'0' != check_digit(m.code))
            .map(Municipality::code)
            .collect();
        assert_eq!(
            exceptions,
            [
                "2201919", "2201988", "2202251", "2611533", "3117836",
                "3152131", "4305871", "5203939", "5203962",
            ]
        );
    }
}
