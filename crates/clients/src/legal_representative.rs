//! Responsável legal: a pessoa física que responde pelo Cliente perante o
//! fisco e os órgãos de registro.

use std::fmt;
use std::str::FromStr;

use jiff::civil::Date;
use pareia_core::Cpf;

use crate::check::{date, digits, email, optional, required, state};
use crate::{FieldChange, Invalid};

/// Estado civil.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaritalStatus {
    /// Solteiro.
    Solteiro,
    /// Casado.
    Casado,
    /// Divorciado.
    Divorciado,
    /// Separado judicialmente.
    Separado,
    /// Viúvo.
    Viuvo,
    /// Em união estável.
    UniaoEstavel,
}

impl MaritalStatus {
    /// Todos os valores.
    pub const ALL: [Self; 6] = [
        Self::Solteiro,
        Self::Casado,
        Self::Divorciado,
        Self::Separado,
        Self::Viuvo,
        Self::UniaoEstavel,
    ];

    /// O nome em texto, como `uniao_estavel`.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Solteiro => "solteiro",
            Self::Casado => "casado",
            Self::Divorciado => "divorciado",
            Self::Separado => "separado",
            Self::Viuvo => "viuvo",
            Self::UniaoEstavel => "uniao_estavel",
        }
    }
}

impl FromStr for MaritalStatus {
    type Err = Invalid;

    fn from_str(s: &str) -> Result<Self, Invalid> {
        Self::ALL
            .into_iter()
            .find(|m| m.as_str() == s)
            .ok_or_else(|| Invalid(format!("estado civil {s:?} desconhecido")))
    }
}

impl fmt::Display for MaritalStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// O Responsável legal de um Cliente. Nome e CPF são obrigatórios; o resto
/// é opcional.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LegalRepresentative {
    /// Nome.
    pub name: String,
    /// CPF.
    pub cpf: Cpf,
    /// Qualificação na tabela de signatários da ECD, 3 dígitos, como 205
    /// (administrador).
    pub qualification: Option<String>,
    /// Cargo, como sócio administrador.
    pub role: Option<String>,
    /// Número do RG.
    pub identity: Option<String>,
    /// Órgão emissor do RG.
    pub identity_issuer: Option<String>,
    /// UF de emissão do RG.
    pub identity_state: Option<String>,
    /// Data de emissão do RG.
    pub identity_issue_date: Option<Date>,
    /// Estado civil.
    pub marital_status: Option<MaritalStatus>,
    /// Nacionalidade.
    pub nationality: Option<String>,
    /// Profissão.
    pub profession: Option<String>,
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
    /// UF.
    pub state: Option<String>,
    /// CEP sem máscara, 8 dígitos.
    pub postal_code: Option<String>,
    /// Telefone com DDD.
    pub phone: Option<String>,
    /// E-mail.
    pub email: Option<String>,
}

impl LegalRepresentative {
    /// Confere o Responsável legal. Obrigatórios: nome e CPF (já válido
    /// pelo tipo).
    ///
    /// # Errors
    ///
    /// [`Invalid`] com o primeiro campo recusado, prefixado por
    /// `legal_representative.`.
    pub fn validate(&self) -> Result<(), Invalid> {
        required("legal_representative.name", &self.name)?;
        digits(
            "legal_representative.qualification",
            self.qualification.as_ref(),
            3,
        )?;
        for (field, value) in [
            ("legal_representative.role", &self.role),
            ("legal_representative.identity", &self.identity),
            (
                "legal_representative.identity_issuer",
                &self.identity_issuer,
            ),
            ("legal_representative.nationality", &self.nationality),
            ("legal_representative.profession", &self.profession),
            ("legal_representative.street", &self.street),
            ("legal_representative.street_number", &self.street_number),
            ("legal_representative.complement", &self.complement),
            ("legal_representative.district", &self.district),
            ("legal_representative.phone", &self.phone),
        ] {
            optional(field, value.as_ref())?;
        }
        state(
            "legal_representative.identity_state",
            self.identity_state.as_ref(),
        )?;
        state("legal_representative.state", self.state.as_ref())?;
        date(
            "legal_representative.identity_issue_date",
            self.identity_issue_date,
        )?;
        digits(
            "legal_representative.municipality_code",
            self.municipality_code.as_ref(),
            7,
        )?;
        digits(
            "legal_representative.postal_code",
            self.postal_code.as_ref(),
            8,
        )?;
        email("legal_representative.email", self.email.as_ref())?;
        Ok(())
    }

    /// Cada campo em texto, com o nome usado nas Alterações cadastrais.
    fn fields(&self) -> [(&'static str, Option<String>); 20] {
        [
            ("legal_representative.name", Some(self.name.clone())),
            (
                "legal_representative.cpf",
                Some(self.cpf.as_str().to_owned()),
            ),
            (
                "legal_representative.qualification",
                self.qualification.clone(),
            ),
            ("legal_representative.role", self.role.clone()),
            ("legal_representative.identity", self.identity.clone()),
            (
                "legal_representative.identity_issuer",
                self.identity_issuer.clone(),
            ),
            (
                "legal_representative.identity_state",
                self.identity_state.clone(),
            ),
            (
                "legal_representative.identity_issue_date",
                self.identity_issue_date.map(|d| d.to_string()),
            ),
            (
                "legal_representative.marital_status",
                self.marital_status.map(|m| m.as_str().to_owned()),
            ),
            ("legal_representative.nationality", self.nationality.clone()),
            ("legal_representative.profession", self.profession.clone()),
            ("legal_representative.street", self.street.clone()),
            (
                "legal_representative.street_number",
                self.street_number.clone(),
            ),
            ("legal_representative.complement", self.complement.clone()),
            ("legal_representative.district", self.district.clone()),
            (
                "legal_representative.municipality_code",
                self.municipality_code.clone(),
            ),
            ("legal_representative.state", self.state.clone()),
            ("legal_representative.postal_code", self.postal_code.clone()),
            ("legal_representative.phone", self.phone.clone()),
            ("legal_representative.email", self.email.clone()),
        ]
    }
}

/// Os campos do Responsável legal que mudaram, na ordem do cadastro.
/// `None` é a ausência de Responsável legal: informar um pela primeira vez
/// lista todos os campos preenchidos, e removê-lo lista todos os que
/// estavam preenchidos.
#[must_use]
pub fn changes(
    old: Option<&LegalRepresentative>,
    new: Option<&LegalRepresentative>,
) -> Vec<FieldChange> {
    let fields = |r: Option<&LegalRepresentative>| {
        r.map_or_default(|r| r.fields().map(|(_, v)| v))
    };
    let names = new
        .or(old)
        .map_or_default(|r| r.fields().map(|(name, _)| name));
    names
        .into_iter()
        .zip(fields(old).into_iter().zip(fields(new)))
        .filter(|(_, (a, b))| a != b)
        .map(|(field, (old_value, new_value))| FieldChange {
            field,
            old_value,
            new_value,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use jiff::civil::date;

    use super::*;

    fn representative() -> LegalRepresentative {
        LegalRepresentative {
            name: "Maria".into(),
            cpf: "123.456.789-09".parse().unwrap(),
            qualification: None,
            role: None,
            identity: None,
            identity_issuer: None,
            identity_state: None,
            identity_issue_date: None,
            marital_status: None,
            nationality: None,
            profession: None,
            street: None,
            street_number: None,
            complement: None,
            district: None,
            municipality_code: None,
            state: None,
            postal_code: None,
            phone: None,
            email: None,
        }
    }

    /// Uma edição de um campo, nos casos de validação.
    type Edit = fn(&mut LegalRepresentative);

    #[test]
    fn name_and_cpf_are_enough() {
        assert_eq!(representative().validate(), Ok(()));
    }

    #[test]
    fn refuses_each_invalid_field() {
        let cases: [(&str, Edit); 8] = [
            ("name", |r| r.name = " ".into()),
            ("qualification", |r| r.qualification = Some("49".into())),
            ("role", |r| r.role = Some(String::new())),
            ("identity_state", |r| r.identity_state = Some("XX".into())),
            ("identity_issue_date", |r| {
                r.identity_issue_date = Some(date(1899, 12, 31));
            }),
            ("municipality_code", |r| {
                r.municipality_code = Some("352430".into());
            }),
            ("postal_code", |r| r.postal_code = Some("14870-000".into())),
            ("email", |r| r.email = Some("a b@c".into())),
        ];
        for (field, edit) in cases {
            let mut r = representative();
            edit(&mut r);
            let result = r.validate();
            assert!(
                matches!(
                    &result,
                    Err(Invalid(m)) if m.starts_with("legal_representative.")
                        && m.contains(field)
                ),
                "{field}: {result:?}"
            );
        }
    }

    #[test]
    fn changes_between_two_representatives() {
        let old = representative();
        let mut new = representative();
        new.role = Some("SOCIO ADMINISTRADOR".into());
        new.marital_status = Some(MaritalStatus::Casado);
        assert_eq!(
            changes(Some(&old), Some(&new)),
            [
                FieldChange {
                    field: "legal_representative.role",
                    old_value: None,
                    new_value: Some("SOCIO ADMINISTRADOR".into()),
                },
                FieldChange {
                    field: "legal_representative.marital_status",
                    old_value: None,
                    new_value: Some("casado".into()),
                },
            ]
        );
        assert_eq!(changes(Some(&old), Some(&old)), []);
    }

    #[test]
    fn adding_and_removing_list_the_filled_fields() {
        let r = representative();
        let added = changes(None, Some(&r));
        let fields: Vec<_> = added.iter().map(|c| c.field).collect();
        assert_eq!(
            fields,
            ["legal_representative.name", "legal_representative.cpf"]
        );
        assert!(added.iter().all(|c| c.old_value.is_none()));
        let removed = changes(Some(&r), None);
        assert_eq!(removed.len(), 2);
        assert!(removed.iter().all(|c| c.new_value.is_none()));
        assert_eq!(changes(None, None), []);
    }

    #[test]
    fn marital_status_round_trips() {
        for m in MaritalStatus::ALL {
            assert_eq!(m.as_str().parse::<MaritalStatus>(), Ok(m));
        }
        assert!("concubinado".parse::<MaritalStatus>().is_err());
    }
}
