# Spec 211 — Guarda de Release: App Rust com Dependência Dev é Recusado

> Ticket: cccp#211 (pacote de revisão da norma, macro lumen/gost#50)
> Política: publicação dupla (dev só no registro da Gambi, estável só no
> crates.io; gost#63 — sem canal beta manual, prerelease é só a dev
> automática do cccp). Pré-condição da publicação dupla do cccp#210.

## Problema

Na tag estável, o app Rust publicado no crates.io precisa ser reproduzível
a partir de dependências estáveis. Se qualquer dependência interna
(amarrada ao registro `gambi`) estiver em versão prerelease (`-dev`,
`-alpha`, …), a release estável vazaria dependência dev para o canal
estável.

## Desenho

### Guarda prévia (`release::guard_release_against_dev_deps`)

Primeira coisa no `execute_release_tag` (o fluxo do `cccp tag`, que é o
release desta ferramenta), **antes de qualquer efeito colateral** (antes de
escrever `VERSION`, sincronizar manifestos, gerar CHANGELOG ou criar tag):

1. Sem `Cargo.toml` na raiz → não é app Rust; a guarda passa.
2. Lê o manifesto raiz e os membros do workspace (`[workspace] members`,
   incluindo glob simples `prefixo/*`), mais `[workspace.dependencies]`.
3. Varre `[dependencies]` e `[build-dependencies]` de cada manifesto
   procurando dependências com `registry = "gambi"` cujo requisito de
   versão é prerelease. (`dev-dependencies` ficam fora: não entram no
   grafo publicado.)
4. Sem ofensores → a release prossegue.
5. Com ofensores → **recusa** com `ERR_RELEASE_DEV_DEPENDENCY`, nomeando
   cada dependência ofensora (nome, requisito, quem a declara) e a **ordem
   topológica sugerida** de estabilização calculada do grafo de
   dependências internas dos manifestos disponíveis: estabiliza-se a
   dependência antes, o downstream trava na versão estável, e só então a
   release do app sai.

### Peças puras (testáveis sem I/O)

- `version_req_is_prerelease(req)`: o requisito contém componente
  prerelease (parte `-...` após o número da versão, em qualquer cláusula
  separada por vírgula, ignorados operadores `>=`, `^`, `~`, `=` etc.).
- `scan_manifest_dev_deps(texto)`: ofensores de um manifesto.
- `manifest_package_name(texto)`, `manifest_internal_deps(texto)`:
  nome do pacote e arestas internas (para o grafo).
- `stabilization_order(grafo)`: ordem topológica, dependências primeiro;
  ciclo não trava (restantes ao final, em ordem de declaração).

### Fora de escopo

- A reescrita de manifesto para o crates.io (remover `registry="gambi"`)
  **não** é feita aqui — e nunca pousa na main; é assunto da publicação
  (cccp#210), na cópia do artefato.
- Nenhum modo `--beta`: prerelease é só a dev automática, só na Gambi.

## Critério de aceite (do ticket)

- App Rust com dependência interna em versão `-dev`/prerelease tem o
  release recusado, com mensagem nomeando a dependência e a ordem
  topológica sugerida.
- App Rust com todas as dependências internas estáveis passa pela guarda
  e o release prossegue.
- A recusa acontece antes de qualquer efeito colateral (sem tag, sem bump
  parcial, sem `VERSION` escrito).

## Validação — fase 7 (mutação manual do diff)

Mutantes aplicados sobre a guarda, todos mortos pela suíte
(`release_dev_guard_test`):

1. Detecção de prerelease procurando `+` em vez de `-`: morto.
2. Registro conferido trocado (`gambi` → outro): morto (nada é detectado).
3. Ordem topológica em pré-ordem (dependente antes da dependência): morto.
4. Chamada da guarda removida do `execute_release_tag`: morto (a release
   volta a produzir efeito antes da recusa).
