//! Quadro societário por data: cada quadro lista os Sócios a partir da sua
//! data e vale até o dia anterior ao quadro seguinte; o último vale sem fim.

use std::fmt;
use std::str::FromStr;

use jiff::civil::Date;
use pareia_core::{TaxId, TaxIdKind};

use crate::Invalid;
use crate::check::{date, digits, invalid, optional, required};

/// Participação no capital, em centésimos de ponto percentual: de 0 a
/// 10000 (100%).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Share(u16);

impl Share {
    /// 100%.
    pub const FULL: Self = Self(10_000);

    /// A participação em centésimos de ponto percentual.
    ///
    /// # Errors
    ///
    /// [`Invalid`] acima de 10000 (100%).
    pub fn from_basis_points(value: u16) -> Result<Self, Invalid> {
        if value > Self::FULL.0 {
            return Err(invalid("share vai de 0 a 100"));
        }
        Ok(Self(value))
    }

    /// Centésimos de ponto percentual: 3333 é 33,33%.
    #[must_use]
    pub fn basis_points(self) -> u16 {
        self.0
    }
}

impl FromStr for Share {
    type Err = Invalid;

    /// Lê o percentual com ponto e até duas casas: `25`, `33.3`, `33.33`.
    fn from_str(s: &str) -> Result<Self, Invalid> {
        let bad = || {
            invalid(format!(
                "share {s:?} inválida; use de 0 a 100 com até duas casas, \
                 como 33.33"
            ))
        };
        let (whole, fraction) = s.split_once('.').unwrap_or((s, ""));
        let all_digits = |p: &str| p.bytes().all(|b| b.is_ascii_digit());
        if whole.is_empty()
            || whole.len() > 3
            || fraction.len() > 2
            || (s.contains('.') && fraction.is_empty())
            || !all_digits(whole)
            || !all_digits(fraction)
        {
            return Err(bad());
        }
        let whole: u16 = whole.parse().map_err(|_| bad())?;
        let fraction: u16 =
            format!("{fraction:0<2}").parse().map_err(|_| bad())?;
        Self::from_basis_points(whole * 100 + fraction).map_err(|_| bad())
    }
}

impl fmt::Display for Share {
    /// Escreve com ponto e duas casas: `33.33`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{:02}", self.0 / 100, self.0 % 100)
    }
}

/// Um Sócio num quadro societário.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Partner {
    /// CPF ou CNPJ.
    pub tax_id: TaxId,
    /// Nome ou razão social.
    pub name: String,
    /// Participação no capital.
    pub share: Share,
    /// Qualificação na tabela de qualificação de sócios da Receita Federal,
    /// 2 dígitos, como 49 (sócio-administrador).
    pub qualification: String,
    /// Cargo.
    pub role: Option<String>,
    /// Data de ingresso na sociedade.
    pub entry_date: Date,
    /// Data de saída da sociedade.
    pub exit_date: Option<Date>,
}

impl Partner {
    /// Confere o Sócio.
    ///
    /// # Errors
    ///
    /// [`Invalid`] com o primeiro campo recusado.
    pub fn validate(&self) -> Result<(), Invalid> {
        if !matches!(self.tax_id.kind(), TaxIdKind::Cpf | TaxIdKind::Cnpj) {
            return Err(invalid(format!(
                "tax_id do sócio é CPF ou CNPJ, não {}",
                self.tax_id.kind()
            )));
        }
        required("name", &self.name)?;
        digits("qualification", Some(&self.qualification), 2)?;
        optional("role", self.role.as_ref())?;
        date("entry_date", Some(self.entry_date))?;
        date("exit_date", self.exit_date)?;
        if self.exit_date.is_some_and(|exit| exit < self.entry_date) {
            return Err(invalid("exit_date é anterior a entry_date"));
        }
        Ok(())
    }
}

/// Os Sócios de um quadro societário, na ordem do cadastro.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartnerComposition {
    /// Os Sócios.
    pub partners: Vec<Partner>,
}

impl PartnerComposition {
    /// Confere o quadro: pelo menos um Sócio, cada um válido, a mesma
    /// Inscrição uma vez só e a soma das participações até 100%.
    ///
    /// # Errors
    ///
    /// [`Invalid`] com o motivo; erros de um Sócio dizem a posição, a partir
    /// de 1.
    pub fn validate(&self) -> Result<(), Invalid> {
        if self.partners.is_empty() {
            return Err(invalid("o quadro societário tem ao menos um sócio"));
        }
        let mut total = 0u32;
        for (i, partner) in self.partners.iter().enumerate() {
            partner.validate().map_err(|Invalid(m)| {
                invalid(format!("partners[{}]: {m}", i + 1))
            })?;
            if self.partners[..i]
                .iter()
                .any(|p| p.tax_id == partner.tax_id)
            {
                return Err(invalid(format!(
                    "partners[{}]: {} repetido no quadro",
                    i + 1,
                    partner.tax_id
                )));
            }
            total += u32::from(partner.share.basis_points());
        }
        if total > u32::from(Share::FULL.basis_points()) {
            return Err(invalid(format!(
                "a soma das participações é {}.{:02}%, acima de 100%",
                total / 100,
                total % 100
            )));
        }
        Ok(())
    }
}

/// Confere se um Cliente com Inscrição do tipo `kind` tem quadro
/// societário: só CNPJ e CEI; CPF e CAEPF são pessoa física.
///
/// # Errors
///
/// [`Invalid`] para CPF e CAEPF.
pub fn check_client(kind: TaxIdKind) -> Result<(), Invalid> {
    match kind {
        TaxIdKind::Cnpj | TaxIdKind::Cei => Ok(()),
        TaxIdKind::Cpf | TaxIdKind::Caepf => Err(invalid(format!(
            "Cliente com {kind} não tem quadro societário"
        ))),
    }
}

/// Confere a data de um quadro: entre 1900 e 2100.
///
/// # Errors
///
/// [`Invalid`] fora do intervalo.
pub fn check_date(effective_from: Date) -> Result<(), Invalid> {
    date("effective_from", Some(effective_from))
}

/// O último dia de cada quadro, dadas as datas em ordem crescente: o dia
/// anterior ao quadro seguinte, ou `None` no último.
#[must_use]
pub fn effective_until(starts: &[Date]) -> Vec<Option<Date>> {
    (0..starts.len())
        .map(|i| starts.get(i + 1).and_then(|next| next.yesterday().ok()))
        .collect()
}

/// O quadro que vale em `day`: o de maior data até `day`. `items` deve
/// estar em ordem crescente de data.
#[must_use]
pub fn in_effect<T>(
    items: &[T],
    day: Date,
    effective_from: impl Fn(&T) -> Date,
) -> Option<&T> {
    items.iter().rev().find(|item| effective_from(item) <= day)
}

#[cfg(test)]
mod tests {
    use jiff::civil::date;

    use super::*;

    fn share(s: &str) -> Share {
        s.parse().unwrap()
    }

    fn partner(tax_id: &str, kind: TaxIdKind, share_text: &str) -> Partner {
        Partner {
            tax_id: kind.parse(tax_id).unwrap(),
            name: "Sócio".into(),
            share: share(share_text),
            qualification: "49".into(),
            role: None,
            entry_date: date(2020, 1, 1),
            exit_date: None,
        }
    }

    fn cpf(share_text: &str) -> Partner {
        partner("123.456.789-09", TaxIdKind::Cpf, share_text)
    }

    fn cnpj(share_text: &str) -> Partner {
        partner("11.222.333/0001-81", TaxIdKind::Cnpj, share_text)
    }

    #[test]
    fn share_reads_up_to_two_decimals() {
        assert_eq!(share("100").basis_points(), 10_000);
        assert_eq!(share("33.3").basis_points(), 3330);
        assert_eq!(share("0.01").basis_points(), 1);
        assert_eq!(share("33.33").to_string(), "33.33");
        assert_eq!(share("5").to_string(), "5.00");
        for bad in ["", "100.01", "1000", "33.333", "-1", "3,5", ".5", "5."] {
            assert!(bad.parse::<Share>().is_err(), "{bad:?}");
        }
        assert!(Share::from_basis_points(10_001).is_err());
    }

    #[test]
    fn composition_up_to_one_hundred_percent() {
        let full = PartnerComposition {
            partners: vec![cpf("60"), cnpj("40")],
        };
        assert_eq!(full.validate(), Ok(()));
        let partial = PartnerComposition {
            partners: vec![cpf("50")],
        };
        assert_eq!(partial.validate(), Ok(()));
        let over = PartnerComposition {
            partners: vec![cpf("60"), cnpj("40.01")],
        };
        let err = over.validate().unwrap_err();
        assert!(err.0.contains("100.01%"), "{err}");
    }

    #[test]
    fn composition_refuses_empty_and_repeated() {
        let empty = PartnerComposition { partners: vec![] };
        assert!(empty.validate().is_err());
        let repeated = PartnerComposition {
            partners: vec![cpf("10"), cpf("20")],
        };
        let err = repeated.validate().unwrap_err();
        assert!(err.0.contains("partners[2]"), "{err}");
    }

    #[test]
    fn partner_rules() {
        let cei = partner("111111111118", TaxIdKind::Cei, "1");
        assert_eq!(cei.tax_id.kind(), TaxIdKind::Cei);
        assert!(cei.validate().unwrap_err().0.contains("CPF ou CNPJ"));
        let mut p = cpf("10");
        p.qualification = "205".into();
        assert!(p.validate().unwrap_err().0.contains("qualification"));
        let mut p = cpf("10");
        p.exit_date = Some(date(2019, 12, 31));
        assert!(p.validate().unwrap_err().0.contains("exit_date"));
        let mut p = cpf("10");
        p.exit_date = Some(date(2020, 1, 1));
        assert_eq!(p.validate(), Ok(()));
        let mut p = cpf("10");
        p.name = " ".into();
        let err = PartnerComposition { partners: vec![p] }
            .validate()
            .unwrap_err();
        assert!(err.0.starts_with("partners[1]: name"), "{err}");
    }

    #[test]
    fn only_legal_entities_have_partners() {
        assert!(check_client(TaxIdKind::Cnpj).is_ok());
        assert!(check_client(TaxIdKind::Cei).is_ok());
        assert!(check_client(TaxIdKind::Cpf).is_err());
        assert!(check_client(TaxIdKind::Caepf).is_err());
    }

    #[test]
    fn each_composition_ends_the_day_before_the_next() {
        let starts = [date(2020, 3, 15), date(2024, 1, 1)];
        assert_eq!(effective_until(&starts), [Some(date(2023, 12, 31)), None]);
        let at = |d| in_effect(&starts, d, |s| *s).copied();
        assert_eq!(at(date(2020, 3, 14)), None);
        assert_eq!(at(date(2023, 12, 31)), Some(date(2020, 3, 15)));
        assert_eq!(at(date(2024, 1, 1)), Some(date(2024, 1, 1)));
        assert!(check_date(date(1899, 12, 31)).is_err());
    }
}
