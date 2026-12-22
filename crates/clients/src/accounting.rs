//! Organização contábil e Contador: quem responde tecnicamente pelos
//! Clientes do Escritório perante o CRC.

use std::fmt;
use std::str::FromStr;

use pareia_core::{Cnpj, Cpf};

use crate::check::{email, invalid, required};
use crate::{Invalid, STATES};

/// Registro no Conselho Regional de Contabilidade, como `1SP123456/O-7`:
/// prefixo opcional (1 para pessoa física, 2 para pessoa jurídica), UF do
/// conselho, número, `/`, letra da categoria e dígito opcional.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Crc(String);

impl Crc {
    /// O registro em maiúsculas, sem espaços.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// A UF do conselho.
    #[must_use]
    pub fn state(&self) -> &str {
        let start = usize::from(self.prefix().is_some());
        &self.0[start..start + 2]
    }

    /// O prefixo: `1` para pessoa física, `2` para pessoa jurídica.
    #[must_use]
    pub fn prefix(&self) -> Option<char> {
        self.0.chars().next().filter(char::is_ascii_digit)
    }
}

impl FromStr for Crc {
    type Err = Invalid;

    fn from_str(input: &str) -> Result<Self, Invalid> {
        let s: String = input
            .chars()
            .filter(|c| !c.is_whitespace())
            .map(|c| c.to_ascii_uppercase())
            .collect();
        let bad = || {
            invalid(format!(
                "crc {input:?} inválido; use UF, número, / e categoria, \
                 como 1SP123456/O-7"
            ))
        };
        let rest = s.strip_prefix(['1', '2']).unwrap_or(&s);
        let (state, rest) = rest.split_at_checked(2).ok_or_else(bad)?;
        if !STATES.contains(&state) {
            return Err(bad());
        }
        let (number, category) = rest.split_once('/').ok_or_else(bad)?;
        if number.is_empty()
            || number.len() > 6
            || !number.bytes().all(|b| b.is_ascii_digit())
        {
            return Err(bad());
        }
        let (letter, digit) = match category.split_once('-') {
            Some((letter, digit)) => (letter, Some(digit)),
            None => (category, None),
        };
        let digit_ok = digit.is_none_or(|d| {
            d.len() == 1 && d.bytes().all(|b| b.is_ascii_digit())
        });
        if letter.len() != 1
            || !letter.bytes().all(|b| b.is_ascii_uppercase())
            || !digit_ok
        {
            return Err(bad());
        }
        Ok(Self(s))
    }
}

impl fmt::Display for Crc {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Uma Organização contábil do Escritório.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountingFirm {
    /// Razão social.
    pub legal_name: String,
    /// CNPJ.
    pub cnpj: Cnpj,
    /// Registro da pessoa jurídica no CRC.
    pub crc: Crc,
}

impl AccountingFirm {
    /// Confere a Organização contábil: razão social obrigatória e CRC que
    /// não seja de pessoa física.
    ///
    /// # Errors
    ///
    /// [`Invalid`] com o campo recusado.
    pub fn validate(&self) -> Result<(), Invalid> {
        required("legal_name", &self.legal_name)?;
        if self.crc.prefix() == Some('1') {
            return Err(invalid(format!(
                "crc {} é de pessoa física; a Organização contábil usa o \
                 registro de pessoa jurídica",
                self.crc
            )));
        }
        Ok(())
    }
}

/// Um Contador do Escritório.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Accountant {
    /// Nome.
    pub name: String,
    /// CPF.
    pub cpf: Cpf,
    /// Registro da pessoa física no CRC.
    pub crc: Crc,
    /// E-mail.
    pub email: Option<String>,
}

impl Accountant {
    /// Confere o Contador: nome obrigatório, CRC que não seja de pessoa
    /// jurídica e e-mail válido.
    ///
    /// # Errors
    ///
    /// [`Invalid`] com o campo recusado.
    pub fn validate(&self) -> Result<(), Invalid> {
        required("name", &self.name)?;
        if self.crc.prefix() == Some('2') {
            return Err(invalid(format!(
                "crc {} é de pessoa jurídica; o Contador usa o registro de \
                 pessoa física",
                self.crc
            )));
        }
        email("email", self.email.as_ref())?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn crc(s: &str) -> Crc {
        s.parse().unwrap()
    }

    #[test]
    fn crc_formats() {
        let c = crc(" 1sp123456/o-7 ");
        assert_eq!(c.as_str(), "1SP123456/O-7");
        assert_eq!(c.state(), "SP");
        assert_eq!(c.prefix(), Some('1'));
        let c = crc("SP123456/O");
        assert_eq!(c.state(), "SP");
        assert_eq!(c.prefix(), None);
        assert_eq!(crc("2RJ012345/O-1").prefix(), Some('2'));
        for bad in [
            "",
            "1XX123456/O-7",
            "1SP/O-7",
            "1SP1234567/O-7",
            "1SP123456",
            "1SP123456/-7",
            "1SP123456/OO-7",
            "1SP123456/O-",
            "1SP123456/O-77",
            "3SP123456/O",
        ] {
            assert!(bad.parse::<Crc>().is_err(), "{bad:?}");
        }
    }

    #[test]
    fn firm_and_accountant_use_their_own_registration() {
        let firm = AccountingFirm {
            legal_name: "Organização Contábil Ltda".into(),
            cnpj: "11.222.333/0001-81".parse().unwrap(),
            crc: crc("2SP012345/O-1"),
        };
        assert_eq!(firm.validate(), Ok(()));
        let person_crc = AccountingFirm {
            crc: crc("1SP123456/O-7"),
            ..firm.clone()
        };
        assert!(person_crc.validate().is_err());
        let unnamed = AccountingFirm {
            legal_name: " ".into(),
            ..firm
        };
        assert!(unnamed.validate().is_err());

        let accountant = Accountant {
            name: "Contadora".into(),
            cpf: "123.456.789-09".parse().unwrap(),
            crc: crc("1SP123456/O-7"),
            email: None,
        };
        assert_eq!(accountant.validate(), Ok(()));
        let firm_crc = Accountant {
            crc: crc("2SP012345/O-1"),
            ..accountant.clone()
        };
        assert!(firm_crc.validate().is_err());
        let bad_email = Accountant {
            email: Some("sem-arroba".into()),
            ..accountant
        };
        assert!(bad_email.validate().is_err());
    }
}
