use std::sync::LazyLock;

use crate::rows;

/// Unidades da Federação, do IBGE (API de localidades, `v1/localidades/
/// estados`), baixadas em 2026-12-21: 27 UFs.
const DATA: &str = include_str!("../data/states.tsv");

static STATES: LazyLock<Vec<State>> = LazyLock::new(|| {
    rows::<4>(DATA)
        .filter_map(|[code, abbreviation, name, region]| {
            Some(State {
                code: code.parse().ok()?,
                abbreviation,
                name,
                region: Region::from_abbreviation(region)?,
            })
        })
        .collect()
});

/// Grande região do IBGE.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Region {
    /// Norte.
    Norte,
    /// Nordeste.
    Nordeste,
    /// Sudeste.
    Sudeste,
    /// Sul.
    Sul,
    /// Centro-Oeste.
    CentroOeste,
}

impl Region {
    fn from_abbreviation(s: &str) -> Option<Self> {
        match s {
            "N" => Some(Self::Norte),
            "NE" => Some(Self::Nordeste),
            "SE" => Some(Self::Sudeste),
            "S" => Some(Self::Sul),
            "CO" => Some(Self::CentroOeste),
            _ => None,
        }
    }

    /// Nome da região: `Norte`, `Nordeste`, `Sudeste`, `Sul` ou
    /// `Centro-Oeste`.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Norte => "Norte",
            Self::Nordeste => "Nordeste",
            Self::Sudeste => "Sudeste",
            Self::Sul => "Sul",
            Self::CentroOeste => "Centro-Oeste",
        }
    }
}

/// Unidade da Federação (UF): um estado ou o Distrito Federal.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct State {
    code: u8,
    abbreviation: &'static str,
    name: &'static str,
    region: Region,
}

impl State {
    /// Código do IBGE, 2 dígitos (`35` para SP); é o começo do código de
    /// cada município da UF.
    #[must_use]
    pub fn code(&self) -> u8 {
        self.code
    }

    /// Sigla: `SP`.
    #[must_use]
    pub fn abbreviation(&self) -> &'static str {
        self.abbreviation
    }

    /// Nome: `São Paulo`.
    #[must_use]
    pub fn name(&self) -> &'static str {
        self.name
    }

    /// Grande região.
    #[must_use]
    pub fn region(&self) -> Region {
        self.region
    }
}

/// As 27 UFs, em ordem de código do IBGE.
#[must_use]
pub fn states() -> &'static [State] {
    &STATES
}

/// A UF pela sigla, sem diferenciar maiúsculas: `state("sp")`.
#[must_use]
pub fn state(abbreviation: &str) -> Option<&'static State> {
    let abbreviation = abbreviation.trim();
    STATES
        .iter()
        .find(|s| s.abbreviation.eq_ignore_ascii_case(abbreviation))
}

/// A UF pelo código do IBGE.
pub(crate) fn state_by_code(code: u8) -> Option<&'static State> {
    STATES.iter().find(|s| s.code == code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn has_all_27_states() {
        assert_eq!(states().len(), 27);
        let sp = state("sp").unwrap();
        assert_eq!(sp.code(), 35);
        assert_eq!(sp.name(), "São Paulo");
        assert_eq!(sp.region(), Region::Sudeste);
        assert_eq!(state("DF").unwrap().region().name(), "Centro-Oeste");
        assert!(state("EX").is_none());
        assert!(state("").is_none());
    }
}
