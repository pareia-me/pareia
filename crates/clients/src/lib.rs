//! Regras do cadastro de Clientes: o que um cadastro precisa ter, quais
//! campos mudaram entre duas versões (Alteração cadastral) e o Regime
//! tributário por Vigência mensal.
//!
//! Nada aqui lê ou grava dados: quem persiste chama estas funções antes de
//! gravar.

mod client;
pub mod tax_regime;

pub use client::{
    ClientData, FieldChange, MAX_DATE, MIN_DATE, STATES, Status, changes,
};

/// Dado recusado pelas regras; a mensagem diz qual campo e por quê.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct Invalid(pub String);
