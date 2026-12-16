# SPEC-221 — CI externa: espelho de checks no GitHub e imagens gost-ci pelo GHCR

Contrato permanente de como a CI do cccp se divide entre as duas forjas.
Introduzido no ticket #221 (migração de CI externa, onda 2, padrão provado
em lunokhod, kvant, iranse, gossnab, esporo, lirica, kombinat, lacraia,
papeli e tatupeba).

## Canônica

A forja canônica é a Gambi (`gambi.2lp.in/lumen/cccp`): tickets, PRs,
ciclo cccp e releases nascem e fecham lá. O GitHub
(`github.com/lumenpink/cccp`) é espelho público (vitrine) e runner
externo de checks, alimentado por push mirror da Gambi.

## Workflows

- `.forgejo/workflows/ci.yml` — workflow canônico da Gambi. Roda o job
  `test` (fmt, clippy `-D warnings`, `cargo test --all-targets`,
  verificação do bundle standalone via `combine.sh`, auditoria cccp
  condicional e telemetria sccache) e o job `deploy-banca` (build
  multiarch e publicação pra Banca e pros Generic Packages da forja,
  com segredo, só em push na main ou tag `v*`). O `deploy-banca` é
  publish/CD interno e continua exclusivo deste arquivo. Os dois jobs
  rodam na imagem hermética `ghcr.io/lumenpink/gost-ci-cross:latest` —
  a mesma imagem da fábrica, servida pelo GHCR público, sem depender do
  registro interno pra puxar a imagem.
- `.github/workflows/ci.yml` — espelho de checks pro GitHub Actions.
  Contém **somente** o job de checks, equivalente ao job `test`
  canônico (mesmos comandos, mesma ordem), na mesma imagem hermética
  pelo GHCR, sem segredos: dependências via registro gambi resolvem por
  leitura anônima. O job tem a guarda
  `if: github.server_url == 'https://github.com'`: se a Forgejo ler
  este arquivo pelo fallback, o job é pulado sem custo.

## Armadilhas do espelho (não redescobrir)

- Job de checks em contêiner no GitHub: o `safe.directory` que o
  `actions/checkout` registra vale só pra HOME temporária dele; o
  espelho registra de novo com
  `git config --global --add safe.directory "$GITHUB_WORKSPACE"` logo
  após o checkout, senão os passos que rodam git morrem por
  *dubious ownership*.
- O compilador de workflows do GitHub trata chaves de `env` sem
  distinguir caixa e rejeita o arquivo **inteiro** quando `no_proxy` e
  `NO_PROXY` aparecem juntos no mesmo mapa. No espelho, os passos que
  no canônico declaram o par mantêm **só** `no_proxy` minúsculo. No
  canônico o par pode ficar.
- Em job de contêiner o GitHub força `HOME=/github/home`, mas a imagem
  gost-ci fixa `CARGO_HOME=/root/.cargo`: o passo de registro Cargo do
  espelho grava a config nos **dois** lugares (`$HOME/.cargo` e
  `$CARGO_HOME`), senão o cargo não lê o índice do registro gambi.
- Repo espelhado por push nasce com o Actions **desabilitado** no
  GitHub; habilitar via API (feito em 2026-12-16, no ticket #221).

## Regra de sincronia

Quem muda o job de checks muda os dois arquivos no mesmo ciclo,
mantendo comandos e ordem idênticos. O teste
`tests/github_workflow_test.rs` trava a equivalência, a guarda, a
ausência de segredos, de publish/CD e de `NO_PROXY` no workflow do
GitHub, e o host GHCR das imagens gost-ci no canônico.

## Registro de execução (ticket #221)

- Vermelho da ph4 provado (2 testes pelo motivo certo), verde na ph5;
  mutantes da guarda e do host interno mortos em verificação manual.
- fmt e clippy `-D warnings` limpos; suíte sem regressão (os vermelhos
  de `tests/act_test.rs` são pré-existentes de ambiente, idênticos na
  main limpa).
- A CI canônica do PR ficou só em `waiting` (sem a falha de pull
  `denied` do GHCR); merge pela forja pelo precedente esporo/lirica,
  com a prova final lida no run do Actions do espelho pós-merge,
  registrada em comentário no ticket #221.
