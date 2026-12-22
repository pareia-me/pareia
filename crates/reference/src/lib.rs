//! Tabelas de referência oficiais usadas no cadastro de Clientes: UFs,
//! municípios do IBGE, CNAE e natureza jurídica.
//!
//! Os dados vêm embutidos no binário (arquivos em `data/`) e são lidos na
//! primeira consulta. Cada tabela informa a fonte e a data em que foi
//! baixada; `data/README.md` explica como atualizar.
//!
//! As consultas aceitam o código com ou sem máscara (`4721-1/02` ou
//! `4721102`, `206-2` ou `2062`) e devolvem `None` para código
//! desconhecido.

mod cnae;
mod legal_nature;
mod municipality;
mod state;

pub use cnae::{Cnae, CnaeLevel, cnae, cnae_entries, cnae_entry};
pub use legal_nature::{
    LegalNature, LegalNatureCategory, legal_nature, legal_natures,
};
pub use municipality::{
    Municipality, municipalities, municipalities_in, municipality,
};
pub use state::{Region, State, state, states};

/// Remove a máscara (`.`, `/`, `-` e espaços) e passa letras para
/// maiúsculas.
fn normalize(input: &str) -> String {
    input
        .chars()
        .filter(|c| !matches!(c, '.' | '/' | '-' | ' '))
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

/// Linhas de um arquivo TSV embutido, separadas em colunas; linhas com
/// outra quantidade de colunas são ignoradas (os testes conferem as
/// contagens).
fn rows<const N: usize>(
    data: &'static str,
) -> impl Iterator<Item = [&'static str; N]> {
    data.lines().filter_map(|line| {
        let mut columns = line.split('\t');
        let row: [Option<&'static str>; N] =
            std::array::from_fn(|_| columns.next());
        if columns.next().is_some() || row.iter().any(Option::is_none) {
            return None;
        }
        Some(row.map(Option::unwrap_or_default))
    })
}
