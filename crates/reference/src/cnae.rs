use std::sync::LazyLock;

use crate::{normalize, rows};

/// CNAE 2.3 (Classificação Nacional de Atividades Econômicas), da CONCLA/
/// IBGE (API de CNAE, `v2/cnae/subclasses`), baixada em 2026-12-21: 21
/// seções, 87 divisões, 283 grupos, 671 classes e 1.332 subclasses. Seções,
/// divisões, grupos e classes vêm da hierarquia de cada subclasse; as duas
/// classes que não têm subclasse (47.90-3 e 70.10-7) ficam de fora.
const DATA: &str = include_str!("../data/cnae.tsv");

/// Ordenadas por nível e, dentro do nível, por código.
static ENTRIES: LazyLock<Vec<Cnae>> = LazyLock::new(|| {
    let mut all: Vec<Cnae> = rows::<3>(DATA)
        .filter_map(|[code, parent, description]| {
            Some(Cnae {
                level: CnaeLevel::from_code(code)?,
                code,
                parent,
                description,
            })
        })
        .collect();
    all.sort_by(|a, b| (a.level, a.code).cmp(&(b.level, b.code)));
    all
});

/// Nível da hierarquia da CNAE.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CnaeLevel {
    /// Seção, uma letra: `G`.
    Section,
    /// Divisão, 2 dígitos: `47`.
    Division,
    /// Grupo, 3 dígitos: `47.2`.
    Group,
    /// Classe, 5 dígitos: `47.21-1`.
    Class,
    /// Subclasse, 7 dígitos: `4721-1/02`. É o nível usado no cadastro.
    Subclass,
}

impl CnaeLevel {
    fn from_code(code: &str) -> Option<Self> {
        let digits = code.bytes().all(|b| b.is_ascii_digit());
        match code.len() {
            1 if code.bytes().all(|b| b.is_ascii_uppercase()) => {
                Some(Self::Section)
            }
            2 if digits => Some(Self::Division),
            3 if digits => Some(Self::Group),
            5 if digits => Some(Self::Class),
            7 if digits => Some(Self::Subclass),
            _ => None,
        }
    }
}

/// Um item da CNAE, de qualquer nível.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Cnae {
    level: CnaeLevel,
    code: &'static str,
    parent: &'static str,
    description: &'static str,
}

impl Cnae {
    /// Nível na hierarquia.
    #[must_use]
    pub fn level(&self) -> CnaeLevel {
        self.level
    }

    /// Código sem máscara: `4721102`, `47211`, `472`, `47` ou `G`.
    #[must_use]
    pub fn code(&self) -> &'static str {
        self.code
    }

    /// Descrição oficial, em maiúsculas como na publicação do IBGE.
    #[must_use]
    pub fn description(&self) -> &'static str {
        self.description
    }

    /// Código com a máscara oficial do nível: `4721-1/02`, `47.21-1`,
    /// `47.2`, `47` ou `G`.
    #[must_use]
    pub fn formatted(&self) -> String {
        let c = self.code;
        match self.level {
            CnaeLevel::Section | CnaeLevel::Division => c.to_owned(),
            CnaeLevel::Group => format!("{}.{}", &c[..2], &c[2..]),
            CnaeLevel::Class => {
                format!("{}.{}-{}", &c[..2], &c[2..4], &c[4..])
            }
            CnaeLevel::Subclass => {
                format!("{}-{}/{}", &c[..4], &c[4..5], &c[5..])
            }
        }
    }

    /// O item do nível acima; `None` para seção.
    #[must_use]
    pub fn parent(&self) -> Option<&'static Cnae> {
        find(self.parent)
    }

    /// A seção a que o item pertence; a própria seção, se for uma.
    #[must_use]
    pub fn section(&'static self) -> &'static Cnae {
        let mut item = self;
        while let Some(parent) = item.parent() {
            item = parent;
        }
        item
    }
}

fn find(code: &str) -> Option<&'static Cnae> {
    let level = CnaeLevel::from_code(code)?;
    ENTRIES
        .binary_search_by(|e| (e.level, e.code).cmp(&(level, code)))
        .ok()
        .map(|i| &ENTRIES[i])
}

/// A subclasse da CNAE pelo código, com ou sem máscara (`4721-1/02` ou
/// `4721102`). Só subclasses: é o nível que identifica a atividade de um
/// Cliente.
#[must_use]
pub fn cnae(code: &str) -> Option<&'static Cnae> {
    cnae_entry(code).filter(|e| e.level == CnaeLevel::Subclass)
}

/// Um item da CNAE de qualquer nível pelo código, com ou sem máscara:
/// `G`, `47`, `47.2`, `47.21-1` ou `4721-1/02`.
#[must_use]
pub fn cnae_entry(code: &str) -> Option<&'static Cnae> {
    find(&normalize(code))
}

/// Todos os itens da CNAE, ordenados por nível (seções primeiro,
/// subclasses por último) e por código dentro do nível.
#[must_use]
pub fn cnae_entries() -> &'static [Cnae] {
    &ENTRIES
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_subclass_with_or_without_mask() {
        let a = cnae("4721-1/02").unwrap();
        let b = cnae("4721102").unwrap();
        assert_eq!(a, b);
        assert_eq!(a.formatted(), "4721-1/02");
        assert_eq!(
            a.description(),
            "PADARIA E CONFEITARIA COM PREDOMINÂNCIA DE REVENDA"
        );
        assert!(cnae("4721101").is_none(), "extinta na CNAE 2.3");
        assert!(cnae("47").is_none(), "divisão não é subclasse");
        assert!(cnae("").is_none());
    }

    #[test]
    fn walks_the_hierarchy() {
        let sub = cnae("6920601").unwrap();
        let class = sub.parent().unwrap();
        assert_eq!(class.formatted(), "69.20-6");
        let group = class.parent().unwrap();
        assert_eq!(group.formatted(), "69.2");
        let division = group.parent().unwrap();
        assert_eq!(division.code(), "69");
        let section = division.parent().unwrap();
        assert_eq!(section.code(), "M");
        assert!(section.parent().is_none());
        assert_eq!(sub.section(), section);
        assert_eq!(cnae_entry("m").unwrap(), section);
        assert_eq!(cnae_entry("69.20-6").unwrap(), class);
    }

    #[test]
    fn has_every_level() {
        let count =
            |level| cnae_entries().iter().filter(|e| e.level == level).count();
        assert_eq!(count(CnaeLevel::Section), 21);
        assert_eq!(count(CnaeLevel::Division), 87);
        assert_eq!(count(CnaeLevel::Group), 283);
        assert_eq!(count(CnaeLevel::Class), 671);
        assert_eq!(count(CnaeLevel::Subclass), 1332);
        assert_eq!(cnae_entries().len(), 2394);
        for e in cnae_entries() {
            if e.level != CnaeLevel::Section {
                assert!(e.parent().is_some(), "{} sem pai", e.code);
            }
        }
    }
}
