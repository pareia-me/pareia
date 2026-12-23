//! Quadro societário por data: cada quadro lista os Sócios e o capital
//! social a partir da sua data e vale até o dia anterior ao quadro
//! seguinte; o último vale sem fim.

use std::fmt;
use std::str::FromStr;

use jiff::civil::Date;
use pareia_core::{Cpf, TaxId, TaxIdKind};
use rust_decimal::Decimal;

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

/// Valor em reais, de zero a 999.999.999.999.999,99, com até duas casas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Money(Decimal);

impl Money {
    /// Zero.
    pub const ZERO: Self = Self(Decimal::from_parts(0, 0, 0, false, 2));

    /// O maior valor: 999.999.999.999.999,99 (cabe em `numeric(17,2)`).
    pub const MAX: Self =
        Self(Decimal::from_parts(0x5d89_ffff, 0x0163_4578, 0, false, 2));

    /// O valor, com até duas casas.
    ///
    /// # Errors
    ///
    /// [`Invalid`] negativo, com mais de duas casas ou acima de
    /// [`Money::MAX`].
    pub fn new(value: Decimal) -> Result<Self, Invalid> {
        if value.is_sign_negative() && !value.is_zero() {
            return Err(invalid("valor negativo"));
        }
        if value.normalize().scale() > 2 {
            return Err(invalid("valor com mais de duas casas"));
        }
        if value > Self::MAX.0 {
            return Err(invalid(format!("valor acima de {}", Self::MAX)));
        }
        let mut value = value.abs();
        value.rescale(2);
        Ok(Self(value))
    }

    /// O valor em reais.
    #[must_use]
    pub fn amount(self) -> Decimal {
        self.0
    }
}

impl FromStr for Money {
    type Err = Invalid;

    /// Lê o valor com ponto e até duas casas: `1500000`, `1500000.5`,
    /// `1500000.50`.
    fn from_str(s: &str) -> Result<Self, Invalid> {
        let bad = || {
            invalid(format!(
                "valor {s:?} inválido; use reais com ponto e até duas \
                 casas, como 1500000.00"
            ))
        };
        let (whole, fraction) = s.split_once('.').unwrap_or((s, ""));
        let all_digits = |p: &str| p.bytes().all(|b| b.is_ascii_digit());
        if whole.is_empty()
            || whole.len() > 15
            || fraction.len() > 2
            || (s.contains('.') && fraction.is_empty())
            || !all_digits(whole)
            || !all_digits(fraction)
        {
            return Err(bad());
        }
        Self::new(s.parse().map_err(|_| bad())?)
    }
}

impl fmt::Display for Money {
    /// Escreve com ponto e duas casas: `1500000.00`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Qualificações de Sócio que exigem representante: incapaz, menor,
/// comanditário incapaz, titular incapaz e titular menor.
pub const REPRESENTED: [&str; 5] = ["29", "30", "58", "67", "68"];

/// Qualificação de beneficiário final na tabela de qualificação de sócios
/// da Receita Federal, para quem não é Sócio.
pub const BENEFICIAL_OWNER: &str = "69";

/// Quem representa um Sócio menor, incapaz ou residente no exterior.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartnerRepresentative {
    /// CPF.
    pub cpf: Cpf,
    /// Nome.
    pub name: String,
    /// Qualificação na tabela de qualificação de sócios da Receita Federal,
    /// 2 dígitos: 17 procurador, 09 curador, 14 mãe, 15 pai, 35 tutor.
    pub qualification: String,
}

impl PartnerRepresentative {
    fn validate(&self) -> Result<(), Invalid> {
        required("representative.name", &self.name)?;
        digits("representative.qualification", Some(&self.qualification), 2)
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
    /// Capital integralizado.
    pub paid_in_capital: Option<Money>,
    /// Capital a integralizar.
    pub unpaid_capital: Option<Money>,
    /// Representante do Sócio.
    pub representative: Option<PartnerRepresentative>,
    /// Beneficiário final do Cliente: só pessoa física.
    pub beneficial_owner: bool,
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
        if let Some(rep) = &self.representative {
            rep.validate()?;
            if rep.cpf.as_str() == self.tax_id.as_str() {
                return Err(invalid("representative.cpf é o do próprio sócio"));
            }
        } else if REPRESENTED.contains(&self.qualification.as_str()) {
            return Err(invalid(format!(
                "sócio com qualificação {} precisa de representative",
                self.qualification
            )));
        }
        if self.beneficial_owner && self.tax_id.kind() != TaxIdKind::Cpf {
            return Err(invalid("beneficial_owner só para sócio com CPF"));
        }
        if self.qualification == BENEFICIAL_OWNER && !self.beneficial_owner {
            return Err(invalid(format!(
                "qualificação {BENEFICIAL_OWNER} exige beneficial_owner"
            )));
        }
        Ok(())
    }

    /// Capital integralizado mais o a integralizar; `None` sem nenhum dos
    /// dois.
    #[must_use]
    pub fn capital(&self) -> Option<Decimal> {
        match (self.paid_in_capital, self.unpaid_capital) {
            (None, None) => None,
            (paid, unpaid) => Some(
                paid.unwrap_or(Money::ZERO).amount()
                    + unpaid.unwrap_or(Money::ZERO).amount(),
            ),
        }
    }
}

/// O capital social e os Sócios de um quadro societário, na ordem do
/// cadastro.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartnerComposition {
    /// Capital social.
    pub share_capital: Option<Money>,
    /// Os Sócios.
    pub partners: Vec<Partner>,
}

impl PartnerComposition {
    /// Confere o quadro: pelo menos um Sócio, cada um válido, a mesma
    /// Inscrição uma vez só, a soma das participações até 100% e o capital
    /// social acima de zero. Com capital de algum Sócio, o quadro precisa
    /// do capital social, e a soma do capital dos Sócios vai até ele.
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
        self.validate_capital()
    }

    fn validate_capital(&self) -> Result<(), Invalid> {
        if self.share_capital == Some(Money::ZERO) {
            return Err(invalid("share_capital é maior que zero"));
        }
        let Some(partners) = self
            .partners
            .iter()
            .filter_map(Partner::capital)
            .reduce(|a, b| a + b)
        else {
            return Ok(());
        };
        let Some(share_capital) = self.share_capital else {
            return Err(invalid(
                "capital de sócio exige share_capital no quadro",
            ));
        };
        if partners > share_capital.amount() {
            return Err(invalid(format!(
                "a soma do capital dos sócios é {partners}, acima do \
                 share_capital de {share_capital}"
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
            paid_in_capital: None,
            unpaid_capital: None,
            representative: None,
            beneficial_owner: false,
        }
    }

    fn money(s: &str) -> Money {
        s.parse().unwrap()
    }

    fn composition(partners: Vec<Partner>) -> PartnerComposition {
        PartnerComposition {
            share_capital: None,
            partners,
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
        let full = composition(vec![cpf("60"), cnpj("40")]);
        assert_eq!(full.validate(), Ok(()));
        let partial = composition(vec![cpf("50")]);
        assert_eq!(partial.validate(), Ok(()));
        let over = composition(vec![cpf("60"), cnpj("40.01")]);
        let err = over.validate().unwrap_err();
        assert!(err.0.contains("100.01%"), "{err}");
    }

    #[test]
    fn composition_refuses_empty_and_repeated() {
        let empty = composition(vec![]);
        assert!(empty.validate().is_err());
        let repeated = composition(vec![cpf("10"), cpf("20")]);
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
        let err = composition(vec![p]).validate().unwrap_err();
        assert!(err.0.starts_with("partners[1]: name"), "{err}");
    }

    #[test]
    fn money_reads_up_to_two_decimals() {
        assert_eq!(money("1500000").to_string(), "1500000.00");
        assert_eq!(money("1500000.5").to_string(), "1500000.50");
        assert_eq!(money("0.01").amount(), Decimal::new(1, 2));
        assert_eq!(Money::ZERO.to_string(), "0.00");
        assert_eq!(money("999999999999999.99"), Money::MAX);
        for bad in [
            "",
            "-1",
            "1,5",
            "1.555",
            ".5",
            "5.",
            "1e3",
            "+1",
            " 1",
            "1000000000000000",
        ] {
            assert!(bad.parse::<Money>().is_err(), "{bad:?}");
        }
        assert!(Money::new(Decimal::new(-1, 0)).is_err());
        assert!(Money::new(Decimal::new(1001, 3)).is_err());
        assert_eq!(Money::new(Decimal::new(1500, 3)), Ok(money("1.5")));
        assert_eq!(Money::new(Decimal::new(1, 0)).unwrap().to_string(), "1.00");
    }

    #[test]
    fn partners_capital_goes_up_to_the_share_capital() {
        let mut a = cpf("60");
        a.paid_in_capital = Some(money("6000"));
        let mut b = cnpj("40");
        b.paid_in_capital = Some(money("3000"));
        b.unpaid_capital = Some(money("1000"));
        assert_eq!(b.capital(), Some(Decimal::new(4000, 0)));
        assert_eq!(cpf("1").capital(), None);
        let mut c = PartnerComposition {
            share_capital: Some(money("10000")),
            partners: vec![a, b],
        };
        assert_eq!(c.validate(), Ok(()));
        // Abaixo do capital, como participações abaixo de 100%.
        c.share_capital = Some(money("20000"));
        assert_eq!(c.validate(), Ok(()));
        c.share_capital = Some(money("9999.99"));
        let err = c.validate().unwrap_err();
        assert!(err.0.contains("10000.00"), "{err}");
        assert!(err.0.contains("9999.99"), "{err}");
        c.share_capital = None;
        assert!(c.validate().unwrap_err().0.contains("share_capital"));
        c.share_capital = Some(Money::ZERO);
        assert!(c.validate().unwrap_err().0.contains("maior que zero"));
        // Só o capital social, sem o dos Sócios.
        let only_total = PartnerComposition {
            share_capital: Some(money("1500000")),
            partners: vec![cpf("100")],
        };
        assert_eq!(only_total.validate(), Ok(()));
    }

    #[test]
    fn representative_of_a_partner() {
        let rep = PartnerRepresentative {
            cpf: "529.982.247-25".parse().unwrap(),
            name: "Mãe".into(),
            qualification: "14".into(),
        };
        let mut minor = cpf("10");
        minor.qualification = "30".into();
        let err = minor.validate().unwrap_err();
        assert!(err.0.contains("representative"), "{err}");
        minor.representative = Some(rep.clone());
        assert_eq!(minor.validate(), Ok(()));
        let mut own = rep.clone();
        own.cpf = "123.456.789-09".parse().unwrap();
        minor.representative = Some(own);
        assert!(minor.validate().unwrap_err().0.contains("próprio"));
        let mut bad = rep.clone();
        bad.qualification = "1".into();
        minor.representative = Some(bad);
        let err = minor.validate().unwrap_err();
        assert!(err.0.contains("representative.qualification"), "{err}");
        let mut unnamed = rep;
        unnamed.name = " ".into();
        minor.representative = Some(unnamed);
        let err = minor.validate().unwrap_err();
        assert!(err.0.contains("representative.name"), "{err}");
    }

    #[test]
    fn beneficial_owner_is_a_natural_person() {
        let mut p = cpf("30");
        p.beneficial_owner = true;
        assert_eq!(p.validate(), Ok(()));
        let mut company = cnpj("30");
        company.beneficial_owner = true;
        assert!(company.validate().unwrap_err().0.contains("CPF"));
        let mut owner = cpf("0");
        owner.qualification = BENEFICIAL_OWNER.into();
        assert!(owner.validate().unwrap_err().0.contains("beneficial_owner"));
        owner.beneficial_owner = true;
        assert_eq!(owner.validate(), Ok(()));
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
