# Spec 234 — Adoção do Molde Notify: CI Inteira no GitHub

> Ticket: cccp#234 (auditoria de CI de 2026-12-20; adoção autorizada
> pela Lumen em 2026-12-20, na frente dedicada do cccp)
> Molde: gossnab#112 (fechado — `notify_job_yaml` em `src/scaffold.rs`
> do gossnab e contrato em `docs/api-and-contracts.md` §4.2.2 dele)
> Receptor: gossnab#111 (fechado — evento `ci_ready`, §4.2.1)

## Problema

O offload da CI deste repo foi aditivo, não substitutivo: o
`.github/workflows/ci.yml` roda os checks no GitHub, mas o
`.forgejo/workflows/ci.yml` continua rodando o job `test` em casa a
cada push/PR, sem guarda inversa — e é lá que mora também o
`deploy-banca` (build multiarch + publicação no registro de pacotes
genéricos da Gambi, com o token efêmero da própria forja).

Decisão da Lumen (2026-12-20, regra da CI externa): **toda** a CI
roda no GitHub — test, deploy e a fase final `notify` que avisa o
Gossnab. O `.forgejo/workflows/` sai deste repo.

## Desenho

### `.github/workflows/ci.yml` (arquivo único de CI)

1. **`test`** — checks como estão hoje (guarda
   `server_url == 'https://github.com'`, imagem `gost-ci-cross`,
   `safe.directory`, registro cargo nos dois `CARGO_HOME`, só
   `no_proxy` minúsculo nos mapas `env`).
2. **`deploy-banca`** — portado do job homônimo do workflow da
   forja, com os mesmos artefatos e as mesmas condições de disparo
   (push na `main` e tags `v*`; `needs: [test]`):
   - mesmos passos de build: bundle `combine.sh`, compilação
     multiarch (musl amd64/arm64 estáticos validados, windows-gnu),
     empacotamento idêntico (`dist/packages/*`, `SHA256SUMS`,
     `site.tar.gz`);
   - **publicação muda de transporte, não de destino final:** os
     pacotes viram assets de release do GitHub — release fixa
     `latest` (prerelease, canal nightly/dev) ou a release da tag
     (canal stable) — porque a CI não regrava nada na forja
     (contrato do receptor, §4.2.1) e o token da forja não existe no
     GitHub. Quem entrega na Banca é a CD despachada pelo Gossnab
     (`kn delivery`), a partir do manifesto — mesmo destino final
     (Banca), transporte novo;
   - o alias `nightly` no registro de pacotes genéricos da Gambi
     (consumido pelo gost-ci) é aposentado neste desenho: o
     equivalente é a release `latest` do GitHub. Registrado como
     decisão recusada manter os dois canais;
   - ao publicar, o job emite os **descritores** dos artefatos
     (um JSON por artefato: `type`, `name`, `version`, `location`,
     `digest` — tipos `binary` pros pacotes e scripts, `site` pro
     `site.tar.gz`; `location` é a URL de download do asset na
     release; todos os artefatos de entrega compartilham a mesma
     `version` da entrega, como o receptor exige), num artefato de
     workflow `descriptor-cccp`. Desvio registrado do molde: o
     molde prevê um artefato `descriptor-<nome>` por artefato
     quando há vários jobs produtores; aqui um único job produz
     todos, então os descritores vão agrupados num artefato só —
     o `download-artifact` do `notify` (padrão `descriptor-*`,
     `merge-multiple`) produz exatamente o mesmo diretório de
     JSONs e o manifesto montado é idêntico.
3. **`notify`** — snippet canônico do gossnab#112, **verbatim**:
   `needs: [test, deploy-banca]`, `if: success()`,
   `permissions: contents: write`; baixa os descritores, monta o
   `ci-manifest.json` (`{repo, sha, artifacts}`), publica o mesmo
   arquivo na release `latest` (URL padronizada
   `https://github.com/lumenpink/cccp/releases/latest/download/ci-manifest.json`)
   e só então envia o POST assinado (HMAC-SHA256 com
   `GOSSNAB_NOTIFY_SECRET`) pro receptor do Gossnab com
   `X-GitHub-Event: ci_ready`. Sem descritores, não publica nem
   envia (o receptor recusaria manifesto vazio).

### Remoção

- `.forgejo/workflows/ci.yml` removido. O repo fica sem workflow
  de CI na forja; a unidade Actions da Gambi deste repo é
  desligada por despacho separado (não é deste ticket).

### Gatilhos

O arquivo do GitHub ganha o gatilho de tags `v*` (que hoje só o
workflow da forja tinha), mantendo `push` na `main`,
`pull_request` pra `main` e `workflow_dispatch`.

## Segredo — bloqueio nomeado (registrado na ph3)

O `notify` exige `GOSSNAB_NOTIFY_SECRET` nos Actions secrets do
espelho `lumenpink/cccp` — o mesmo segredo do receptor
(`GOSSNAB_GITHUB_WEBHOOK_SECRET` no servidor do Gossnab).

Conferência em 2026-12-20: a credencial GitHub da Blau (PAT
fine-grained: Administration, Contents, Pull requests, Workflows)
**não tem a permissão de Secrets** — `GET
/repos/lumenpink/cccp/actions/secrets` devolve 403 ("Resource not
accessible by personal access token"). Sem essa permissão não dá
nem pra listar os nomes dos secrets, nem pra provisionar. Quem
provê: a Lumen, na UI do GitHub (Settings → Secrets and variables
→ Actions do repo `lumenpink/cccp`), ou quem detém o segredo do
servidor do Gossnab.

**Consequência:** este ciclo entrega o PR pronto e provado (checks
verdes no run do GitHub sobre o head exato, via `workflow_dispatch`
na branch) e **para antes do merge**. Mergear com o `notify` sem
segredo entregaria a fase final quebrada — o receptor é
fail-closed e a assinatura com segredo vazio/ausente recebe 401.
O merge e a prova de ponta pós-merge (run completo na `main`:
checks + publish + notify, manifesto na URL padronizada) acontecem
depois do provisionamento, com o laudo ph9 completado nessa hora.

## Nota de implementação (ph5)

- A publicação foi separada num job `publish` próprio (runner
  padrão do GitHub, com `gh` e `jq` garantidos — os mesmos do job
  `notify` do molde): o `deploy-banca` (contêiner `gost-ci-cross`)
  builda, empacota e sobe o `dist` como artefato de workflow; o
  `publish` baixa, sobe os assets pra release e emite os
  descritores. O `notify` fecha com `needs: [test, deploy-banca,
  publish]`. Build e artefatos são idênticos aos do job original;
  a separação só move a etapa que depende de `gh`, cuja presença
  dentro da imagem `gost-ci-cross` não é garantida.
- Em `pull_request` e em `workflow_dispatch` fora da `main`/tag,
  `deploy-banca` e `publish` são pulados pela condição de disparo
  e o `notify` é pulado junto (needs não cumprido) — PR prova
  checks, não notifica.

## Aceite (do ticket, com o desenho acima)

- `main` sem `.forgejo/workflows/` — após o merge desbloqueado;
- checks verdes lidos no run do GitHub Actions do head;
- destino do `deploy-banca` registrado no fechamento: transporte
  novo (assets de release do GitHub + despacho de CD do Gossnab
  via manifesto), destino final inalterado (Banca).
