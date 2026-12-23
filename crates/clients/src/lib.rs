//! Regras do cadastro de Clientes: o que um cadastro precisa ter, quais
//! campos mudaram entre duas versões (Alteração cadastral), o Responsável
//! legal, o Quadro societário por data, com capital social, representante
//! do Sócio e beneficiário final, o Regime tributário por Vigência
//! mensal, as Organizações contábeis e os Contadores do Escritório, os
//! Perfis de Cliente, que copiam a configuração de um Cliente modelo, e a
//! Data de corte e o Fechamento de cada Módulo que calcula.
//!
//! Nada aqui lê ou grava dados: quem persiste chama estas funções antes de
//! gravar.

pub mod accounting;
mod check;
mod client;
pub mod legal_representative;
mod module;
pub mod partners;
pub mod period;
pub mod profile;
pub mod tax_regime;

pub use client::{
    ClientData, FieldChange, MAX_DATE, MIN_DATE, STATES, Status, changes,
};
pub use module::Module;

/// Dado recusado pelas regras; a mensagem diz qual campo e por quê.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct Invalid(pub String);
