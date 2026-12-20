# Spec 228 — `cccp commit` Avança o VERSION Sem Depender de Hook

> Ticket: cccp#228 (pacote cccp aberto pela Lumen em 2026-12-19)
> Diagnóstico de origem: o avanço de VERSION morava só no hook pre-commit;
> onde o hook não dispara, o VERSION congela (prova viva no Lauda:
> `0.6.0-dev.262` parado desde 2026-12-12, com ph9 posteriores sem tocar
> no arquivo).

## Problema

O avanço de VERSION por commit está em `run_pre_commit`
(`src/hook_runner.rs`) e só executa quando o git invoca o hook que chama o
cccp de volta. O caminho canônico de commit — `execute_commit`
(`src/commit_exec.rs`), chamado por `handle_commit` e `handle_close`
(`src/ddtdd.rs`) e pelo assistente interativo (`src/main.rs`) — executa
apenas `git commit -F` com `CCCP_MAESTRO_ACTIVE=1`, sem cálculo de versão.

Ambientes sem hook (VM com `core.hooksPath=/dev/null` forçado pelo
runtime, clone sem `cccp hook --install`, CI sem hooks) produzem commits
sem avanço de VERSION, em silêncio.

## Desenho

### Núcleo único compartilhado

Extrair de `run_pre_commit` o núcleo de avanço para uma função pública em
`src/hook_runner.rs`:

```rust
pub enum VersionAdvance {
    Advanced(String),      // VERSION avançado e staged (valor novo)
    AlreadyCurrent(String),// VERSION já estava no valor calculado
    Skipped,               // guarda ativa ou repo sem VERSION: nada a fazer
    Failed(String),        // tentou avançar e falhou (escrita/stage)
}

pub fn advance_version_for_commit(
    repo: &GitRepo,
    theme: &Theme,
    verbose: u8,
) -> Result<VersionAdvance, String>
```

O núcleo contém exatamente a lógica atual do hook: cálculo preditivo
(`calculate_version`), prerelease `dev.<commits_since_tag + 1>`, build
`<data>.<short-id>`, escrita do VERSION, `sync_project_manifests` e
`git add` de VERSION + manifestos. Sem duplicação: hook e comando chamam
a mesma função.

### Guardas (dentro do núcleo, valem pros dois chamadores)

- `HOOK_ACTIVE=1` → `Skipped` (anti-recursão entre hooks).
- `CCCP_RELEASE_TAG=1` → `Skipped` (preserva a versão limpa gravada pelo
  `cccp tag`; o pre-commit não pode reescrevê-la para `-dev.<N>`).
- Repo sem arquivo VERSION → `Skipped` (no-op, comportamento atual).

### Idempotência comando × hook

O cálculo é função do estado pré-commit (`commits_since_tag` do HEAD
atual): comando e hook calculam o **mesmo** valor alvo para o mesmo
commit nascente. Quem roda segundo encontra `VERSION == valor alvo` e
devolve `AlreadyCurrent`, sem reescrever, sem novo stage e sem pular
número. Logo, com hook instalado, o resultado é um único avanço —
idêntico ao caminho sem hook.

### Quem chama

- `run_pre_commit` (hook): mantém a checagem de autorização
  (`CCCP_MAESTRO_ACTIVE`/`CCCP_BYPASS_LOCKS`/CI) e delega ao núcleo.
  Falha de avanço (`Failed`) mantém a semântica atual do hook: aviso e
  retorno 0 — o hook é um portão compartilhado com o `git commit` direto
  e seu contrato histórico é consultivo para falha de E/S de VERSION.
- `execute_commit` (caminho canônico do Maestro): após a checagem de
  mudanças staged e antes de executar o `git commit`, abre o repo
  (`GitRepo::open`) e chama o núcleo. `Failed` **aborta o commit** com
  erro claro (`Err`) — no caminho canônico, commitar com a versão errada
  em silêncio é exatamente o defeito deste ticket. `dry_run` não avança
  nada. Se o diretório não é um repo git legível, o avanço é pulado e o
  `git commit` produz seu erro habitual.

Como `handle_commit`, `handle_close` e o assistente interativo passam
todos por `execute_commit`, `cccp commit` e `cccp close` (ph9) avançam
pelo mesmo caminho, sem código por handler.

## O que NÃO muda (fora de escopo do ticket)

- `reconcile_merge_version`: sem chamador hoje; destino é do ticket de
  auditoria de hooks (cccp#229).
- Bump pós-merge na main: é do job de CI de cada repo (decisão de
  2026-12-19), não do cccp local.
- Bloqueio de `git commit` direto sem autorização: continua papel do
  hook pre-commit.

## Validação — fase 7 (mutação manual do diff)

O `cccp mutate` (cargo-mutants 27.1.0) está incompatível com o comando
que o Maestro monta (`--in-diff` sem valor) e a baseline local tem
vermelhos ambientais pré-existentes; seguindo o precedente da spec-212,
a mutação foi manual, sobre o diff deste ticket, com a suíte
`version_advance_commit_test` como oráculo. Quatro mutantes, todos
mortos:

1. Guarda `CCCP_RELEASE_TAG` removida do núcleo → o teste da guarda de
   release falha (VERSION seria reescrito). **Morto.**
2. Contador do prerelease `+ 1` → `+ 2` → os testes de commit sem hook,
   com hook e de close falham (versão pularia para `dev.3`). **Morto.**
3. Chamada de avanço em `execute_commit` substituída por `Skipped` →
   os testes de commit sem hook e de close falham (é o defeito
   original). **Morto.**
4. `VersionAdvance::Failed` ignorado em `execute_commit` → o teste de
   aborto por falha de avanço falha. **Morto** — este mutante nasceu de
   uma lacuna real: a suíte não cobria o caminho `Failed`; o teste
   `test_commit_aborts_when_version_advance_fails` (trava de índice do
   git) foi adicionado nesta fase para matá-lo.

## Resultado (ph9)

Implementado como desenhado: núcleo `advance_version_for_commit` +
`VersionAdvance` em `src/hook_runner.rs`, consumido pelo hook (semântica
consultiva preservada) e por `execute_commit` (falha aborta o commit).
Suíte nova `tests/version_advance_commit_test.rs` com 5 testes cobrindo
os quatro itens do aceite mais o caminho de falha. Mutação manual do
diff: 4 mutantes, todos mortos. Higiene da fase 8 verde. Os vermelhos
locais pré-existentes desta VM (act/Docker e o isolamento de hooks do
ambiente) foram separados dos introduzidos por comparação com o pai; o
veredito vinculante é a CI hermética da forja no PR deste ticket.

## Critério de aceite (do ticket)

- Repo de teste sem hooks (ou `core.hooksPath=/dev/null`): `cccp commit`
  (via `execute_commit`) produz commit cujo VERSION avança exatamente um
  `dev.<N>`, com manifestos sincronizados no mesmo commit.
- Com hook: um único avanço, sem commit extra nem versão pulada.
- `cccp close` avança pelo mesmo caminho (mesmo `execute_commit`).
- `CCCP_RELEASE_TAG=1`: VERSION limpo preservado.
- Suíte verde na CI, com teste do caminho novo rodando sem hook.
