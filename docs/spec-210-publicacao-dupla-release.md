# Spec 210 — Publicação Dupla no Release (dev só na Gambi; estável na Gambi e no crates.io)

> Ticket: cccp#210 (pacote de revisão da norma, macro lumen/gost#50)
> Política: lumen/gost#63 (SPEC §10.6) e lumen/gost#64 (SPEC §10.6.1).
> Pré-condições fechadas: cccp#211 (guarda de release, spec-211) e a
> decisão de prerelease (emendas 14989, 15059 e 15068 neste ticket).

## Problema

A política de publicação dupla está normatizada, mas a ferramenta não a
executa: não há `cargo publish` em nenhum caminho do cccp, nenhum
conceito de nome público e nenhum portão que impeça uma versão dev de
tocar o crates.io. Neste código, o rito de release é o `cccp tag`
(`release::execute_release_tag`); é nele que o suporte entra.

## Desenho

### Declaração no manifesto (`Cargo.toml` da crate)

```toml
[package.metadata.cccp]
public-name = "gost-cccp"   # presença declara a crate pública, com este nome no crates.io
internal = true             # opcional: interna/fork — nunca vai ao crates.io
```

- `public-name` presente e `internal` ausente/falso → crate **pública**.
- `internal = true` → **interna**; `public-name` junto é declaração
  conflitante e falha rápido (`ERR_DUAL_PUBLISH_CONFLICTING_DECLARATION`).
- Nenhum dos dois → **sem declaração**: publica só na Gambi, com log
  explícito da omissão. Default seguro por desenho: o critério
  interno × público da SPEC §10.6 é de desenho do projeto, não algo que
  a ferramenta infira sozinha.

### Plano de publicação (peça pura)

`release::plan_dual_publish(manifest_text, channel) -> Result<Vec<PublishStep>, String>`

- `PublishChannel::{Dev, Stable}` — binário por decisão: **não existe
  canal beta** (emenda 15059); prerelease manual não é um caminho.
- `PublishStep { registry, package_name, manifest }`, com
  `PublishRegistry::{Gambi, CratesIo}` nomeado explicitamente em toda
  saída ("registro Cargo da Gambi (gambi)" × "crates.io") — a SPEC
  proíbe "publicar" sem registro nomeado.
- **Dev** → um passo só: Gambi, nome interno, manifesto original.
  Sempre — nem crate pública escapa: dev é o barramento interno.
- **Stable** → Gambi (nome interno, manifesto original) + crates.io
  (nome público, manifesto reescrito), o segundo passo só para crate
  pública.
- Versão pré-estável (`-dev`, `-beta`, metadados) no canal Stable →
  recusa (`ERR_DUAL_PUBLISH_PRERELEASE_IN_STABLE`): o crates.io só
  recebe estável, e a dev já tem o canal dela.

### Reescrita do manifesto para o crates.io (peça pura, só na cópia)

`release::rewrite_manifest_for_crates_io(text, public_name) -> Result<String, String>`

- `package.name` := nome público;
- remove `registry = "gambi"` de todas as tabelas de dependência (as
  internas passam a resolver pelo crates.io **na cópia**);
- preserva `[[bin]]` e todo o resto — renomear é só o pacote
  (gost#64). O arquivo na `main` nunca é modificado (emenda 14989); a
  reescrita vive na cópia temporária do artefato de release.

### Execução

`release::execute_publish_plan(root, steps, runner)` — o `runner` é
injetável: produção executa `cargo publish` via `Command`; os testes
usam um executor falso que grava as invocações, sem publicar nada real.

- Passo Gambi: `cargo publish --registry gambi`, no repo.
- Passo crates.io: cópia temporária do crate com o manifesto reescrito;
  `cargo publish` (o registro default do cargo é o crates.io; o log
  nomeia "crates.io" explicitamente).

Integração no rito: `cccp tag --publish` (`ReleaseTagOptions.publish`).
Sem a flag, o rito é o atual, intacto. Com a flag, selada a tag, o rito
executa o plano do canal Stable e imprime cada registro nomeado; falha
de publish aborta com erro nomeando registro e etapa — a tag já existe
e refazer o publish é ato do operador/serviço credenciado (a escrita em
registro é ato credenciado, SPEC §10.7; credencial é do ambiente, não
da ferramenta).

- *Alternativa recusada:* publicar antes do commit/tag da release.
  Exigiria `--allow-dirty` sobre manifestos ainda por sincronizar e
  poderia publicar uma versão cujo selo falhasse em seguida. O rito já
  é em duas etapas com o operador (tag local → push); o publish entra
  como etapa final nomeada.
- *Alternativa recusada:* publicar a dev a partir do cccp. Quem publica
  a dev é o Kombinat sob despacho do Gossnab (SPEC §10.6; gossnab#94 e
  kombinat#58). O cccp entrega a política como função de plano — o
  canal Dev provado nunca inclui o crates.io.

## Testes (`tests/dual_publish_test.rs`)

1. Dev de crate pública → só Gambi, nome interno.
2. Stable de crate pública → Gambi (interno) + crates.io (público,
   reescrito sem `registry = "gambi"`, `[[bin]]` preservado).
3. Stable de crate interna → só Gambi.
4. Stable sem declaração → só Gambi.
5. Declaração conflitante → erro nomeado.
6. Versão pré-estável no canal Stable → erro nomeado.
7. Executor com runner falso: ordem e argumentos das invocações
   (Gambi antes de crates.io; crates.io roda na cópia reescrita).
8. Manifesto original intacto após plano + execução.
