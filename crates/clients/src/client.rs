//! O cadastro de um Cliente.

use std::fmt;
use std::str::FromStr;

use jiff::civil::Date;
use pareia_core::TaxId;

use crate::Invalid;

/// Menor data aceita em qualquer campo de data do cadastro.
pub const MIN_DATE: Date = jiff::civil::date(1900, 1, 1);
/// Maior data aceita em qualquer campo de data do cadastro.
pub const MAX_DATE: Date = jiff::civil::date(2100, 12, 31);

/// As 27 UFs.
pub const STATES: [&str; 27] = [
    "AC", "AL", "AM", "AP", "BA", "CE", "DF", "ES", "GO", "MA", "MG", "MS",
    "MT", "PA", "PB", "PE", "PI", "PR", "RJ", "RN", "RO", "RR", "RS", "SC",
    "SE", "SP", "TO",
];

/// Situação do Cliente.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Ativo.
    Active,
    /// Inativo.
    Inactive,
}

impl Status {
    /// O nome em texto: `active` ou `inactive`.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Inactive => "inactive",
        }
    }
}

impl FromStr for Status {
    type Err = Invalid;

    fn from_str(s: &str) -> Result<Self, Invalid> {
        match s {
            "active" => Ok(Self::Active),
            "inactive" => Ok(Self::Inactive),
            other => Err(Invalid(format!("situação {other:?} desconhecida"))),
        }
    }
}

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// O cadastro editável de um Cliente. Cada CNPJ é um Cliente; matriz e
/// filiais se ligam pela raiz do CNPJ.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientData {
    /// Código no Escritório.
    pub code: i32,
    /// Inscrição.
    pub tax_id: TaxId,
    /// Código da natureza jurídica, 4 dígitos.
    pub legal_nature: String,
    /// Apelido.
    pub nickname: String,
    /// Nome.
    pub name: String,
    /// Razão social.
    pub legal_name: String,
    /// Nome fantasia.
    pub trade_name: Option<String>,
    /// UF.
    pub state: String,
    /// Tipo do logradouro.
    pub street_type: Option<String>,
    /// Logradouro.
    pub street: Option<String>,
    /// Número.
    pub street_number: Option<String>,
    /// Complemento.
    pub complement: Option<String>,
    /// Bairro.
    pub district: Option<String>,
    /// Código IBGE do município, 7 dígitos.
    pub municipality_code: Option<String>,
    /// CEP sem máscara, 8 dígitos.
    pub postal_code: Option<String>,
    /// Telefone.
    pub phone: Option<String>,
    /// E-mail.
    pub email: Option<String>,
    /// Página na internet.
    pub website: Option<String>,
    /// Inscrição estadual.
    pub state_registration: Option<String>,
    /// Inscrição municipal.
    pub municipal_registration: Option<String>,
    /// NIRE.
    pub nire: Option<String>,
    /// Data do registro na junta comercial.
    pub nire_date: Option<Date>,
    /// Início das atividades.
    pub activity_start: Date,
    /// Cliente desde.
    pub client_since: Date,
    /// Situação.
    pub status: Status,
    /// Data da situação.
    pub status_date: Option<Date>,
    /// Motivo da situação.
    pub status_reason: Option<String>,
    /// Fim do contrato; `None` quando indeterminado.
    pub contract_end: Option<Date>,
}

fn invalid(message: impl Into<String>) -> Invalid {
    Invalid(message.into())
}

fn required(field: &str, value: &str) -> Result<(), Invalid> {
    if value.trim().is_empty() {
        return Err(invalid(format!("{field} é obrigatório")));
    }
    Ok(())
}

fn optional(field: &str, value: Option<&String>) -> Result<(), Invalid> {
    if value.is_some_and(|v| v.trim().is_empty()) {
        return Err(invalid(format!("{field} não pode ser vazio; use null")));
    }
    Ok(())
}

fn digits(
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

/// Confere se a data está entre [`MIN_DATE`] e [`MAX_DATE`].
///
/// # Errors
///
/// [`Invalid`] com o nome do campo.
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

impl ClientData {
    /// Confere o cadastro. Obrigatórios: Inscrição (já válida pelo tipo),
    /// código, natureza jurídica, apelido, nome, razão social, UF e início
    /// das atividades. Datas fora de 1900 a 2100 são recusadas.
    ///
    /// # Errors
    ///
    /// [`Invalid`] com o primeiro campo recusado.
    pub fn validate(&self) -> Result<(), Invalid> {
        if self.code <= 0 {
            return Err(invalid("code é maior que zero"));
        }
        digits("legal_nature", Some(&self.legal_nature), 4)?;
        required("nickname", &self.nickname)?;
        required("name", &self.name)?;
        required("legal_name", &self.legal_name)?;
        if !STATES.contains(&self.state.as_str()) {
            return Err(invalid(format!(
                "state {:?} não é uma UF",
                self.state
            )));
        }
        for (field, value) in [
            ("trade_name", &self.trade_name),
            ("street_type", &self.street_type),
            ("street", &self.street),
            ("street_number", &self.street_number),
            ("complement", &self.complement),
            ("district", &self.district),
            ("phone", &self.phone),
            ("website", &self.website),
            ("state_registration", &self.state_registration),
            ("municipal_registration", &self.municipal_registration),
            ("nire", &self.nire),
            ("status_reason", &self.status_reason),
        ] {
            optional(field, value.as_ref())?;
        }
        digits("municipality_code", self.municipality_code.as_ref(), 7)?;
        digits("postal_code", self.postal_code.as_ref(), 8)?;
        if let Some(email) = &self.email {
            let ok = email.split_once('@').is_some_and(|(user, host)| {
                !user.is_empty()
                    && !host.is_empty()
                    && !host.contains('@')
                    && !email.chars().any(char::is_whitespace)
            });
            if !ok {
                return Err(invalid(format!("email {email:?} inválido")));
            }
        }
        date("activity_start", Some(self.activity_start))?;
        date("client_since", Some(self.client_since))?;
        date("nire_date", self.nire_date)?;
        date("status_date", self.status_date)?;
        date("contract_end", self.contract_end)?;
        Ok(())
    }

    /// Cada campo em texto, com o nome usado nas integrações.
    fn fields(&self) -> Vec<(&'static str, Option<String>)> {
        let d = |v: Option<Date>| v.map(|d| d.to_string());
        vec![
            ("code", Some(self.code.to_string())),
            ("tax_id_kind", Some(self.tax_id.kind().as_str().to_owned())),
            ("tax_id", Some(self.tax_id.as_str().to_owned())),
            ("legal_nature", Some(self.legal_nature.clone())),
            ("nickname", Some(self.nickname.clone())),
            ("name", Some(self.name.clone())),
            ("legal_name", Some(self.legal_name.clone())),
            ("trade_name", self.trade_name.clone()),
            ("state", Some(self.state.clone())),
            ("street_type", self.street_type.clone()),
            ("street", self.street.clone()),
            ("street_number", self.street_number.clone()),
            ("complement", self.complement.clone()),
            ("district", self.district.clone()),
            ("municipality_code", self.municipality_code.clone()),
            ("postal_code", self.postal_code.clone()),
            ("phone", self.phone.clone()),
            ("email", self.email.clone()),
            ("website", self.website.clone()),
            ("state_registration", self.state_registration.clone()),
            (
                "municipal_registration",
                self.municipal_registration.clone(),
            ),
            ("nire", self.nire.clone()),
            ("nire_date", d(self.nire_date)),
            ("activity_start", Some(self.activity_start.to_string())),
            ("client_since", Some(self.client_since.to_string())),
            ("status", Some(self.status.as_str().to_owned())),
            ("status_date", d(self.status_date)),
            ("status_reason", self.status_reason.clone()),
            ("contract_end", d(self.contract_end)),
        ]
    }
}

/// Um campo que mudou: a base de uma Alteração cadastral.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldChange {
    /// Nome do campo.
    pub field: &'static str,
    /// Valor anterior em texto; `None` se vazio.
    pub old_value: Option<String>,
    /// Valor novo em texto; `None` se vazio.
    pub new_value: Option<String>,
}

/// Os campos que mudaram de `old` para `new`, na ordem do cadastro. Toda
/// mudança conta, inclusive a do início das atividades.
#[must_use]
pub fn changes(old: &ClientData, new: &ClientData) -> Vec<FieldChange> {
    old.fields()
        .into_iter()
        .zip(new.fields())
        .filter(|((_, a), (_, b))| a != b)
        .map(|((field, old_value), (_, new_value))| FieldChange {
            field,
            old_value,
            new_value,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use jiff::civil::date;
    use pareia_core::TaxIdKind;

    use super::*;

    fn data() -> ClientData {
        ClientData {
            code: 1,
            tax_id: TaxIdKind::Cnpj.parse("11222333000181").unwrap(),
            legal_nature: "2062".into(),
            nickname: "Padaria".into(),
            name: "Padaria".into(),
            legal_name: "Padaria".into(),
            trade_name: None,
            state: "SP".into(),
            street_type: None,
            street: None,
            street_number: None,
            complement: None,
            district: None,
            municipality_code: None,
            postal_code: None,
            phone: None,
            email: None,
            website: None,
            state_registration: None,
            municipal_registration: None,
            nire: None,
            nire_date: None,
            activity_start: date(2026, 1, 1),
            client_since: date(2026, 1, 1),
            status: Status::Active,
            status_date: None,
            status_reason: None,
            contract_end: None,
        }
    }

    /// Uma edição de um campo, nos casos de validação.
    type Edit = fn(&mut ClientData);

    #[test]
    fn minimum_is_valid() {
        assert_eq!(data().validate(), Ok(()));
    }

    #[test]
    fn refuses_each_invalid_field() {
        let cases: [(&str, Edit); 10] = [
            ("code", |d| d.code = 0),
            ("nickname", |d| d.nickname = " ".into()),
            ("name", |d| d.name = String::new()),
            ("legal_name", |d| d.legal_name = String::new()),
            ("state", |d| d.state = "XX".into()),
            ("legal_nature", |d| d.legal_nature = "206".into()),
            ("activity_start", |d| d.activity_start = date(101, 1, 1)),
            ("postal_code", |d| d.postal_code = Some("14870-000".into())),
            ("email", |d| d.email = Some("sem-arroba".into())),
            ("street", |d| d.street = Some(" ".into())),
        ];
        for (field, edit) in cases {
            let mut d = data();
            edit(&mut d);
            let result = d.validate();
            assert!(
                matches!(&result, Err(Invalid(m)) if m.contains(field)),
                "{field}: {result:?}"
            );
        }
    }

    #[test]
    fn changes_lists_each_changed_field_in_order() {
        let old = data();
        let mut new = data();
        new.street = Some("TESTE".into());
        new.activity_start = date(2025, 6, 1);
        new.phone = None;
        assert_eq!(
            changes(&old, &new),
            [
                FieldChange {
                    field: "street",
                    old_value: None,
                    new_value: Some("TESTE".into()),
                },
                FieldChange {
                    field: "activity_start",
                    old_value: Some("2026-01-01".into()),
                    new_value: Some("2025-06-01".into()),
                },
            ]
        );
        assert_eq!(changes(&old, &old), []);
    }

    #[test]
    fn status_round_trips() {
        for s in [Status::Active, Status::Inactive] {
            assert_eq!(s.as_str().parse::<Status>(), Ok(s));
        }
        assert!("em_constituicao".parse::<Status>().is_err());
    }
}
