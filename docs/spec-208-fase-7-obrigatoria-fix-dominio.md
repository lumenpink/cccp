# Spec 208 — Fase 7 Obrigatória para `fix` e Domínio nas Guardas do Ciclo

> Ticket: cccp#208 (pacote de revisão da norma, macro lumen/gost#50)
> Norma de origem: GOST §5.3 + §7.2, conforme gost#52 — a fase 7 (mutação do
> diff) é obrigatória quando o ticket é `fix` ou o diff toca código de domínio.

## Problema

As guardas do ciclo não exigem a fase 7 em lugar nenhum: um ticket `fix` (ou
um `feat` que altera o núcleo) pode ir direto da fase 6 (ou da 5) para o
fechamento (ph9) sem nenhum teste de mutação, contrariando a norma revisada.

## Desenho

### Regra (funções puras em `ddtdd.rs`)

```rust
pub fn is_domain_file(path: &str) -> bool
pub fn phase7_required(kind: &str, diff_files: &[&str]) -> bool
pub fn validate_phase7_before_close(kind, diff_files, log_messages) -> Result<(), String>
```

- **Código de domínio** = arquivo de produção sob `src/` ou `lib/`, excluídos
  arquivos de teste (mesma heurística de caminhos da prova de vermelho,
  `is_test_file_path`).
- **Fase 7 exigida** quando: `kind == "fix"` **ou** qualquer arquivo do diff
  da branch é código de domínio.
- **Cumprida** quando o histórico da branch contém commit com o sufixo
  `- ph7)`.

### Portão (fechamento)

`cccp close` (a ph9) passa a:

1. Calcular o diff da branch contra a base (`git diff --name-only main...HEAD`)
   somado aos arquivos staged (o commit de fechamento pode carregar arquivos).
2. Se `phase7_required` e nenhum commit `- ph7)` no histórico → **recusar o
   fechamento** com `ERR_PHASE7_REQUIRED`, nomeando a fase faltante e o motivo
   (tipo `fix` ou diff em domínio). Nenhum commit é gravado.
3. Fora do escopo (`feat` sem domínio, `docs`, `refactor` sem domínio etc.),
   o fechamento segue como hoje — a guarda não bloqueia o que a norma não
   exige.

### Auto-aplicação neste ciclo

O próprio cccp#208 é um `feat` cujo diff toca `src/` (domínio): pela regra
nova, a fase 7 é obrigatória **neste** ciclo. O binário instalado durante o
ciclo ainda não impõe a guarda (ela nasce neste ticket), mas o ciclo cumpre a
fase 7 normalmente e este fato fica registrado no laudo — a regra vigente foi
aplicada ao próprio ciclo por disciplina, não por imposição da ferramenta.

## Critério de aceite (do ticket, comentário 15043)

- A guarda exige a fase 7 antes da ph9 para `fix` ou diff em domínio.
- `fix`/domínio sem ph7 é **recusado** no fechamento, com erro claro indicando
  a fase faltante.
- `feat` fora de domínio fecha **sem** a exigência.
- A suíte cobre os dois caminhos (unidade + e2e dirigindo o binário).

## Validação — fase 7 (mutação manual do diff)

Mutantes aplicados sobre `phase7_required`/`validate_phase7_before_close`/
`is_domain_file`, todos mortos pela suíte (`phase7_guard_test` +
`phase7_guard_cycle_test`):

1. `kind == "fix"` → `kind == "feat"`: morto (casos `fix` deixam de exigir).
2. Remoção da condição de domínio: morto (feat em `src/` deixa de exigir).
3. Sufixo conferido `- ph7)` → `- ph6)`: morto (fix com ph7 passa a recusar).
4. `is_domain_file` sem o prefixo `lib/`: morto (diff em `lib/` escapa).
