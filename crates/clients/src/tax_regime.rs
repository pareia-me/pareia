//! Regime tributário por Vigência mensal: cada Vigência vale do seu mês até
//! o mês anterior à seguinte; a última vale sem fim.

use std::fmt;
use std::str::FromStr;

use jiff::civil::Date;
use pareia_core::YearMonth;

use crate::Invalid;

/// Regime federal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FederalRegime {
    /// Lucro Real.
    LucroReal,
    /// Lucro Presumido.
    LucroPresumido,
    /// Simples Nacional.
    SimplesNacional,
    /// Imune do IRPJ.
    Imune,
    /// Isenta do IRPJ.
    Isenta,
}

impl FederalRegime {
    /// Todos os regimes.
    pub const ALL: [Self; 5] = [
        Self::LucroReal,
        Self::LucroPresumido,
        Self::SimplesNacional,
        Self::Imune,
        Self::Isenta,
    ];

    /// O nome em texto, como `lucro_presumido`.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::LucroReal => "lucro_real",
            Self::LucroPresumido => "lucro_presumido",
            Self::SimplesNacional => "simples_nacional",
            Self::Imune => "imune",
            Self::Isenta => "isenta",
        }
    }
}

impl FromStr for FederalRegime {
    type Err = Invalid;

    fn from_str(s: &str) -> Result<Self, Invalid> {
        Self::ALL
            .into_iter()
            .find(|r| r.as_str() == s)
            .ok_or_else(|| {
                Invalid(format!("regime federal {s:?} desconhecido"))
            })
    }
}

impl fmt::Display for FederalRegime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Porte no Simples Nacional.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimplesSize {
    /// Microempresa.
    Me,
    /// Empresa de pequeno porte.
    Epp,
}

impl SimplesSize {
    /// O nome em texto: `me` ou `epp`.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Me => "me",
            Self::Epp => "epp",
        }
    }
}

impl FromStr for SimplesSize {
    type Err = Invalid;

    fn from_str(s: &str) -> Result<Self, Invalid> {
        match s {
            "me" => Ok(Self::Me),
            "epp" => Ok(Self::Epp),
            other => Err(Invalid(format!("porte {other:?} desconhecido"))),
        }
    }
}

impl fmt::Display for SimplesSize {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// O regime de uma Vigência.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Regime {
    /// Regime federal.
    pub federal_regime: FederalRegime,
    /// Porte; obrigatório no Simples Nacional e ausente nos outros regimes.
    pub simples_size: Option<SimplesSize>,
    /// Descrição livre.
    pub description: Option<String>,
}

impl Regime {
    /// Confere o regime.
    ///
    /// # Errors
    ///
    /// [`Invalid`] com o motivo.
    pub fn validate(&self) -> Result<(), Invalid> {
        let simples = self.federal_regime == FederalRegime::SimplesNacional;
        if simples && self.simples_size.is_none() {
            return Err(Invalid(
                "simples_size é obrigatório no Simples Nacional".into(),
            ));
        }
        if !simples && self.simples_size.is_some() {
            return Err(Invalid(
                "simples_size só existe no Simples Nacional".into(),
            ));
        }
        if self
            .description
            .as_ref()
            .is_some_and(|d| d.trim().is_empty())
        {
            return Err(Invalid(
                "description não pode ser vazia; use null".into(),
            ));
        }
        Ok(())
    }
}

/// Confere se uma Vigência pode começar em `month` para um Cliente que
/// iniciou as atividades em `activity_start`: não antes do mês do início.
///
/// # Errors
///
/// [`Invalid`] se a Vigência for anterior ao mês do início das atividades,
/// ou se a data estiver fora de 1900 a 2100.
pub fn check_start(
    month: YearMonth,
    activity_start: Date,
) -> Result<(), Invalid> {
    let start =
        YearMonth::of(activity_start).map_err(|e| Invalid(e.to_string()))?;
    if month < start {
        return Err(Invalid(format!(
            "a vigência {month} é anterior ao início das atividades ({start})"
        )));
    }
    Ok(())
}

/// O último mês de cada Vigência, dados os meses iniciais em ordem
/// crescente: o mês anterior ao início da seguinte, ou `None` na última.
#[must_use]
pub fn effective_until(starts: &[YearMonth]) -> Vec<Option<YearMonth>> {
    (0..starts.len())
        .map(|i| starts.get(i + 1).and_then(|next| next.previous()))
        .collect()
}

/// A Vigência que vale em `month`: a de maior mês inicial até `month`.
/// `items` deve estar em ordem crescente de mês inicial.
#[must_use]
pub fn in_effect<T>(
    items: &[T],
    month: YearMonth,
    effective_from: impl Fn(&T) -> YearMonth,
) -> Option<&T> {
    items
        .iter()
        .rev()
        .find(|item| effective_from(item) <= month)
}

#[cfg(test)]
mod tests {
    use jiff::civil::date;

    use super::*;

    fn month(s: &str) -> YearMonth {
        s.parse().unwrap()
    }

    fn regime(
        federal_regime: FederalRegime,
        size: Option<SimplesSize>,
    ) -> Regime {
        Regime {
            federal_regime,
            simples_size: size,
            description: None,
        }
    }

    #[test]
    fn simples_size_only_in_simples() {
        assert!(
            regime(FederalRegime::SimplesNacional, Some(SimplesSize::Epp))
                .validate()
                .is_ok()
        );
        assert!(
            regime(FederalRegime::SimplesNacional, None)
                .validate()
                .is_err()
        );
        assert!(
            regime(FederalRegime::LucroReal, Some(SimplesSize::Me))
                .validate()
                .is_err()
        );
        assert!(regime(FederalRegime::Imune, None).validate().is_ok());
    }

    #[test]
    fn starts_no_earlier_than_the_activity_month() {
        let start = date(2020, 3, 15);
        assert!(check_start(month("2020-03"), start).is_ok());
        let err = check_start(month("2020-02"), start).unwrap_err();
        assert!(err.0.contains("anterior ao início"), "{err}");
    }

    #[test]
    fn each_vigencia_ends_before_the_next() {
        let starts = [month("2020-03"), month("2022-07"), month("2024-01")];
        assert_eq!(
            effective_until(&starts),
            [Some(month("2022-06")), Some(month("2023-12")), None]
        );
        assert_eq!(effective_until(&[]), []);
    }

    #[test]
    fn finds_the_vigencia_in_effect() {
        let starts = [month("2020-03"), month("2024-01")];
        let at = |m| in_effect(&starts, month(m), |s| *s).copied();
        assert_eq!(at("2020-02"), None);
        assert_eq!(at("2023-12"), Some(month("2020-03")));
        assert_eq!(at("2024-01"), Some(month("2024-01")));
    }

    #[test]
    fn names_round_trip() {
        for r in FederalRegime::ALL {
            assert_eq!(r.as_str().parse::<FederalRegime>(), Ok(r));
        }
        assert!("estimativa".parse::<FederalRegime>().is_err());
        assert_eq!("epp".parse::<SimplesSize>(), Ok(SimplesSize::Epp));
    }
}
