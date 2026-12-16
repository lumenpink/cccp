# Spec #216 — Classificação do 404 da forja no `cccp start`

## Defeito

Contra uma forja real (Gambi/Forgejo), `cccp start <id> --forge <host>
--repo <dono>/<nome>` com ticket inexistente retorna
`ERR_START_FORGE_UNREACHABLE`, mas o contrato do Dia Zero
(`docs/spec-209-contrato-start-dia-zero.md`) exige
`ERR_START_TICKET_NOT_FOUND` quando a forja **respondeu** 404: a forja
respondeu, o ticket é que não existe. Achado na demonstração viva do
cccp#209 (2026-12-15).

## Causa raiz

O `ForgeClient::fetch_single_issue` (`src/forges.rs`) usa ureq 3.4. No
ureq 3, `call()` já retorna `Err` para qualquer status não-2xx — o erro é
`ureq::Error::StatusCode(404)`, cuja mensagem é `http status: 404`. Por
isso:

1. O ramo `status == 404` depois do `call()` é **inalcançável** (o `?` do
   `map_err` sai antes, com a mensagem genérica
   `HTTP request to ... failed: http status: 404`).
2. O `ddtdd::is_not_found_error` só reconhece o marcador `not found`, que
   a mensagem do transporte não contém — a classificação cai no caminho
   genérico de forja inalcançável.

## Correção

Duas camadas, na ordem:

1. **Normalização no transporte** (`fetch_single_issue`): tratar o erro
   do `call()` por variante — `ureq::Error::StatusCode(404)` produz a
   mensagem canônica `Issue #<n> not found on <host>` (a mesma que o ramo
   inalcançável produziria). Os demais erros seguem pela mensagem
   genérica atual. Precedente na casa: `src/package.rs` já casa
   `ureq::Error::StatusCode(409)`.
2. **Classificação tolerante aos dois formatos** (`is_not_found_error`):
   além de `not found`, reconhecer o formato real do ureq,
   `http status: 404` — assim qualquer outro chamador que receba a
   mensagem crua do transporte classifica certo.

## Fronteira (o que NÃO muda)

- Timeout, DNS, conexão recusada e 5xx **não** são 404: seguem
  `ERR_START_FORGE_UNREACHABLE`. A correção não mascara falha de rede
  como "ticket não encontrado" — só o 404 confirmado muda de classe.
- 403/429 seguem com a mensagem de rate limit; o ramo pós-`call()` que os
  trata permanece para o caso de o transporte um dia devolver a resposta.
- Nenhum estado parcial: o erro continua fail-fast na Fase 2, sem branch
  nem arquivo gravado (contrato do #209).

## Testes

- Unidade em `tests/start_contract_test.rs`: os **dois formatos** de
  mensagem de 404 (canônica `not found` e real do ureq
  `HTTP request to ... failed: http status: 404`) classificam como
  `ERR_START_TICKET_NOT_FOUND` via `classify_ticket_lookup`; formatos de
  falha de rede (timeout, conexão recusada) e de 5xx seguem
  `ERR_START_FORGE_UNREACHABLE`.
- Demonstração viva contra a Gambi ao fim do ciclo, como no #209: repo
  descartável, `start` com ticket inexistente produz
  `ERR_START_TICKET_NOT_FOUND` sem estado parcial, e host inalcançável
  produz `ERR_START_FORGE_UNREACHABLE`.

## Mutação (fase 7)

Mutantes aplicados à mão sobre `is_not_found_error` (o `cargo-mutants`
não está instalado nesta VM; padrão da casa desde o #207), todos mortos
pela suíte `tests/start_contract_test.rs`:

| Mutante | Morto por |
|---|---|
| M1 — remove o ramo `http status: 404` | os 2 testes do formato ureq |
| M2 — `http status: 404` → `http status: 500` | os 2 do formato ureq + os 2 guardas de 5xx |
| M3 — `\|\|` → `&&` entre os dois formatos | testes dos formatos canônico e ureq (4) |
| M4 — retorna `true` sempre | guardas negativos e classificação de transporte (4) |

O mutante do braço de transporte (`StatusCode(404)` → outro código em
`fetch_single_issue`) não é alcançável por teste de unidade — a função
monta URL `https://` da forja e não há servidor local no harness; ele é
morto pela **demonstração viva** contra a Gambi (critério de aceite 1),
executada na validação do ciclo.

## Hygiene (fase 8)

- `cargo fmt --check` limpo; `cargo clippy --all-targets -- -D warnings`
  limpo; `cccp hygiene` verde; `./combine.sh` sai 0.
- Suíte completa: único vermelho é o conjunto pré-existente de
  `tests/act_test.rs` (8 falhas de act/Docker nesta VM), conferido
  teste a teste **idêntico** entre a main limpa (`f30c029`) e a branch
  do ciclo — sem regressão. Uma divergência transitória
  (`test_act_ci_gate_bypass_directive`) ocorreu sob pressão do tmpfs de
  `/tmp` e passou 3/3 isolada e na reexecução com `/tmp` limpo.

## Critério de aceite (do ticket)

- Contra a Gambi, ticket inexistente produz `ERR_START_TICKET_NOT_FOUND`
  e nenhum estado parcial.
- Forja inacessível de verdade segue `ERR_START_FORGE_UNREACHABLE`.
- Suíte cobre os dois formatos de mensagem de 404.
