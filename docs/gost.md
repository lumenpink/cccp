# Conformidade e Auditoria GOST no CCCP

> **ГОСТ** (*Государственный стандарт* / Norma Técnica Estatal)  
> Diretrizes para padronização técnica, engenharia de software e controle de qualidade.

O CCCP atua como a ferramenta canônica de sincronização, auditoria e migração de conformidade com o padrão GOST para repositórios consumidores.

---

## 1. Anatomia GOST v3 (`.gost/profile.toml` como SSOT)

Repositórios compatíveis com o **GOST v3** declaram seu perfil normativo, versão e linguagens em `.gost/profile.toml` (Fonte Única da Verdade declarativa), substituindo o antigo `GOSTVER` na raiz e o diretório legado `.rules/`:

```toml
# .gost/profile.toml — Configuração Declarativa de Perfil GOST
url = "https://lilya.2lp.in"
version = "2.2.0"
languages = ["rust"]
locales = ["pt-br", "en"]
```

### Campos Declarados:
- **`url`**: URL base do perfil operacional ou tático (ou alias como `lilya` / `kollontai` resolvido pelo `cccp`).
- **`version`**: Versão semântica fixada do perfil normativo (ou `"latest"` para resolução via `versions.json`).
- **`languages`**: Lista de stacks/linguagens ativas cujas especificações táticas serão compiladas dentro de `.gost/GOST.md`.
- **`locales`** *(opcional)*: Idiomas de documentação/interface declarados para validação de paridade e RTL.

### Arquivos Compilados e Auxiliares em `.gost/`:
- **`.gost/GOST.md`**: Especificação normativa completa compilada em cascata a partir de `.gost/profile.toml` + `CUSTOM.md` + especificações das linguagens declaradas.
- **`.gost/rules.toml`**: Catálogo declarativo de regras Lua compiladas em cascata (incluindo `custom-rules.toml` local).
- **`.gost/metadata.json`**: Metadados estruturais do projeto (`schema_version = "1.0.0"`, `slug`, `title`, `site_type`, `tags`).
- **`.gost/delivery.toml`**: Manifesto declarativo de entrega contínua (`[services]`, `[binaries]`, `[sites]`).

---

## 2. Comandos

### `cccp gost setup` (ou `cccp profile setup`)
Inicializa ou migra um repositório para a anatomia GOST v3:
- Grava `.gost/profile.toml` com perfil, versão e linguagens detectadas/informadas.
- Monta `.gost/GOST.md` e `.gost/rules.toml` via cascata.
- Cria `.gost/metadata.json` (`schema_version = "1.0.0"`) e `.gost/delivery.toml` se ausentes.
- Purga artefatos legados (`GOSTVER` na raiz e diretório `.rules/`).

```bash
cccp gost setup --profile lilya
```

### `cccp profile get / set / assemble`
Gerencia o perfil ativo em `.gost/profile.toml` e compila os artefatos derivados em `.gost/`:
- `cccp profile get`: Exibe a URL e versão configuradas em `.gost/profile.toml`.
- `cccp profile set <perfil>`: Atualiza `url` em `.gost/profile.toml` e remonta `.gost/GOST.md` e `.gost/rules.toml`.
- `cccp profile assemble` (ou `cccp gost assemble`): Compila `.gost/GOST.md` e `.gost/rules.toml` a partir de `.gost/profile.toml` sem recriar `.rules/` ou `GOSTVER`.

### `cccp check` (ou `cccp gost check`)
Audita as regras do repositório contra o catálogo compilado em `.gost/rules.toml` utilizando a engine isolada **Lunokhod** (`lk`), filtrando automaticamente regras pelo escopo ativo (`project`, `post-build`, `commit-msg`, etc.):

```bash
# Auditoria padrão:
cccp check

# Modo estrito (trata avisos SHOULD como erros bloqueantes):
cccp check --strict

# Auditar outro diretório/repositório:
cccp check -C /caminho/do/projeto
```

### `cccp profile upgrade` (ou `cccp upgrade <versão>`)
Executa o fluxo linear de migração de versão do perfil:
1. Resolve a cadeia linear `replaces` / `valid_since` via `UPGRADE.md`.
2. Atualiza `version` em `.gost/profile.toml`.
3. Executa automaticamente a remontagem de `.gost/rules.toml` e `.gost/GOST.md`.

```bash
cccp upgrade 2.2.0
```

---

## 3. Tipologia de Ciclos no DD-TDD (Full, Short, Chore)

O `cccp` implementa a máquina de inferência e validação de fases do DD-TDD diferenciando os 3 ciclos canônicos:
1. **Ciclo Full (`feat`, `fix`, `perf`):** 9 fases sequenciais completas (ph1 a ph9), exigindo testes Red/Green e de mutação.
2. **Ciclo Short (`docs`, `style`):** Fluxo enxuto que transita de `ph3` (Doc/Style) diretamente para `ph8` (Quality Gate / Hygiene) e `ph9` (Finish & Close), sem testes unitários artificiais.
3. **Ciclo Chore (`chore`, `ci`, `build`):** Tarefas administrativas permitindo commits com `(ref #ID)` e encerramento objetivo `(closes #ID - ph9)` sem obrigatoriedade de numeração de fases intermediárias.

---

## 4. Disciplina de Terminal e Cores

- **Suporte ANSI Completo**: O relatório de auditoria apresenta cores temáticas Gosplan (`[PASS]` em verde, `[WARN]` em amarelo, `[FAIL]` em vermelho).
- **Suporte a `NO_COLOR`**: Atende estritamente à especificação [no-color.org](https://no-color.org) quando a variável de ambiente `NO_COLOR=1` estiver definida.
- **Detecção de TTY**: Cores são automaticamente suprimidas quando a saída é redirecionada para pipes ou arquivos.
