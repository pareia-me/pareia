//! Escrituração contábil em partida dobrada.
//!
//! Um [`Batch`] (Lote) só existe se a soma dos débitos for igual à soma dos
//! créditos. Os formatos 1:1, 1:N, N:1 e N:N são apenas Lotes com mais ou
//! menos [`Entry`] (Lançamentos) de cada lado.

use rust_decimal::Decimal;

/// Identificador de uma Conta analítica do Plano de contas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AccountId(pub u64);

/// Lado de um Lançamento.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Side {
    /// Débito.
    Debit,
    /// Crédito.
    Credit,
}

/// Um débito ou crédito de um valor numa Conta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// Conta movimentada.
    pub account: AccountId,
    /// Débito ou crédito.
    pub side: Side,
    /// Valor em reais, positivo e com no máximo duas casas decimais.
    pub amount: Decimal,
}

impl Entry {
    /// Débito de `amount` em `account`.
    #[must_use]
    pub fn debit(account: AccountId, amount: Decimal) -> Self {
        Self {
            account,
            side: Side::Debit,
            amount,
        }
    }

    /// Crédito de `amount` em `account`.
    #[must_use]
    pub fn credit(account: AccountId, amount: Decimal) -> Self {
        Self {
            account,
            side: Side::Credit,
            amount,
        }
    }
}

/// Motivo pelo qual um Lote foi recusado.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum BatchError {
    /// Falta ao menos um débito ou ao menos um crédito.
    #[error("o Lote precisa de ao menos um débito e um crédito")]
    MissingSide,
    /// Valor zero ou negativo.
    #[error("Lançamento {index}: valor {amount} não é positivo")]
    NonPositiveAmount {
        /// Posição do Lançamento no Lote, a partir de 0.
        index: usize,
        /// Valor recebido.
        amount: Decimal,
    },
    /// Valor com mais de duas casas decimais.
    #[error(
        "Lançamento {index}: valor {amount} tem mais de duas casas decimais"
    )]
    FractionalCents {
        /// Posição do Lançamento no Lote, a partir de 0.
        index: usize,
        /// Valor recebido.
        amount: Decimal,
    },
    /// Débitos e créditos com somas diferentes.
    #[error("débitos {debits} diferentes dos créditos {credits}")]
    Unbalanced {
        /// Soma dos débitos.
        debits: Decimal,
        /// Soma dos créditos.
        credits: Decimal,
    },
}

/// Lote: Lançamentos registrados juntos, com débitos iguais aos créditos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Batch {
    entries: Vec<Entry>,
    total: Decimal,
}

impl Batch {
    /// Monta um Lote, conferindo valores e o fechamento.
    ///
    /// # Errors
    ///
    /// Recusa valores não positivos ou com frações de centavo, Lotes sem
    /// débito ou sem crédito e Lotes em que débitos e créditos diferem.
    pub fn new(entries: Vec<Entry>) -> Result<Self, BatchError> {
        let mut debits = Decimal::ZERO;
        let mut credits = Decimal::ZERO;
        let (mut has_debit, mut has_credit) = (false, false);
        for (index, entry) in entries.iter().enumerate() {
            let amount = entry.amount;
            if amount <= Decimal::ZERO {
                return Err(BatchError::NonPositiveAmount { index, amount });
            }
            if amount.round_dp(2) != amount {
                return Err(BatchError::FractionalCents { index, amount });
            }
            match entry.side {
                Side::Debit => {
                    debits += amount;
                    has_debit = true;
                }
                Side::Credit => {
                    credits += amount;
                    has_credit = true;
                }
            }
        }
        if !(has_debit && has_credit) {
            return Err(BatchError::MissingSide);
        }
        if debits != credits {
            return Err(BatchError::Unbalanced { debits, credits });
        }
        Ok(Self {
            entries,
            total: debits,
        })
    }

    /// Os Lançamentos, na ordem em que foram informados.
    #[must_use]
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// O valor do Lote: a soma dos débitos, igual à soma dos créditos.
    #[must_use]
    pub fn total(&self) -> Decimal {
        self.total
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn brl(s: &str) -> Decimal {
        s.parse().unwrap()
    }

    const CASH: AccountId = AccountId(5);
    const BANK: AccountId = AccountId(7);
    const REVENUE: AccountId = AccountId(301);
    const TAX: AccountId = AccountId(410);

    #[test]
    fn one_to_one() {
        let batch = Batch::new(vec![
            Entry::debit(BANK, brl("100.00")),
            Entry::credit(CASH, brl("100.00")),
        ])
        .unwrap();
        assert_eq!(batch.total(), brl("100.00"));
        assert_eq!(batch.entries().len(), 2);
    }

    #[test]
    fn one_to_many_and_many_to_many() {
        assert!(
            Batch::new(vec![
                Entry::debit(BANK, brl("1000.00")),
                Entry::credit(REVENUE, brl("963.50")),
                Entry::credit(TAX, brl("36.50")),
            ])
            .is_ok()
        );
        assert!(
            Batch::new(vec![
                Entry::debit(BANK, brl("0.10")),
                Entry::debit(CASH, brl("0.20")),
                Entry::credit(REVENUE, brl("0.15")),
                Entry::credit(TAX, brl("0.15")),
            ])
            .is_ok()
        );
    }

    #[test]
    fn decimal_sums_are_exact() {
        // 0,1 + 0,2 em ponto flutuante não dá 0,3.
        let batch = Batch::new(vec![
            Entry::debit(BANK, brl("0.1")),
            Entry::debit(CASH, brl("0.2")),
            Entry::credit(REVENUE, brl("0.3")),
        ])
        .unwrap();
        assert_eq!(batch.total(), brl("0.30"));
    }

    #[test]
    fn rejects_unbalanced() {
        assert_eq!(
            Batch::new(vec![
                Entry::debit(BANK, brl("100.00")),
                Entry::credit(REVENUE, brl("99.99")),
            ]),
            Err(BatchError::Unbalanced {
                debits: brl("100.00"),
                credits: brl("99.99"),
            })
        );
    }

    #[test]
    fn rejects_missing_side() {
        assert_eq!(Batch::new(vec![]), Err(BatchError::MissingSide));
        assert_eq!(
            Batch::new(vec![Entry::debit(BANK, brl("1.00"))]),
            Err(BatchError::MissingSide)
        );
    }

    #[test]
    fn rejects_non_positive_and_fractional_cents() {
        assert_eq!(
            Batch::new(vec![
                Entry::debit(BANK, brl("0")),
                Entry::credit(REVENUE, brl("0")),
            ]),
            Err(BatchError::NonPositiveAmount {
                index: 0,
                amount: brl("0"),
            })
        );
        assert_eq!(
            Batch::new(vec![
                Entry::debit(BANK, brl("10.00")),
                Entry::credit(REVENUE, brl("10.001")),
            ]),
            Err(BatchError::FractionalCents {
                index: 1,
                amount: brl("10.001"),
            })
        );
    }
}
