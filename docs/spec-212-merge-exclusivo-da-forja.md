# Spec 212 — Merge é Ato Exclusivo da Forja: Travar o `cccp merge`

> Ticket: cccp#212 (pacote de revisão da norma, macro lumen/gost#50)
> Norma de origem: GOST §5.1 cláusula 10 (gost#67) — merge só pela forja.

## Problema

O merge local por push deixa o estado da forja mentindo: no piloto de
2026-12-15, o conteúdo do PR lunokhod#22 entrou na main via fast-forward,
mas o PR seguiu "aberto/não mergeado" na Forgejo. Estado do PR, portões de
CI obrigatória e webhooks (Gossnab) só ficam coerentes se o merge acontecer
na forja (botão ou API).

## Desenho

### Erro único

```rust
// governance.rs
pub fn merge_forge_only_error(context: &str) -> String
```

Mensagem com o código `ERR_MERGE_FORGE_ONLY`, o contexto (qual comando/
branch) e a orientação: abrir/revisar o PR e mergear pelo botão ou pela
API da Forgejo. Nenhum caminho recusado altera estado (sem checkout, sem
merge, sem commit).

### Caminhos travados

| Caminho | Comportamento |
|---|---|
| `cccp merge <branch>` (main.rs) | Recusa sempre — inclusive com `--force` (a flag era da trava antiga de closing tag, não é salvo-conduto). |
| `cccp epic finish <slug>` (`cmd_epic_finish`) | Recusa no início, antes do checkout da main. A branch `epic/*` integra via PR na forja. |
| `cccp inbox accept <id>` (`cmd_inbox_accept`) | Recusa **só quando a branch ativa é a main** (integrar contribuição na main é merge). Fora da main, o accept segue como hoje: integrar a quarentena numa branch de trabalho é fluxo local legítimo. |

### O que NÃO muda (escopo explícito do ticket)

- `cccp start`, commits de fase, `cccp push` de branch de trabalho
  (incluído o `merge --ff-only` de sincronização com o upstream dentro do
  push — é fast-forward de atualização, não integração de branch).
- `cccp close` (ph9) e `cccp tag` (release).
- Commits diretos na main da exceção delimitada (chore/ci/build sem
  código): são commit, não merge.
- Textos de orientação: o `close` e a sugestão pós-ph9 deixam de mandar
  rodar `cccp merge` e passam a apontar o PR na forja.

## Critério de aceite (do ticket)

- `cccp merge` recusa com mensagem apontando pra forja e **não altera a
  main**.
- `start`/`commit`/push de branch/`close`/`tag` seguem funcionando.
- Commit direto na main da exceção segue permitido.

## Validação — fase 7 (mutação manual do diff)

Mutantes aplicados sobre a trava, todos mortos pela suíte
(`merge_forge_only_test`):

1. Código do erro trocado (`ERR_MERGE_FORGE_ONLY` → outro): morto.
2. Trava do `inbox accept` conferindo `master` em vez de `main`: morto
   (o accept voltaria a integrar na main).
3. `epic finish` liberado (`Ok` direto): morto.
4. `cccp merge` recusando a mensagem mas saindo com código 0: morto.
