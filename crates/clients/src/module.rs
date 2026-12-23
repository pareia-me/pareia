//! Módulos usados: as áreas em que o Escritório atende o Cliente.

use std::fmt;
use std::str::FromStr;

use crate::Invalid;

/// Uma área em que o Escritório atende o Cliente.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Module {
    /// Contabilidade.
    Accounting,
    /// Escrita fiscal.
    Fiscal,
    /// Folha de pagamento.
    Payroll,
    /// Patrimônio.
    FixedAssets,
    /// Lalur.
    Lalur,
    /// Honorários.
    Fees,
    /// Societário: registro e legalização.
    Corporate,
    /// Protocolo de entrega de documentos.
    DocumentDelivery,
}

impl Module {
    /// Todos os módulos, na ordem de exibição.
    pub const ALL: [Self; 8] = [
        Self::Accounting,
        Self::Fiscal,
        Self::Payroll,
        Self::FixedAssets,
        Self::Lalur,
        Self::Fees,
        Self::Corporate,
        Self::DocumentDelivery,
    ];

    /// Os módulos que calculam, na ordem de exibição: só eles têm Data de
    /// corte e Fechamento.
    pub const COMPUTING: [Self; 5] = [
        Self::Accounting,
        Self::Fiscal,
        Self::Payroll,
        Self::FixedAssets,
        Self::Lalur,
    ];

    /// Se o módulo calcula (escrituração, apuração, folha, depreciação,
    /// Lalur) e por isso tem Data de corte e Fechamento.
    #[must_use]
    pub fn computes(self) -> bool {
        Self::COMPUTING.contains(&self)
    }

    /// O nome em texto, como `fixed_assets`.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Accounting => "accounting",
            Self::Fiscal => "fiscal",
            Self::Payroll => "payroll",
            Self::FixedAssets => "fixed_assets",
            Self::Lalur => "lalur",
            Self::Fees => "fees",
            Self::Corporate => "corporate",
            Self::DocumentDelivery => "document_delivery",
        }
    }
}

impl FromStr for Module {
    type Err = Invalid;

    fn from_str(s: &str) -> Result<Self, Invalid> {
        Self::ALL
            .into_iter()
            .find(|m| m.as_str() == s)
            .ok_or_else(|| Invalid(format!("módulo {s:?} desconhecido")))
    }
}

impl fmt::Display for Module {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_round_trip() {
        for m in Module::ALL {
            assert_eq!(m.as_str().parse::<Module>(), Ok(m));
        }
        assert!("atualizar".parse::<Module>().is_err());
    }

    #[test]
    fn only_computing_modules_compute() {
        let computing: Vec<_> =
            Module::ALL.into_iter().filter(|m| m.computes()).collect();
        assert_eq!(computing, Module::COMPUTING);
        assert!(!Module::Fees.computes());
        assert!(!Module::DocumentDelivery.computes());
    }

    #[test]
    fn order_follows_all() {
        let mut sorted = Module::ALL;
        sorted.sort();
        assert_eq!(sorted, Module::ALL);
    }
}
