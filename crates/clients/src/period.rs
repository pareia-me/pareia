//! Data de corte e Fechamento de cada Módulo que calcula, por Cliente.
//!
//! A Data de corte é o dia a partir do qual o pareia calcula o Módulo para
//! o Cliente; antes dela só existem saldos iniciais. O Saldo inicial vale no
//! dia anterior à Data de corte, na contabilidade, e no mês anterior a ela
//! nos outros Módulos. Na contabilidade a Data de corte é qualquer dia; nos
//! outros Módulos, sempre o primeiro dia de um mês. O Módulo precisa de Data
//! de corte antes de receber dados, e nenhum dado pode ser anterior a ela
//! ([`check_write`]).
//!
//! O Fechamento é o mês até o qual o Módulo não aceita alteração, até o fim
//! desse mês, em todos os Módulos. Fechar é avançar o Fechamento; reabrir é
//! recuá-lo ou apagá-lo. O Fechamento nunca é anterior ao mês da Data de
//! corte e trava a Data de corte: com Fechamento no mês da Data de corte ou
//! depois, ela não muda.
//!
//! Só os Módulos que calculam ([`Module::COMPUTING`]) têm Data de corte e
//! Fechamento, e só nos Clientes que os usam. Perfis de Cliente nunca os
//! copiam: são de cada Cliente.

use std::cmp::Ordering;
use std::fmt;

use jiff::civil::Date;
use pareia_core::YearMonth;

use crate::{FieldChange, Invalid, MAX_DATE, MIN_DATE, Module};

/// A Data de corte e o Fechamento de um Módulo de um Cliente.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Period {
    /// O Módulo, um dos que calculam.
    pub module: Module,
    /// Data de corte; `None` enquanto não definida.
    pub cutover_date: Option<Date>,
    /// Fechamento: o último mês fechado; `None` se nenhum.
    pub closed_until: Option<YearMonth>,
}

impl Period {
    /// Um Módulo ainda sem Data de corte nem Fechamento.
    #[must_use]
    pub fn new(module: Module) -> Self {
        Self {
            module,
            cutover_date: None,
            closed_until: None,
        }
    }
}

/// Por que uma Data de corte, um Fechamento ou um dado foi recusado.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum PeriodError {
    /// O Módulo não calcula, então não tem Data de corte nem Fechamento.
    #[error(
        "o módulo {0} não tem Data de corte nem Fechamento; só accounting, \
         fiscal, payroll, fixed_assets e lalur"
    )]
    NotComputing(Module),
    /// O Cliente não usa o Módulo.
    #[error("o Cliente não usa o módulo {0}")]
    ModuleNotUsed(Module),
    /// Data de corte fora do primeiro dia do mês, num Módulo que não é a
    /// contabilidade.
    #[error(
        "a Data de corte do módulo {module} é o primeiro dia de um mês, não \
         {date}; só accounting aceita qualquer dia"
    )]
    NotFirstDay {
        /// O Módulo.
        module: Module,
        /// A data recusada.
        date: Date,
    },
    /// Data fora de 1900 a 2100.
    #[error("{0} fora do intervalo de {MIN_DATE} a {MAX_DATE}")]
    OutOfRange(Date),
    /// O Módulo ainda não tem Data de corte.
    #[error("o módulo {0} não tem Data de corte")]
    NoCutover(Module),
    /// Dado anterior à Data de corte.
    #[error("{date} é anterior à Data de corte do módulo {module} ({cutover})")]
    BeforeCutover {
        /// O Módulo.
        module: Module,
        /// A data do dado.
        date: Date,
        /// A Data de corte.
        cutover: Date,
    },
    /// Dado num mês fechado.
    #[error(
        "o módulo {module} está fechado até {closed_until}; {date} não aceita \
         alteração"
    )]
    Closed {
        /// O Módulo.
        module: Module,
        /// A data do dado.
        date: Date,
        /// O Fechamento.
        closed_until: YearMonth,
    },
    /// A nova Data de corte deixaria dados antes dela.
    #[error(
        "o módulo {module} tem dados desde {earliest}, antes da Data de corte \
         {cutover}"
    )]
    DataBeforeCutover {
        /// O Módulo.
        module: Module,
        /// A data do dado mais antigo.
        earliest: Date,
        /// A Data de corte pedida.
        cutover: Date,
    },
    /// A Data de corte não pode ser apagada num Módulo com dados.
    #[error(
        "o módulo {module} tem dados desde {earliest}; a Data de corte não \
         pode ser apagada"
    )]
    HasData {
        /// O Módulo.
        module: Module,
        /// A data do dado mais antigo.
        earliest: Date,
    },
    /// O Fechamento trava a Data de corte.
    #[error(
        "o módulo {module} está fechado até {closed_until}; reabra antes de \
         mudar a Data de corte"
    )]
    Locked {
        /// O Módulo.
        module: Module,
        /// O Fechamento.
        closed_until: YearMonth,
    },
    /// Fechamento antes do mês da Data de corte.
    #[error(
        "o Fechamento {closed_until} é anterior ao mês da Data de corte do \
         módulo {module} ({cutover})"
    )]
    ClosingBeforeCutover {
        /// O Módulo.
        module: Module,
        /// O Fechamento pedido.
        closed_until: YearMonth,
        /// A Data de corte.
        cutover: Date,
    },
}

impl From<PeriodError> for Invalid {
    fn from(error: PeriodError) -> Self {
        Self(error.to_string())
    }
}

/// O nome da Data de corte do Módulo no histórico, como
/// `periods.accounting.cutover_date`.
#[must_use]
pub fn cutover_field(module: Module) -> &'static str {
    match module {
        Module::Accounting => "periods.accounting.cutover_date",
        Module::Fiscal => "periods.fiscal.cutover_date",
        Module::Payroll => "periods.payroll.cutover_date",
        Module::FixedAssets => "periods.fixed_assets.cutover_date",
        Module::Lalur => "periods.lalur.cutover_date",
        Module::Fees => "periods.fees.cutover_date",
        Module::Corporate => "periods.corporate.cutover_date",
        Module::DocumentDelivery => "periods.document_delivery.cutover_date",
    }
}

/// O nome do Fechamento do Módulo no histórico, como
/// `periods.accounting.closed_until`.
#[must_use]
pub fn closed_until_field(module: Module) -> &'static str {
    match module {
        Module::Accounting => "periods.accounting.closed_until",
        Module::Fiscal => "periods.fiscal.closed_until",
        Module::Payroll => "periods.payroll.closed_until",
        Module::FixedAssets => "periods.fixed_assets.closed_until",
        Module::Lalur => "periods.lalur.closed_until",
        Module::Fees => "periods.fees.closed_until",
        Module::Corporate => "periods.corporate.closed_until",
        Module::DocumentDelivery => "periods.document_delivery.closed_until",
    }
}

/// Confere se o Módulo pode ter Data de corte e Fechamento num Cliente que
/// usa os Módulos `used`: precisa calcular e estar entre os usados.
///
/// # Errors
///
/// [`PeriodError::NotComputing`] ou [`PeriodError::ModuleNotUsed`].
pub fn check_module(
    module: Module,
    used: &[Module],
) -> Result<(), PeriodError> {
    if !module.computes() {
        return Err(PeriodError::NotComputing(module));
    }
    if !used.contains(&module) {
        return Err(PeriodError::ModuleNotUsed(module));
    }
    Ok(())
}

/// Confere uma Data de corte do Módulo: entre 1900 e 2100 e, fora da
/// contabilidade, no primeiro dia do mês.
///
/// # Errors
///
/// [`PeriodError::OutOfRange`] ou [`PeriodError::NotFirstDay`].
pub fn check_cutover_date(
    module: Module,
    date: Date,
) -> Result<(), PeriodError> {
    if !(MIN_DATE..=MAX_DATE).contains(&date) {
        return Err(PeriodError::OutOfRange(date));
    }
    if module != Module::Accounting && date.day() != 1 {
        return Err(PeriodError::NotFirstDay { module, date });
    }
    Ok(())
}

/// Confere se o Módulo aceita um dado com a data `date`: precisa de Data de
/// corte, o dado não pode ser anterior a ela nem cair num mês fechado.
///
/// # Errors
///
/// [`PeriodError::NoCutover`], [`PeriodError::BeforeCutover`] ou
/// [`PeriodError::Closed`].
pub fn check_write(period: &Period, date: Date) -> Result<(), PeriodError> {
    let module = period.module;
    let Some(cutover) = period.cutover_date else {
        return Err(PeriodError::NoCutover(module));
    };
    if date < cutover {
        return Err(PeriodError::BeforeCutover {
            module,
            date,
            cutover,
        });
    }
    if let Some(closed_until) = period.closed_until
        && date.first_of_month() <= closed_until.first_day()
    {
        return Err(PeriodError::Closed {
            module,
            date,
            closed_until,
        });
    }
    Ok(())
}

/// Confere a troca da Data de corte por `new` (`None` apaga) e devolve a
/// Alteração cadastral; `None` se nada muda. `earliest_data` é a data do
/// dado mais antigo do Módulo no Cliente, se houver.
///
/// Recuar é livre. Nenhuma Data de corte pode deixar dados antes dela, então
/// avançar é recusado se houver dado antes da nova data. Qualquer troca é
/// recusada com Fechamento no mês da menor entre a Data de corte atual e a
/// nova, ou depois; como o Fechamento nunca é anterior ao mês da Data de
/// corte, na prática é preciso reabrir antes. Apagar só vale sem dados e sem
/// Fechamento.
///
/// # Errors
///
/// [`check_cutover_date`], [`PeriodError::Locked`],
/// [`PeriodError::DataBeforeCutover`] ou [`PeriodError::HasData`].
pub fn change_cutover(
    period: &Period,
    new: Option<Date>,
    earliest_data: Option<Date>,
) -> Result<Option<FieldChange>, PeriodError> {
    let module = period.module;
    if new == period.cutover_date {
        return Ok(None);
    }
    if let Some(date) = new {
        check_cutover_date(module, date)?;
    }
    if let Some(closed_until) = period.closed_until {
        let earlier = match (period.cutover_date, new) {
            (Some(old), Some(new)) => Some(old.min(new)),
            (old, new) => old.or(new),
        };
        let locked = new.is_none()
            || earlier
                .is_none_or(|d| closed_until.first_day() >= d.first_of_month());
        if locked {
            return Err(PeriodError::Locked {
                module,
                closed_until,
            });
        }
    }
    match (new, earliest_data) {
        (None, Some(earliest)) => {
            return Err(PeriodError::HasData { module, earliest });
        }
        (Some(cutover), Some(earliest)) if earliest < cutover => {
            return Err(PeriodError::DataBeforeCutover {
                module,
                earliest,
                cutover,
            });
        }
        _ => {}
    }
    Ok(Some(FieldChange {
        field: cutover_field(module),
        old_value: period.cutover_date.map(|d| d.to_string()),
        new_value: new.map(|d| d.to_string()),
    }))
}

/// O sentido de uma troca de Fechamento.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Closing {
    /// O mesmo Fechamento: nada muda.
    Unchanged,
    /// Fechar: avançar o Fechamento, ou definir o primeiro.
    Close,
    /// Reabrir: recuar o Fechamento, ou apagá-lo.
    Reopen,
}

/// O sentido da troca do Fechamento por `new` (`None` apaga).
#[must_use]
pub fn closing(period: &Period, new: Option<YearMonth>) -> Closing {
    // `None` vem antes de qualquer mês: apagar é recuar.
    match new.cmp(&period.closed_until) {
        Ordering::Equal => Closing::Unchanged,
        Ordering::Greater => Closing::Close,
        Ordering::Less => Closing::Reopen,
    }
}

/// Confere a troca do Fechamento por `new` (`None` apaga, reabrindo tudo)
/// e devolve a Alteração cadastral; `None` se nada muda. Um Fechamento
/// exige Data de corte e não pode ser anterior ao mês dela. Quem pode
/// fechar ou reabrir é decidido por quem chama, com [`closing`].
///
/// # Errors
///
/// [`PeriodError::NoCutover`] ou [`PeriodError::ClosingBeforeCutover`].
pub fn change_closed_until(
    period: &Period,
    new: Option<YearMonth>,
) -> Result<Option<FieldChange>, PeriodError> {
    let module = period.module;
    if new == period.closed_until {
        return Ok(None);
    }
    if let Some(closed_until) = new {
        let Some(cutover) = period.cutover_date else {
            return Err(PeriodError::NoCutover(module));
        };
        if closed_until.first_day() < cutover.first_of_month() {
            return Err(PeriodError::ClosingBeforeCutover {
                module,
                closed_until,
                cutover,
            });
        }
    }
    Ok(Some(FieldChange {
        field: closed_until_field(module),
        old_value: period.closed_until.map(|m| m.to_string()),
        new_value: new.map(|m| m.to_string()),
    }))
}

/// Por que um Cliente fica de fora de um Fechamento em lote.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloseSkip {
    /// O Cliente não usa o Módulo.
    ModuleNotUsed,
    /// O Módulo não tem Data de corte.
    NoCutover,
    /// O Módulo já está fechado no mês pedido ou depois; o lote nunca
    /// reabre.
    AlreadyClosed,
    /// O mês pedido é anterior ao mês da Data de corte.
    BeforeCutover,
}

impl CloseSkip {
    /// O motivo em texto, como `no_cutover`.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ModuleNotUsed => "module_not_used",
            Self::NoCutover => "no_cutover",
            Self::AlreadyClosed => "already_closed",
            Self::BeforeCutover => "before_cutover",
        }
    }
}

impl fmt::Display for CloseSkip {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// O que um Fechamento em lote faz num Cliente.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CloseAction {
    /// Fechar, com a Alteração cadastral.
    Close(FieldChange),
    /// Deixar como está.
    Skip(CloseSkip),
}

/// A decisão de um Fechamento em lote para um Cliente.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CloseStep {
    /// A Data de corte e o Fechamento antes do lote.
    pub period: Period,
    /// O mês pedido.
    pub month: YearMonth,
    /// Fechar ou não, e por quê.
    pub action: CloseAction,
}

impl CloseStep {
    /// A decisão em palavras, para o relatório.
    #[must_use]
    pub fn detail(&self) -> String {
        let m = self.period.module;
        let month = self.month;
        match (&self.action, self.period.closed_until) {
            (CloseAction::Close(_), Some(old)) => {
                format!("fechado até {month}; antes, até {old}")
            }
            (CloseAction::Close(_), None) => format!("fechado até {month}"),
            (CloseAction::Skip(CloseSkip::ModuleNotUsed), _) => {
                format!("o Cliente não usa o módulo {m}")
            }
            (CloseAction::Skip(CloseSkip::NoCutover), _) => {
                format!("o módulo {m} não tem Data de corte")
            }
            (CloseAction::Skip(CloseSkip::AlreadyClosed), old) => {
                let old = old.map_or_default(|o| o.to_string());
                format!("o módulo {m} já está fechado até {old}")
            }
            (CloseAction::Skip(CloseSkip::BeforeCutover), _) => {
                let cutover =
                    self.period.cutover_date.map_or_default(|d| d.to_string());
                format!(
                    "{month} é anterior ao mês da Data de corte ({cutover})"
                )
            }
        }
    }
}

/// Decide o Fechamento em lote até `month` num Cliente; `used` diz se o
/// Cliente usa o Módulo. O lote só fecha: nunca reabre nem define Data de
/// corte.
#[must_use]
pub fn plan_close(period: &Period, used: bool, month: YearMonth) -> CloseStep {
    let skip = |reason| CloseAction::Skip(reason);
    let action = if !used {
        skip(CloseSkip::ModuleNotUsed)
    } else if period.cutover_date.is_none() {
        skip(CloseSkip::NoCutover)
    } else if period.closed_until.is_some_and(|c| c >= month) {
        skip(CloseSkip::AlreadyClosed)
    } else {
        match change_closed_until(period, Some(month)) {
            Ok(Some(change)) => CloseAction::Close(change),
            Ok(None) => skip(CloseSkip::AlreadyClosed),
            Err(PeriodError::NoCutover(_)) => skip(CloseSkip::NoCutover),
            Err(_) => skip(CloseSkip::BeforeCutover),
        }
    };
    CloseStep {
        period: *period,
        month,
        action,
    }
}

#[cfg(test)]
mod tests {
    use jiff::civil::date;

    use super::*;

    fn month(s: &str) -> YearMonth {
        s.parse().unwrap()
    }

    fn period(
        module: Module,
        cutover: Option<Date>,
        closed: Option<&str>,
    ) -> Period {
        Period {
            module,
            cutover_date: cutover,
            closed_until: closed.map(month),
        }
    }

    /// Contabilidade com Data de corte em 15/01/2019.
    fn accounting(closed: Option<&str>) -> Period {
        period(Module::Accounting, Some(date(2019, 1, 15)), closed)
    }

    /// Escrita fiscal com Data de corte em 01/01/2019.
    fn fiscal(closed: Option<&str>) -> Period {
        period(Module::Fiscal, Some(date(2019, 1, 1)), closed)
    }

    #[test]
    fn only_used_computing_modules_have_periods() {
        let used = [Module::Fiscal, Module::Fees];
        assert_eq!(check_module(Module::Fiscal, &used), Ok(()));
        assert_eq!(
            check_module(Module::Fees, &used),
            Err(PeriodError::NotComputing(Module::Fees))
        );
        assert_eq!(
            check_module(Module::Payroll, &used),
            Err(PeriodError::ModuleNotUsed(Module::Payroll))
        );
        let err = Invalid::from(PeriodError::NotComputing(Module::Fees));
        assert!(err.0.contains("só accounting, fiscal"), "{err}");
    }

    #[test]
    fn accounting_cutover_is_any_day_and_the_others_the_first() {
        let mid = date(2019, 1, 15);
        assert_eq!(check_cutover_date(Module::Accounting, mid), Ok(()));
        for module in [
            Module::Fiscal,
            Module::Payroll,
            Module::FixedAssets,
            Module::Lalur,
        ] {
            assert_eq!(check_cutover_date(module, date(2019, 1, 1)), Ok(()));
            assert_eq!(
                check_cutover_date(module, mid),
                Err(PeriodError::NotFirstDay { module, date: mid })
            );
        }
        let old = date(1899, 12, 1);
        assert_eq!(
            check_cutover_date(Module::Accounting, old),
            Err(PeriodError::OutOfRange(old))
        );
        let err = check_cutover_date(Module::Payroll, mid).unwrap_err();
        assert!(err.to_string().contains("primeiro dia"), "{err}");
    }

    #[test]
    fn writes_need_a_cutover_and_an_open_month() {
        let none = Period::new(Module::Fiscal);
        assert_eq!(
            check_write(&none, date(2020, 1, 1)),
            Err(PeriodError::NoCutover(Module::Fiscal))
        );
        let p = accounting(Some("2020-03"));
        assert_eq!(
            check_write(&p, date(2019, 1, 14)),
            Err(PeriodError::BeforeCutover {
                module: Module::Accounting,
                date: date(2019, 1, 14),
                cutover: date(2019, 1, 15),
            })
        );
        assert!(matches!(
            check_write(&p, date(2020, 3, 31)),
            Err(PeriodError::Closed { .. })
        ));
        assert!(matches!(
            check_write(&p, date(2019, 1, 15)),
            Err(PeriodError::Closed { .. })
        ));
        assert_eq!(check_write(&p, date(2020, 4, 1)), Ok(()));
        // Sem Fechamento, desde a Data de corte.
        assert_eq!(check_write(&accounting(None), date(2019, 1, 15)), Ok(()));
    }

    #[test]
    fn the_same_cutover_is_a_no_op() {
        let p = fiscal(Some("2020-01"));
        let same = change_cutover(&p, p.cutover_date, Some(date(2018, 1, 1)));
        assert_eq!(same, Ok(None));
        let none = Period::new(Module::Fiscal);
        assert_eq!(change_cutover(&none, None, None), Ok(None));
    }

    #[test]
    fn the_first_cutover_is_recorded() {
        let change = change_cutover(
            &Period::new(Module::Fiscal),
            Some(date(2019, 1, 1)),
            None,
        )
        .unwrap()
        .unwrap();
        assert_eq!(
            change,
            FieldChange {
                field: "periods.fiscal.cutover_date",
                old_value: None,
                new_value: Some("2019-01-01".into()),
            }
        );
        let err = change_cutover(
            &Period::new(Module::Fiscal),
            Some(date(2019, 1, 2)),
            None,
        );
        assert!(matches!(err, Err(PeriodError::NotFirstDay { .. })));
    }

    #[test]
    fn moving_back_is_free_and_forward_needs_no_data_before() {
        let p = fiscal(None);
        let data = Some(date(2019, 6, 10));
        let back = change_cutover(&p, Some(date(2018, 1, 1)), data).unwrap();
        assert_eq!(back.unwrap().old_value.as_deref(), Some("2019-01-01"));
        // Avançar até o mês do dado mais antigo, sem passar dele.
        assert!(change_cutover(&p, Some(date(2019, 6, 1)), data).is_ok());
        assert_eq!(
            change_cutover(&p, Some(date(2019, 7, 1)), data),
            Err(PeriodError::DataBeforeCutover {
                module: Module::Fiscal,
                earliest: date(2019, 6, 10),
                cutover: date(2019, 7, 1),
            })
        );
        // Sem dados, avançar é livre.
        assert!(change_cutover(&p, Some(date(2024, 1, 1)), None).is_ok());
        // A primeira Data de corte também não deixa dados antes dela.
        let none = Period::new(Module::Fiscal);
        assert!(matches!(
            change_cutover(&none, Some(date(2020, 1, 1)), data),
            Err(PeriodError::DataBeforeCutover { .. })
        ));
    }

    #[test]
    fn a_closing_locks_the_cutover_both_ways() {
        let p = accounting(Some("2019-01"));
        let locked = Err(PeriodError::Locked {
            module: Module::Accounting,
            closed_until: month("2019-01"),
        });
        assert_eq!(change_cutover(&p, Some(date(2018, 6, 1)), None), locked);
        assert_eq!(change_cutover(&p, Some(date(2019, 1, 20)), None), locked);
        assert_eq!(change_cutover(&p, None, None), locked);
        let err = change_cutover(&p, None, None).unwrap_err();
        assert!(err.to_string().contains("reabra"), "{err}");
        // Reaberto, a troca passa.
        let open = accounting(None);
        assert!(change_cutover(&open, Some(date(2018, 6, 1)), None).is_ok());
    }

    #[test]
    fn clearing_needs_no_data_and_no_closing() {
        let p = fiscal(None);
        assert_eq!(
            change_cutover(&p, None, Some(date(2019, 2, 1))),
            Err(PeriodError::HasData {
                module: Module::Fiscal,
                earliest: date(2019, 2, 1),
            })
        );
        assert_eq!(
            change_cutover(&p, None, None),
            Ok(Some(FieldChange {
                field: "periods.fiscal.cutover_date",
                old_value: Some("2019-01-01".into()),
                new_value: None,
            }))
        );
    }

    #[test]
    fn closing_moves_forward_and_reopening_back() {
        let p = fiscal(Some("2020-06"));
        assert_eq!(closing(&p, Some(month("2020-06"))), Closing::Unchanged);
        assert_eq!(closing(&p, Some(month("2020-07"))), Closing::Close);
        assert_eq!(closing(&p, Some(month("2020-05"))), Closing::Reopen);
        assert_eq!(closing(&p, None), Closing::Reopen);
        let open = fiscal(None);
        assert_eq!(closing(&open, Some(month("2019-01"))), Closing::Close);
        assert_eq!(closing(&open, None), Closing::Unchanged);
    }

    #[test]
    fn a_closing_needs_a_cutover_and_starts_at_its_month() {
        let none = Period::new(Module::Payroll);
        assert_eq!(
            change_closed_until(&none, Some(month("2020-01"))),
            Err(PeriodError::NoCutover(Module::Payroll))
        );
        let p = accounting(None);
        assert_eq!(
            change_closed_until(&p, Some(month("2018-12"))),
            Err(PeriodError::ClosingBeforeCutover {
                module: Module::Accounting,
                closed_until: month("2018-12"),
                cutover: date(2019, 1, 15),
            })
        );
        // O mês da Data de corte pode ser fechado, mesmo no meio do mês.
        assert_eq!(
            change_closed_until(&p, Some(month("2019-01"))),
            Ok(Some(FieldChange {
                field: "periods.accounting.closed_until",
                old_value: None,
                new_value: Some("2019-01".into()),
            }))
        );
    }

    #[test]
    fn the_same_closing_is_a_no_op_and_clearing_reopens() {
        let p = fiscal(Some("2020-06"));
        assert_eq!(change_closed_until(&p, Some(month("2020-06"))), Ok(None));
        let reopen = change_closed_until(&p, None).unwrap().unwrap();
        assert_eq!(reopen.old_value.as_deref(), Some("2020-06"));
        assert_eq!(reopen.new_value, None);
        let back = change_closed_until(&p, Some(month("2020-01")))
            .unwrap()
            .unwrap();
        assert_eq!(back.new_value.as_deref(), Some("2020-01"));
    }

    #[test]
    fn bulk_closing_only_moves_forward() {
        let m = month("2020-06");
        let action = |p: &Period, used| plan_close(p, used, m).action;
        assert_eq!(
            action(&fiscal(None), false),
            CloseAction::Skip(CloseSkip::ModuleNotUsed)
        );
        assert_eq!(
            action(&Period::new(Module::Fiscal), true),
            CloseAction::Skip(CloseSkip::NoCutover)
        );
        for closed in ["2020-06", "2021-01"] {
            assert_eq!(
                action(&fiscal(Some(closed)), true),
                CloseAction::Skip(CloseSkip::AlreadyClosed)
            );
        }
        let late = period(Module::Fiscal, Some(date(2021, 1, 1)), None);
        assert_eq!(
            action(&late, true),
            CloseAction::Skip(CloseSkip::BeforeCutover)
        );
        let step = plan_close(&fiscal(Some("2020-01")), true, m);
        assert_eq!(
            step.action,
            CloseAction::Close(FieldChange {
                field: "periods.fiscal.closed_until",
                old_value: Some("2020-01".into()),
                new_value: Some("2020-06".into()),
            })
        );
        assert_eq!(step.detail(), "fechado até 2020-06; antes, até 2020-01");
        assert_eq!(
            plan_close(&late, true, m).detail(),
            "2020-06 é anterior ao mês da Data de corte (2021-01-01)"
        );
        assert_eq!(
            plan_close(&fiscal(Some("2021-01")), true, m).detail(),
            "o módulo fiscal já está fechado até 2021-01"
        );
        assert_eq!(CloseSkip::AlreadyClosed.to_string(), "already_closed");
    }

    #[test]
    fn field_names_follow_the_module() {
        for module in Module::ALL {
            assert_eq!(
                cutover_field(module),
                format!("periods.{module}.cutover_date")
            );
            assert_eq!(
                closed_until_field(module),
                format!("periods.{module}.closed_until")
            );
        }
    }
}
