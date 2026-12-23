# pareia

Contabilidade de código aberto para escritórios de contabilidade
brasileiros: escrituração contábil, escrita fiscal, apuração de tributos
(incluindo IBS e CBS da reforma tributária), folha de pagamento e
obrigações acessórias.

## Repositórios

O repositório principal fica em <https://git.pareia.me/pareia/>. Os
espelhos são só leitura e recebem cada push automaticamente:

- <https://github.com/pareia-me/pareia>
- <https://git.sr.ht/~ijanc/pareia> (projeto
  [pareia-me](https://sr.ht/~ijanc/pareia-me/))

## Crates

O pareia é um conjunto de bibliotecas de domínio, sem banco de dados nem
servidor: cada regra é uma função pura, testável sem infraestrutura.

- `pareia-core`: Inscrições (CNPJ, inclusive alfanumérico, CPF, CEI e
  CAEPF) com dígito verificador e mês de vigência.
- `pareia-clients`: cadastro de Clientes (com CNAEs, Módulos usados e
  Cliente só modelo), Alteração cadastral, Responsável legal, Quadro
  societário por data (com capital social, representante do Sócio e
  beneficiário final), Regime tributário por Vigência mensal,
  Organizações contábeis, Contadores, Perfis de Cliente, que copiam a
  configuração de um Cliente modelo sem sobrescrever nada, e Data de corte
  e Fechamento por Cliente e Módulo.
- `pareia-ledger`: Lotes e Lançamentos em partida dobrada.
- `pareia-reference`: tabelas de referência oficiais: UFs, municípios do
  IBGE, CNAE e natureza jurídica.

```sh
cargo test
```

## Licença

[ISC](LICENSE).
