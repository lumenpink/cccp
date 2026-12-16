# Spec 209 — Contrato do `cccp start` para o Dia Zero (invocação pelo `gossnab new`)

> Ticket: cccp#209 (pacote de revisão da norma, macro lumen/gost#50)
> Grupo Dia Zero: critérios em gost#59, rito em gosplan#20, chamador em
> gossnab#92. Este documento é o contrato que o `gossnab new` implementa
> contra — entrada, saída, erros — sem precisar ler o código do cccp.

## Contexto

No Dia Zero, o `gossnab new` cria o repo na forja, confere que o ticket de
inauguração existe e está aberto (padrão: #1), faz o `git init` local e
executa `cccp start 1` **antes de gravar o primeiro arquivo**. O `cccp start`
precisa, portanto: funcionar em repo vazio (HEAD não nascida), verificar o
ticket na forja com erros distintos por causa, e ser seguro de repetir.

## Contrato

### Invocação

```text
cccp start <ticket> [--base <branch>] [--forge <host>] [--repo <dono/nome>]
```

| Parâmetro | Obrigatório | Significado |
|---|---|---|
| `<ticket>` | sim | Número do ticket de inauguração (no Dia Zero, `1`). |
| `--forge <host>` | não | Host da forja (ex.: `gambi.2lp.in`). Dado junto com `--repo`, dispensa a detecção pelo remote `origin`. |
| `--repo <dono/nome>` | não | Coordenadas do repo na forja. |
| `--base <branch>` | não | Branch base (padrão `main`); ignorada em repo vazio (não há commit base). |

`--forge` e `--repo` são um par: informar só um é erro de parâmetro
(`ERR_START_PARAMS`).

### Pré-condições

1. Diretório é um repositório git (pode estar vazio, sem nenhum commit).
2. Árvore de trabalho limpa (`git status --porcelain` vazio).
3. O ticket existe e está **aberto** na forja identificada (pelos parâmetros
   ou pelo remote `origin`).

### Saída

- **Sucesso (exit 0)**: a branch canônica `<tipo>/<ticket>-<slug>` está
  criada e ativa (HEAD aponta para ela, mesmo sem nenhum commit), e o ciclo
  está na fase 2, pronto para a fase 3.
- **Idempotência**: repetir o `start` para o mesmo ticket com a branch já
  criada (ou já ativa) retorna sucesso sem alterar estado — o chamador pode
  retentar sem medo.

### Erros (fail-fast, sem estado parcial)

Nenhum erro abaixo cria branch, altera HEAD ou grava arquivo:

| Código | Causa | Exit |
|---|---|---|
| `ERR_START_PARAMS` | `--forge` sem `--repo` ou vice-versa | ≠ 0 |
| `ERR_START_TICKET_NOT_FOUND` | A forja respondeu e o ticket não existe | ≠ 0 |
| `ERR_START_TICKET_CLOSED` | O ticket existe, mas está fechado | ≠ 0 |
| `ERR_START_FORGE_UNREACHABLE` | Sem remote e sem `--forge/--repo`, ou a forja não respondeu e não há cache local | ≠ 0 |
| (mensagem GOST Fase 2) | Árvore de trabalho suja | ≠ 0 |

> Nota de implementação (#216): no ureq 3, o `call()` erra para status
> não-2xx, então o 404 chega ao `fetch_single_issue` como
> `Error::StatusCode(404)` e é normalizado no transporte para a mensagem
> canônica de não-encontrado; o classificador reconhece os dois formatos
> (canônico e `http status: 404`). Timeout, DNS e 5xx seguem
> `ERR_START_FORGE_UNREACHABLE` — só o 404 confirmado é NOT_FOUND.
> Detalhes em `docs/spec-216-classificacao-404-start.md`.

### Cache local (uso interativo)

Se `.antigravity/tickets.md` contém o título do ticket, ele é usado quando a
forja está inacessível (trabalho offline). Quando a forja responde, a
resposta dela governa: ticket fechado na forja é `ERR_START_TICKET_CLOSED`
mesmo com cache presente. No fluxo do Dia Zero o `gossnab new` já verificou
o ticket antes, então o caminho esperado é a resposta da forja.

## Implementação (resumo)

- `StartArgs` ganha `--forge`/`--repo`; `forges::forge_info_from_parts`
  monta o `RepoForgeInfo` a partir de host + dono/nome (reutiliza o parser
  de URL remota para classificar o provedor).
- `handle_start`: classifica a consulta à forja em título / não encontrado /
  fechado / inacessível (`ddtdd::classify_ticket_lookup`,
  `ddtdd::validate_ticket_open`); em repo vazio cria a branch sem ponto de
  partida (`git checkout -b <branch>`), que só move o HEAD simbólico.

## Validação — fase 7 (mutação manual do diff)

Mutantes aplicados sobre o código novo, todos mortos pela suíte
(`start_contract_test` + `start_dia_zero_test`):

1. `validate_ticket_open` com a comparação invertida: morto.
2. `is_not_found_error` procurando outro marcador: morto.
3. Guarda do par `--forge`/`--repo` invertida: morto.
4. Detecção de HEAD não nascida invertida: morto (o start em repo vazio
   volta a tentar criar a branch a partir de `main` e falha).

A precedência "resposta da forja governa sobre o cache" não é exercitável
pela suíte hermética (a consulta é HTTPS); ela é coberta pelos testes de
unidade da classificação e pela demonstração viva do Dia Zero registrada no
laudo do ticket (repo descartável na forja real: start com sucesso,
idempotência, ticket inexistente e ticket fechado).
