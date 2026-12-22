use std::fmt;
use std::str::FromStr;

use crate::{Caepf, Cei, Cnpj, Cpf, DocumentError};

/// Tipo de Inscrição.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TaxIdKind {
    /// CNPJ de pessoa jurídica.
    Cnpj,
    /// CPF de pessoa física.
    Cpf,
    /// CEI, matrícula no INSS.
    Cei,
    /// CAEPF, atividade econômica de pessoa física.
    Caepf,
}

impl TaxIdKind {
    /// Todos os tipos, na ordem de exibição.
    pub const ALL: [Self; 4] = [Self::Cnpj, Self::Cpf, Self::Cei, Self::Caepf];

    /// O nome guardado no banco e usado na API.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Cnpj => "cnpj",
            Self::Cpf => "cpf",
            Self::Cei => "cei",
            Self::Caepf => "caepf",
        }
    }

    /// Valida `value` como Inscrição deste tipo.
    ///
    /// # Errors
    ///
    /// O motivo da recusa: tamanho, caractere, repetição ou dígito
    /// verificador.
    pub fn parse(self, value: &str) -> Result<TaxId, DocumentError> {
        Ok(match self {
            Self::Cnpj => TaxId::Cnpj(value.parse()?),
            Self::Cpf => TaxId::Cpf(value.parse()?),
            Self::Cei => TaxId::Cei(value.parse()?),
            Self::Caepf => TaxId::Caepf(value.parse()?),
        })
    }
}

/// Tipo de Inscrição desconhecido.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("tipo de inscrição desconhecido: {0}")]
pub struct UnknownTaxIdKind(pub String);

impl FromStr for TaxIdKind {
    type Err = UnknownTaxIdKind;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|k| k.as_str() == input)
            .ok_or_else(|| UnknownTaxIdKind(input.to_owned()))
    }
}

impl fmt::Display for TaxIdKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Inscrição: o número que identifica um Cliente perante o fisco.
///
/// O tipo é sempre informado: CNPJ e CAEPF têm o mesmo tamanho.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TaxId {
    /// Pessoa jurídica.
    Cnpj(Cnpj),
    /// Pessoa física.
    Cpf(Cpf),
    /// Matrícula CEI.
    Cei(Cei),
    /// Atividade econômica de pessoa física.
    Caepf(Caepf),
}

impl TaxId {
    /// O tipo da Inscrição.
    #[must_use]
    pub fn kind(&self) -> TaxIdKind {
        match self {
            Self::Cnpj(_) => TaxIdKind::Cnpj,
            Self::Cpf(_) => TaxIdKind::Cpf,
            Self::Cei(_) => TaxIdKind::Cei,
            Self::Caepf(_) => TaxIdKind::Caepf,
        }
    }

    /// Os caracteres sem máscara.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Cnpj(v) => v.as_str(),
            Self::Cpf(v) => v.as_str(),
            Self::Cei(v) => v.as_str(),
            Self::Caepf(v) => v.as_str(),
        }
    }

    /// A raiz do CNPJ, que liga a matriz às filiais; só para CNPJ.
    #[must_use]
    pub fn cnpj_root(&self) -> Option<&str> {
        match self {
            Self::Cnpj(v) => Some(v.root()),
            _ => None,
        }
    }
}

impl fmt::Display for TaxId {
    /// Formata com máscara.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Cnpj(v) => v.fmt(f),
            Self::Cpf(v) => v.fmt(f),
            Self::Cei(v) => v.fmt(f),
            Self::Caepf(v) => v.fmt(f),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_by_explicit_kind() {
        let cpf = TaxIdKind::Cpf.parse("123.456.789-09").unwrap();
        assert_eq!(cpf.kind(), TaxIdKind::Cpf);
        assert_eq!(cpf.as_str(), "12345678909");
        assert_eq!(cpf.cnpj_root(), None);
        let cnpj = TaxIdKind::Cnpj.parse("12.ABC.345/01DE-35").unwrap();
        assert_eq!(cnpj.to_string(), "12.ABC.345/01DE-35");
        assert_eq!(cnpj.cnpj_root(), Some("12ABC345"));
    }

    #[test]
    fn same_digits_differ_by_kind() {
        // Um CNPJ válido não é um CAEPF válido: os verificadores diferem.
        assert!(TaxIdKind::Cnpj.parse("11222333000181").is_ok());
        assert_eq!(
            TaxIdKind::Caepf.parse("11222333000181"),
            Err(DocumentError::CheckDigits)
        );
    }

    #[test]
    fn kind_round_trips_through_text() {
        for kind in TaxIdKind::ALL {
            assert_eq!(kind.as_str().parse::<TaxIdKind>(), Ok(kind));
        }
        assert!("rg".parse::<TaxIdKind>().is_err());
    }
}
