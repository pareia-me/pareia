# Tabelas de referência

Arquivos TSV (UTF-8, separados por tabulação, sem cabeçalho) embutidos na
crate `pareia-reference`. São gerados por `update.py`; não edite à mão.

| Arquivo | Colunas | Fonte | Baixado em | Linhas |
|---|---|---|---|---|
| `states.tsv` | código IBGE, sigla, nome, região | IBGE, API de localidades: `servicodados.ibge.gov.br/api/v1/localidades/estados` | 2026-12-21 | 27 |
| `municipalities.tsv` | código IBGE (7 dígitos), nome | IBGE, API de localidades: `servicodados.ibge.gov.br/api/v1/localidades/municipios` | 2026-12-21 | 5.571 |
| `cnae.tsv` | código, código do pai, descrição | CONCLA/IBGE, CNAE 2.3: `servicodados.ibge.gov.br/api/v2/cnae/subclasses` | 2026-12-21 | 2.394 |
| `legal_natures.tsv` | código (4 dígitos), recebe CNPJ (`S`/`N`), descrição | Receita Federal, Dados Abertos do CNPJ, edição 2026-12 (`Naturezas.zip`), e Anexo I dos leiautes do eSocial v2.5, Tabela 21 | 2026-12-21 | 95 |

## Atualizar

Requer Python 3 (só a biblioteca padrão) e `pdftotext` (poppler). A
partir da raiz do repositório:

```sh
python3 -I crates/reference/data/update.py crates/reference/data
cargo test -p pareia-reference
```

O script baixa tudo num diretório temporário novo e apaga ao terminar.
Os testes conferem as contagens de cada tabela; se a fonte mudou, ajuste
as contagens e as datas nas documentações das tabelas (`src/*.rs`) e
nesta página.

## Decisões

- Municípios: o sétimo dígito do código do IBGE é um dígito verificador
  (módulo 10, pesos 1 e 2), mas nove códigos oficiais não seguem a regra
  (2201919, 2201988, 2202251, 2611533, 3117836, 3152131, 4305871,
  5203939, 5203962). O código vale se estiver na tabela; o dígito não é
  conferido à parte.
- CNAE: a API entrega as subclasses com a hierarquia completa; seções,
  divisões, grupos e classes saem dela. As classes 47.90-3 e 70.10-7 não
  têm subclasse e ficam de fora. As descrições ficam em maiúsculas, como
  publicadas.
- Natureza jurídica: a tabela do CNPJ da Receita é a versão corrente, mas
  não tem acentos e só traz as naturezas que recebem CNPJ. A Tabela 21 do
  eSocial v2.5 dá os acentos e as naturezas de pessoa física sem CNPJ
  (402-2 Segurado Especial, 408-1 Contribuinte individual, 411-1
  Leiloeiro). Quando a descrição difere da do eSocial além dos acentos,
  ou o código não está lá, vale a da Receita, com os acentos da lista
  `ACCENTS` do script. Os códigos 000-0 e 888-5 ("não informada") ficam
  de fora. A página da CONCLA com a tabela de 2021 bloqueia acesso
  automatizado.
