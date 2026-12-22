//! Tipos básicos compartilhados pelos módulos do pareia.

mod caepf;
mod cei;
mod cnpj;
mod cpf;
mod tax_id;
mod year_month;

pub use caepf::Caepf;
pub use cei::Cei;
pub use cnpj::Cnpj;
pub use cpf::Cpf;
pub use tax_id::{TaxId, TaxIdKind, UnknownTaxIdKind};
pub use year_month::{InvalidYearMonth, YearMonth};

/// Motivo pelo qual uma Inscrição (CNPJ, CPF, CEI ou CAEPF) foi recusada.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum DocumentError {
    /// Quantidade de caracteres diferente da esperada, sem contar a máscara.
    #[error("esperados {expected} caracteres, recebidos {found}")]
    Length {
        /// Quantidade esperada.
        expected: usize,
        /// Quantidade recebida.
        found: usize,
    },
    /// Caractere fora do permitido na posição.
    #[error("caractere inválido {found:?} na posição {position}")]
    Character {
        /// Posição, a partir de 1, sem contar a máscara.
        position: usize,
        /// Caractere recebido.
        found: char,
    },
    /// Todos os caracteres iguais, como `000.000.000-00`.
    #[error("todos os caracteres são iguais")]
    Repeated,
    /// Dígitos verificadores não conferem.
    #[error("dígitos verificadores não conferem")]
    CheckDigits,
}

/// Remove a máscara (`.`, `/`, `-` e espaços) e passa letras para
/// maiúsculas.
fn normalize(input: &str) -> String {
    input
        .chars()
        .filter(|c| !matches!(c, '.' | '/' | '-' | ' '))
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

/// Dígito verificador módulo 11: resto menor que 2 vira 0.
fn mod11(values: impl Iterator<Item = u32>, weights: &[u32]) -> u8 {
    let sum: u32 = values.zip(weights).map(|(v, w)| v * w).sum();
    let rest = sum % 11;
    // O resto é menor que 11, então cabe em u8.
    if rest < 2 {
        0
    } else {
        u8::try_from(11 - rest).unwrap_or(0)
    }
}

/// Remove a máscara e confere tamanho, dígitos e repetição; devolve os
/// dígitos em ASCII.
fn digits<const N: usize>(input: &str) -> Result<[u8; N], DocumentError> {
    let s = normalize(input);
    let found = s.chars().count();
    if found != N {
        return Err(DocumentError::Length { expected: N, found });
    }
    if let Some((i, c)) =
        s.chars().enumerate().find(|(_, c)| !c.is_ascii_digit())
    {
        return Err(DocumentError::Character {
            position: i + 1,
            found: c,
        });
    }
    let bytes: [u8; N] = s
        .as_bytes()
        .try_into()
        .map_err(|_| DocumentError::Length { expected: N, found })?;
    if bytes.iter().all(|b| *b == bytes[0]) {
        return Err(DocumentError::Repeated);
    }
    Ok(bytes)
}
