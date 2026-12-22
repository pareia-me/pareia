use std::sync::LazyLock;

use crate::{normalize, rows};

/// Tabela de Natureza Jurídica (CONCLA/IBGE e Receita Federal), montada a
/// partir de duas publicações oficiais, baixadas em 2026-12-21:
///
/// - a tabela de naturezas dos Dados Abertos do CNPJ da Receita Federal,
///   edição 2026-12: 92 códigos, todos atribuídos a CNPJ;
/// - a Tabela 21 do Anexo I dos leiautes do eSocial versão 2.5
///   (consolidada até a NT 19/2020), de onde vêm os acentos e os três
///   códigos de pessoa física que não recebem CNPJ: 402-2 Segurado
///   Especial, 408-1 Contribuinte individual e 411-1 Leiloeiro.
///
/// Total: 95 códigos. Os códigos de "não informada" (`000-0`, `888-5`)
/// ficam de fora.
const DATA: &str = include_str!("../data/legal_natures.tsv");

static NATURES: LazyLock<Vec<LegalNature>> = LazyLock::new(|| {
    let mut all: Vec<LegalNature> = rows::<3>(DATA)
        .filter_map(|[code, cnpj, description]| {
            let digits =
                code.len() == 4 && code.bytes().all(|b| b.is_ascii_digit());
            Some(LegalNature {
                code,
                description,
                category: LegalNatureCategory::from_code(code)
                    .filter(|_| digits)?,
                cnpj: match cnpj {
                    "S" => true,
                    "N" => false,
                    _ => return None,
                },
            })
        })
        .collect();
    all.sort_by_key(|n| n.code);
    all
});

/// Grupo da Tabela de Natureza Jurídica, dado pelo primeiro dígito do
/// código.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LegalNatureCategory {
    /// 1: Administração Pública.
    PublicAdministration,
    /// 2: Entidades Empresariais.
    BusinessEntities,
    /// 3: Entidades sem Fins Lucrativos.
    NonProfitEntities,
    /// 4: Pessoas Físicas.
    NaturalPersons,
    /// 5: Organizações Internacionais e Outras Instituições
    /// Extraterritoriais.
    InternationalOrganizations,
}

impl LegalNatureCategory {
    fn from_code(code: &str) -> Option<Self> {
        match code.as_bytes().first()? {
            b'1' => Some(Self::PublicAdministration),
            b'2' => Some(Self::BusinessEntities),
            b'3' => Some(Self::NonProfitEntities),
            b'4' => Some(Self::NaturalPersons),
            b'5' => Some(Self::InternationalOrganizations),
            _ => None,
        }
    }

    /// Número do grupo, de 1 a 5.
    #[must_use]
    pub fn number(self) -> u8 {
        match self {
            Self::PublicAdministration => 1,
            Self::BusinessEntities => 2,
            Self::NonProfitEntities => 3,
            Self::NaturalPersons => 4,
            Self::InternationalOrganizations => 5,
        }
    }

    /// Nome oficial do grupo.
    #[must_use]
    pub fn description(self) -> &'static str {
        match self {
            Self::PublicAdministration => "Administração Pública",
            Self::BusinessEntities => "Entidades Empresariais",
            Self::NonProfitEntities => "Entidades sem Fins Lucrativos",
            Self::NaturalPersons => "Pessoas Físicas",
            Self::InternationalOrganizations => {
                "Organizações Internacionais e Outras Instituições \
                 Extraterritoriais"
            }
        }
    }
}

/// Natureza jurídica: a forma legal de constituição de um Cliente.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct LegalNature {
    code: &'static str,
    description: &'static str,
    category: LegalNatureCategory,
    cnpj: bool,
}

impl LegalNature {
    /// Código sem máscara, 4 dígitos: `2062`.
    #[must_use]
    pub fn code(&self) -> &'static str {
        self.code
    }

    /// Código com a máscara oficial: `206-2`.
    #[must_use]
    pub fn formatted(&self) -> String {
        format!("{}-{}", &self.code[..3], &self.code[3..])
    }

    /// Descrição oficial: `Sociedade Empresária Limitada`.
    #[must_use]
    pub fn description(&self) -> &'static str {
        self.description
    }

    /// Grupo da tabela.
    #[must_use]
    pub fn category(&self) -> LegalNatureCategory {
        self.category
    }

    /// Se a natureza é do grupo 4, Pessoas Físicas. Algumas recebem CNPJ
    /// (Produtor Rural, Empresa Individual Imobiliária); veja
    /// [`LegalNature::has_cnpj`].
    #[must_use]
    pub fn is_natural_person(&self) -> bool {
        self.category == LegalNatureCategory::NaturalPersons
    }

    /// Se a Receita Federal atribui CNPJ a essa natureza (consta da tabela
    /// de naturezas do CNPJ). Segurado Especial, Contribuinte individual e
    /// Leiloeiro não recebem: se inscrevem por CPF, CEI ou CAEPF.
    #[must_use]
    pub fn has_cnpj(&self) -> bool {
        self.cnpj
    }
}

/// A natureza jurídica pelo código, com ou sem máscara (`206-2` ou
/// `2062`).
#[must_use]
pub fn legal_nature(code: &str) -> Option<&'static LegalNature> {
    let code = normalize(code);
    NATURES
        .binary_search_by(|n| n.code.cmp(code.as_str()))
        .ok()
        .map(|i| &NATURES[i])
}

/// Todas as naturezas jurídicas, em ordem de código.
#[must_use]
pub fn legal_natures() -> &'static [LegalNature] {
    &NATURES
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_with_or_without_mask() {
        let a = legal_nature("206-2").unwrap();
        assert_eq!(a, legal_nature("2062").unwrap());
        assert_eq!(a.formatted(), "206-2");
        assert_eq!(a.description(), "Sociedade Empresária Limitada");
        assert_eq!(a.category(), LegalNatureCategory::BusinessEntities);
        assert!(a.has_cnpj());
        assert!(!a.is_natural_person());
        assert!(legal_nature("0000").is_none());
        assert!(legal_nature("2000").is_none(), "título de grupo");
        assert!(legal_nature("").is_none());
    }

    #[test]
    fn natural_persons_without_cnpj() {
        let ci = legal_nature("408-1").unwrap();
        assert_eq!(ci.description(), "Contribuinte individual");
        assert!(ci.is_natural_person());
        assert!(!ci.has_cnpj());
        let rural = legal_nature("412-0").unwrap();
        assert!(rural.is_natural_person());
        assert!(rural.has_cnpj());
        let without: Vec<_> = legal_natures()
            .iter()
            .filter(|n| !n.has_cnpj())
            .map(LegalNature::code)
            .collect();
        assert_eq!(without, ["4022", "4081", "4111"]);
    }

    #[test]
    fn has_every_code_once() {
        let all = legal_natures();
        assert_eq!(all.len(), 95);
        assert!(all.windows(2).all(|w| w[0].code < w[1].code));
        assert_eq!(LegalNatureCategory::InternationalOrganizations.number(), 5);
    }
}
