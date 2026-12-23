//! Perfil de Cliente: um tipo de Cliente que o Escritório atende do mesmo
//! jeito. Para cada Módulo usado, o perfil aponta um Cliente modelo e os
//! itens a copiar dele.
//!
//! Aplicar um perfil nunca sobrescreve: só acrescenta ao Cliente de destino
//! o que ele ainda não tem, e aplicar de novo não muda nada. Um Módulo que
//! o destino não usa fica de fora, com aviso. Dado com Vigência segue
//! [`copy_vigencias`]: a Vigência do modelo em vigor no início das
//! atividades do destino passa a valer nesse mês, e as seguintes vêm com o
//! próprio mês; dado sem Vigência é copiado como está.
//!
//! Para acrescentar um item: uma variante em [`Item`], o nome e o Módulo
//! dela, o dado em [`ClientState`] e a regra em `plan_item`.
//!
//! A Data de corte e o Fechamento ([`crate::period`]) nunca são itens: são
//! de cada Cliente, e nenhum perfil os copia.

use std::collections::BTreeMap;
use std::fmt;

use jiff::civil::Date;
use pareia_core::YearMonth;

use crate::check::{invalid, required};
use crate::tax_regime::Regime;
use crate::{FieldChange, Invalid, Module};

/// Um item que um Perfil de Cliente copia do Cliente modelo. Cada item
/// pertence a um Módulo, e o nome só é único dentro do Módulo. Data de
/// corte e Fechamento ficam de fora de propósito: nunca são copiados.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Item {
    /// Regime tributário, do módulo de escrita fiscal.
    TaxRegime,
}

impl Item {
    /// Todos os itens, na ordem de exibição.
    pub const ALL: [Self; 1] = [Self::TaxRegime];

    /// O Módulo do item.
    #[must_use]
    pub fn module(self) -> Module {
        match self {
            Self::TaxRegime => Module::Fiscal,
        }
    }

    /// O nome em texto, como `tax_regime`; único dentro do Módulo.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::TaxRegime => "tax_regime",
        }
    }

    /// Os itens de um Módulo, na ordem de exibição.
    pub fn of(module: Module) -> impl Iterator<Item = Self> {
        Self::ALL.into_iter().filter(move |i| i.module() == module)
    }

    /// O item do Módulo com este nome.
    ///
    /// # Errors
    ///
    /// [`Invalid`] se o Módulo não tem item com esse nome.
    pub fn parse(module: Module, name: &str) -> Result<Self, Invalid> {
        Self::of(module)
            .find(|i| i.as_str() == name)
            .ok_or_else(|| {
                let known: Vec<_> =
                    Self::of(module).map(Self::as_str).collect();
                if known.is_empty() {
                    invalid(format!(
                        "o módulo {module} ainda não tem itens a copiar"
                    ))
                } else {
                    invalid(format!(
                        "item {name:?} não existe no módulo {module}; use {}",
                        known.join(", ")
                    ))
                }
            })
    }
}

impl fmt::Display for Item {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A configuração de um Módulo no perfil: de qual Cliente modelo copiar e
/// o quê.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleEntry {
    /// O Módulo.
    pub module: Module,
    /// Identificador do Cliente modelo.
    pub model_client_id: i64,
    /// Os itens a copiar, todos do Módulo.
    pub items: Vec<Item>,
}

/// Um Perfil de Cliente.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientProfile {
    /// Nome, como Simples Nacional filial.
    pub name: String,
    /// Os Módulos configurados, cada um uma vez.
    pub modules: Vec<ModuleEntry>,
}

impl ClientProfile {
    /// Confere o perfil: nome obrigatório, Módulo sem repetição e, em cada
    /// Módulo, itens sem repetição e do próprio Módulo. Um Módulo sem itens
    /// só registra o Cliente modelo, para os itens que vierem depois.
    ///
    /// # Errors
    ///
    /// [`Invalid`] com o primeiro problema.
    pub fn validate(&self) -> Result<(), Invalid> {
        required("name", &self.name)?;
        for (i, entry) in self.modules.iter().enumerate() {
            let m = entry.module;
            if self.modules[..i].iter().any(|e| e.module == m) {
                return Err(invalid(format!("modules repete {m}")));
            }
            for (j, item) in entry.items.iter().enumerate() {
                if item.module() != m {
                    return Err(invalid(format!(
                        "{m}: o item {item} é do módulo {}",
                        item.module()
                    )));
                }
                if entry.items[..j].contains(item) {
                    return Err(invalid(format!("{m}: items repete {item}")));
                }
            }
        }
        Ok(())
    }

    /// Confere se o perfil pode ser aplicado ao Cliente `client_id`: um
    /// Cliente modelo do perfil não recebe o próprio perfil.
    ///
    /// # Errors
    ///
    /// [`Invalid`] se o Cliente é Cliente modelo de algum Módulo do perfil.
    pub fn check_destination(&self, client_id: i64) -> Result<(), Invalid> {
        if let Some(e) =
            self.modules.iter().find(|e| e.model_client_id == client_id)
        {
            return Err(invalid(format!(
                "o Cliente {client_id} é o Cliente modelo do módulo {} e \
                 não recebe o próprio perfil",
                e.module
            )));
        }
        Ok(())
    }
}

/// O mês inicial de uma Vigência copiada para o Cliente de destino: o mês
/// do início das atividades dele.
///
/// # Errors
///
/// [`Invalid`] se a data estiver fora de 1900 a 2100.
pub fn copy_month(activity_start: Date) -> Result<YearMonth, Invalid> {
    YearMonth::of(activity_start).map_err(|e| invalid(e.to_string()))
}

/// As Vigências do Cliente modelo que o destino recebe, em ordem crescente
/// de mês. A que vale em `start` (ou, se nenhuma vale ainda, a mais
/// antiga) passa a valer em `start`; as seguintes vêm com o próprio mês; as
/// anteriores ficam de fora. Vazio se o modelo não tem nenhuma.
#[must_use]
pub fn copy_vigencias<T: Clone>(
    model: &[(YearMonth, T)],
    start: YearMonth,
) -> Vec<(YearMonth, T)> {
    let base = model.iter().rposition(|(m, _)| *m <= start).unwrap_or(0);
    let Some((_, first)) = model.get(base) else {
        return Vec::new();
    };
    std::iter::once((start, first.clone()))
        .chain(model[base + 1..].iter().cloned())
        .collect()
}

/// O que um Cliente tem nos itens que um Perfil de Cliente copia.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientState {
    /// Módulos usados.
    pub modules: Vec<Module>,
    /// Início das atividades.
    pub activity_start: Date,
    /// Vigências do Regime tributário, em ordem crescente de mês.
    pub tax_regimes: Vec<(YearMonth, Regime)>,
}

/// Um dado a copiar para o Cliente de destino.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Copy {
    /// As Vigências do Regime tributário, dadas por [`copy_vigencias`]:
    /// nunca vazio, em ordem crescente de mês.
    TaxRegime(Vec<(YearMonth, Regime)>),
}

impl Copy {
    /// A primeira Vigência no destino, para dado com Vigência.
    #[must_use]
    pub fn effective_from(&self) -> Option<YearMonth> {
        match self {
            Self::TaxRegime(vigencias) => vigencias.first().map(|(m, _)| *m),
        }
    }

    /// As Alterações cadastrais que a cópia grava, uma por Vigência, com a
    /// data a partir da qual cada uma vale.
    #[must_use]
    pub fn changes(&self) -> Vec<(FieldChange, Date)> {
        match self {
            Self::TaxRegime(vigencias) => {
                let mut old = None;
                vigencias
                    .iter()
                    .map(|(month, regime)| {
                        let new = regime_text(regime);
                        let change = FieldChange {
                            field: "tax_regime",
                            old_value: old.replace(new.clone()),
                            new_value: Some(new),
                        };
                        (change, month.first_day())
                    })
                    .collect()
            }
        }
    }
}

/// O regime em texto no histórico: `lucro_presumido` ou, no Simples
/// Nacional, `simples_nacional/me`.
fn regime_text(regime: &Regime) -> String {
    match regime.simples_size {
        Some(size) => format!("{}/{size}", regime.federal_regime),
        None => regime.federal_regime.to_string(),
    }
}

/// Por que um item não é copiado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Skip {
    /// O Cliente de destino não usa o Módulo do item.
    ModuleNotUsed,
    /// O Cliente de destino já tem o dado; nada é substituído.
    AlreadyPresent,
    /// O Cliente modelo não tem o dado.
    MissingInModel,
}

impl Skip {
    /// O motivo em texto, como `module_not_used`.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ModuleNotUsed => "module_not_used",
            Self::AlreadyPresent => "already_present",
            Self::MissingInModel => "missing_in_model",
        }
    }
}

impl fmt::Display for Skip {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// O que fazer com um item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// Copiar.
    Copy(Copy),
    /// Deixar como está.
    Skip(Skip),
}

/// A decisão sobre um item do perfil para um Cliente de destino.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    /// O Módulo.
    pub module: Module,
    /// O item.
    pub item: Item,
    /// Copiar ou não, e por quê.
    pub action: Action,
}

impl Step {
    /// A decisão em palavras, para o relatório.
    #[must_use]
    pub fn detail(&self) -> String {
        let what = match self.item {
            Item::TaxRegime => "regime tributário",
        };
        match &self.action {
            Action::Copy(Copy::TaxRegime(vigencias)) => {
                let list: Vec<String> = vigencias
                    .iter()
                    .map(|(m, r)| format!("{} a partir de {m}", regime_text(r)))
                    .collect();
                format!("{what} copiado: {}", list.join("; "))
            }
            Action::Skip(Skip::ModuleNotUsed) => {
                format!("o Cliente não usa o módulo {}", self.module)
            }
            Action::Skip(Skip::AlreadyPresent) => {
                format!("o Cliente já tem {what}; nada foi substituído")
            }
            Action::Skip(Skip::MissingInModel) => {
                format!("o Cliente modelo não tem {what} em vigor")
            }
        }
    }
}

/// Decide, item a item, o que o perfil copia para o Cliente de destino.
/// `models` traz o estado de cada Cliente modelo do perfil.
///
/// # Errors
///
/// [`Invalid`] se o destino é Cliente modelo do perfil, se falta o estado
/// de um Cliente modelo ou se uma data está fora de 1900 a 2100.
pub fn plan(
    profile: &ClientProfile,
    models: &BTreeMap<i64, ClientState>,
    destination_id: i64,
    destination: &ClientState,
) -> Result<Vec<Step>, Invalid> {
    profile.check_destination(destination_id)?;
    let mut steps = Vec::new();
    for entry in &profile.modules {
        let model = models.get(&entry.model_client_id).ok_or_else(|| {
            invalid(format!(
                "Cliente modelo {} não encontrado",
                entry.model_client_id
            ))
        })?;
        let used = destination.modules.contains(&entry.module);
        for &item in &entry.items {
            let action = if used {
                plan_item(item, model, destination)?
            } else {
                Action::Skip(Skip::ModuleNotUsed)
            };
            steps.push(Step {
                module: entry.module,
                item,
                action,
            });
        }
    }
    Ok(steps)
}

/// A regra de cada item, num Módulo que o destino usa.
fn plan_item(
    item: Item,
    model: &ClientState,
    destination: &ClientState,
) -> Result<Action, Invalid> {
    match item {
        Item::TaxRegime => {
            if !destination.tax_regimes.is_empty() {
                return Ok(Action::Skip(Skip::AlreadyPresent));
            }
            let start = copy_month(destination.activity_start)?;
            let vigencias = copy_vigencias(&model.tax_regimes, start);
            if vigencias.is_empty() {
                return Ok(Action::Skip(Skip::MissingInModel));
            }
            Ok(Action::Copy(Copy::TaxRegime(vigencias)))
        }
    }
}

/// A Alteração cadastral do último perfil aplicado, com o identificador
/// em texto; `None` se o perfil não muda.
#[must_use]
pub fn profile_change(
    old: Option<i64>,
    new: Option<i64>,
) -> Option<FieldChange> {
    (old != new).then(|| FieldChange {
        field: "profile",
        old_value: old.map(|id| id.to_string()),
        new_value: new.map(|id| id.to_string()),
    })
}

#[cfg(test)]
mod tests {
    use jiff::civil::date;

    use super::*;
    use crate::tax_regime::{FederalRegime, SimplesSize};

    fn month(s: &str) -> YearMonth {
        s.parse().unwrap()
    }

    fn simples(size: SimplesSize) -> Regime {
        Regime {
            federal_regime: FederalRegime::SimplesNacional,
            simples_size: Some(size),
            description: Some("Simples".into()),
        }
    }

    fn presumido() -> Regime {
        Regime {
            federal_regime: FederalRegime::LucroPresumido,
            simples_size: None,
            description: None,
        }
    }

    fn profile(model: i64) -> ClientProfile {
        ClientProfile {
            name: "Simples Nacional filial".into(),
            modules: vec![ModuleEntry {
                module: Module::Fiscal,
                model_client_id: model,
                items: vec![Item::TaxRegime],
            }],
        }
    }

    fn state(modules: &[Module], regimes: &[(&str, Regime)]) -> ClientState {
        ClientState {
            modules: modules.to_vec(),
            activity_start: date(2026, 5, 20),
            tax_regimes: regimes
                .iter()
                .map(|(m, r)| (month(m), r.clone()))
                .collect(),
        }
    }

    /// Cliente modelo 9 com três Vigências.
    fn models() -> BTreeMap<i64, ClientState> {
        BTreeMap::from([(
            9,
            state(
                &[Module::Fiscal],
                &[
                    ("2010-01", presumido()),
                    ("2021-01", simples(SimplesSize::Epp)),
                    ("2030-01", presumido()),
                ],
            ),
        )])
    }

    /// Uma edição do perfil, nos casos de validação.
    type Edit = fn(&mut ClientProfile);

    #[test]
    fn items_belong_to_a_module() {
        for item in Item::ALL {
            assert_eq!(Item::parse(item.module(), item.as_str()), Ok(item));
        }
        assert_eq!(
            Item::of(Module::Fiscal).collect::<Vec<_>>(),
            [Item::TaxRegime]
        );
        let err = Item::parse(Module::Fiscal, "cfop").unwrap_err();
        assert!(err.0.contains("use tax_regime"), "{err}");
        let err = Item::parse(Module::Payroll, "tax_regime").unwrap_err();
        assert!(err.0.contains("ainda não tem itens"), "{err}");
    }

    #[test]
    fn validate_refuses_each_problem() {
        assert_eq!(profile(9).validate(), Ok(()));
        let empty = ClientProfile {
            modules: Vec::new(),
            ..profile(9)
        };
        assert_eq!(empty.validate(), Ok(()));
        let no_items = ClientProfile {
            modules: vec![ModuleEntry {
                items: Vec::new(),
                ..profile(9).modules[0].clone()
            }],
            ..profile(9)
        };
        assert_eq!(no_items.validate(), Ok(()));
        let cases: [(&str, Edit); 4] = [
            ("name é obrigatório", |p| p.name = " ".into()),
            ("modules repete fiscal", |p| {
                p.modules.push(p.modules[0].clone());
            }),
            ("items repete tax_regime", |p| {
                p.modules[0].items.push(Item::TaxRegime);
            }),
            ("é do módulo fiscal", |p| {
                p.modules[0].module = Module::Accounting;
            }),
        ];
        for (reason, edit) in cases {
            let mut p = profile(9);
            edit(&mut p);
            let result = p.validate();
            assert!(
                matches!(&result, Err(Invalid(m)) if m.contains(reason)),
                "{reason}: {result:?}"
            );
        }
    }

    #[test]
    fn the_model_does_not_receive_its_own_profile() {
        assert_eq!(profile(9).check_destination(1), Ok(()));
        let err = profile(9).check_destination(9).unwrap_err();
        assert!(err.0.contains("Cliente modelo do módulo fiscal"), "{err}");
        let err =
            plan(&profile(9), &models(), 9, &state(&[Module::Fiscal], &[]))
                .unwrap_err();
        assert!(err.0.contains("Cliente modelo"), "{err}");
    }

    #[test]
    fn copy_month_is_the_activity_start_month() {
        assert_eq!(copy_month(date(2026, 5, 20)), Ok(month("2026-05")));
        assert_eq!(copy_month(date(2019, 1, 1)), Ok(month("2019-01")));
        assert!(copy_month(date(1899, 12, 31)).is_err());
    }

    #[test]
    fn copy_vigencias_redates_the_one_in_force_and_keeps_the_later() {
        let model = [
            (month("2010-01"), 'a'),
            (month("2016-01"), 'b'),
            (month("2018-01"), 'c'),
            (month("2021-01"), 'd'),
        ];
        assert_eq!(
            copy_vigencias(&model, month("2017-03")),
            [
                (month("2017-03"), 'b'),
                (month("2018-01"), 'c'),
                (month("2021-01"), 'd'),
            ]
        );
        assert_eq!(
            copy_vigencias(&model, month("2026-05")),
            [(month("2026-05"), 'd')]
        );
        assert_eq!(
            copy_vigencias(&model, month("2018-01")),
            [(month("2018-01"), 'c'), (month("2021-01"), 'd')]
        );
        // Nada vale ainda no início: a mais antiga passa a valer nele.
        let later = [(month("2019-01"), 'a'), (month("2021-01"), 'b')];
        assert_eq!(
            copy_vigencias(&later, month("2017-03")),
            [(month("2017-03"), 'a'), (month("2021-01"), 'b')]
        );
        assert_eq!(copy_vigencias::<char>(&[], month("2017-03")), []);
    }

    #[test]
    fn copies_the_regime_from_the_activity_start() {
        let mut destination = state(&[Module::Fiscal], &[]);
        destination.activity_start = date(2015, 3, 15);
        let steps = plan(&profile(9), &models(), 1, &destination).unwrap();
        let copy = Copy::TaxRegime(vec![
            (month("2015-03"), presumido()),
            (month("2021-01"), simples(SimplesSize::Epp)),
            (month("2030-01"), presumido()),
        ]);
        assert_eq!(
            steps,
            [Step {
                module: Module::Fiscal,
                item: Item::TaxRegime,
                action: Action::Copy(copy.clone()),
            }]
        );
        assert_eq!(
            steps[0].detail(),
            "regime tributário copiado: lucro_presumido a partir de \
             2015-03; simples_nacional/epp a partir de 2021-01; \
             lucro_presumido a partir de 2030-01"
        );
        assert_eq!(copy.effective_from(), Some(month("2015-03")));
        let changes = copy.changes();
        assert_eq!(changes.len(), 3);
        assert_eq!(
            changes[1],
            (
                FieldChange {
                    field: "tax_regime",
                    old_value: Some("lucro_presumido".into()),
                    new_value: Some("simples_nacional/epp".into()),
                },
                date(2021, 1, 1)
            )
        );
        assert_eq!(changes[0].0.old_value, None);
        assert_eq!(changes[0].1, date(2015, 3, 1));
    }

    #[test]
    fn never_replaces_and_a_second_run_copies_nothing() {
        let mut destination = state(&[Module::Fiscal], &[]);
        let first = plan(&profile(9), &models(), 1, &destination).unwrap();
        let Action::Copy(Copy::TaxRegime(vigencias)) = &first[0].action else {
            panic!("{first:?}");
        };
        destination.tax_regimes.clone_from(vigencias);
        let second = plan(&profile(9), &models(), 1, &destination).unwrap();
        assert_eq!(second[0].action, Action::Skip(Skip::AlreadyPresent));

        // Um regime diferente do modelo também fica como está.
        let other = state(&[Module::Fiscal], &[("2026-05", presumido())]);
        let steps = plan(&profile(9), &models(), 1, &other).unwrap();
        assert_eq!(steps[0].action, Action::Skip(Skip::AlreadyPresent));
        assert!(steps[0].detail().contains("nada foi substituído"));
    }

    #[test]
    fn skips_a_module_the_client_does_not_use() {
        let steps =
            plan(&profile(9), &models(), 1, &state(&[Module::Payroll], &[]))
                .unwrap();
        assert_eq!(steps[0].action, Action::Skip(Skip::ModuleNotUsed));
        assert_eq!(steps[0].detail(), "o Cliente não usa o módulo fiscal");
    }

    #[test]
    fn skips_what_the_model_lacks() {
        // O modelo não tem nenhuma Vigência.
        let models = BTreeMap::from([(9, state(&[Module::Fiscal], &[]))]);
        let steps =
            plan(&profile(9), &models, 1, &state(&[Module::Fiscal], &[]))
                .unwrap();
        assert_eq!(steps[0].action, Action::Skip(Skip::MissingInModel));
        assert_eq!(Skip::MissingInModel.to_string(), "missing_in_model");

        let err = plan(&profile(8), &models, 1, &state(&[Module::Fiscal], &[]))
            .unwrap_err();
        assert!(err.0.contains("Cliente modelo 8"), "{err}");
    }

    #[test]
    fn profile_changes_only_when_it_differs() {
        assert_eq!(profile_change(Some(3), Some(3)), None);
        assert_eq!(
            profile_change(None, Some(3)),
            Some(FieldChange {
                field: "profile",
                old_value: None,
                new_value: Some("3".into()),
            })
        );
        assert_eq!(
            profile_change(Some(3), None).unwrap().old_value.as_deref(),
            Some("3")
        );
    }
}
