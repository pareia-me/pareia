//! Conferências de campo usadas por todo o cadastro.

use jiff::civil::Date;

use crate::{Invalid, MAX_DATE, MIN_DATE, STATES};

pub(crate) fn invalid(message: impl Into<String>) -> Invalid {
    Invalid(message.into())
}

/// Texto obrigatório: não pode ser vazio nem só espaços.
pub(crate) fn required(field: &str, value: &str) -> Result<(), Invalid> {
    if value.trim().is_empty() {
        return Err(invalid(format!("{field} é obrigatório")));
    }
    Ok(())
}

/// Texto opcional: ausente é `None`, nunca texto vazio.
pub(crate) fn optional(
    field: &str,
    value: Option<&String>,
) -> Result<(), Invalid> {
    if value.is_some_and(|v| v.trim().is_empty()) {
        return Err(invalid(format!("{field} não pode ser vazio; use null")));
    }
    Ok(())
}

/// Exatamente `len` dígitos, quando informado.
pub(crate) fn digits(
    field: &str,
    value: Option<&String>,
    len: usize,
) -> Result<(), Invalid> {
    if let Some(v) = value
        && (v.len() != len || !v.bytes().all(|b| b.is_ascii_digit()))
    {
        return Err(invalid(format!("{field} tem {len} dígitos")));
    }
    Ok(())
}

/// Uma das 27 UFs, quando informada.
pub(crate) fn state(
    field: &str,
    value: Option<&String>,
) -> Result<(), Invalid> {
    if let Some(v) = value
        && !STATES.contains(&v.as_str())
    {
        return Err(invalid(format!("{field} {v:?} não é uma UF")));
    }
    Ok(())
}

/// Endereço de e-mail com uma arroba e sem espaços, quando informado.
pub(crate) fn email(
    field: &str,
    value: Option<&String>,
) -> Result<(), Invalid> {
    if let Some(email) = value {
        let ok = email.split_once('@').is_some_and(|(user, host)| {
            !user.is_empty()
                && !host.is_empty()
                && !host.contains('@')
                && !email.chars().any(char::is_whitespace)
        });
        if !ok {
            return Err(invalid(format!("{field} {email:?} inválido")));
        }
    }
    Ok(())
}

/// Data entre [`MIN_DATE`] e [`MAX_DATE`], quando informada.
pub(crate) fn date(field: &str, value: Option<Date>) -> Result<(), Invalid> {
    if let Some(d) = value
        && !(MIN_DATE..=MAX_DATE).contains(&d)
    {
        return Err(invalid(format!(
            "{field} fora do intervalo de {MIN_DATE} a {MAX_DATE}"
        )));
    }
    Ok(())
}
