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

/// Natureza jurídica da tabela oficial.
pub(crate) fn legal_nature(field: &str, value: &str) -> Result<(), Invalid> {
    digits(field, Some(&value.to_owned()), 4)?;
    if pareia_reference::legal_nature(value).is_none() {
        return Err(invalid(format!(
            "{field} {value:?} não está na tabela de naturezas jurídicas"
        )));
    }
    Ok(())
}

/// Município da tabela do IBGE, na UF informada, quando informado.
pub(crate) fn municipality(
    field: &str,
    value: Option<&String>,
    uf: &str,
) -> Result<(), Invalid> {
    digits(field, value, 7)?;
    if let Some(code) = value {
        let Some(m) = pareia_reference::municipality(code) else {
            return Err(invalid(format!(
                "{field} {code:?} não está na tabela do IBGE"
            )));
        };
        if m.state().abbreviation() != uf {
            return Err(invalid(format!(
                "{field} {code:?} ({}) é de {}, não de {uf}",
                m.name(),
                m.state().abbreviation()
            )));
        }
    }
    Ok(())
}

/// Subclasse da CNAE 2.3, quando informada.
pub(crate) fn cnae(field: &str, value: Option<&String>) -> Result<(), Invalid> {
    digits(field, value, 7)?;
    if let Some(code) = value
        && pareia_reference::cnae(code).is_none()
    {
        return Err(invalid(format!(
            "{field} {code:?} não é uma subclasse da CNAE 2.3"
        )));
    }
    Ok(())
}
