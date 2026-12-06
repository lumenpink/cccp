# Changelog

## [3.2.0] - 2026-12-06

### Features
- adotar .gost/profile.toml como SSOT GOST v3 (closes #197 - ph9)
- **profile:** adotar .gost/profile.toml como SSOT (ref #197 - ph5)
- suportar filename no package upload (closes #193 - ph9)
- resolucao em cascata e montagem no gost.md (closes #183 - ph9)
- portao de qualidade de resolucao de linguagens (ref #183 - ph8)
- adicionar testes de mutacao para resolucao (ref #183 - ph7)
- refatorar codigo de resolucao de linguagens (ref #183 - ph6)
- implementar resolucao de linguagens na cascata (ref #183 - ph5)
- teste de absorcao de linguagens no gost.md (ref #183 - ph4)
- especificacao de resolucao de linguagens (ref #183 - ph3)
- manifesto declarativo de entrega no cccp (closes #181 - ph9)
- **delivery:** quality gate e conformidade estrita (ref #181 - ph8)
- **delivery:** testes de mutacao de delivery.toml (ref #181 - ph7)
- **delivery:** manifesto delivery.toml com binaries (ref #181 - ph5)
- **delivery:** teste de presenca de delivery.toml (ref #181 - ph4)
- **delivery:** especificar manifesto delivery no cccp (ref #181 - ph3)
- leitura de spec via .gost e gost setup (closes #180 - ph9)
- **gost:** quality gate e conformidade estrita (ref #180 - ph8)
- **gost:** testes de mutacao para spec e linguagens (ref #180 - ph7)
- **gost:** leitura de spec via .gost e gost setup (ref #180 - ph5)
- **gost:** testes de resolucao de spec e autodeteccao (ref #180 - ph4)
- **gost:** especificar leitura de spec e gost setup (ref #180 - ph3)
- upload de pacotes para staging na forja (closes #179 - ph9)
- **package:** quality gate e conformidade estrita (ref #179 - ph8)
- **package:** testes de mutacao e borda de package (ref #179 - ph7)
- **package:** upload para staging na forja (ref #179 - ph5)
- adicionar teste vermelho de package upload (ref #179 - ph4)
- especificar package upload para staging (ref #179 - ph3)
- consolidar status operacional (closes #178 - ph9)
- **status:** implementar painel consolidado em status (ref #178 - ph5)
- resolucao linear de upgrade com valid_since (closes #176 - ph9)
- quality gate aprovado para upgrade linear (ref #176 - ph8)
- testes de mutacao no resolvedor de upgrade (ref #176 - ph7)
- formatacao e polimento no resolvedor de upgrade (ref #176 - ph6)
- implementar resolucao linear de upgrade (ref #176 - ph5)
- red test para resolucao linear de upgrade (ref #176 - ph4)
- spec do resolvedor linear de upgrade (ref #176 - ph3)
- injetar tier hierarquico no assemble (closes #163 - ph9)
- aprovacao do quality gate e formatacao (ref #163 - ph7)
- testes de mutacao de preservacao de tier (ref #163 - ph6)
- injetar tier hierarquico no assemble em cascata (ref #163 - ph5)
- red test injecao de tier no assemble (ref #163 - ph4)
- especificacao de injecao de tier no assemble (ref #163 - ph3)
- flag failures only com strict implicito (closes #162 - ph9)
- aprovacao do quality gate e formatacao (ref #162 - ph7)
- testes de mutacao de failures only (ref #162 - ph6)
- implementar failures only com strict implicito (ref #162 - ph5)
- red test failures only no relatorio de auditoria (ref #162 - ph4)
- especificacao de flag failures only no check (ref #162 - ph3)
- catalogo dinamico do gossnab com cache (closes #161 - ph9)
- aprovacao do quality gate e formatacao (ref #161 - ph7)
- testes de mutacao de catalogo e fallback (ref #161 - ph6)
- implementar catalogo dinamico do gossnab e cache (ref #161 - ph5)
- red test catalogo dinamico e cache (ref #161 - ph4)
- especificacao de consumo de catalogo do gossnab (ref #161 - ph3)
- **audit:** implementar metadados .rules/ e lunokhod (ref #159 - ph5)
- migrar arquitetura de normas para .rules/ (closes #158 - ph9)
- implementar arquitetura .rules/ e catalogo (ref #158 - ph5)
- ocultar atalho raiz divan no menu principal (closes #131 - ph9)
- ocultar atalho raiz divan no menu principal (ref #131 - ph5)
- adicionar flag force no push com bypass (closes #130 - ph9)
- implementar flag force no push com bypass (ref #130 - ph5)
- especificar expurgo de libgit2 para git cli (ref #156 - ph3)
- especificar cccp check agnostico (ref #155 - ph3)
- especificar fallback raw forgejo (ref #154 - ph3)
- especificar higienizacao de termos no assemble (ref #153 - ph3)
- especificar lunokhod via registry gambi (ref #152 - ph3)
- suportar cabecalhos universais (closes #151 - ph9)
- mutante de validation ausente no laudo (ref #151 - ph6)
- implementar suporte a cabecalhos universais (ref #151 - ph5)
- especificar cabecalhos universais da fase 9 (ref #151 - ph3)
- suporte a post-build e APP_TYPE no cccp (closes #150 - ph9)
- testes de mutacao para fallback de app_type (ref #150 - ph6)
- implementar post-build e read_app_type (ref #150 - ph5)
- testes para post-build e read_app_type (ref #150 - ph4)
- especificar post-build e APP_TYPE no cccp (ref #150 - ph3)
- filtragem de regras por escopo (closes #149 - ph9)
- implementar filtragem de escopo no runner (ref #149 - ph5)
- testar filtragem por escopo no runner (ref #149 - ph4)
- filtragem por escopo no runner (ref #149 - ph3)
- suporte a ciclos short e chore (closes #148 - ph9)
- implementar inferencia de ciclos short e chore (ref #148 - ph5)
- adicionar testes para ciclos short e chore (ref #148 - ph4)
- documentar ciclos full short e chore no ddtdd (ref #148 - ph3)
- contratos externos gossnab e fail-fast (closes #147 - ph9)
- implementar modelos externos gossnab (ref #147 - ph5)
- testes para contratos externos do gossnab (ref #147 - ph4)
- fixar contrato externo gossnab.yaml (ref #147 - ph3)
- implementar config disable e disabled rules (closes #144 - ph9)
- **config:** implementar config disable de rules (ref #144 - ph5)
- compilar rules toml em cascata no assemble (closes #143 - ph9)
- **assemble:** implementar assemble em cascata (ref #143 - ph5)
- incorporar runtime lua e primitivos gost (closes #142 - ph9)
- **lua:** incorporar runtime lua e primitivos gost (ref #142 - ph5)
- abertura instantanea e sync concorrente de ci (closes #140 - ph9)
- abertura instantanea e sync concorrente (ref #140 - ph5)
- espelhar repos recentes e status ci da forja (closes #138 - ph9)
- implementar ci real e ordenacao recente (ref #138 - ph5)
- **ci:** aprovar laudo do quality gate (ref #133 - ph8)
- exibir nome da forja ao inves do software (closes #127 - ph9)
- **catalog:** aprovar laudo do quality gate (ref #127 - ph8)
- **catalog:** usar nome da forja no lugar do software (ref #127 - ph5)
- **ci:** aprovar laudo do quality gate (ref #126 - ph8)
- cancelar esteiras redundantes em fila (closes #124 - ph9)
- **ci:** habilitar cancel-in-progress em ci e molde (ref #124 - ph5)
- adicionar coluna dedicada de tempo no monitor (closes #123 - ph9)
- **ci:** aprovar laudo do quality gate (ref #123 - ph8)
- **ci:** implementar coluna tempo e duracao (ref #123 - ph5)
- **ci:** especificar coluna de tempo no monitor (ref #123 - ph3)
- priorizar running no topo do monitor (closes #122 - ph9)
- **ci:** aprovar laudo do quality gate (ref #122 - ph8)
- **ci:** implementar ordenacao running no topo (ref #122 - ph5)
- **ci:** especificar ordenacao running no topo (ref #122 - ph3)
- normalizar pending e cor ciano para running (closes #121 - ph9)
- **ci:** aprovar laudo do quality gate (ref #121 - ph8)
- **ci:** implementar normalizacao de pending e ciano (ref #121 - ph5)
- **ci:** especificar normalizacao ci e ciano (ref #121 - ph3)
- espelhar fila running waiting e casar jobs (closes #120 - ph9)
- formatar codigo e aprovar laudo da especificacao (ref #120 - ph8)
- testes de mutacao de casamento de jobs e fila (ref #120 - ph7)
- changelog estados da fila e casamento de jobs (ref #120 - ph6)
- espelhar estados da fila e casar jobs de runner (ref #120 - ph5)
- teste de diferenciacao de running e waiting (ref #120 - ph4)
- spec espelhar fila running waiting e casar jobs (ref #120 - ph3)
- sincronizar manifestos multi linguagem (closes #116 - ph9)
- **version:** sincronizar manifestos multi linguagem (ref #116 - ph5)
- sincronizar cargo toml com version (closes #114 - ph9)
- **version:** sincronizar manifestos cargo toml (ref #114 - ph5)
- atualizar repos em background no repo top (closes #112 - ph9)
- **cli:** implementar background sync no repo top (ref #112 - ph5)
- consultar fila de ci consolidada (closes #103 - ph9)
- validar quality gate de fila de ci consolidada (ref #103 - ph8)
- testes de mutacao para runner jobs consolidado (ref #103 - ph7)
- consultar fila de ci consolidada via runner jobs (ref #103 - ph5)
- adicionar testes red de runner jobs e fila de ci (ref #103 - ph4)
- especificar consulta consolidada de fila de ci (ref #103 - ph3)
- isentar commits chore de ticket e branch (closes #101 - ph9)
- validar quality gate de isencao de chores (ref #101 - ph8)
- testes de mutacao para isencao de chores (ref #101 - ph7)
- implementar isencao de commits chore (ref #101 - ph5)
- adicionar teste red para isencao de chores (ref #101 - ph4)
- especificar isencao para commits chore (ref #101 - ph3)
- adicionar flag force ao commit (closes #100 - ph9)
- validar quality gate da flag force (ref #100 - ph8)
- testes de mutacao para flag force (ref #100 - ph7)
- implementar flag force no commit (ref #100 - ph5)
- adicionar teste red para flag force (ref #100 - ph4)
- especificar flag force no cccp commit (ref #100 - ph3)
- simplificar option phase do commit (closes #99 - ph9)
- validar quality gate de option phase (ref #99 - ph8)
- testes de mutacao para parse de phase (ref #99 - ph7)
- implementar parser numerico para option phase (ref #99 - ph5)
- adicionar teste red para parse numerico de phase (ref #99 - ph4)
- especificar option phase simplificada (ref #99 - ph3)
- subcomando repo top para monitorar ci (closes #81 - ph9)
- subcomando repo top para monitoramento de ci (ref #81 - ph5)
- subcomandos esteira ci de artefatos e site (closes #76 - ph9)
- subcomandos de esteira ci (ref #76 - ph5)
- filter mirror repositories in catalog and repo list (ref #80)
- precedencia de cccp_gemini_token (closes #79 - ph9)
- precedencia de cccp_gemini_token (ref #79 - ph5)
- gerador deterministico cccp site banner (closes #75 - ph9)
- gerador deterministico de site banner (ref #75 - ph5)
- subcomandos cccp epic e cccp inbox (closes #74 - ph9)
- subcomandos cccp epic e cccp inbox (ref #74 - ph5)
- ajustes no init, merge e auditoria (closes #78 - ph9)
- correcao de versao canonica e checksum de hooks (closes #77 - ph9)
- remover fallbacks hardcoded do codeberg (closes #54 - ph9)
- soberania git.2lp.in como forja padrao (ref #54 - ph5)
- autocompletion dinamico e instalador no shell (closes #68 - ph9)
- candidatos dinamicos e instalador de completion (ref #68 - ph5)
- subcomando cccp prompt para shell (closes #67 - ph9)
- implementar subcomando cccp prompt para shell (ref #67 - ph5)
- repassar contexto de repo e workspace no divan (ref #63 - ph5)
- url canonica host e apelidos customizados (closes #69 - ph9)
- implement canonical url and domain aliases (ref #69 - ph5)
- assemble seletivo e trava working tree (closes #65 - ph9)
- implement selective repo assemble and dirty guard (ref #65 - ph5)
- travas git manuais e paridade push (closes #64 - ph9)
- implement git locks and push parity check (ref #64 - ph5)
- expandir auditoria para gost 2 0 (closes #70 - ph9)
- implement gost 2 0 audit checks (ref #70 - ph5)
- **ddtdd:** finalize mutate and hygiene tools (closes #73 - ph9)
- **ddtdd:** implement mutate and hygiene commands (ref #73 - ph5)
- **ddtdd:** finalize ddtdd lifecycle commands (closes #72 - ph9)
- **ddtdd:** implement start commit and close (ref #72 - ph5)
- **git:** integrar libgit2 com suporte a ssl (#60)
- **cli:** suportar alias tickets e atalho direto cccp divan (#52)
- **catalog:** display ci pipeline status in catalog list (#155)
- **ci:** implement ci pipeline status collection and sync (#154)
- **updater:** support banca channel endpoints and cccprc (#157)
- implement banca distribution and pre-tag act gate (ref #156)
- **catalog:** sync ticket counts directly via forge api (#151)
- **catalog:** add safe catalog remove with clean dir (closes #152)
- **catalog:** adicionar flags de filtro dirty e unpushed (#129)
- **catalog:** atualizar contagem de tickets no catalogo (#127)
- **catalog:** implementar remocao de repositorios (#126)
- **tickets:** implementar suporte a comentarios no cli e divan (#148)
- **cli:** implementar subcomandos tag e changelog (closes #150)
- **draft:** implementar salvamento manual de rascunhos (#135)
- **ai:** implementar suporte a provedor local de IA (#149)
- **editor:** posicionar cursor inicial apos comentarios (#131)
- **editor:** implementar toggle de soft wrap e offset (#132)
- **checkpoint:** implementar recuperacao de sessao no divan (#134)
- **editor:** integrar revisao e submissao de tickets no editor (#138)
- **catalog:** adicionar gerenciamento e validacao de apelidos (#136)
- **editor:** implementar soft wrap e mapeamento visual de cursor (#139)
- **catalog:** exibir coluna gost e suportar ordenacao (#146)
- **hook:** sincronizar VERSION no pre-commit e post-merge (#147)
- **catalog:** implementar batch_assemble_gost (#145)
- **catalog:** implementar batch_push_clean_repos (#128)
- **tickets:** isolar gravacao de tickets.md no repo alvo (#140)
- **act:** implementar isolamento de jobs de teste para act (#130)
- **act:** implementar RunnerPauseGuard com ciclo de vida RAII (#144)
- **hooks:** template versioning and safe auto-update (ref #141)
- **profile:** implement cascading assemble (ref #143)
- **profile:** implement cccp profile get list set (ref #142)
- **core:** fechar tickets no merge e trava de closes (closes #133)
- **cli:** add short alias for catalog and integrate built-in editor
- **ai:** enforce GOST 9-phase DD-TDD checklist in Divan tickets

### Bug Fixes
- atualizar versao lilya no governance test (closes #196 - ph9)
- idempotencia em package upload (409) (closes #192 - ph9)
- completar newrepo e alinhar testes v3 (closes #191 - ph9)
- especificar correcao newrepo e testes v3 (ref #191 - ph3)
- hermetizar teste language_cascade_assemble (closes #190 - ph9)
- especificar hermetizacao de teste de cascata (ref #190 - ph3)
- alinhar ci_pipeline_test com kombinat (closes #189 - ph9)
- especificar alinhamento de ci_pipeline_test (ref #189 - ph3)
- remover injecao composer.json e limpar ci (closes #188 - ph9)
- red test proibindo injecao em composer.json (ref #188 - ph4)
- especificar remocao composer.json e ci (ref #188 - ph3)
- tolerar espacos no parser de GOSTVER (closes #187 - ph9)
- especificar espacos no parser de GOSTVER (ref #187 - ph3)
- normalizar linguagem para None no read_gostver (closes #186 - ph9)
- normalizar linguagem para None no read_gostver (ref #186 - ph5)
- adicionar red test para fallback de linguagem None (ref #186 - ph4)
- especificar normalizacao de fallback de linguagem (ref #186 - ph3)
- quebra de recursao mutua em audit e profile (closes #185 - ph9)
- testes de mutacao de profile_url (ref #185 - ph7)
- formatacao de read_profile_config (ref #185 - ph6)
- quebra de recursao mutua em audit e profile (ref #185 - ph5)
- red test recursao gostver sem perfil (ref #185 - ph4)
- spec quebra de recursao em audit (ref #185 - ph3)
- parser resiliente frontmatter gost (closes #182 - ph9)
- qualidade e laudo de resolucao ticket 182 (ref #182 - ph8)
- resiliencia a comentarios e formatacao (ref #182 - ph7)
- extracao resiliente de frontmatter em gost (ref #182 - ph5)
- test extracao frontmatter em gost montado (ref #182 - ph4)
- spec extracao resiliente frontmatter (ref #182 - ph3)
- unificar detalhe de regras skipped (closes #175 - ph9)
- registrar aprovacao no quality gate (ref #175 - ph8)
- validar mutante de detalhe de regras ativas (ref #175 - ph7)
- documentar rastreabilidade de regras skipped (ref #175 - ph6)
- unificar mensagem de detalhe para regras skipped (ref #175 - ph5)
- red test para checagem de detalhe skipped (ref #175 - ph4)
- spec para alinhamento de detalhe de regras (ref #175 - ph3)
- status skip em regras e gostver no init (closes #174 - ph9)
- registrar aprovacao no quality gate (ref #174 - ph8)
- validar mutante de status para regras ativas (ref #174 - ph7)
- documentar rastreabilidade de regras skip (ref #174 - ph6)
- mapear skip em regras e preservar gostver (ref #174 - ph5)
- validar skip e mensagem no teste de auditoria (ref #174 - ph4)
- especificar preservacao de skip e gostver (ref #174 - ph3)
- consumir daemon sccache via uds montado (closes #173 - ph9)
- consumir daemon sccache via uds montado (ref #173 - ph5)
- inicializar sccache daemon e manter aceleracao (closes #172 - ph9)
- **ci:** inicializar sccache daemon e manter aceleracao (ref #172 - ph5)
- desabilitar sccache com erro no container (closes #171 - ph9)
- **ci:** desabilitar sccache com erro no container (ref #171 - ph5)
- unificar compilacao estatica musl amd64 (closes #165 - ph9)
- comandos no singular e purgar tickets (closes #164 - ph9)
- **cli:** comandos no singular e purgar tickets (ref #164 - ph5)
- atualizar lunokhod e metadados de .rules/ (closes #159 - ph9)
- restaurar alias act para subcomando ci (closes #157 - ph9)
- restaurar alias act para subcomando ci (ref #157 - ph5)
- repassar git args e tags no cccp push (closes #137 - ph9)
- repassar git args no push sob guarda do maestro (ref #137 - ph5)
- fallback raw forgejo em fetch_rules (closes #154 - ph9)
- implementar fallback raw forgejo (ref #154 - ph5)
- purgar termos proibidos no assemble (closes #153 - ph9)
- documentar saneamento de termos proibidos (ref #153 - ph6)
- higienizar termos imperialistas no assemble (ref #153 - ph5)
- consumir lunokhod via registry gambi (closes #152 - ph9)
- adicionar mutante para path dependency (ref #152 - ph6)
- consumir lunokhod via registry gambi (ref #152 - ph5)
- fallback semver em repositorios vazios (closes #145 - ph9)
- fallback semver em repo vazio sem commits (ref #145 - ph5)
- adicionar teste para repo vazio sem commits (ref #145 - ph4)
- especificar fallback semver para repo vazio (ref #145 - ph3)
- normalizar esquemas de forge no enriquecimento (closes #141 - ph9)
- aplicar formatacao e quality gate (ref #141 - ph8)
- remover esquemas e portas ao enriquecer catalogo (ref #141 - ph5)
- aplicar formatacao e aprovacao no clippy (ref #140 - ph8)
- respeitar estado canonico de ci da forja (closes #139 - ph9)
- aplicar formatacao e aprovacao no clippy (ref #139 - ph8)
- consolidar ci da forja e limpar pendentes (ref #139 - ph5)
- formatar codigo e passar quality gate (ref #138 - ph8)
- resolver fqdn completo para hosts de forjas (closes #136 - ph9)
- formatar codigo e passar quality gate (ref #136 - ph8)
- testes de mutacao para fqdn de forjas (ref #136 - ph7)
- resolver fqdn gambi no catalogo (ref #136 - ph5)
- adicionar testes falhos para fqdn gambi (ref #136 - ph4)
- especificar resolucao fqdn para forjas (ref #136 - ph3)
- isolar auto sync e testes (closes #134 - ph9)
- atualizar laudo de resolucao na spec (ref #134 - ph8)
- formatar codigo e passar quality gate (ref #134 - ph8)
- testes de mutacao para auto sync (ref #134 - ph7)
- otimizar auto sync e validacao de caminho (ref #134 - ph6)
- isolar persistencia de auto sync (ref #134 - ph5)
- testes isolados para auto sync (ref #134 - ph4)
- isolar auto sync e testes (ref #134 - ph3)
- reconciliar running e auto salvar catalogo (closes #133 - ph9)
- **ci:** reconciliar running e auto salvar catalogo (ref #133 - ph5)
- usar status consolidado e tempo na fila (closes #126 - ph9)
- **ci:** usar status consolidado e tempo na fila (ref #126 - ph5)
- casar jobs CI/CD e tempo resiliente (closes #125 - ph9)
- **ci:** casar jobs CI/CD e tempo resiliente (ref #125 - ph5)
- consolidar ci monitor via runner jobs ao vivo (closes #119 - ph9)
- formatar codigo conforme cargo fmt (ref #119 - ph8)
- testes de mutacao de precedencia e atualizacao (ref #119 - ph7)
- changelog ci monitor via runner jobs ao vivo (ref #119 - ph6)
- consolidar ci monitor via runner jobs ao vivo (ref #119 - ph5)
- teste de precedencia de runners sobre falha (ref #119 - ph4)
- spec simplificacao do ci monitor repo top (ref #119 - ph3)
- corrigir altura e flickering no repo top (closes #118 - ph9)
- formatar codigo conforme cargo fmt (ref #118 - ph8)
- mutacao de altura e bordas no repo top (ref #118 - ph7)
- registrar correcao do repo top no changelog (ref #118 - ph6)
- orcamento de linhas e redesenho sem flicker (ref #118 - ph5)
- teste limite de altura de linhas repo top (ref #118 - ph4)
- spec correcao de altura e flicker repo top (ref #118 - ph3)
- desativar default-features do git2 (closes #117 - ph9)
- **build:** formatar codigo e testes para quality gate (ref #117 - ph8)
- **build:** desativar default-features do git2 (ref #117 - ph5)
- sobrescrever linker musl amd64 no ci (closes #115 - ph9)
- **ci:** formatar testes para quality gate (ref #115 - ph8)
- **ci:** sobrepor linker musl amd64 com gcc no ci (ref #115 - ph5)
- **cli:** formatar codigo para quality gate (ref #112 - ph8)
- aceitar repo remoto no ticket divan sem git (closes #109 - ph9)
- **cli:** formatar codigo para quality gate (ref #109 - ph8)
- **cli:** permitir ticket divan sem git local (ref #109 - ph5)
- implementar quebra por palavra no editor (closes #110 - ph9)
- **ui:** validar conformidade no quality gate (ref #110 - ph8)
- **ui:** implementar quebra por palavra no editor (ref #110 - ph5)
- substituir ampulheta por simbolo largura 1 (closes #113 - ph9)
- **ui:** formatar codigo para quality gate (ref #113 - ph8)
- **ui:** substituir ampulheta por simbolo largura 1 (ref #113 - ph5)
- retornar a edicao apos falhas no divan (closes #111 - ph9)
- **cli:** formatar testes para quality gate (ref #111 - ph8)
- **cli:** retorno ao editor apos falhas no divan (ref #111 - ph5)
- precedencia de cccp_gemini_api_key em dotfiles (closes #108 - ph9)
- **ai:** formatar codigo e testes para quality gate (ref #108 - ph8)
- **ai:** respeitar precedencia em arquivos de config (ref #108 - ph5)
- fix: compilar musl amd64 nativo sem musl-gcc (closes #107 - ph9)
- **build:** formatar assercoes para quality gate (ref #107 - ph8)
- **build:** compilar musl amd64 nativo e smoke test (ref #107 - ph5)
- compilar musl estaticamente sem interpretador (closes #106 - ph9)
- **build:** formatar testes para quality gate (ref #106 - ph8)
- **build:** configurar link-arg=-static em musl (ref #106 - ph5)
- live sync da forja, filtro fail+pending e ordem (closes #105 - ph9)
- **top:** validar quality gate para live top (ref #105 - ph8)
- **top:** live sync, filtro fail+pending e ordem (ref #105 - ph5)
- aplicar crlf e limpeza de linha no top (closes #104 - ph9)
- validar quality gate e formatacao para crlf do top (ref #104 - ph8)
- testes de mutacao para crlf e limpeza de linha (ref #104 - ph7)
- aplicar crlf e limpeza de linha no top (ref #104 - ph5)
- adicionar teste red de crlf no output do top (ref #104 - ph4)
- especificar crlf e limpeza no modo raw do top (ref #104 - ph3)
- ajustar layout responsivo e corte utf8 no top (closes #102 - ph9)
- validar quality gate e formatacao de layout do top (ref #102 - ph8)
- testes de mutacao para layout e corte utf8 no top (ref #102 - ph7)
- implementar layout 80 colunas e corte utf8 no top (ref #102 - ph5)
- adicionar testes red de layout e padding no top (ref #102 - ph4)
- especificar layout responsivo e corte utf8 no top (ref #102 - ph3)
- integrar resolucao canonica de branch no start (closes #98)
- resolver branch canonica da forja no start (closes #98 - ph9)
- validar quality gate de resolucao de branch (ref #98 - ph8)
- testes de mutacao para resolucao de branch (ref #98 - ph7)
- implementar resolucao canonica de branch no start (ref #98 - ph5)
- adicionar teste red para branch canonica (ref #98 - ph4)
- incluir catalog.json no commit na banca (closes #97 - ph9)
- especificar resolucao canonica de branch no start (ref #98 - ph3)
- **ci:** incluir catalog.json no commit na banca (ref #97 - ph5)
- sobrescrever binario nightly generic package (closes #94 - ph9)
- validar quality gate de sobrescrita ci (ref #94 - ph8)
- testes de mutacao para sobrescrita no ci (ref #94 - ph6)
- adicionar delete previo de generic package (ref #94 - ph5)
- adicionar teste red para sobrescrita ci (ref #94 - ph4)
- especificar sobrescrita de pacote nightly (ref #94 - ph3)
- instruir comandos cccp nos hooks (closes #92 - ph9)
- validar quality gate de instrucoes (ref #92 - ph8)
- formatacao e eliminacao de clippy warnings (ref #92 - ph7)
- testes de mutacao para mensagens dos hooks (ref #92 - ph6)
- instruir cccp e avisos antibypass nos hooks (ref #92 - ph5)
- adicionar testes red instrucoes cccp (ref #92 - ph4)
- especificar instrucao cccp nos hooks (ref #92 - ph3)
- restaurar compilacao estatica musl (closes #93 - ph9)
- testes de mutacao para musl estatico (ref #93 - ph6)
- restaurar build musl no ci e config (ref #93 - ph5)
- adicionar teste red para musl amd64 (ref #93 - ph4)
- especificar musl estatico amd64 (ref #93 - ph3)
- **tests:** passar quality gate de env sync (ref #91 - ph8)
- **ci:** passar quality gate de no_proxy e testes (ref #90 - ph8)
- **ci:** escopar no_proxy no clippy e hermetizar teste (ref #90 - ph5)
- **ci:** passar quality gate de compilacao linux gnu (ref #89 - ph8)
- **ci:** compilar linux-amd64 com gnu.2.28 no workflow (ref #89 - ph5)
- **profile:** atualizar endpoint canonico da spec gost (closes #88)
- normalizar analise de erro de ai (closes #87 - ph9)
- normalizar analise de erro de conexao na camada ai (ref #87 - ph5)
- **ci:** injetar no_proxy no passo de testes da esteira (closes #86)
- sincronizar tracking branch no fetch (closes #85 - ph9)
- atualizar tracking branch no fetch de paridade (ref #85 - ph5)
- **tests:** padronizar branch main em remotos bare (closes #84)
- reconciliar teste cli para ci (closes #83 - ph9)
- reconciliar assercoes de ci em cli_test (ref #83 - ph5)
- reconciliar testes cli com subcomando ci (closes #82 - ph9)
- reconciliar assercoes cli com subcomando ci (ref #82 - ph5)
- ocultar espelhos na listagem de catalogo (closes #80 - ph9)
- **governance:** adicionar modulo governance.rs
- sincronizar gost e gostver no profile assemble (closes #53 - ph9)
- sincronizar gost e gostver durante assemble (ref #53 - ph5)
- ajustes no init, ff-merge e chores (ref #78 - ph5)
- calculo correto de checksum e versao canonica (ref #77 - ph5)
- permitir repo posicional ou flag no divan (closes #63 - ph9)
- isolar repositorios remotos e upstream (closes #66 - ph9)
- isolate upstream repositories from mutations (ref #66 - ph5)
- **hook:** permitir sufixo ph em tags closes (closes #71)
- **deps:** vendored-openssl no git2 para build musl (closes #62)
- **test:** atualizar assercao cli para divan de topo (closes #61)
- **ci:** usar imagem soberana gambi.2lp.in para cross (closes #59)
- **ci:** remover campo permissions do workflow (ref #58)
- **ci:** desvincular musl de teste e elevar stack (#56)
- **cli:** inject and display canonical version from VERSION (#158)
- **forges:** diferenciar forge de motor e detectar tildegit (ref #137)
- **profile:** add codeberg raw url fallback for base GOST SPEC.md

### Refactoring
- redirecionar duplicados ao gossnab (closes #199 - ph9)
- **cli:** redirecionar duplicados ao gossnab (ref #199 - ph5)
- depreciar cccp repo new ate v4 (closes #198 - ph9)
- **cli:** depreciar cccp repo new ate v4 (ref #198 - ph5)
- **profile:** preservar url no gost setup (ref #197 - ph6)
- purga de elementos obsoletos no cccp (closes #184 - ph9)
- desacoplar motor lua e delegar ao lunokhod (closes #170 - ph9)
- delegar catalogo e scaffolding ao gossnab (closes #169 - ph9)
- delegar forjas e tickets ao gossnab (closes #168 - ph9)
- purgar gerador de site banner (closes #167 - ph9)
- purgar cockpit web e matraca (closes #166 - ph9)
- relatorio ingles e busca deterministica (closes #160 - ph9)
- formatacao e quality gate aprovado (ref #160 - ph8)
- mutacao de sanitizacao de barras em urls (ref #160 - ph7)
- testes de mutacao de caminhos deterministas (ref #160 - ph6)
- relatorio ingles e busca deterministica (ref #160 - ph5)
- compactar menu de ajuda principal (closes #132 - ph9)
- organizar menu de ajuda por categorias (ref #132 - ph5)
- expurgar libgit2 e unificar no git cli (closes #156 - ph9)
- unificar operacoes git via cli nativo (ref #156 - ph5)
- tornar auditoria agnostica via lunokhod (closes #155 - ph9)
- delegar auditoria ao lunokhod (ref #155 - ph5)
- integrar engine lunokhod e branches ci (closes #146 - ph9)
- integrar engine lunokhod e branches ci (ref #146 - ph5)
- testes para integracao lunokhod e branch (ref #146 - ph4)
- especificar integracao da engine lunokhod (ref #146 - ph3)
- modularizar helpers de fqdn (ref #141 - ph6)
- parametrizar limites e lotes de sync (ref #140 - ph6)
- unificar identificador de jobs pulados (ref #139 - ph6)
- refatorar ordenacao e parsing de status (ref #138 - ph6)
- **ci:** formatar codigo e simplificar busca (ref #125 - ph6)
- **ci:** padronizar template e workflow (ref #124 - ph6)
- **ci:** padronizar layout da coluna de tempo (ref #123 - ph6)
- **ci:** padronizar prioridades de ordenacao (ref #122 - ph6)
- **ci:** padronizar normalizacao e estilos (ref #121 - ph6)
- **build:** solucao git2 sem openssl no changelog (ref #117 - ph6)
- **version:** polir clippy e scan de manifestos (ref #116 - ph6)
- **ci:** registrar solucao musl no changelog (ref #115 - ph6)
- **version:** polir formatacao e clippy (ref #114 - ph6)
- **cli:** registrar background sync no changelog (ref #112 - ph6)
- **cli:** registrar repo remoto divan no changelog (ref #109 - ph6)
- **ui:** registrar word wrap no changelog (ref #110 - ph6)
- **ui:** registrar solucao ampulheta no changelog (ref #113 - ph6)
- **cli:** solucao divan recovery no changelog (ref #111 - ph6)
- **ai:** registrar solucao no changelog (ref #108 - ph6)
- **build:** solucao musl nativo no changelog (ref #107 - ph6)
- **build:** atualizar changelog para musl estatico (ref #106 - ph6)
- **top:** refinar textos de ajuda e cli (ref #105 - ph6)
- saneamento de analise de erro de ai (ref #87 - ph6)
- formatacao de fetch e testes de push (ref #85 - ph6)
- formatacao e saneamento de testes cli (ref #83 - ph6)
- saneamento de assercoes de integridade cli (ref #82 - ph6)
- ordenacao idiomatica e formatacao de repo top (ref #81 - ph6)
- modularizacao de artefatos e ci (ref #76 - ph6)
- atualizar assercoes nos testes de catalogo (ref #80 - ph3)
- update catalog summaries and fix clippy warnings (ref #80)
- resolucao canonica de gemini token (ref #79 - ph6)
- canvas e truncamento no site banner (ref #75 - ph6)
- descontinuar auto-update interno (closes #57 - ph9)
- diretivas informativas sobre a jornaleira (ref #57 - ph6)
- descontinuar check_auto_update em startup (ref #57 - ph5)
- modularizar extratores de corpo de hook (ref #77 - ph6)
- docstring catalog add para git.2lp.in (ref #54 - ph6)
- clean up formatting on repo isolation (ref #66 - ph6)
- format and polish assemble dirty checks (ref #65 - ph6)
- format and polish git locks and push module (ref #64 - ph6)
- format and lint gost 2 0 audit checks (ref #70 - ph6)
- **ddtdd:** clean up hygiene toolchain resolution (ref #73 - ph6)
- **ddtdd:** clean up phase inference and formatting (ref #72 - ph6)
- **cli:** format and clean up version resolution logic (#158)
- **cli:** format and clean up consolidated cli codebase (#156)
- **cli:** consolidate commands into domains and slim help (#156)
- **catalog:** format code and clean up ci status formatting (#155)
- format and polish banca endpoints and gates (ref #156)
- **catalog:** formatacao dos testes de filtro (#129)
- **catalog:** formatacao e compatibilidade de testes (#127)
- **catalog:** ajustes de clippy no teste de remocao (#126)
- **tickets:** formatacao e conformidade com clippy (#148)
- **editor:** simplificar tipos de draft handler e formatar (#135)
- **ai:** formatacao e conformidade com clippy (#149)
- **editor:** ajustar iterador de linhas para clippy (#138)
- **catalog:** padronizar inicializacao de apelidos (#136)
- **editor:** formatar e otimizar motor de soft wrap (#139)
- **catalog:** padronizar formatacao da tabela do catalogo (#146)
- **hook:** padronizar formatacao do sync de VERSION (#147)
- **catalog:** padronizar formatacao do batch assemble (#145)
- **catalog:** padronizar formatacao do batch push (#128)
- **act:** otimizar parsing de needs e formatacao (#130)
- **act:** corrigir copia de Theme e formatacao (#144)
- **forges:** formatar codigo e adequar estilos clippy (ref #137)

### Documentation
- **profile:** documentar .gost/profile.toml como SSOT (ref #197 - ph3)
- **spec:** documentar status operacional consolidado (ref #178 - ph3)
- **audit:** especificar ingles e busca unica (ref #160 - ph3)
- **audit:** especificar metadados .rules/ e lunokhod (ref #159 - ph3)
- especificar arquitetura .rules/ e versions (ref #158 - ph3)
- especificar restauracao do alias act (ref #157 - ph3)
- especificar compactacao do menu de ajuda (ref #132 - ph3)
- especificar atalhos ocultos no nivel raiz (ref #131 - ph3)
- especificar flag force em comandos operacionais (ref #130 - ph3)
- especificar repasse de git args e tags no push (ref #137 - ph3)
- **config:** especificar config disable de rules (ref #144 - ph3)
- **assemble:** especificar assemble em cascata (ref #143 - ph3)
- **spec:** especificar runtime lua e primitivos gost (ref #142 - ph3)
- especificar normalizacao de esquemas de forge (ref #141 - ph3)
- especificar abertura instantanea e sync (ref #140 - ph3)
- especificar consolidacao e saneamento de ci (ref #139 - ph3)
- especificar sincronizacao de ci real no repo top (ref #138 - ph3)
- **ci:** especificar reconciliacao de running (ref #133 - ph3)
- **catalog:** especificar nome de forja na listagem (ref #127 - ph3)
- **ci:** especificar status consolidado e tempo (ref #126 - ph3)
- **ci:** especificar casamento de jobs CI/CD (ref #125 - ph3)
- **ci:** especificar cancel-in-progress (ref #124 - ph3)
- **build:** especificar git2 sem default-features (ref #117 - ph3)
- **spec:** especificar sincronizacao multi manifesto (ref #116 - ph3)
- **ci:** especificar sobreposicao de linker musl amd64 (ref #115 - ph3)
- **spec:** especificar sincronizacao de cargo toml (ref #114 - ph3)
- **cli:** especificar background sync no repo top (ref #112 - ph3)
- **cli:** especificar repo remoto no ticket divan (ref #109 - ph3)
- **ui:** especificar quebra por palavra no editor (ref #110 - ph3)
- **ui:** especificar caractere largura 1 no repo top (ref #113 - ph3)
- **cli:** retorno a edicao apos falha no divan (ref #111 - ph3)
- **ai:** precedencia de cccp_gemini_api_key (ref #108 - ph3)
- **build:** especificar compilacao musl sem musl-gcc (ref #107 - ph3)
- **build:** especificar compilacao estatica musl (ref #106 - ph3)
- **top:** especificar live sync, filtro e ordem (ref #105 - ph3)
- **ci:** especificar sync de catalogo (ref #97 - ph3)
- condensar readme para conformidade gost (closes #96 - ph9)
- validar quality gate de conformidade gost (ref #96 - ph8)
- testes de mutacao para readme gost (ref #96 - ph6)
- condensar readme para conformidade gost (ref #96 - ph5)
- adicionar teste red para limite de linhas (ref #96 - ph4)
- especificar condensacao do readme gost (ref #96 - ph3)
- **tests:** finalizar sync de env em testes (closes #91 - ph9)
- **ci:** finalizar escopo de no_proxy e testes (closes #90 - ph9)
- **ci:** finalizar suporte a linux-amd64 gnu (closes #89 - ph9)
- especificacao de erro de conexao na camada ai (ref #87 - ph3)
- especificacao de fetch de paridade no push (ref #85 - ph3)
- especificacao de reconciliacao de teste cli ci (ref #83 - ph3)
- especificacao de reconciliacao de teste cli ci (ref #82 - ph3)
- especificacao do subcomando repo top para ci (ref #81 - ph3)
- especificacao dos subcomandos de esteira ci (ref #76 - ph3)
- finalize documentation and changelog (closes #80)
- specify mirror filtering in repo and catalog list (ref #80)
- especificacao de precedencia gemini token (ref #79 - ph3)
- especificacao do gerador de site banner (ref #75 - ph3)
- especificacao de governanca epic e inbox (ref #74 - ph3)
- especificacao de assemble de gost e gostver (ref #53 - ph3)
- especificacao de gplv3, ci, ff-merge e chores (ref #78 - ph3)
- descontinuar auto-update em favor de jornaleira (ref #57 - ph3)
- especificacao de correcao de checksum dos hooks (ref #77 - ph3)
- especificar migracao para forja git.2lp.in (ref #54 - ph3)
- especificar autocompletion dinamico e instalador (ref #68 - ph3)
- especificar subcomando cccp prompt para shell (ref #67 - ph3)
- especificar repo posicional e flag no divan (ref #63 - ph3)
- spec 69 url canonica host e apelidos (ref #69 - ph3)
- spec 66 isolar repositorios upstream (ref #66 - ph3)
- spec 65 assemble seletivo e trava dirty (ref #65 - ph3)
- spec 64 travas git e paridade push (ref #64 - ph3)
- specify gost 2 0 audit and ddtdd rules (ref #70 - ph3)
- **spec:** specify mutate and hygiene commands (ref #73 - ph3)
- **spec:** specify ddtdd lifecycle subcommands (ref #72 - ph3)
- **changelog:** registrar integracao com libgit2 (closes #60)
- **spec:** especificar integracao com libgit2 e ssl (#60)
- **changelog:** registrar alias tickets e divan (closes #52)
- **spec:** especificar parsing de repo e options em tickets divan (#52)
- **spec:** documentar remocao de permissions no ci (#58)
- **changelog:** document canonical version display (closes #158)
- **spec:** add specification for canonical version display (#158)
- **changelog:** document domain-driven cli consolidation (closes #156)
- **spec:** add specification for cli domain consolidation (#156)
- **changelog:** add notes for catalog ci status ui (closes #155)
- **spec:** add specification for catalog ci status ui (#155)
- **changelog:** add release notes for ci status sync (closes #154)
- **spec:** add specification for ci pipeline status sync (#154)
- **changelog:** add notes for banca updater channels (closes #157)
- **spec:** add specification for banca updater channels (#157)
- finalize changelog for banca and pre-tag gate (closes #156)
- specify esteira compilation and banca distribution (ref #156)
- **changelog:** add release notes for catalog ticket sync (closes #151)
- **spec:** add specification for catalog ticket sync (#151)
- **spec:** add catalog remove clean dir spec (#152)
- **changelog:** filtros dirty e unpushed no catalogo (closes #129)
- **specs:** especificacao de filtros dirty e unpushed (#129)
- **changelog:** sincronizacao de tickets do catalogo (closes #127)
- **specs:** especificacao para update-tickets do catalogo (#127)
- **changelog:** remocao de itens do catalogo (closes #126)
- **specs:** contrato de remocao de repositorios do catalogo (#126)
- **changelog:** suporte a comentarios em tickets (closes #148)
- **specs:** contrato de comentarios em tickets no cli e divan (#148)
- **changelog:** salvamento manual de rascunhos no divan (closes #135)
- **release:** especificar contratos para cccp tag e changelog (#150)
- **specs:** contrato do salvamento de rascunhos no divan (#135)
- **changelog:** suporte a instancia local de IA (closes #149)
- **specs:** contrato do provedor local de IA no divan (#149)
- **changelog:** cursor pos-comentario no editor (closes #131)
- **specs:** contrato do cursor no editor do divan (#131)
- **changelog:** registrar fechamento do ticket #132 (closes #132)
- **spec:** adicionar especificacao do ticket #132 (#132)
- **changelog:** registrar fechamento do ticket #134 (closes #134)
- **spec:** adicionar especificacao do ticket #134 (#134)
- **changelog:** registrar fechamento do ticket #138 (closes #138)
- **spec:** adicionar especificacao do ticket #138
- **changelog:** registrar apelidos no catalogo (closes #136)
- **specs:** adicionar especificacao de apelidos no catalogo (#136)
- **changelog:** registrar soft wrap no cccp editor (closes #139)
- **specs:** adicionar especificacao de soft wrap no editor (#139)
- **changelog:** registrar coluna gost no catalogo (closes #146)
- **specs:** adicionar especificacao da coluna gost no catalogo (#146)
- **changelog:** registrar fechamento do ticket #147 (closes #147)
- **specs:** adicionar especificacao do sync de VERSION (#147)
- **changelog:** registrar fechamento do ticket #145 (closes #145)
- **specs:** adicionar especificacao do batch gost assemble (#145)
- **changelog:** registrar fechamento do ticket #128 (closes #128)
- **catalog:** adicionar especificacao para push em lote (#128)
- **changelog:** registrar isolamento de cache de tickets (closes #140)
- **tickets:** especificar cache no repositorio alvo (#140)
- **changelog:** registrar isolamento de jobs de teste (closes #130)
- **act:** adicionar especificacao para isolamento de jobs (#130)
- **changelog:** registrar auto-pause do runner (closes #144)
- **act:** adicionar especificacao para pausa do runner (#144)
- **tickets:** sincronizar tickets abertos apos fechamento de #137
- **forges:** documentar conclusao do ciclo dd-tdd (closes #137)
- **forges:** spec para diferenciacao de forge e motor (ref #137)
- **hooks:** update documentation and close issue (closes #141)
- **hooks:** specify hook versioning and safe auto-update (ref #141)
- **profile:** finalize cascading assemble integration (closes #143)
- **profile:** document profile assemble specification (ref #143)
- **profile:** complete profile set integration (closes #142)
- **profile:** document cccp profile set specification (ref #142)

### Testing
- **cli:** testes red de redirecionamento ao gossnab (ref #199 - ph4)
- **cli:** testes red para cccp repo new (ref #198 - ph4)
- **profile:** testes red de .gost/profile.toml (ref #197 - ph4)
- **status:** validar mutacao de repositorio limpo (ref #178 - ph7)
- **status:** validar falha de StatusDetails (ref #178 - ph4)
- **ci:** alinhar assercoes de compilacao musl (ref #165 - ph5)
- **audit:** testar relatorio e busca canonica (ref #160 - ph4)
- **audit:** validar mutantes de .rules/ e precedencia (ref #159 - ph7)
- **audit:** testar profile.toml em read_gostver (ref #159 - ph4)
- validar mutantes de catalogo e profile (ref #158 - ph7)
- adicionar testes para .rules/ e catalogo (ref #158 - ph4)
- validar mutante de alias act (ref #157 - ph7)
- assercoes para alias act no ci (ref #157 - ph4)
- validar mutante de help detalhado (ref #132 - ph7)
- red test de organizacao categorica de comandos (ref #132 - ph4)
- validar mutantes de help contextual de divan (ref #131 - ph7)
- red test de ocultacao de atalho raiz divan (ref #131 - ph4)
- validar mutantes de cli e paridade com force (ref #130 - ph7)
- red test de bypass com flag force no push (ref #130 - ph4)
- validar mutante de encerramento em push limpo (ref #137 - ph7)
- red test de repasse de git args no push (ref #137 - ph4)
- adicionar mutantes para git cli nativo (ref #156 - ph7)
- adicionar red test para expurgo de git2 (ref #156 - ph4)
- adicionar mutantes para auditoria agnostica (ref #155 - ph7)
- testar auditoria agnostica via lunokhod (ref #155 - ph4)
- adicionar mutantes para fallback raw (ref #154 - ph7)
- testar fallback raw forgejo (ref #154 - ph4)
- testar higienizacao de termos no assemble (ref #153 - ph4)
- testar dependencia canonica do lunokhod (ref #152 - ph4)
- testar laudo com cabecalhos em ingles (ref #151 - ph4)
- **config:** adicionar testes de mutacao em disable (ref #144 - ph7)
- **config:** adicionar teste para disable rules (ref #144 - ph4)
- **assemble:** adicionar testes de mutacao no assemble (ref #143 - ph7)
- **assemble:** adicionar teste para assemble de rules (ref #143 - ph4)
- **lua:** adicionar testes de mutacao em rules lua (ref #142 - ph7)
- **lua:** adicionar teste para execucao de rules lua (ref #142 - ph4)
- adicionar testes de mutacao para fqdn e portas (ref #141 - ph7)
- reproduzir falhas de esquema em catalog metadata (ref #141 - ph4)
- cobrir mutacoes de alvos prioritarios (ref #140 - ph7)
- adicionar teste falho para alvos prioritarios (ref #140 - ph4)
- cobrir mutacoes de estado de ci e saneamento (ref #139 - ph7)
- adicionar testes falhos para saneamento de ci (ref #139 - ph4)
- testes de mutacao para ci e ordem recente (ref #138 - ph7)
- testes falhos para ci e ordem recente (ref #138 - ph4)
- **ci:** cobrir mutacoes de reconciliacao de running (ref #133 - ph7)
- **ci:** testar reconciliacao de running fantasma (ref #133 - ph4)
- **catalog:** cobrir mutacoes de nome de forja e host (ref #127 - ph7)
- **catalog:** testar nome de forja real no catalogo (ref #127 - ph4)
- **ci:** cobrir mutacoes de parsing de status e dedup (ref #126 - ph7)
- **ci:** testar status consolidado e tempo na fila (ref #126 - ph4)
- **ci:** validar quality gate nativo (ref #125 - ph8)
- **ci:** adicionar testes de mutacao CI/CD (ref #125 - ph7)
- **ci:** teste red formatacao de tempo resiliente (ref #125 - ph4)
- **ci:** validar quality gate nativo (ref #124 - ph8)
- **ci:** adicionar teste de mutacao (ref #124 - ph7)
- **ci:** adicionar teste red cancel-in-progress (ref #124 - ph4)
- **ci:** testes de mutacao de parsing iso e tempo (ref #123 - ph7)
- **ci:** adicionar teste de calculo de tempo (ref #123 - ph4)
- **ci:** testes de mutacao de priorizacao running (ref #122 - ph7)
- **ci:** adicionar teste de priorizacao running (ref #122 - ph4)
- **ci:** testes de mutacao de normalizacao e ciano (ref #121 - ph7)
- **ci:** adicionar teste de normalizacao e ciano (ref #121 - ph4)
- **build:** testes de mutacao para git2 sem openssl (ref #117 - ph7)
- **build:** asserir git2 sem default-features (ref #117 - ph4)
- **version:** testes de mutacao monorepo e deps (ref #116 - ph7)
- **version:** testes de sincronizacao multi manifesto (ref #116 - ph4)
- **ci:** testes mutacao para linker musl amd64 no ci (ref #115 - ph7)
- **ci:** asserir sobreposicao de linker musl no ci (ref #115 - ph4)
- **version:** testes de mutacao e preservacao de deps (ref #114 - ph7)
- **version:** testes de sincronizacao de cargo toml (ref #114 - ph4)
- **cli:** testes mutacao para spinner e convergencia (ref #112 - ph7)
- **cli:** teste falho para spinner e convergencia (ref #112 - ph4)
- **cli:** testes mutacao para divan sem git local (ref #109 - ph7)
- **cli:** teste falho para divan sem git local (ref #109 - ph4)
- **ui:** testes mutacao para quebra por palavra (ref #110 - ph7)
- **ui:** teste falho para quebra por palavra no editor (ref #110 - ph4)
- **ui:** testes mutacao para largura de caractere (ref #113 - ph7)
- **ui:** teste falho para simbolo largura 1 (ref #113 - ph4)
- **cli:** testes mutacao para divan recovery (ref #111 - ph7)
- **cli:** teste falho para recuperacao no divan (ref #111 - ph4)
- **ai:** testes de mutacao para precedencia em config (ref #108 - ph7)
- **ai:** teste falho para precedencia em config (ref #108 - ph4)
- **build:** testes mutacao para smoke test e musl-gcc (ref #107 - ph7)
- **build:** assercoes musl sem musl-gcc e smoke test (ref #107 - ph4)
- **build:** testes de mutacao para link-arg e readelf (ref #106 - ph7)
- **build:** validar enlace estatico link-arg=-static (ref #106 - ph4)
- **top:** testes de mutacao para job id e tea config (ref #105 - ph7)
- **top:** testes red para live sync, filtro e ordem (ref #105 - ph4)
- **ci:** adicionar teste de mutacao para catalog (ref #97 - ph7)
- **ci:** adicionar teste de rotacao de catalogo (ref #97 - ph4)
- **ci:** contrato de no_proxy no clippy (ref #90 - ph4)
- **ci:** contrato de compilacao linux gnu (ref #89 - ph4)
- mutacao de diagnostico de conexao de ai (ref #87 - ph7)
- contrato de erro para host inalcancavel de ai (ref #87 - ph4)
- mutacao de fetch e fallback com remote invalido (ref #85 - ph7)
- contrato de atualizacao de tracking branch (ref #85 - ph4)
- mutacao de validacao de subcomando ci em cli_test (ref #83 - ph7)
- contrato de reconciliacao de teste cli ci (ref #83 - ph4)
- mutacao de subcomandos ci e rejeicao de invalidos (ref #82 - ph7)
- contrato de reconciliacao de teste cli ci (ref #82 - ph4)
- mutacao de parsing navegacao e limites em repo top (ref #81 - ph7)
- contrato de subcomando repo top para ci (ref #81 - ph4)
- mutacao de validacoes e erros na esteira ci (ref #76 - ph7)
- contrato de subcomandos de esteira ci (ref #76 - ph4)
- eliminate surviving mutants in mirror filtering (ref #80)
- add failing tests for mirror filtering in repo list (ref #80)
- mutacao de fallbacks de gemini token (ref #79 - ph7)
- contrato de precedencia de gemini token (ref #79 - ph4)
- mutacao e bordas no site banner (ref #75 - ph7)
- contrato do gerador de site banner (ref #75 - ph4)
- mutacao de validacoes e erros em epic e inbox (ref #74 - ph6)
- contrato de governanca epic e inbox (ref #74 - ph4)
- mutacao de batch assemble e falha parcial (ref #53 - ph6)
- contrato de assemble de gost e gostver (ref #53 - ph4)
- mutacao para eliminar runs-on native (ref #78 - ph7)
- mutacao de chores e features sem ticket (ref #78 - ph6)
- contrato de gplv3, ci ubuntu-latest e gost 2.0 (ref #78 - ph4)
- mutacao de variaveis de ambiente em auto-update (ref #57 - ph7)
- contrato de descontinuacao de check_auto_update (ref #57 - ph4)
- mutacao e preservacao de comentarios no checksum (ref #77 - ph7)
- contrato de versao e integridade dos hooks (ref #77 - ph4)
- mutacao de sufixo git e host maiusculo (ref #54 - ph7)
- adicionar testes red para forja padrao git.2lp.in (ref #54 - ph4)
- mutacao de zsh e catalogo vazio em completion (ref #68 - ph6)
- adicionar testes red para instalador completion (ref #68 - ph4)
- adicionar casos de mutacao bash zsh e status (ref #67 - ph6)
- adicionar testes red para subcomando cccp prompt (ref #67 - ph4)
- adicionar testes de mutacao e borda no divan (ref #63 - ph6)
- adicionar testes red para repo e contexto no divan (ref #63 - ph4)
- add mutation boundary tests for host parsing (ref #69 - ph6)
- add failing tests for canonical url and aliases (ref #69 - ph4)
- add mutation tests for upstream alias isolation (ref #66 - ph7)
- add failing tests for upstream repo isolation (ref #66 - ph4)
- add mutation tests for assemble idempotency (ref #65 - ph7)
- add failing tests for repo assemble dirty guard (ref #65 - ph4)
- add mutation boundary tests for parity and locks (ref #64 - ph7)
- add failing tests for git locks and parity (ref #64 - ph4)
- add mutation boundary tests for gost 2 0 audit (ref #70 - ph7)
- add failing tests for gost 2 0 audit (ref #70 - ph4)
- **ddtdd:** eliminate mutants on toolchain resolution (ref #73 - ph7)
- **ddtdd:** add failing tests for hygiene and mutate (ref #73 - ph4)
- **ddtdd:** eliminate mutants on phase deduction (ref #72 - ph7)
- **ddtdd:** add failing tests for ddtdd lifecycle (ref #72 - ph4)
- **mutation:** validar bordas e repositorio vazio no git2 (#60)
- **git:** adicionar teste para integracao com libgit2 (#60)
- **mutation:** adicionar testes de borda para resolucao de repo (#52)
- **cli:** adicionar testes red para alias tickets e cccp divan (#52)
- **mutation:** validar sensibilidade de permissions no ci (ref #58)
- **ci:** adicionar teste red para remocao de permissions (ref #58)
- **forges:** isolar variaveis de ambiente em teste (#56)
- **cli:** add mutation tests for canonical version resolution (#158)
- **cli:** add red tests for canonical version display (#158)
- **cli:** add mutation tests for domain consolidation (#156)
- **cli:** add red tests for domain consolidation and cleanup (#156)
- **catalog:** add mutation tests for ci status ui and filters (#155)
- **catalog:** add red test for ci status in catalog ui (#155)
- **catalog:** add ci_status to test_catalog_entry_serialization (#154)
- **ci:** add mutation tests for ci status sync resilience (#154)
- **ci:** add red test for ci pipeline status model and forge (#154)
- **cli:** align update unit test assertion with optional channel
- **updater:** add mutation tests for channel resolution (#157)
- **updater:** add red test for banca endpoints and channels (#157)
- fortify distribution urls and pre-push bypass (ref #156)
- add failing test for banca endpoints in update module (ref #156)
- **catalog:** add mutation tests for ticket sync resilience (#151)
- **catalog:** add red test for ticket count sync via api (#151)
- **catalog:** add failing red tests for clean dir remove (#152)
- **catalog:** adicionar testes de merge e mutacao de filtros (#129)
- **catalog:** adicionar testes para filtros dirty e unpushed (#129)
- **catalog:** adicionar testes de borda para update-tickets (#127)
- **catalog:** adicionar testes para update-tickets (#127)
- **catalog:** adicionar teste de remocao case-insensitive (#126)
- **catalog:** testes falhos para remocao de repositorios (#126)
- **tickets:** testes de mutacao e borda para comentarios (#148)
- **tickets:** testes falhos para suporte a comentarios (#148)
- **release:** adicionar testes red para cccp tag e changelog (#150)
- **draft:** testes de mutacao e borda para rascunhos (#135)
- **draft:** testes falhos para rascunhos manuais no divan (#135)
- **ai:** sincronizar assercoes de provider local em ai_test (#149)
- **ai:** testes de mutacao e borda para provedor local (#149)
- **ai:** teste falho para provedor local de IA (#149)
- **editor:** testes de mutacao e borda para cursor no prompt (#131)
- **editor:** teste falho para posicionamento de cursor (#131)
- **editor:** adicionar casos de mutacao no toggle de wrap (#132)
- **editor:** adicionar testes de alternancia do soft wrap (#132)
- **checkpoint:** adicionar testes de mutacao e borda (#134)
- **checkpoint:** adicionar testes de estado e sessao (#134)
- **editor:** adicionar casos de borda e mutacao de tickets (#138)
- **editor:** adicionar testes de revisao e submissao de tickets (#138)
- **catalog:** adicionar testes de mutacao para aliases (#136)
- **catalog:** adicionar teste red para gerenciamento de aliases (#136)
- **editor:** adicionar testes de mutacao para soft wrap (#139)
- **editor:** adicionar teste red para soft wrap no editor (#139)
- **catalog:** adicionar testes de mutacao para coluna gost (#146)
- **catalog:** adicionar teste red para coluna gost no catalogo (#146)
- **hook:** adicionar testes de mutacao para pre-commit e merge (#147)
- **hook:** adicionar testes red para pre-commit e merge sync (#147)
- **catalog:** adicionar testes de mutacao para batch assemble (#145)
- **catalog:** adicionar teste red para batch gost assemble (#145)
- **catalog:** adicionar testes de mutacao para batch push (#128)
- **catalog:** adicionar teste de batch push (fase red) (#128)
- **tickets:** adicionar testes para override e paths (#140)
- **tickets:** adicionar teste para cache em repo alvo (fase red) (#140)
- **act:** adicionar testes de mutacao para needs e edge cases (#130)
- **act:** adicionar teste para isolar jobs de teste (fase red) (#130)
- **act:** adicionar teste de degradacao para falha no docker (#144)
- **act:** adicionar teste para RunnerPauseGuard (fase red) (#144)
- **serve:** aumentar resiliencia de conexao no teste de servidor
- **forges:** isolar variaveis de ambiente nos testes de token
- **forges:** mutacoes para protocolos e tokens (ref #137)
- **forges:** adicionar testes para tildegit e motor (ref #137)
- **git:** relax timeout threshold for dockerized act environment
- **hooks:** strengthen assertions against version mutation (ref #141)
- **hooks:** add Red tests for template versioning (ref #141)
- **profile:** add tests for assemble and CUSTOM.md (ref #143)
- **profile:** add tests for cccp profile set (ref #142)

### Maintenance
- elevar padrao Lilya para 2.3.0 (closes #200 - ph9)
- **profile:** elevar padrao Lilya para 2.3.0 (ref #200 - ph5)
- **profile:** aplicar cargo fmt (ref #197 - ph8)
- sincronizar Cargo.lock, .gost e .gitignore (closes #195 - ph9)
- atualizar perfil lilya para 2.2.0 (closes #194 - ph9)
- migracao para gost 3 e perfil lilya 2.1 (closes #177 - ph9)
- quality gate aprovado para upgrade do cccp (ref #177 - ph8)
- testes de mutacao de governanca e upgrade (ref #177 - ph7)
- bloqueio de recriacao de gostver e assemble (ref #177 - ph6)
- upgrade para lilya 2.1 e purga do gostver (ref #177 - ph5)
- teste falho de migracao para gost 3 e lilya 2.1 (ref #177 - ph4)
- especificacao de upgrade para gost 3 (ref #177 - ph3)
- **ci:** formatar assercoes em ci_pipeline_test (ref #165 - ph8)
- **audit:** formatacao e quality gate aprovados (ref #159 - ph8)
- formatacao e quality gate aprovados (ref #158 - ph8)
- formatacao e changelog aprovados (ref #157 - ph8)
- formatacao e quality gate aprovado (ref #132 - ph8)
- formatacao e quality gate aprovado (ref #131 - ph8)
- formatacao e quality gate aprovado (ref #130 - ph8)
- formatacao e quality gate aprovado (ref #137 - ph8)
- formatacao e quality gate aprovado (ref #156 - ph8)
- formatacao e quality gate aprovado (ref #155 - ph8)
- formatar codigo conforme rustfmt (ref #154 - ph8)
- formatar teste de mutacao (ref #152 - ph6)
- registrar ticket 104 no cache local
- registrar tickets 102 e 103 no cache local
- sincronizar tickets.md apos conclusao dos ciclos
- **version:** sincronizar VERSION para 3.2.0-dev.450+20261029.aaa01e0
- **version:** sincronizar VERSION para 3.2.0-dev.447+20261029.d5c724c
- **version:** sincronizar VERSION para 3.2.0-dev.442+20261029.5e26ff8
- **version:** sincronizar VERSION para 3.2.0-dev.437+20261029.73655c8
- **version:** sincronizar VERSION para 3.2.0-dev.435+20261029.fb4237a
- **version:** sincronizar VERSION para 3.2.0-dev.428+20261029.7ce35d6
- **version:** sincronizar VERSION para 3.2.0-dev.426+20261029.e75247d
- **version:** sincronizar VERSION para 3.2.0-dev.418+20261029.74adc88
- **version:** sincronizar VERSION para 3.2.0-dev.356+20261028.65e7631
- **version:** sincronizar VERSION para 3.2.0-dev.349+20261027.dd83b8b
- formatacao e aprovacao no quality gate (ref #77 - ph8)
- **version:** sincronizar VERSION para 3.2.0-dev.341+20261027.248d257
- formatacao e aprovacao no quality gate (ref #54 - ph8)
- **version:** sincronizar VERSION para 3.2.0-dev.333+20261027.9895df7
- **version:** sincronizar VERSION para 3.2.0-dev.327+20261027.6c64862
- pass quality gate on prompt formatting and lints (ref #67 - ph7)
- **version:** sincronizar VERSION para 3.2.0-dev.320+20261027.7a1e900
- pass quality gate on divan repo context (ref #63 - ph7)
- **version:** sincronizar VERSION para 3.2.0-dev.313+20261027.270d2b7
- pass quality gate on catalog metadata tests (ref #69 - ph7)
- **version:** sincronizar VERSION para 3.2.0-dev.306+20261027.c7b2e5d
- **version:** sincronizar VERSION para 3.2.0-dev.299+20261027.cb516f5
- pass quality gate on assemble tests (ref #65 - ph8)
- **version:** sincronizar VERSION para 3.2.0-dev.291+20261027.e77ba91
- **version:** sincronizar VERSION para 3.2.0-dev.284+20261027.eae6556
- pass quality gate checks on audit and cli (ref #70 - ph8)
- **version:** sincronizar VERSION para 3.2.0-dev.276+20261027.6d9237c
- **version:** sincronizar VERSION para 3.2.0-dev.269+20261027.1425b03
- **version:** sincronizar VERSION para 3.2.0-dev.262+20261027.8348777
- **version:** sincronizar VERSION para 3.2.0-dev.260+20261026.6db085c
- **version:** sincronizar VERSION para 3.2.0-dev.258+20261026.01efa58
- **version:** sincronizar VERSION para 3.2.0-dev.255+20261026.c449732
- **merge:** mesclar feat/60-libgit2-ssl (closes #60)
- **version:** sincronizar VERSION para 3.2.0-dev.248+20261026.bbce312
- **git:** formatar modulo git e testes via cargo fmt (#60)
- **test:** formatar codigo conforme cargo fmt (#52)
- re-trigger pipeline no runner limpo
- **version:** sincronizar VERSION para 3.2.0-dev.240+20261025.2fa4626
- **version:** sincronizar VERSION para 3.2.0-dev.238+20261024.d1cfe10
- **changelog:** registrar remocao de permissions (closes #58)
- **version:** sincronizar VERSION para 3.2.0-dev.232+20261023.2c89afa
- **workflow:** sanitizar base_ver para versao canonica SemVer
- **banca:** migrar esteira hermetica e build multiarch (#55)
- **version:** sincronizar VERSION para 3.2.0-dev.227+20261020.50fb04f
- **version:** sincronizar VERSION para 3.2.0-dev.220+20261020.1163143
- **tickets:** sync open issues after closing #155
- **version:** sincronizar VERSION para 3.2.0-dev.212+20261020.64f39ca
- **tickets:** sync tickets cache post-merge (#154)
- **version:** sincronizar VERSION para 3.2.0-dev.204+20261020.399bc7b
- **tickets:** sync tickets cache post-merge (#157)
- **version:** sincronizar VERSION para 3.2.0-dev.196+20261020.2564994
- **version:** sincronizar VERSION para 3.2.0-dev.189+20261019.e3be1d3
- format test assertions (ref #156)
- **tickets:** sync tickets cache post-merge (#151)
- **version:** sincronizar VERSION para 3.2.0-dev.180+20261019.7f8219f
- **tickets:** sync active tickets state
- **version:** sincronizar VERSION para 3.2.0-dev.173+20261019.9127bce
- **version:** sincronizar VERSION para 3.2.0-dev.169+20261019.f143dca
- **gost:** align with GOST v1.4.0 and lumen profile
- **version:** sincronizar VERSION para 3.2.0-dev.167+20261015.48d703f
- **version:** sincronizar VERSION para 3.2.0-dev.160+20261015.ae566c8
- **version:** sincronizar VERSION para 3.2.0-dev.153+20261015.e4bec9a
- **catalog:** formatar testes de remocao (#126)
- **version:** sincronizar VERSION para 3.2.0-dev.145+20261015.692c56b
- integrar feat/150-canonical-tag-changelog na main (#150)
- **version:** sincronizar VERSION para 3.2.0-dev.134+20261014.5e5381a
- **version:** sincronizar VERSION para 3.2.0-dev.127+20261014.d9cb42e
- **version:** sincronizar VERSION para 3.2.0-dev.119+20261014.7d3aee5
- **editor:** formatacao do teste de cursor no editor (#131)
- **tickets:** sincronizar tickets locais (#132)
- **checkpoint:** formatar testes de mutacao com rustfmt (#134)
- **checkpoint:** formatar codigo conforme rustfmt (#134)
- **editor:** formatar codigo conforme rustfmt (#138)
- **catalog:** formatar despacho de comandos em main.rs (#136)
- **catalog:** formatar quebra final em catalog_test (#146)
- **hook:** formatar tests/hook_runner_test.rs (#147)
- **catalog:** formatar tests/catalog_test.rs (#145)
- **catalog:** formatar tests/catalog_test.rs (#128)
- **tickets:** aplicar formatacao em src/tickets.rs (#140)
- **gost:** sincronizar especificacao rust em .gost/languages (#144)
- **forges:** formatar assercoes de testes com cargo fmt (ref #137)
- **profile:** format code with cargo fmt
- **gost:** align with Kollontai implementation profile
- **gost:** update GOST specification alignment to v1.4.0
- **gost:** align audit rules, test assertion, and canonical footer

## [3.2.0] - 2026-12-06

### Features
- adotar .gost/profile.toml como SSOT GOST v3 (closes #197 - ph9)
- **profile:** adotar .gost/profile.toml como SSOT (ref #197 - ph5)
- suportar filename no package upload (closes #193 - ph9)
- resolucao em cascata e montagem no gost.md (closes #183 - ph9)
- portao de qualidade de resolucao de linguagens (ref #183 - ph8)
- adicionar testes de mutacao para resolucao (ref #183 - ph7)
- refatorar codigo de resolucao de linguagens (ref #183 - ph6)
- implementar resolucao de linguagens na cascata (ref #183 - ph5)
- teste de absorcao de linguagens no gost.md (ref #183 - ph4)
- especificacao de resolucao de linguagens (ref #183 - ph3)
- manifesto declarativo de entrega no cccp (closes #181 - ph9)
- **delivery:** quality gate e conformidade estrita (ref #181 - ph8)
- **delivery:** testes de mutacao de delivery.toml (ref #181 - ph7)
- **delivery:** manifesto delivery.toml com binaries (ref #181 - ph5)
- **delivery:** teste de presenca de delivery.toml (ref #181 - ph4)
- **delivery:** especificar manifesto delivery no cccp (ref #181 - ph3)
- leitura de spec via .gost e gost setup (closes #180 - ph9)
- **gost:** quality gate e conformidade estrita (ref #180 - ph8)
- **gost:** testes de mutacao para spec e linguagens (ref #180 - ph7)
- **gost:** leitura de spec via .gost e gost setup (ref #180 - ph5)
- **gost:** testes de resolucao de spec e autodeteccao (ref #180 - ph4)
- **gost:** especificar leitura de spec e gost setup (ref #180 - ph3)
- upload de pacotes para staging na forja (closes #179 - ph9)
- **package:** quality gate e conformidade estrita (ref #179 - ph8)
- **package:** testes de mutacao e borda de package (ref #179 - ph7)
- **package:** upload para staging na forja (ref #179 - ph5)
- adicionar teste vermelho de package upload (ref #179 - ph4)
- especificar package upload para staging (ref #179 - ph3)
- consolidar status operacional (closes #178 - ph9)
- **status:** implementar painel consolidado em status (ref #178 - ph5)
- resolucao linear de upgrade com valid_since (closes #176 - ph9)
- quality gate aprovado para upgrade linear (ref #176 - ph8)
- testes de mutacao no resolvedor de upgrade (ref #176 - ph7)
- formatacao e polimento no resolvedor de upgrade (ref #176 - ph6)
- implementar resolucao linear de upgrade (ref #176 - ph5)
- red test para resolucao linear de upgrade (ref #176 - ph4)
- spec do resolvedor linear de upgrade (ref #176 - ph3)
- injetar tier hierarquico no assemble (closes #163 - ph9)
- aprovacao do quality gate e formatacao (ref #163 - ph7)
- testes de mutacao de preservacao de tier (ref #163 - ph6)
- injetar tier hierarquico no assemble em cascata (ref #163 - ph5)
- red test injecao de tier no assemble (ref #163 - ph4)
- especificacao de injecao de tier no assemble (ref #163 - ph3)
- flag failures only com strict implicito (closes #162 - ph9)
- aprovacao do quality gate e formatacao (ref #162 - ph7)
- testes de mutacao de failures only (ref #162 - ph6)
- implementar failures only com strict implicito (ref #162 - ph5)
- red test failures only no relatorio de auditoria (ref #162 - ph4)
- especificacao de flag failures only no check (ref #162 - ph3)
- catalogo dinamico do gossnab com cache (closes #161 - ph9)
- aprovacao do quality gate e formatacao (ref #161 - ph7)
- testes de mutacao de catalogo e fallback (ref #161 - ph6)
- implementar catalogo dinamico do gossnab e cache (ref #161 - ph5)
- red test catalogo dinamico e cache (ref #161 - ph4)
- especificacao de consumo de catalogo do gossnab (ref #161 - ph3)
- **audit:** implementar metadados .rules/ e lunokhod (ref #159 - ph5)
- migrar arquitetura de normas para .rules/ (closes #158 - ph9)
- implementar arquitetura .rules/ e catalogo (ref #158 - ph5)
- ocultar atalho raiz divan no menu principal (closes #131 - ph9)
- ocultar atalho raiz divan no menu principal (ref #131 - ph5)
- adicionar flag force no push com bypass (closes #130 - ph9)
- implementar flag force no push com bypass (ref #130 - ph5)
- especificar expurgo de libgit2 para git cli (ref #156 - ph3)
- especificar cccp check agnostico (ref #155 - ph3)
- especificar fallback raw forgejo (ref #154 - ph3)
- especificar higienizacao de termos no assemble (ref #153 - ph3)
- especificar lunokhod via registry gambi (ref #152 - ph3)
- suportar cabecalhos universais (closes #151 - ph9)
- mutante de validation ausente no laudo (ref #151 - ph6)
- implementar suporte a cabecalhos universais (ref #151 - ph5)
- especificar cabecalhos universais da fase 9 (ref #151 - ph3)
- suporte a post-build e APP_TYPE no cccp (closes #150 - ph9)
- testes de mutacao para fallback de app_type (ref #150 - ph6)
- implementar post-build e read_app_type (ref #150 - ph5)
- testes para post-build e read_app_type (ref #150 - ph4)
- especificar post-build e APP_TYPE no cccp (ref #150 - ph3)
- filtragem de regras por escopo (closes #149 - ph9)
- implementar filtragem de escopo no runner (ref #149 - ph5)
- testar filtragem por escopo no runner (ref #149 - ph4)
- filtragem por escopo no runner (ref #149 - ph3)
- suporte a ciclos short e chore (closes #148 - ph9)
- implementar inferencia de ciclos short e chore (ref #148 - ph5)
- adicionar testes para ciclos short e chore (ref #148 - ph4)
- documentar ciclos full short e chore no ddtdd (ref #148 - ph3)
- contratos externos gossnab e fail-fast (closes #147 - ph9)
- implementar modelos externos gossnab (ref #147 - ph5)
- testes para contratos externos do gossnab (ref #147 - ph4)
- fixar contrato externo gossnab.yaml (ref #147 - ph3)
- implementar config disable e disabled rules (closes #144 - ph9)
- **config:** implementar config disable de rules (ref #144 - ph5)
- compilar rules toml em cascata no assemble (closes #143 - ph9)
- **assemble:** implementar assemble em cascata (ref #143 - ph5)
- incorporar runtime lua e primitivos gost (closes #142 - ph9)
- **lua:** incorporar runtime lua e primitivos gost (ref #142 - ph5)
- abertura instantanea e sync concorrente de ci (closes #140 - ph9)
- abertura instantanea e sync concorrente (ref #140 - ph5)
- espelhar repos recentes e status ci da forja (closes #138 - ph9)
- implementar ci real e ordenacao recente (ref #138 - ph5)
- **ci:** aprovar laudo do quality gate (ref #133 - ph8)
- exibir nome da forja ao inves do software (closes #127 - ph9)
- **catalog:** aprovar laudo do quality gate (ref #127 - ph8)
- **catalog:** usar nome da forja no lugar do software (ref #127 - ph5)
- **ci:** aprovar laudo do quality gate (ref #126 - ph8)
- cancelar esteiras redundantes em fila (closes #124 - ph9)
- **ci:** habilitar cancel-in-progress em ci e molde (ref #124 - ph5)
- adicionar coluna dedicada de tempo no monitor (closes #123 - ph9)
- **ci:** aprovar laudo do quality gate (ref #123 - ph8)
- **ci:** implementar coluna tempo e duracao (ref #123 - ph5)
- **ci:** especificar coluna de tempo no monitor (ref #123 - ph3)
- priorizar running no topo do monitor (closes #122 - ph9)
- **ci:** aprovar laudo do quality gate (ref #122 - ph8)
- **ci:** implementar ordenacao running no topo (ref #122 - ph5)
- **ci:** especificar ordenacao running no topo (ref #122 - ph3)
- normalizar pending e cor ciano para running (closes #121 - ph9)
- **ci:** aprovar laudo do quality gate (ref #121 - ph8)
- **ci:** implementar normalizacao de pending e ciano (ref #121 - ph5)
- **ci:** especificar normalizacao ci e ciano (ref #121 - ph3)
- espelhar fila running waiting e casar jobs (closes #120 - ph9)
- formatar codigo e aprovar laudo da especificacao (ref #120 - ph8)
- testes de mutacao de casamento de jobs e fila (ref #120 - ph7)
- changelog estados da fila e casamento de jobs (ref #120 - ph6)
- espelhar estados da fila e casar jobs de runner (ref #120 - ph5)
- teste de diferenciacao de running e waiting (ref #120 - ph4)
- spec espelhar fila running waiting e casar jobs (ref #120 - ph3)
- sincronizar manifestos multi linguagem (closes #116 - ph9)
- **version:** sincronizar manifestos multi linguagem (ref #116 - ph5)
- sincronizar cargo toml com version (closes #114 - ph9)
- **version:** sincronizar manifestos cargo toml (ref #114 - ph5)
- atualizar repos em background no repo top (closes #112 - ph9)
- **cli:** implementar background sync no repo top (ref #112 - ph5)
- consultar fila de ci consolidada (closes #103 - ph9)
- validar quality gate de fila de ci consolidada (ref #103 - ph8)
- testes de mutacao para runner jobs consolidado (ref #103 - ph7)
- consultar fila de ci consolidada via runner jobs (ref #103 - ph5)
- adicionar testes red de runner jobs e fila de ci (ref #103 - ph4)
- especificar consulta consolidada de fila de ci (ref #103 - ph3)
- isentar commits chore de ticket e branch (closes #101 - ph9)
- validar quality gate de isencao de chores (ref #101 - ph8)
- testes de mutacao para isencao de chores (ref #101 - ph7)
- implementar isencao de commits chore (ref #101 - ph5)
- adicionar teste red para isencao de chores (ref #101 - ph4)
- especificar isencao para commits chore (ref #101 - ph3)
- adicionar flag force ao commit (closes #100 - ph9)
- validar quality gate da flag force (ref #100 - ph8)
- testes de mutacao para flag force (ref #100 - ph7)
- implementar flag force no commit (ref #100 - ph5)
- adicionar teste red para flag force (ref #100 - ph4)
- especificar flag force no cccp commit (ref #100 - ph3)
- simplificar option phase do commit (closes #99 - ph9)
- validar quality gate de option phase (ref #99 - ph8)
- testes de mutacao para parse de phase (ref #99 - ph7)
- implementar parser numerico para option phase (ref #99 - ph5)
- adicionar teste red para parse numerico de phase (ref #99 - ph4)
- especificar option phase simplificada (ref #99 - ph3)
- subcomando repo top para monitorar ci (closes #81 - ph9)
- subcomando repo top para monitoramento de ci (ref #81 - ph5)
- subcomandos esteira ci de artefatos e site (closes #76 - ph9)
- subcomandos de esteira ci (ref #76 - ph5)
- filter mirror repositories in catalog and repo list (ref #80)
- precedencia de cccp_gemini_token (closes #79 - ph9)
- precedencia de cccp_gemini_token (ref #79 - ph5)
- gerador deterministico cccp site banner (closes #75 - ph9)
- gerador deterministico de site banner (ref #75 - ph5)
- subcomandos cccp epic e cccp inbox (closes #74 - ph9)
- subcomandos cccp epic e cccp inbox (ref #74 - ph5)
- ajustes no init, merge e auditoria (closes #78 - ph9)
- correcao de versao canonica e checksum de hooks (closes #77 - ph9)
- remover fallbacks hardcoded do codeberg (closes #54 - ph9)
- soberania git.2lp.in como forja padrao (ref #54 - ph5)
- autocompletion dinamico e instalador no shell (closes #68 - ph9)
- candidatos dinamicos e instalador de completion (ref #68 - ph5)
- subcomando cccp prompt para shell (closes #67 - ph9)
- implementar subcomando cccp prompt para shell (ref #67 - ph5)
- repassar contexto de repo e workspace no divan (ref #63 - ph5)
- url canonica host e apelidos customizados (closes #69 - ph9)
- implement canonical url and domain aliases (ref #69 - ph5)
- assemble seletivo e trava working tree (closes #65 - ph9)
- implement selective repo assemble and dirty guard (ref #65 - ph5)
- travas git manuais e paridade push (closes #64 - ph9)
- implement git locks and push parity check (ref #64 - ph5)
- expandir auditoria para gost 2 0 (closes #70 - ph9)
- implement gost 2 0 audit checks (ref #70 - ph5)
- **ddtdd:** finalize mutate and hygiene tools (closes #73 - ph9)
- **ddtdd:** implement mutate and hygiene commands (ref #73 - ph5)
- **ddtdd:** finalize ddtdd lifecycle commands (closes #72 - ph9)
- **ddtdd:** implement start commit and close (ref #72 - ph5)
- **git:** integrar libgit2 com suporte a ssl (#60)
- **cli:** suportar alias tickets e atalho direto cccp divan (#52)
- **catalog:** display ci pipeline status in catalog list (#155)
- **ci:** implement ci pipeline status collection and sync (#154)
- **updater:** support banca channel endpoints and cccprc (#157)
- implement banca distribution and pre-tag act gate (ref #156)
- **catalog:** sync ticket counts directly via forge api (#151)
- **catalog:** add safe catalog remove with clean dir (closes #152)
- **catalog:** adicionar flags de filtro dirty e unpushed (#129)
- **catalog:** atualizar contagem de tickets no catalogo (#127)
- **catalog:** implementar remocao de repositorios (#126)
- **tickets:** implementar suporte a comentarios no cli e divan (#148)
- **cli:** implementar subcomandos tag e changelog (closes #150)
- **draft:** implementar salvamento manual de rascunhos (#135)
- **ai:** implementar suporte a provedor local de IA (#149)
- **editor:** posicionar cursor inicial apos comentarios (#131)
- **editor:** implementar toggle de soft wrap e offset (#132)
- **checkpoint:** implementar recuperacao de sessao no divan (#134)
- **editor:** integrar revisao e submissao de tickets no editor (#138)
- **catalog:** adicionar gerenciamento e validacao de apelidos (#136)
- **editor:** implementar soft wrap e mapeamento visual de cursor (#139)
- **catalog:** exibir coluna gost e suportar ordenacao (#146)
- **hook:** sincronizar VERSION no pre-commit e post-merge (#147)
- **catalog:** implementar batch_assemble_gost (#145)
- **catalog:** implementar batch_push_clean_repos (#128)
- **tickets:** isolar gravacao de tickets.md no repo alvo (#140)
- **act:** implementar isolamento de jobs de teste para act (#130)
- **act:** implementar RunnerPauseGuard com ciclo de vida RAII (#144)
- **hooks:** template versioning and safe auto-update (ref #141)
- **profile:** implement cascading assemble (ref #143)
- **profile:** implement cccp profile get list set (ref #142)
- **core:** fechar tickets no merge e trava de closes (closes #133)
- **cli:** add short alias for catalog and integrate built-in editor
- **ai:** enforce GOST 9-phase DD-TDD checklist in Divan tickets

### Bug Fixes
- atualizar versao lilya no governance test (closes #196 - ph9)
- idempotencia em package upload (409) (closes #192 - ph9)
- completar newrepo e alinhar testes v3 (closes #191 - ph9)
- especificar correcao newrepo e testes v3 (ref #191 - ph3)
- hermetizar teste language_cascade_assemble (closes #190 - ph9)
- especificar hermetizacao de teste de cascata (ref #190 - ph3)
- alinhar ci_pipeline_test com kombinat (closes #189 - ph9)
- especificar alinhamento de ci_pipeline_test (ref #189 - ph3)
- remover injecao composer.json e limpar ci (closes #188 - ph9)
- red test proibindo injecao em composer.json (ref #188 - ph4)
- especificar remocao composer.json e ci (ref #188 - ph3)
- tolerar espacos no parser de GOSTVER (closes #187 - ph9)
- especificar espacos no parser de GOSTVER (ref #187 - ph3)
- normalizar linguagem para None no read_gostver (closes #186 - ph9)
- normalizar linguagem para None no read_gostver (ref #186 - ph5)
- adicionar red test para fallback de linguagem None (ref #186 - ph4)
- especificar normalizacao de fallback de linguagem (ref #186 - ph3)
- quebra de recursao mutua em audit e profile (closes #185 - ph9)
- testes de mutacao de profile_url (ref #185 - ph7)
- formatacao de read_profile_config (ref #185 - ph6)
- quebra de recursao mutua em audit e profile (ref #185 - ph5)
- red test recursao gostver sem perfil (ref #185 - ph4)
- spec quebra de recursao em audit (ref #185 - ph3)
- parser resiliente frontmatter gost (closes #182 - ph9)
- qualidade e laudo de resolucao ticket 182 (ref #182 - ph8)
- resiliencia a comentarios e formatacao (ref #182 - ph7)
- extracao resiliente de frontmatter em gost (ref #182 - ph5)
- test extracao frontmatter em gost montado (ref #182 - ph4)
- spec extracao resiliente frontmatter (ref #182 - ph3)
- unificar detalhe de regras skipped (closes #175 - ph9)
- registrar aprovacao no quality gate (ref #175 - ph8)
- validar mutante de detalhe de regras ativas (ref #175 - ph7)
- documentar rastreabilidade de regras skipped (ref #175 - ph6)
- unificar mensagem de detalhe para regras skipped (ref #175 - ph5)
- red test para checagem de detalhe skipped (ref #175 - ph4)
- spec para alinhamento de detalhe de regras (ref #175 - ph3)
- status skip em regras e gostver no init (closes #174 - ph9)
- registrar aprovacao no quality gate (ref #174 - ph8)
- validar mutante de status para regras ativas (ref #174 - ph7)
- documentar rastreabilidade de regras skip (ref #174 - ph6)
- mapear skip em regras e preservar gostver (ref #174 - ph5)
- validar skip e mensagem no teste de auditoria (ref #174 - ph4)
- especificar preservacao de skip e gostver (ref #174 - ph3)
- consumir daemon sccache via uds montado (closes #173 - ph9)
- consumir daemon sccache via uds montado (ref #173 - ph5)
- inicializar sccache daemon e manter aceleracao (closes #172 - ph9)
- **ci:** inicializar sccache daemon e manter aceleracao (ref #172 - ph5)
- desabilitar sccache com erro no container (closes #171 - ph9)
- **ci:** desabilitar sccache com erro no container (ref #171 - ph5)
- unificar compilacao estatica musl amd64 (closes #165 - ph9)
- comandos no singular e purgar tickets (closes #164 - ph9)
- **cli:** comandos no singular e purgar tickets (ref #164 - ph5)
- atualizar lunokhod e metadados de .rules/ (closes #159 - ph9)
- restaurar alias act para subcomando ci (closes #157 - ph9)
- restaurar alias act para subcomando ci (ref #157 - ph5)
- repassar git args e tags no cccp push (closes #137 - ph9)
- repassar git args no push sob guarda do maestro (ref #137 - ph5)
- fallback raw forgejo em fetch_rules (closes #154 - ph9)
- implementar fallback raw forgejo (ref #154 - ph5)
- purgar termos proibidos no assemble (closes #153 - ph9)
- documentar saneamento de termos proibidos (ref #153 - ph6)
- higienizar termos imperialistas no assemble (ref #153 - ph5)
- consumir lunokhod via registry gambi (closes #152 - ph9)
- adicionar mutante para path dependency (ref #152 - ph6)
- consumir lunokhod via registry gambi (ref #152 - ph5)
- fallback semver em repositorios vazios (closes #145 - ph9)
- fallback semver em repo vazio sem commits (ref #145 - ph5)
- adicionar teste para repo vazio sem commits (ref #145 - ph4)
- especificar fallback semver para repo vazio (ref #145 - ph3)
- normalizar esquemas de forge no enriquecimento (closes #141 - ph9)
- aplicar formatacao e quality gate (ref #141 - ph8)
- remover esquemas e portas ao enriquecer catalogo (ref #141 - ph5)
- aplicar formatacao e aprovacao no clippy (ref #140 - ph8)
- respeitar estado canonico de ci da forja (closes #139 - ph9)
- aplicar formatacao e aprovacao no clippy (ref #139 - ph8)
- consolidar ci da forja e limpar pendentes (ref #139 - ph5)
- formatar codigo e passar quality gate (ref #138 - ph8)
- resolver fqdn completo para hosts de forjas (closes #136 - ph9)
- formatar codigo e passar quality gate (ref #136 - ph8)
- testes de mutacao para fqdn de forjas (ref #136 - ph7)
- resolver fqdn gambi no catalogo (ref #136 - ph5)
- adicionar testes falhos para fqdn gambi (ref #136 - ph4)
- especificar resolucao fqdn para forjas (ref #136 - ph3)
- isolar auto sync e testes (closes #134 - ph9)
- atualizar laudo de resolucao na spec (ref #134 - ph8)
- formatar codigo e passar quality gate (ref #134 - ph8)
- testes de mutacao para auto sync (ref #134 - ph7)
- otimizar auto sync e validacao de caminho (ref #134 - ph6)
- isolar persistencia de auto sync (ref #134 - ph5)
- testes isolados para auto sync (ref #134 - ph4)
- isolar auto sync e testes (ref #134 - ph3)
- reconciliar running e auto salvar catalogo (closes #133 - ph9)
- **ci:** reconciliar running e auto salvar catalogo (ref #133 - ph5)
- usar status consolidado e tempo na fila (closes #126 - ph9)
- **ci:** usar status consolidado e tempo na fila (ref #126 - ph5)
- casar jobs CI/CD e tempo resiliente (closes #125 - ph9)
- **ci:** casar jobs CI/CD e tempo resiliente (ref #125 - ph5)
- consolidar ci monitor via runner jobs ao vivo (closes #119 - ph9)
- formatar codigo conforme cargo fmt (ref #119 - ph8)
- testes de mutacao de precedencia e atualizacao (ref #119 - ph7)
- changelog ci monitor via runner jobs ao vivo (ref #119 - ph6)
- consolidar ci monitor via runner jobs ao vivo (ref #119 - ph5)
- teste de precedencia de runners sobre falha (ref #119 - ph4)
- spec simplificacao do ci monitor repo top (ref #119 - ph3)
- corrigir altura e flickering no repo top (closes #118 - ph9)
- formatar codigo conforme cargo fmt (ref #118 - ph8)
- mutacao de altura e bordas no repo top (ref #118 - ph7)
- registrar correcao do repo top no changelog (ref #118 - ph6)
- orcamento de linhas e redesenho sem flicker (ref #118 - ph5)
- teste limite de altura de linhas repo top (ref #118 - ph4)
- spec correcao de altura e flicker repo top (ref #118 - ph3)
- desativar default-features do git2 (closes #117 - ph9)
- **build:** formatar codigo e testes para quality gate (ref #117 - ph8)
- **build:** desativar default-features do git2 (ref #117 - ph5)
- sobrescrever linker musl amd64 no ci (closes #115 - ph9)
- **ci:** formatar testes para quality gate (ref #115 - ph8)
- **ci:** sobrepor linker musl amd64 com gcc no ci (ref #115 - ph5)
- **cli:** formatar codigo para quality gate (ref #112 - ph8)
- aceitar repo remoto no ticket divan sem git (closes #109 - ph9)
- **cli:** formatar codigo para quality gate (ref #109 - ph8)
- **cli:** permitir ticket divan sem git local (ref #109 - ph5)
- implementar quebra por palavra no editor (closes #110 - ph9)
- **ui:** validar conformidade no quality gate (ref #110 - ph8)
- **ui:** implementar quebra por palavra no editor (ref #110 - ph5)
- substituir ampulheta por simbolo largura 1 (closes #113 - ph9)
- **ui:** formatar codigo para quality gate (ref #113 - ph8)
- **ui:** substituir ampulheta por simbolo largura 1 (ref #113 - ph5)
- retornar a edicao apos falhas no divan (closes #111 - ph9)
- **cli:** formatar testes para quality gate (ref #111 - ph8)
- **cli:** retorno ao editor apos falhas no divan (ref #111 - ph5)
- precedencia de cccp_gemini_api_key em dotfiles (closes #108 - ph9)
- **ai:** formatar codigo e testes para quality gate (ref #108 - ph8)
- **ai:** respeitar precedencia em arquivos de config (ref #108 - ph5)
- fix: compilar musl amd64 nativo sem musl-gcc (closes #107 - ph9)
- **build:** formatar assercoes para quality gate (ref #107 - ph8)
- **build:** compilar musl amd64 nativo e smoke test (ref #107 - ph5)
- compilar musl estaticamente sem interpretador (closes #106 - ph9)
- **build:** formatar testes para quality gate (ref #106 - ph8)
- **build:** configurar link-arg=-static em musl (ref #106 - ph5)
- live sync da forja, filtro fail+pending e ordem (closes #105 - ph9)
- **top:** validar quality gate para live top (ref #105 - ph8)
- **top:** live sync, filtro fail+pending e ordem (ref #105 - ph5)
- aplicar crlf e limpeza de linha no top (closes #104 - ph9)
- validar quality gate e formatacao para crlf do top (ref #104 - ph8)
- testes de mutacao para crlf e limpeza de linha (ref #104 - ph7)
- aplicar crlf e limpeza de linha no top (ref #104 - ph5)
- adicionar teste red de crlf no output do top (ref #104 - ph4)
- especificar crlf e limpeza no modo raw do top (ref #104 - ph3)
- ajustar layout responsivo e corte utf8 no top (closes #102 - ph9)
- validar quality gate e formatacao de layout do top (ref #102 - ph8)
- testes de mutacao para layout e corte utf8 no top (ref #102 - ph7)
- implementar layout 80 colunas e corte utf8 no top (ref #102 - ph5)
- adicionar testes red de layout e padding no top (ref #102 - ph4)
- especificar layout responsivo e corte utf8 no top (ref #102 - ph3)
- integrar resolucao canonica de branch no start (closes #98)
- resolver branch canonica da forja no start (closes #98 - ph9)
- validar quality gate de resolucao de branch (ref #98 - ph8)
- testes de mutacao para resolucao de branch (ref #98 - ph7)
- implementar resolucao canonica de branch no start (ref #98 - ph5)
- adicionar teste red para branch canonica (ref #98 - ph4)
- incluir catalog.json no commit na banca (closes #97 - ph9)
- especificar resolucao canonica de branch no start (ref #98 - ph3)
- **ci:** incluir catalog.json no commit na banca (ref #97 - ph5)
- sobrescrever binario nightly generic package (closes #94 - ph9)
- validar quality gate de sobrescrita ci (ref #94 - ph8)
- testes de mutacao para sobrescrita no ci (ref #94 - ph6)
- adicionar delete previo de generic package (ref #94 - ph5)
- adicionar teste red para sobrescrita ci (ref #94 - ph4)
- especificar sobrescrita de pacote nightly (ref #94 - ph3)
- instruir comandos cccp nos hooks (closes #92 - ph9)
- validar quality gate de instrucoes (ref #92 - ph8)
- formatacao e eliminacao de clippy warnings (ref #92 - ph7)
- testes de mutacao para mensagens dos hooks (ref #92 - ph6)
- instruir cccp e avisos antibypass nos hooks (ref #92 - ph5)
- adicionar testes red instrucoes cccp (ref #92 - ph4)
- especificar instrucao cccp nos hooks (ref #92 - ph3)
- restaurar compilacao estatica musl (closes #93 - ph9)
- testes de mutacao para musl estatico (ref #93 - ph6)
- restaurar build musl no ci e config (ref #93 - ph5)
- adicionar teste red para musl amd64 (ref #93 - ph4)
- especificar musl estatico amd64 (ref #93 - ph3)
- **tests:** passar quality gate de env sync (ref #91 - ph8)
- **ci:** passar quality gate de no_proxy e testes (ref #90 - ph8)
- **ci:** escopar no_proxy no clippy e hermetizar teste (ref #90 - ph5)
- **ci:** passar quality gate de compilacao linux gnu (ref #89 - ph8)
- **ci:** compilar linux-amd64 com gnu.2.28 no workflow (ref #89 - ph5)
- **profile:** atualizar endpoint canonico da spec gost (closes #88)
- normalizar analise de erro de ai (closes #87 - ph9)
- normalizar analise de erro de conexao na camada ai (ref #87 - ph5)
- **ci:** injetar no_proxy no passo de testes da esteira (closes #86)
- sincronizar tracking branch no fetch (closes #85 - ph9)
- atualizar tracking branch no fetch de paridade (ref #85 - ph5)
- **tests:** padronizar branch main em remotos bare (closes #84)
- reconciliar teste cli para ci (closes #83 - ph9)
- reconciliar assercoes de ci em cli_test (ref #83 - ph5)
- reconciliar testes cli com subcomando ci (closes #82 - ph9)
- reconciliar assercoes cli com subcomando ci (ref #82 - ph5)
- ocultar espelhos na listagem de catalogo (closes #80 - ph9)
- **governance:** adicionar modulo governance.rs
- sincronizar gost e gostver no profile assemble (closes #53 - ph9)
- sincronizar gost e gostver durante assemble (ref #53 - ph5)
- ajustes no init, ff-merge e chores (ref #78 - ph5)
- calculo correto de checksum e versao canonica (ref #77 - ph5)
- permitir repo posicional ou flag no divan (closes #63 - ph9)
- isolar repositorios remotos e upstream (closes #66 - ph9)
- isolate upstream repositories from mutations (ref #66 - ph5)
- **hook:** permitir sufixo ph em tags closes (closes #71)
- **deps:** vendored-openssl no git2 para build musl (closes #62)
- **test:** atualizar assercao cli para divan de topo (closes #61)
- **ci:** usar imagem soberana gambi.2lp.in para cross (closes #59)
- **ci:** remover campo permissions do workflow (ref #58)
- **ci:** desvincular musl de teste e elevar stack (#56)
- **cli:** inject and display canonical version from VERSION (#158)
- **forges:** diferenciar forge de motor e detectar tildegit (ref #137)
- **profile:** add codeberg raw url fallback for base GOST SPEC.md

### Refactoring
- redirecionar duplicados ao gossnab (closes #199 - ph9)
- **cli:** redirecionar duplicados ao gossnab (ref #199 - ph5)
- depreciar cccp repo new ate v4 (closes #198 - ph9)
- **cli:** depreciar cccp repo new ate v4 (ref #198 - ph5)
- **profile:** preservar url no gost setup (ref #197 - ph6)
- purga de elementos obsoletos no cccp (closes #184 - ph9)
- desacoplar motor lua e delegar ao lunokhod (closes #170 - ph9)
- delegar catalogo e scaffolding ao gossnab (closes #169 - ph9)
- delegar forjas e tickets ao gossnab (closes #168 - ph9)
- purgar gerador de site banner (closes #167 - ph9)
- purgar cockpit web e matraca (closes #166 - ph9)
- relatorio ingles e busca deterministica (closes #160 - ph9)
- formatacao e quality gate aprovado (ref #160 - ph8)
- mutacao de sanitizacao de barras em urls (ref #160 - ph7)
- testes de mutacao de caminhos deterministas (ref #160 - ph6)
- relatorio ingles e busca deterministica (ref #160 - ph5)
- compactar menu de ajuda principal (closes #132 - ph9)
- organizar menu de ajuda por categorias (ref #132 - ph5)
- expurgar libgit2 e unificar no git cli (closes #156 - ph9)
- unificar operacoes git via cli nativo (ref #156 - ph5)
- tornar auditoria agnostica via lunokhod (closes #155 - ph9)
- delegar auditoria ao lunokhod (ref #155 - ph5)
- integrar engine lunokhod e branches ci (closes #146 - ph9)
- integrar engine lunokhod e branches ci (ref #146 - ph5)
- testes para integracao lunokhod e branch (ref #146 - ph4)
- especificar integracao da engine lunokhod (ref #146 - ph3)
- modularizar helpers de fqdn (ref #141 - ph6)
- parametrizar limites e lotes de sync (ref #140 - ph6)
- unificar identificador de jobs pulados (ref #139 - ph6)
- refatorar ordenacao e parsing de status (ref #138 - ph6)
- **ci:** formatar codigo e simplificar busca (ref #125 - ph6)
- **ci:** padronizar template e workflow (ref #124 - ph6)
- **ci:** padronizar layout da coluna de tempo (ref #123 - ph6)
- **ci:** padronizar prioridades de ordenacao (ref #122 - ph6)
- **ci:** padronizar normalizacao e estilos (ref #121 - ph6)
- **build:** solucao git2 sem openssl no changelog (ref #117 - ph6)
- **version:** polir clippy e scan de manifestos (ref #116 - ph6)
- **ci:** registrar solucao musl no changelog (ref #115 - ph6)
- **version:** polir formatacao e clippy (ref #114 - ph6)
- **cli:** registrar background sync no changelog (ref #112 - ph6)
- **cli:** registrar repo remoto divan no changelog (ref #109 - ph6)
- **ui:** registrar word wrap no changelog (ref #110 - ph6)
- **ui:** registrar solucao ampulheta no changelog (ref #113 - ph6)
- **cli:** solucao divan recovery no changelog (ref #111 - ph6)
- **ai:** registrar solucao no changelog (ref #108 - ph6)
- **build:** solucao musl nativo no changelog (ref #107 - ph6)
- **build:** atualizar changelog para musl estatico (ref #106 - ph6)
- **top:** refinar textos de ajuda e cli (ref #105 - ph6)
- saneamento de analise de erro de ai (ref #87 - ph6)
- formatacao de fetch e testes de push (ref #85 - ph6)
- formatacao e saneamento de testes cli (ref #83 - ph6)
- saneamento de assercoes de integridade cli (ref #82 - ph6)
- ordenacao idiomatica e formatacao de repo top (ref #81 - ph6)
- modularizacao de artefatos e ci (ref #76 - ph6)
- atualizar assercoes nos testes de catalogo (ref #80 - ph3)
- update catalog summaries and fix clippy warnings (ref #80)
- resolucao canonica de gemini token (ref #79 - ph6)
- canvas e truncamento no site banner (ref #75 - ph6)
- descontinuar auto-update interno (closes #57 - ph9)
- diretivas informativas sobre a jornaleira (ref #57 - ph6)
- descontinuar check_auto_update em startup (ref #57 - ph5)
- modularizar extratores de corpo de hook (ref #77 - ph6)
- docstring catalog add para git.2lp.in (ref #54 - ph6)
- clean up formatting on repo isolation (ref #66 - ph6)
- format and polish assemble dirty checks (ref #65 - ph6)
- format and polish git locks and push module (ref #64 - ph6)
- format and lint gost 2 0 audit checks (ref #70 - ph6)
- **ddtdd:** clean up hygiene toolchain resolution (ref #73 - ph6)
- **ddtdd:** clean up phase inference and formatting (ref #72 - ph6)
- **cli:** format and clean up version resolution logic (#158)
- **cli:** format and clean up consolidated cli codebase (#156)
- **cli:** consolidate commands into domains and slim help (#156)
- **catalog:** format code and clean up ci status formatting (#155)
- format and polish banca endpoints and gates (ref #156)
- **catalog:** formatacao dos testes de filtro (#129)
- **catalog:** formatacao e compatibilidade de testes (#127)
- **catalog:** ajustes de clippy no teste de remocao (#126)
- **tickets:** formatacao e conformidade com clippy (#148)
- **editor:** simplificar tipos de draft handler e formatar (#135)
- **ai:** formatacao e conformidade com clippy (#149)
- **editor:** ajustar iterador de linhas para clippy (#138)
- **catalog:** padronizar inicializacao de apelidos (#136)
- **editor:** formatar e otimizar motor de soft wrap (#139)
- **catalog:** padronizar formatacao da tabela do catalogo (#146)
- **hook:** padronizar formatacao do sync de VERSION (#147)
- **catalog:** padronizar formatacao do batch assemble (#145)
- **catalog:** padronizar formatacao do batch push (#128)
- **act:** otimizar parsing de needs e formatacao (#130)
- **act:** corrigir copia de Theme e formatacao (#144)
- **forges:** formatar codigo e adequar estilos clippy (ref #137)

### Documentation
- **profile:** documentar .gost/profile.toml como SSOT (ref #197 - ph3)
- **spec:** documentar status operacional consolidado (ref #178 - ph3)
- **audit:** especificar ingles e busca unica (ref #160 - ph3)
- **audit:** especificar metadados .rules/ e lunokhod (ref #159 - ph3)
- especificar arquitetura .rules/ e versions (ref #158 - ph3)
- especificar restauracao do alias act (ref #157 - ph3)
- especificar compactacao do menu de ajuda (ref #132 - ph3)
- especificar atalhos ocultos no nivel raiz (ref #131 - ph3)
- especificar flag force em comandos operacionais (ref #130 - ph3)
- especificar repasse de git args e tags no push (ref #137 - ph3)
- **config:** especificar config disable de rules (ref #144 - ph3)
- **assemble:** especificar assemble em cascata (ref #143 - ph3)
- **spec:** especificar runtime lua e primitivos gost (ref #142 - ph3)
- especificar normalizacao de esquemas de forge (ref #141 - ph3)
- especificar abertura instantanea e sync (ref #140 - ph3)
- especificar consolidacao e saneamento de ci (ref #139 - ph3)
- especificar sincronizacao de ci real no repo top (ref #138 - ph3)
- **ci:** especificar reconciliacao de running (ref #133 - ph3)
- **catalog:** especificar nome de forja na listagem (ref #127 - ph3)
- **ci:** especificar status consolidado e tempo (ref #126 - ph3)
- **ci:** especificar casamento de jobs CI/CD (ref #125 - ph3)
- **ci:** especificar cancel-in-progress (ref #124 - ph3)
- **build:** especificar git2 sem default-features (ref #117 - ph3)
- **spec:** especificar sincronizacao multi manifesto (ref #116 - ph3)
- **ci:** especificar sobreposicao de linker musl amd64 (ref #115 - ph3)
- **spec:** especificar sincronizacao de cargo toml (ref #114 - ph3)
- **cli:** especificar background sync no repo top (ref #112 - ph3)
- **cli:** especificar repo remoto no ticket divan (ref #109 - ph3)
- **ui:** especificar quebra por palavra no editor (ref #110 - ph3)
- **ui:** especificar caractere largura 1 no repo top (ref #113 - ph3)
- **cli:** retorno a edicao apos falha no divan (ref #111 - ph3)
- **ai:** precedencia de cccp_gemini_api_key (ref #108 - ph3)
- **build:** especificar compilacao musl sem musl-gcc (ref #107 - ph3)
- **build:** especificar compilacao estatica musl (ref #106 - ph3)
- **top:** especificar live sync, filtro e ordem (ref #105 - ph3)
- **ci:** especificar sync de catalogo (ref #97 - ph3)
- condensar readme para conformidade gost (closes #96 - ph9)
- validar quality gate de conformidade gost (ref #96 - ph8)
- testes de mutacao para readme gost (ref #96 - ph6)
- condensar readme para conformidade gost (ref #96 - ph5)
- adicionar teste red para limite de linhas (ref #96 - ph4)
- especificar condensacao do readme gost (ref #96 - ph3)
- **tests:** finalizar sync de env em testes (closes #91 - ph9)
- **ci:** finalizar escopo de no_proxy e testes (closes #90 - ph9)
- **ci:** finalizar suporte a linux-amd64 gnu (closes #89 - ph9)
- especificacao de erro de conexao na camada ai (ref #87 - ph3)
- especificacao de fetch de paridade no push (ref #85 - ph3)
- especificacao de reconciliacao de teste cli ci (ref #83 - ph3)
- especificacao de reconciliacao de teste cli ci (ref #82 - ph3)
- especificacao do subcomando repo top para ci (ref #81 - ph3)
- especificacao dos subcomandos de esteira ci (ref #76 - ph3)
- finalize documentation and changelog (closes #80)
- specify mirror filtering in repo and catalog list (ref #80)
- especificacao de precedencia gemini token (ref #79 - ph3)
- especificacao do gerador de site banner (ref #75 - ph3)
- especificacao de governanca epic e inbox (ref #74 - ph3)
- especificacao de assemble de gost e gostver (ref #53 - ph3)
- especificacao de gplv3, ci, ff-merge e chores (ref #78 - ph3)
- descontinuar auto-update em favor de jornaleira (ref #57 - ph3)
- especificacao de correcao de checksum dos hooks (ref #77 - ph3)
- especificar migracao para forja git.2lp.in (ref #54 - ph3)
- especificar autocompletion dinamico e instalador (ref #68 - ph3)
- especificar subcomando cccp prompt para shell (ref #67 - ph3)
- especificar repo posicional e flag no divan (ref #63 - ph3)
- spec 69 url canonica host e apelidos (ref #69 - ph3)
- spec 66 isolar repositorios upstream (ref #66 - ph3)
- spec 65 assemble seletivo e trava dirty (ref #65 - ph3)
- spec 64 travas git e paridade push (ref #64 - ph3)
- specify gost 2 0 audit and ddtdd rules (ref #70 - ph3)
- **spec:** specify mutate and hygiene commands (ref #73 - ph3)
- **spec:** specify ddtdd lifecycle subcommands (ref #72 - ph3)
- **changelog:** registrar integracao com libgit2 (closes #60)
- **spec:** especificar integracao com libgit2 e ssl (#60)
- **changelog:** registrar alias tickets e divan (closes #52)
- **spec:** especificar parsing de repo e options em tickets divan (#52)
- **spec:** documentar remocao de permissions no ci (#58)
- **changelog:** document canonical version display (closes #158)
- **spec:** add specification for canonical version display (#158)
- **changelog:** document domain-driven cli consolidation (closes #156)
- **spec:** add specification for cli domain consolidation (#156)
- **changelog:** add notes for catalog ci status ui (closes #155)
- **spec:** add specification for catalog ci status ui (#155)
- **changelog:** add release notes for ci status sync (closes #154)
- **spec:** add specification for ci pipeline status sync (#154)
- **changelog:** add notes for banca updater channels (closes #157)
- **spec:** add specification for banca updater channels (#157)
- finalize changelog for banca and pre-tag gate (closes #156)
- specify esteira compilation and banca distribution (ref #156)
- **changelog:** add release notes for catalog ticket sync (closes #151)
- **spec:** add specification for catalog ticket sync (#151)
- **spec:** add catalog remove clean dir spec (#152)
- **changelog:** filtros dirty e unpushed no catalogo (closes #129)
- **specs:** especificacao de filtros dirty e unpushed (#129)
- **changelog:** sincronizacao de tickets do catalogo (closes #127)
- **specs:** especificacao para update-tickets do catalogo (#127)
- **changelog:** remocao de itens do catalogo (closes #126)
- **specs:** contrato de remocao de repositorios do catalogo (#126)
- **changelog:** suporte a comentarios em tickets (closes #148)
- **specs:** contrato de comentarios em tickets no cli e divan (#148)
- **changelog:** salvamento manual de rascunhos no divan (closes #135)
- **release:** especificar contratos para cccp tag e changelog (#150)
- **specs:** contrato do salvamento de rascunhos no divan (#135)
- **changelog:** suporte a instancia local de IA (closes #149)
- **specs:** contrato do provedor local de IA no divan (#149)
- **changelog:** cursor pos-comentario no editor (closes #131)
- **specs:** contrato do cursor no editor do divan (#131)
- **changelog:** registrar fechamento do ticket #132 (closes #132)
- **spec:** adicionar especificacao do ticket #132 (#132)
- **changelog:** registrar fechamento do ticket #134 (closes #134)
- **spec:** adicionar especificacao do ticket #134 (#134)
- **changelog:** registrar fechamento do ticket #138 (closes #138)
- **spec:** adicionar especificacao do ticket #138
- **changelog:** registrar apelidos no catalogo (closes #136)
- **specs:** adicionar especificacao de apelidos no catalogo (#136)
- **changelog:** registrar soft wrap no cccp editor (closes #139)
- **specs:** adicionar especificacao de soft wrap no editor (#139)
- **changelog:** registrar coluna gost no catalogo (closes #146)
- **specs:** adicionar especificacao da coluna gost no catalogo (#146)
- **changelog:** registrar fechamento do ticket #147 (closes #147)
- **specs:** adicionar especificacao do sync de VERSION (#147)
- **changelog:** registrar fechamento do ticket #145 (closes #145)
- **specs:** adicionar especificacao do batch gost assemble (#145)
- **changelog:** registrar fechamento do ticket #128 (closes #128)
- **catalog:** adicionar especificacao para push em lote (#128)
- **changelog:** registrar isolamento de cache de tickets (closes #140)
- **tickets:** especificar cache no repositorio alvo (#140)
- **changelog:** registrar isolamento de jobs de teste (closes #130)
- **act:** adicionar especificacao para isolamento de jobs (#130)
- **changelog:** registrar auto-pause do runner (closes #144)
- **act:** adicionar especificacao para pausa do runner (#144)
- **tickets:** sincronizar tickets abertos apos fechamento de #137
- **forges:** documentar conclusao do ciclo dd-tdd (closes #137)
- **forges:** spec para diferenciacao de forge e motor (ref #137)
- **hooks:** update documentation and close issue (closes #141)
- **hooks:** specify hook versioning and safe auto-update (ref #141)
- **profile:** finalize cascading assemble integration (closes #143)
- **profile:** document profile assemble specification (ref #143)
- **profile:** complete profile set integration (closes #142)
- **profile:** document cccp profile set specification (ref #142)

### Testing
- **cli:** testes red de redirecionamento ao gossnab (ref #199 - ph4)
- **cli:** testes red para cccp repo new (ref #198 - ph4)
- **profile:** testes red de .gost/profile.toml (ref #197 - ph4)
- **status:** validar mutacao de repositorio limpo (ref #178 - ph7)
- **status:** validar falha de StatusDetails (ref #178 - ph4)
- **ci:** alinhar assercoes de compilacao musl (ref #165 - ph5)
- **audit:** testar relatorio e busca canonica (ref #160 - ph4)
- **audit:** validar mutantes de .rules/ e precedencia (ref #159 - ph7)
- **audit:** testar profile.toml em read_gostver (ref #159 - ph4)
- validar mutantes de catalogo e profile (ref #158 - ph7)
- adicionar testes para .rules/ e catalogo (ref #158 - ph4)
- validar mutante de alias act (ref #157 - ph7)
- assercoes para alias act no ci (ref #157 - ph4)
- validar mutante de help detalhado (ref #132 - ph7)
- red test de organizacao categorica de comandos (ref #132 - ph4)
- validar mutantes de help contextual de divan (ref #131 - ph7)
- red test de ocultacao de atalho raiz divan (ref #131 - ph4)
- validar mutantes de cli e paridade com force (ref #130 - ph7)
- red test de bypass com flag force no push (ref #130 - ph4)
- validar mutante de encerramento em push limpo (ref #137 - ph7)
- red test de repasse de git args no push (ref #137 - ph4)
- adicionar mutantes para git cli nativo (ref #156 - ph7)
- adicionar red test para expurgo de git2 (ref #156 - ph4)
- adicionar mutantes para auditoria agnostica (ref #155 - ph7)
- testar auditoria agnostica via lunokhod (ref #155 - ph4)
- adicionar mutantes para fallback raw (ref #154 - ph7)
- testar fallback raw forgejo (ref #154 - ph4)
- testar higienizacao de termos no assemble (ref #153 - ph4)
- testar dependencia canonica do lunokhod (ref #152 - ph4)
- testar laudo com cabecalhos em ingles (ref #151 - ph4)
- **config:** adicionar testes de mutacao em disable (ref #144 - ph7)
- **config:** adicionar teste para disable rules (ref #144 - ph4)
- **assemble:** adicionar testes de mutacao no assemble (ref #143 - ph7)
- **assemble:** adicionar teste para assemble de rules (ref #143 - ph4)
- **lua:** adicionar testes de mutacao em rules lua (ref #142 - ph7)
- **lua:** adicionar teste para execucao de rules lua (ref #142 - ph4)
- adicionar testes de mutacao para fqdn e portas (ref #141 - ph7)
- reproduzir falhas de esquema em catalog metadata (ref #141 - ph4)
- cobrir mutacoes de alvos prioritarios (ref #140 - ph7)
- adicionar teste falho para alvos prioritarios (ref #140 - ph4)
- cobrir mutacoes de estado de ci e saneamento (ref #139 - ph7)
- adicionar testes falhos para saneamento de ci (ref #139 - ph4)
- testes de mutacao para ci e ordem recente (ref #138 - ph7)
- testes falhos para ci e ordem recente (ref #138 - ph4)
- **ci:** cobrir mutacoes de reconciliacao de running (ref #133 - ph7)
- **ci:** testar reconciliacao de running fantasma (ref #133 - ph4)
- **catalog:** cobrir mutacoes de nome de forja e host (ref #127 - ph7)
- **catalog:** testar nome de forja real no catalogo (ref #127 - ph4)
- **ci:** cobrir mutacoes de parsing de status e dedup (ref #126 - ph7)
- **ci:** testar status consolidado e tempo na fila (ref #126 - ph4)
- **ci:** validar quality gate nativo (ref #125 - ph8)
- **ci:** adicionar testes de mutacao CI/CD (ref #125 - ph7)
- **ci:** teste red formatacao de tempo resiliente (ref #125 - ph4)
- **ci:** validar quality gate nativo (ref #124 - ph8)
- **ci:** adicionar teste de mutacao (ref #124 - ph7)
- **ci:** adicionar teste red cancel-in-progress (ref #124 - ph4)
- **ci:** testes de mutacao de parsing iso e tempo (ref #123 - ph7)
- **ci:** adicionar teste de calculo de tempo (ref #123 - ph4)
- **ci:** testes de mutacao de priorizacao running (ref #122 - ph7)
- **ci:** adicionar teste de priorizacao running (ref #122 - ph4)
- **ci:** testes de mutacao de normalizacao e ciano (ref #121 - ph7)
- **ci:** adicionar teste de normalizacao e ciano (ref #121 - ph4)
- **build:** testes de mutacao para git2 sem openssl (ref #117 - ph7)
- **build:** asserir git2 sem default-features (ref #117 - ph4)
- **version:** testes de mutacao monorepo e deps (ref #116 - ph7)
- **version:** testes de sincronizacao multi manifesto (ref #116 - ph4)
- **ci:** testes mutacao para linker musl amd64 no ci (ref #115 - ph7)
- **ci:** asserir sobreposicao de linker musl no ci (ref #115 - ph4)
- **version:** testes de mutacao e preservacao de deps (ref #114 - ph7)
- **version:** testes de sincronizacao de cargo toml (ref #114 - ph4)
- **cli:** testes mutacao para spinner e convergencia (ref #112 - ph7)
- **cli:** teste falho para spinner e convergencia (ref #112 - ph4)
- **cli:** testes mutacao para divan sem git local (ref #109 - ph7)
- **cli:** teste falho para divan sem git local (ref #109 - ph4)
- **ui:** testes mutacao para quebra por palavra (ref #110 - ph7)
- **ui:** teste falho para quebra por palavra no editor (ref #110 - ph4)
- **ui:** testes mutacao para largura de caractere (ref #113 - ph7)
- **ui:** teste falho para simbolo largura 1 (ref #113 - ph4)
- **cli:** testes mutacao para divan recovery (ref #111 - ph7)
- **cli:** teste falho para recuperacao no divan (ref #111 - ph4)
- **ai:** testes de mutacao para precedencia em config (ref #108 - ph7)
- **ai:** teste falho para precedencia em config (ref #108 - ph4)
- **build:** testes mutacao para smoke test e musl-gcc (ref #107 - ph7)
- **build:** assercoes musl sem musl-gcc e smoke test (ref #107 - ph4)
- **build:** testes de mutacao para link-arg e readelf (ref #106 - ph7)
- **build:** validar enlace estatico link-arg=-static (ref #106 - ph4)
- **top:** testes de mutacao para job id e tea config (ref #105 - ph7)
- **top:** testes red para live sync, filtro e ordem (ref #105 - ph4)
- **ci:** adicionar teste de mutacao para catalog (ref #97 - ph7)
- **ci:** adicionar teste de rotacao de catalogo (ref #97 - ph4)
- **ci:** contrato de no_proxy no clippy (ref #90 - ph4)
- **ci:** contrato de compilacao linux gnu (ref #89 - ph4)
- mutacao de diagnostico de conexao de ai (ref #87 - ph7)
- contrato de erro para host inalcancavel de ai (ref #87 - ph4)
- mutacao de fetch e fallback com remote invalido (ref #85 - ph7)
- contrato de atualizacao de tracking branch (ref #85 - ph4)
- mutacao de validacao de subcomando ci em cli_test (ref #83 - ph7)
- contrato de reconciliacao de teste cli ci (ref #83 - ph4)
- mutacao de subcomandos ci e rejeicao de invalidos (ref #82 - ph7)
- contrato de reconciliacao de teste cli ci (ref #82 - ph4)
- mutacao de parsing navegacao e limites em repo top (ref #81 - ph7)
- contrato de subcomando repo top para ci (ref #81 - ph4)
- mutacao de validacoes e erros na esteira ci (ref #76 - ph7)
- contrato de subcomandos de esteira ci (ref #76 - ph4)
- eliminate surviving mutants in mirror filtering (ref #80)
- add failing tests for mirror filtering in repo list (ref #80)
- mutacao de fallbacks de gemini token (ref #79 - ph7)
- contrato de precedencia de gemini token (ref #79 - ph4)
- mutacao e bordas no site banner (ref #75 - ph7)
- contrato do gerador de site banner (ref #75 - ph4)
- mutacao de validacoes e erros em epic e inbox (ref #74 - ph6)
- contrato de governanca epic e inbox (ref #74 - ph4)
- mutacao de batch assemble e falha parcial (ref #53 - ph6)
- contrato de assemble de gost e gostver (ref #53 - ph4)
- mutacao para eliminar runs-on native (ref #78 - ph7)
- mutacao de chores e features sem ticket (ref #78 - ph6)
- contrato de gplv3, ci ubuntu-latest e gost 2.0 (ref #78 - ph4)
- mutacao de variaveis de ambiente em auto-update (ref #57 - ph7)
- contrato de descontinuacao de check_auto_update (ref #57 - ph4)
- mutacao e preservacao de comentarios no checksum (ref #77 - ph7)
- contrato de versao e integridade dos hooks (ref #77 - ph4)
- mutacao de sufixo git e host maiusculo (ref #54 - ph7)
- adicionar testes red para forja padrao git.2lp.in (ref #54 - ph4)
- mutacao de zsh e catalogo vazio em completion (ref #68 - ph6)
- adicionar testes red para instalador completion (ref #68 - ph4)
- adicionar casos de mutacao bash zsh e status (ref #67 - ph6)
- adicionar testes red para subcomando cccp prompt (ref #67 - ph4)
- adicionar testes de mutacao e borda no divan (ref #63 - ph6)
- adicionar testes red para repo e contexto no divan (ref #63 - ph4)
- add mutation boundary tests for host parsing (ref #69 - ph6)
- add failing tests for canonical url and aliases (ref #69 - ph4)
- add mutation tests for upstream alias isolation (ref #66 - ph7)
- add failing tests for upstream repo isolation (ref #66 - ph4)
- add mutation tests for assemble idempotency (ref #65 - ph7)
- add failing tests for repo assemble dirty guard (ref #65 - ph4)
- add mutation boundary tests for parity and locks (ref #64 - ph7)
- add failing tests for git locks and parity (ref #64 - ph4)
- add mutation boundary tests for gost 2 0 audit (ref #70 - ph7)
- add failing tests for gost 2 0 audit (ref #70 - ph4)
- **ddtdd:** eliminate mutants on toolchain resolution (ref #73 - ph7)
- **ddtdd:** add failing tests for hygiene and mutate (ref #73 - ph4)
- **ddtdd:** eliminate mutants on phase deduction (ref #72 - ph7)
- **ddtdd:** add failing tests for ddtdd lifecycle (ref #72 - ph4)
- **mutation:** validar bordas e repositorio vazio no git2 (#60)
- **git:** adicionar teste para integracao com libgit2 (#60)
- **mutation:** adicionar testes de borda para resolucao de repo (#52)
- **cli:** adicionar testes red para alias tickets e cccp divan (#52)
- **mutation:** validar sensibilidade de permissions no ci (ref #58)
- **ci:** adicionar teste red para remocao de permissions (ref #58)
- **forges:** isolar variaveis de ambiente em teste (#56)
- **cli:** add mutation tests for canonical version resolution (#158)
- **cli:** add red tests for canonical version display (#158)
- **cli:** add mutation tests for domain consolidation (#156)
- **cli:** add red tests for domain consolidation and cleanup (#156)
- **catalog:** add mutation tests for ci status ui and filters (#155)
- **catalog:** add red test for ci status in catalog ui (#155)
- **catalog:** add ci_status to test_catalog_entry_serialization (#154)
- **ci:** add mutation tests for ci status sync resilience (#154)
- **ci:** add red test for ci pipeline status model and forge (#154)
- **cli:** align update unit test assertion with optional channel
- **updater:** add mutation tests for channel resolution (#157)
- **updater:** add red test for banca endpoints and channels (#157)
- fortify distribution urls and pre-push bypass (ref #156)
- add failing test for banca endpoints in update module (ref #156)
- **catalog:** add mutation tests for ticket sync resilience (#151)
- **catalog:** add red test for ticket count sync via api (#151)
- **catalog:** add failing red tests for clean dir remove (#152)
- **catalog:** adicionar testes de merge e mutacao de filtros (#129)
- **catalog:** adicionar testes para filtros dirty e unpushed (#129)
- **catalog:** adicionar testes de borda para update-tickets (#127)
- **catalog:** adicionar testes para update-tickets (#127)
- **catalog:** adicionar teste de remocao case-insensitive (#126)
- **catalog:** testes falhos para remocao de repositorios (#126)
- **tickets:** testes de mutacao e borda para comentarios (#148)
- **tickets:** testes falhos para suporte a comentarios (#148)
- **release:** adicionar testes red para cccp tag e changelog (#150)
- **draft:** testes de mutacao e borda para rascunhos (#135)
- **draft:** testes falhos para rascunhos manuais no divan (#135)
- **ai:** sincronizar assercoes de provider local em ai_test (#149)
- **ai:** testes de mutacao e borda para provedor local (#149)
- **ai:** teste falho para provedor local de IA (#149)
- **editor:** testes de mutacao e borda para cursor no prompt (#131)
- **editor:** teste falho para posicionamento de cursor (#131)
- **editor:** adicionar casos de mutacao no toggle de wrap (#132)
- **editor:** adicionar testes de alternancia do soft wrap (#132)
- **checkpoint:** adicionar testes de mutacao e borda (#134)
- **checkpoint:** adicionar testes de estado e sessao (#134)
- **editor:** adicionar casos de borda e mutacao de tickets (#138)
- **editor:** adicionar testes de revisao e submissao de tickets (#138)
- **catalog:** adicionar testes de mutacao para aliases (#136)
- **catalog:** adicionar teste red para gerenciamento de aliases (#136)
- **editor:** adicionar testes de mutacao para soft wrap (#139)
- **editor:** adicionar teste red para soft wrap no editor (#139)
- **catalog:** adicionar testes de mutacao para coluna gost (#146)
- **catalog:** adicionar teste red para coluna gost no catalogo (#146)
- **hook:** adicionar testes de mutacao para pre-commit e merge (#147)
- **hook:** adicionar testes red para pre-commit e merge sync (#147)
- **catalog:** adicionar testes de mutacao para batch assemble (#145)
- **catalog:** adicionar teste red para batch gost assemble (#145)
- **catalog:** adicionar testes de mutacao para batch push (#128)
- **catalog:** adicionar teste de batch push (fase red) (#128)
- **tickets:** adicionar testes para override e paths (#140)
- **tickets:** adicionar teste para cache em repo alvo (fase red) (#140)
- **act:** adicionar testes de mutacao para needs e edge cases (#130)
- **act:** adicionar teste para isolar jobs de teste (fase red) (#130)
- **act:** adicionar teste de degradacao para falha no docker (#144)
- **act:** adicionar teste para RunnerPauseGuard (fase red) (#144)
- **serve:** aumentar resiliencia de conexao no teste de servidor
- **forges:** isolar variaveis de ambiente nos testes de token
- **forges:** mutacoes para protocolos e tokens (ref #137)
- **forges:** adicionar testes para tildegit e motor (ref #137)
- **git:** relax timeout threshold for dockerized act environment
- **hooks:** strengthen assertions against version mutation (ref #141)
- **hooks:** add Red tests for template versioning (ref #141)
- **profile:** add tests for assemble and CUSTOM.md (ref #143)
- **profile:** add tests for cccp profile set (ref #142)

### Maintenance
- elevar padrao Lilya para 2.3.0 (closes #200 - ph9)
- **profile:** elevar padrao Lilya para 2.3.0 (ref #200 - ph5)
- **profile:** aplicar cargo fmt (ref #197 - ph8)
- sincronizar Cargo.lock, .gost e .gitignore (closes #195 - ph9)
- atualizar perfil lilya para 2.2.0 (closes #194 - ph9)
- migracao para gost 3 e perfil lilya 2.1 (closes #177 - ph9)
- quality gate aprovado para upgrade do cccp (ref #177 - ph8)
- testes de mutacao de governanca e upgrade (ref #177 - ph7)
- bloqueio de recriacao de gostver e assemble (ref #177 - ph6)
- upgrade para lilya 2.1 e purga do gostver (ref #177 - ph5)
- teste falho de migracao para gost 3 e lilya 2.1 (ref #177 - ph4)
- especificacao de upgrade para gost 3 (ref #177 - ph3)
- **ci:** formatar assercoes em ci_pipeline_test (ref #165 - ph8)
- **audit:** formatacao e quality gate aprovados (ref #159 - ph8)
- formatacao e quality gate aprovados (ref #158 - ph8)
- formatacao e changelog aprovados (ref #157 - ph8)
- formatacao e quality gate aprovado (ref #132 - ph8)
- formatacao e quality gate aprovado (ref #131 - ph8)
- formatacao e quality gate aprovado (ref #130 - ph8)
- formatacao e quality gate aprovado (ref #137 - ph8)
- formatacao e quality gate aprovado (ref #156 - ph8)
- formatacao e quality gate aprovado (ref #155 - ph8)
- formatar codigo conforme rustfmt (ref #154 - ph8)
- formatar teste de mutacao (ref #152 - ph6)
- registrar ticket 104 no cache local
- registrar tickets 102 e 103 no cache local
- sincronizar tickets.md apos conclusao dos ciclos
- **version:** sincronizar VERSION para 3.2.0-dev.450+20261029.aaa01e0
- **version:** sincronizar VERSION para 3.2.0-dev.447+20261029.d5c724c
- **version:** sincronizar VERSION para 3.2.0-dev.442+20261029.5e26ff8
- **version:** sincronizar VERSION para 3.2.0-dev.437+20261029.73655c8
- **version:** sincronizar VERSION para 3.2.0-dev.435+20261029.fb4237a
- **version:** sincronizar VERSION para 3.2.0-dev.428+20261029.7ce35d6
- **version:** sincronizar VERSION para 3.2.0-dev.426+20261029.e75247d
- **version:** sincronizar VERSION para 3.2.0-dev.418+20261029.74adc88
- **version:** sincronizar VERSION para 3.2.0-dev.356+20261028.65e7631
- **version:** sincronizar VERSION para 3.2.0-dev.349+20261027.dd83b8b
- formatacao e aprovacao no quality gate (ref #77 - ph8)
- **version:** sincronizar VERSION para 3.2.0-dev.341+20261027.248d257
- formatacao e aprovacao no quality gate (ref #54 - ph8)
- **version:** sincronizar VERSION para 3.2.0-dev.333+20261027.9895df7
- **version:** sincronizar VERSION para 3.2.0-dev.327+20261027.6c64862
- pass quality gate on prompt formatting and lints (ref #67 - ph7)
- **version:** sincronizar VERSION para 3.2.0-dev.320+20261027.7a1e900
- pass quality gate on divan repo context (ref #63 - ph7)
- **version:** sincronizar VERSION para 3.2.0-dev.313+20261027.270d2b7
- pass quality gate on catalog metadata tests (ref #69 - ph7)
- **version:** sincronizar VERSION para 3.2.0-dev.306+20261027.c7b2e5d
- **version:** sincronizar VERSION para 3.2.0-dev.299+20261027.cb516f5
- pass quality gate on assemble tests (ref #65 - ph8)
- **version:** sincronizar VERSION para 3.2.0-dev.291+20261027.e77ba91
- **version:** sincronizar VERSION para 3.2.0-dev.284+20261027.eae6556
- pass quality gate checks on audit and cli (ref #70 - ph8)
- **version:** sincronizar VERSION para 3.2.0-dev.276+20261027.6d9237c
- **version:** sincronizar VERSION para 3.2.0-dev.269+20261027.1425b03
- **version:** sincronizar VERSION para 3.2.0-dev.262+20261027.8348777
- **version:** sincronizar VERSION para 3.2.0-dev.260+20261026.6db085c
- **version:** sincronizar VERSION para 3.2.0-dev.258+20261026.01efa58
- **version:** sincronizar VERSION para 3.2.0-dev.255+20261026.c449732
- **merge:** mesclar feat/60-libgit2-ssl (closes #60)
- **version:** sincronizar VERSION para 3.2.0-dev.248+20261026.bbce312
- **git:** formatar modulo git e testes via cargo fmt (#60)
- **test:** formatar codigo conforme cargo fmt (#52)
- re-trigger pipeline no runner limpo
- **version:** sincronizar VERSION para 3.2.0-dev.240+20261025.2fa4626
- **version:** sincronizar VERSION para 3.2.0-dev.238+20261024.d1cfe10
- **changelog:** registrar remocao de permissions (closes #58)
- **version:** sincronizar VERSION para 3.2.0-dev.232+20261023.2c89afa
- **workflow:** sanitizar base_ver para versao canonica SemVer
- **banca:** migrar esteira hermetica e build multiarch (#55)
- **version:** sincronizar VERSION para 3.2.0-dev.227+20261020.50fb04f
- **version:** sincronizar VERSION para 3.2.0-dev.220+20261020.1163143
- **tickets:** sync open issues after closing #155
- **version:** sincronizar VERSION para 3.2.0-dev.212+20261020.64f39ca
- **tickets:** sync tickets cache post-merge (#154)
- **version:** sincronizar VERSION para 3.2.0-dev.204+20261020.399bc7b
- **tickets:** sync tickets cache post-merge (#157)
- **version:** sincronizar VERSION para 3.2.0-dev.196+20261020.2564994
- **version:** sincronizar VERSION para 3.2.0-dev.189+20261019.e3be1d3
- format test assertions (ref #156)
- **tickets:** sync tickets cache post-merge (#151)
- **version:** sincronizar VERSION para 3.2.0-dev.180+20261019.7f8219f
- **tickets:** sync active tickets state
- **version:** sincronizar VERSION para 3.2.0-dev.173+20261019.9127bce
- **version:** sincronizar VERSION para 3.2.0-dev.169+20261019.f143dca
- **gost:** align with GOST v1.4.0 and lumen profile
- **version:** sincronizar VERSION para 3.2.0-dev.167+20261015.48d703f
- **version:** sincronizar VERSION para 3.2.0-dev.160+20261015.ae566c8
- **version:** sincronizar VERSION para 3.2.0-dev.153+20261015.e4bec9a
- **catalog:** formatar testes de remocao (#126)
- **version:** sincronizar VERSION para 3.2.0-dev.145+20261015.692c56b
- integrar feat/150-canonical-tag-changelog na main (#150)
- **version:** sincronizar VERSION para 3.2.0-dev.134+20261014.5e5381a
- **version:** sincronizar VERSION para 3.2.0-dev.127+20261014.d9cb42e
- **version:** sincronizar VERSION para 3.2.0-dev.119+20261014.7d3aee5
- **editor:** formatacao do teste de cursor no editor (#131)
- **tickets:** sincronizar tickets locais (#132)
- **checkpoint:** formatar testes de mutacao com rustfmt (#134)
- **checkpoint:** formatar codigo conforme rustfmt (#134)
- **editor:** formatar codigo conforme rustfmt (#138)
- **catalog:** formatar despacho de comandos em main.rs (#136)
- **catalog:** formatar quebra final em catalog_test (#146)
- **hook:** formatar tests/hook_runner_test.rs (#147)
- **catalog:** formatar tests/catalog_test.rs (#145)
- **catalog:** formatar tests/catalog_test.rs (#128)
- **tickets:** aplicar formatacao em src/tickets.rs (#140)
- **gost:** sincronizar especificacao rust em .gost/languages (#144)
- **forges:** formatar assercoes de testes com cargo fmt (ref #137)
- **profile:** format code with cargo fmt
- **gost:** align with Kollontai implementation profile
- **gost:** update GOST specification alignment to v1.4.0
- **gost:** align audit rules, test assertion, and canonical footer

## [Unreleased]

### Padrão Lilya 2.3.0
- **profile:** atualizar `DEFAULT_PROFILE_VERSION` de `2.2.0` para `2.3.0` após publicação das normas GOST `3.1.0`, Kollontai `2.3.0` e Lilya `2.3.0` (closes #200)

### Redirecionamento de Comandos Duplicados para o Gossnab (#199)
- **cli,migration:** substituir `cccp ticket`, `cccp forge`, `cccp divan` e subcomandos de catálogo do `cccp repo` (`add`, `add-new`, `list`, `top`, `alias`, `push`, `rm`, `update-tickets`) por falha rápida redirecionando aos equivalentes em `gossnab` até a v4.0.0, preservando `cccp repo assemble` como Maestro local (closes #199)

### Depreciação de cccp repo new/init até v4.0.0
- **cli,newrepo:** substituir a engine legada GOST v2 de `cccp repo new`/`init` por falha imediata (`fail-fast`) instruindo o comando equivalente em `gossnab new`, com remoção definitiva prevista para `cccp v4.0.0` (closes #198)

### Adoção de .gost/profile.toml como SSOT GOST v3
- **profile,audit:** adotar `.gost/profile.toml` como SSOT declarativa no `assemble`, `profile get/set/upgrade`, `gost setup` e `read_gostver`, eliminando `GOSTVER` e `.rules/` (closes #197)

### Remoção de Injeção em composer.json e Migração de CI para Generic Packages
- **newrepo,test:** completar scaffolding pós-Gossnab em `cmd_newrepo` e alinhar `repo_assemble_test` e `repo_upgrade_governance_test` ao GOST v3 (closes #191)
- **test:** hermetizar `language_cascade_assemble_spec` contra dependência de rede na CI (closes #190)
- **test:** alinhar `ci_pipeline_test` com delegação ao Kombinat via Generic Packages (closes #189)
- **semver,ci:** cessar injeção automática de `version` em `composer.json` e delegar entrega do cccp via Generic Packages da Gambi para o Kombinat (closes #188)

### Correção do Parser de GOSTVER com Espaços
- **audit:** tolerar espacos ao redor do operador = no parser de GOSTVER e atualizar KOLLONTAI-018 (closes #187)

### Correção de Fallback de Linguagem no read_gostver
- **audit:** normalizar fallback de linguagem para None no read_gostver (closes #186)
  - Padroniza o retorno de linguagem para "None" quando vazia ou "none", eliminando assimetria com outros campos no relatório de auditoria e testes.

### Resolução em Cascata de Linguagens e Absorção no GOST.md
- **gost:** resolucao em cascata de linguagens e montagem no gost.md (closes #183)
  - Resolve especificações de linguagem a partir da hierarquia de perfis (Lilya -> Kollontai).
  - Embutir especificações técnicas completas de stacks dentro de `.gost/GOST.md`.
  - Cessada criação redundante de `.rules/`, `.gost/languages/`, `.gost/rules.json` e `.gost/PROFILE.md`.

### Painel Operacional Consolidado em cccp status
- **status:** consolidar estado operacional do repositorio e eliminar comandos git manuais (closes #178)

### Migração de Governança para GOST v3.0.0 e Perfil Lilya v2.1.0
- **Adoção do Padrão Canônico e Purga de Manifestos Legados (`.rules/profile.toml`, `src/profile.rs`)**:
  - Migra repositório cccp para a Metanorma GOST v3.0.0 e Perfil Operacional Lilya v2.1.0 via `cccp upgrade 2.1.0`.
  - Purgado manifesto legado `GOSTVER` e bloqueada a sua recriação em rotinas de assemble do livro de regras `.gost/GOST.md`.
  - Gerados e sincronizados `.gost/UPGRADE.md`, `.rules/profile.toml` e `.gost/metadata.json`.
  - Ajustadas políticas e documentações alcançando 100% de conformidade com auditoria estrita `cccp check --strict`. (closes #177)


### Resolução Linear de Upgrade com valid_since e replaces
- **Resolução Determinística de Migrações de Perfil (`src/profile.rs`, `src/cli.rs`)**:
  - Implementa algoritmo linear de resolução de upgrade de perfis a partir de `UPGRADE.md` com frontmatter YAML (`valid_since`, `replaces`).
  - Aplica princípio constitucional de Fail-Fast estrito: aborta com erro imediato se a versão instalada for inferior ao piso `valid_since`.
  - Reúne e sintetiza relatório consolidado de quebras de contrato em `.gost/UPGRADE.md` na raiz do repositório alvo.
  - Oferece suporte a `--dry-run` para prévia do plano de migração e disponibiliza atalho canônico de 1º nível `cccp upgrade`. (closes #176)


### Inicialização e Aceleração com Sccache na CI
- **Ativação e Telemetria do Sccache (`.forgejo/workflows/ci.yml`)**:
  - Restaura o uso do `sccache` como wrapper acelerador de compilação em `gost-ci-cross`.
  - Inicializa explicitamente o daemon (`sccache --start-server`), cria o diretório de cache `/root/.cache/sccache` e emite relatório de telemetria e cache hits com `sccache --show-stats`. (closes #172)

### Desacoplamento do Motor Lua e Delegação ao Lunokhod
- **Auditoria Normativa e Remoção de C Vendored (`src/lua_rules.rs`, `Cargo.toml`)**:
  - Remove dependências diretas de `mlua` e da crate `lunokhod`, tornando o binário do CCCP 100% Rust estático puro.
  - Delega avaliação de regras em `rules.toml` para o processo CLI `lunokhod check --json`.
  - Garante resiliência e degradação graciosa caso o motor externo não esteja no PATH. (closes #170)


### Delegação de Catálogo e Scaffolding ao Gossnab
- **Desacoplamento de Ecossistema (`src/newrepo.rs`, `src/cli.rs`)**:
  - Delega provisionamento de repositórios (`new`) e gerenciamento de catálogo (`repo`) ao `gossnab`.
  - Mantém fallback local resiliente preservando a experiência da CLI. (closes #169)

### Delegação de Gestão de Forjas e Tickets ao Gossnab
- **Desacoplamento e Resiliência no Merge (`src/tickets.rs`, `src/cli.rs`)**:
  - Desacopla o fechamento de tickets durante o `cccp merge`, tornando a operação autônoma e offline-friendly via commit tag `(closes #ID)`.
  - Atualiza anotações dos comandos `ticket` e `forge` delegando a autoridade de forjas ao `gossnab`. (closes #168)

### Purgatório de Gerador de Site Banner
- **Desacoplamento de Artefatos Gráficos (`src/cli.rs`, `src/main.rs`, `src/ci_pipeline.rs`)**:
  - Elimina o gerador de banners Open Graph PNG (`src/site_banner.rs`) e o subcomando `cccp site banner`.
  - Remove gancho implícito de renderização de preview gráfico no deploy de documentação (`deploy_site`). (closes #167)

### Purgatório de Cockpit Web e Matraca
- **Simplificação e Desacoplamento da CLI (`src/cli.rs`, `src/main.rs`, `src/lib.rs`)**:
  - Elimina completamente o servidor web embutido `cockpit` e a fila FIFO `matraca` (`spool`).
  - Remove código morto associado em `src/web.rs`, `src/matraca.rs` e suítes de testes (`tests/web_test.rs`, `tests/matraca_test.rs`).
  - Introduz lock determinístico de variáveis de ambiente em `tests/config_test.rs`. (closes #166)

### Unificação da Compilação Estática Musl com Cargo Zigbuild
- **Pipeline de Release Multiarch (`.forgejo/workflows/ci.yml`)**:
  - Unifica a compilação de `x86_64-unknown-linux-musl` sob `cargo zigbuild`, eliminando conflitos de símbolos LFS glibc em dependências C e viabilizando o deploy na Banca. (closes #165)

### Padronização de Comandos no Singular e Purgatório de Aliases
- **Consistência Semântica na CLI (`src/cli.rs`, `tests/divan_cli_test.rs`)**:
  - Padroniza todos os comandos estritamente no singular (`cccp ticket`), expurgando aliases ambíguos no plural (`tickets`).
  - Isola credenciais e mitiga vazamento de variáveis globais de ambiente nos testes de configuração e IA.
  - Sincroniza compilação em cascata com `.rules/` e catálogo de versões. (closes #164)

### Atualização do Motor Lunokhod e Metadados `.rules/`
- **Execução Declarativa e Resolução de Metadados (`src/audit.rs`, `src/profile.rs`, `Cargo.lock`)**:
  - Atualiza o motor `lunokhod` para versão com suporte prioritário a `.rules/RULES.toml`, `.rules/rules.toml` e primitivo `gost.git_remotes()`.
  - Enriquece `read_gostver` para extrair perfil e versão de `.rules/profile.toml` sob ausência de arquivo legado `GOSTVER`.
  - Gera tanto `RULES.toml` quanto o alias `rules.toml` em `assemble_rules_specs` para máxima robustez de ferramentas. (closes #159)

### Migração da Arquitetura de Normas para `.rules/` e Catálogo de Versões
- **Padrão Universal e Agnóstico de Normas (`src/profile.rs`, `src/audit.rs`, `src/lua_rules.rs`, `src/main.rs`)**:
  - Migra a persistência e compilação de especificações e regras para o diretório `.rules/`, encapsulando a configuração em `profile.toml` (`url`, `version`) e gerando estritamente os artefatos compilados `RULES.md` e `RULES.toml`.
  - Implementa resolução automática de versão estável a partir do catálogo `{url}/versions.json` e suporte determinístico a endpoints versionados.
  - Elimina a geração de arquivos legados redundantes (`rules.json`, `PROFILE.md`) e expurga acoplamentos estáticos com nomes de normas específicas. (closes #158)

### Restauração do Alias `act` para Subcomando `ci`
- **Retrocompatibilidade de Invocação de Esteira Local (`src/cli.rs`, `tests/cli_domains_consolidation_test.rs`)**:
  - Restaura anotação `#[command(alias = "act")]` na variante `Ci(CiArgs)` do enum `Commands`, garantindo paridade total para invocações de esteira e sanando regressão na suíte de testes de consolidação de CLI. (closes #157)

### Compactação e Organização do Menu de Ajuda Principal
- **Agrupamento e Descrições Sucintas no Root Help (`src/cli.rs`)**:
  - Configura `ROOT_HELP_TEMPLATE` na definição do comando raiz `Cli`, agrupando visualmente os comandos disponíveis por contexto operacional (`Ciclo DD-TDD`, `Operações Git & Esteira`, `Gestão de Repositórios & Catálogo`, `Ferramental & Utilitários`).
  - Reduz as descrições na listagem principal a uma única linha clara e objetiva, mantendo intactas as documentações aprofundadas e flags contextuais nos menus de ajuda individuais dos subcomandos. (closes #132)

### Atalhos Ocultos no Nível Raiz para Subcomandos
- **Ocultação de Atalho Raiz `cccp divan` (`src/cli.rs`)**:
  - Configura o atalho de nível raiz `Divan` com `hide = true`, impedindo a poluição visual do menu principal `cccp --help`.
  - Documenta explicitamente a disponibilidade do atalho rápido na ajuda contextual do comando pai (`cccp ticket --help`). (closes #131)

### Suporte Universal à Flag `--force` nos Comandos Operacionais
- **Flag `--force` e `-f` no Envio Remoto (`src/cli.rs`, `src/push.rs`, `tests/git_locks_push_test.rs`)**:
  - Adiciona suporte explícito a `--force` / `-f` no comando `cccp push`, completando a paridade de bypass com `commit`, `merge`, `hook`, `sync` e `check`.
  - Permite contornar verificações prévias de divergência no tracking branch emitindo aviso visual de advertência e repassando `--force` ao git push sob a guarda do Maestro. (closes #130)

### Repasse de Git Args e Envio de Tags no Push
- **Encaminhamento de Argumentos Explícitos e Envio de Release Tags (`src/push.rs`, `src/main.rs`, `tests/git_locks_push_test.rs`)**:
  - Permite o encaminhamento de argumentos explícitos (`git_args`, ex.: `origin v1.0.0` ou `--tags`) para o `git push` sob a guarda do Maestro mesmo quando a branch estiver em paridade com o upstream remoto (`ahead == 0`).
  - Alinha as instruções pós-release tag emitidas pelo comando `cccp tag` para recomendar `cccp push` em substituição ao comando manual direto bloqueado pelo pre-push. (closes #137)

### Expurgar libgit2 e Unificar no Git CLI Nativo
- **Unificação no Git CLI e Remoção da C-ABI (`src/git.rs`, `src/ci_pipeline.rs`, `Cargo.toml`, `tests/git_native_cli_test.rs`)**:
  - Elimina a dependência da crate `git2` e da biblioteca C `libgit2`, removendo compilação de código C e fragilidades de linkagem estática com musl e multi-arquitetura.
  - Reimplementa o módulo de inspeção `GitRepo` através de chamadas estruturadas ao binário `git` do sistema (`rev-parse`, `log`, `status --porcelain`, `tag --list`), unificando leitura e escrita sob o mesmo motor confiável e respeitando integralmente as configurações locais do usuário.
  - Reimplementa a criação de commits de páginas em `ci_pipeline` via encanamento nativo (`write-tree`, `commit-tree`, `update-ref`) com índice isolado. (closes #156)

### Auditoria Agnóstica e Desacoplamento via Motor Lunokhod
- **Auditoria 100% Declarativa e Agnóstica (`src/audit.rs`, `tests/audit_test.rs`, `tests/audit_gost2_test.rs`)**:
  - Elimina todas as verificações estáticas hardcoded em Rust (`GOST-01..28`), convertendo o maestro `cccp` em um executor 100% neutro e agnóstico de regras de negócio.
  - Delega a totalidade da avaliação de conformidade para o motor `lunokhod` executando regras declarativas a partir de `rules.toml` / `.gost/rules.toml`.
  - Emite falha explícita (`NO-RULES-FOUND`) na ausência de catálogo de regras declarativas, assegurando que nenhum repositório seja auditado sem especificações explícitas. (closes #155)

### Fallback Raw Forgejo na Resolução de Regras Declarativas
- **Fallback Canônico para CDN Fria e CI (`src/profile.rs`, `tests/assemble_rules_cascade_test.rs`)**:
  - Implementa resolução resiliente de URLs de regras declarativas (`get_rules_candidate_urls` e `fetch_rules_from_urls`) com fallback automático para os endpoints raw do Forgejo, assegurando montagem hermética mesmo sob CDN fria ou em ambientes isolados de CI. (closes #154)

### Higienização de Termos Imperialistas no Assemble de Perfis
- **Purga de Jargões em Perfis Compilados (`src/profile.rs`, `tests/assemble_rules_cascade_test.rs`)**:
  - Implementa `sanitize_prohibited_terms` no pipeline de montagem de especificações `assemble_gost_specs`, expurgando termos imperialistas proibidos (como 'soberan...') de qualquer camada ou cache remoto. (closes #153)

### Consumo Canônico de Lunokhod e Expurgo de Dependência Local
- **Consumo via Registry Gambi e Correção de CI (`Cargo.toml`, `.forgejo/workflows/ci.yml`, `tests/lunokhod_integration_test.rs`)**:
  - Migra dependência `lunokhod` para consumo a partir do registro `gambi` (`https://gambi.2lp.in/api/packages/lumen/cargo/`), eliminando dependência por caminho local em conformidade com `KOLLONTAI-016`.
  - Configura o registro `gambi` na esteira de CI do Forgejo e expurga terminologia imperialista. (closes #152)

### Suporte a Cabeçalhos Universais no Laudo da Fase 9
- **Resolução de Laudos com Cabeçalhos em Inglês (`src/ddtdd.rs`, `src/cli.rs`, `tests/ddtdd_lifecycle_test.rs`)**:
  - Atualiza `validate_resolution_report` para suportar cabeçalhos universais `[Summary]:`, `[Solution]:`, `[Validation]:` mantendo compatibilidade com as formas em português.
  - Atualiza template interativo e ajuda do CLI `cccp close`. (closes #151)

### Integração do Escopo post-build e Reconhecimento de APP_TYPE
- **Auditoria Pós-Compilação e Arquétipos de Aplicação (`src/audit.rs`, `src/cli.rs`, `src/main.rs`, `tests/lua_rules_test.rs`)**:
  - Implementa flag `--scope` em `cccp check` permitindo avaliar regras sob o escopo canônico `post-build`.
  - Adiciona parser canônico de `APP_TYPE` no `GOSTVER` com fallback seguro para `binary` ou `manifesto`. (closes #150)

### Filtragem de Regras por Escopo Canônico
- **Separação de Escopos na Execução de Regras (`src/lua_rules.rs`, `src/hook_runner.rs`, `tests/lua_rules_test.rs`)**:
  - Implementa `evaluate_lua_rules_for_scope` restringindo a execução de `cccp check` ao escopo `project`.
  - Integra a avaliação de regras com escopo `commit-msg` diretamente na interceptação do hook `commit-msg`. (closes #149)


### Suporte a Ciclos Short e Chore no DD-TDD
- **Inferência e Validação de Ciclos (`src/ddtdd.rs`, `tests/ddtdd_lifecycle_test.rs`)**:
  - Implementa `infer_next_phase_for_kind` permitindo avanço direto de `ph3` para `ph8` em ciclos curtos (`docs`, `style`).
  - Suporta ciclo administrativo simplificado para `chore`, `ci` e `build` permitindo commits com `ref #ID` sem exigir fases intermediárias.
  - Elimina recomendação de criação de arquivos efêmeros em `docs/specs/`. (closes #148)


### Fixação do Snapshot OpenAPI e Modelos de Integração com Gossnab
- **Modelos de Integração Gossnab e Fail-Fast (`src/external/gossnab.rs`, `docs/external/gossnab.yaml`, `tests/external_contracts_test.rs`)**:
  - Adiciona o snapshot OpenAPI canônico de integração em `docs/external/gossnab.yaml`.
  - Implementa modelos fortemente tipados com `#[serde(deny_unknown_fields)]` para respostas de atualização, fila e catálogo do Gossnab, prevenindo drift de API. (closes #147)


### Integração da Engine Lunokhod e Suporte a Novas Branches
- **Delegação da Avaliação de Regras para Lunokhod (`src/lua_rules.rs`, `src/ddtdd.rs`, `Cargo.toml`)**:
  - Integra o crate dedicado `lunokhod` para a execução isolada de scripts Lua e primitivos `gost.*`.
  - Expande a inferência de branches no ciclo DD-TDD para reconhecer prefixos `ci/`, `build/` e `style/`. (closes #146)

### Fallback SemVer em Repositórios Vazios sem Commits
- **Suporte a Cálculo de Versão Inicial no Dia Zero (`src/semver_calc.rs`, `src/git.rs`, `src/hook_runner.rs`)**:
  - Evita falha `empty identifier segment in build metadata` em repositórios recém-inicializados atribuindo fallback seguro `0000000` quando não houver commits. (closes #145)

### Rule Disabling Ergonomics and Disabled Rules Support
- **Gestão de Regras Dispensadas e Status Skip (`src/audit.rs`, `src/lua_rules.rs`, `src/cli.rs`, `src/main.rs`, `tests/config_disable_test.rs`)**:
  - **Subcomandos CLI**: `cccp config disable <REGRAS...>` e `cccp config enable <REGRAS...>` para manipulação idempotente de `DISABLED_RULES` em `.gost/config`.
  - **Exibição de Status [SKIP]**: Regras dispensadas são avaliadas com `CheckStatus::Skip` e badge colorida no relatório sem computar como falhas.
  - **Flag Universal --force com Justificativa**: Exige justificativa formal obrigatória (`--reason`) para waivers de auditoria. (closes #144)

### Cascading Rules Assembly and Local Override
- **Assemble em Cascata de rules.toml (`src/profile.rs`, `tests/assemble_rules_cascade_test.rs`)**:
  - **Suporte a inherits_from.base_url**: Extrai o caminho canônico a montante da Metanorma GOST e GOSPLAN.
  - **Compilação de .gost/rules.toml**: Mescla recursivamente as regras das camadas Fundamental, Estratégica, Tática e Operacional.
  - **Sobreposição Local Máxima**: Mescla regras de `custom-rules.toml` da raiz do repositório no manifesto compilado `.gost/rules.toml`.
  - **Purga Terminológica**: Substitui referências imperialistas nos comentários gerados pelo assemble. (closes #143)

### Embedded Lua Rules Runtime and gost Library Primitives
- **Runtime Lua Embutido e Primitivos gost (`src/lua_rules.rs`, `src/audit.rs`, `tests/lua_rules_test.rs`)**:
  - **Execução Declarativa de Regras**: Capacita `cccp check` a executar validações declarativas expressas em `rules.toml` utilizando a engine segura `mlua`.
  - **Biblioteca gost.***: Injeta o namespace canônico com primitivos de sistema de arquivos, git e parsers (`gost.file_exists`, `gost.is_dir`, `gost.read_file`, `gost.count_lines`, `gost.list_files`, `gost.git_branch`, `gost.git_commits`, `gost.parse_toml`, `gost.parse_json`).
  - **I18n e Interpolação**: Mapeia códigos de erro e interpola dicionários de parâmetros a partir dos catálogos de tradução (`locales/<lang>.toml`). (closes #142)

### Mirroring Live Queue States (running, waiting, blocked) and Composite Runner Job Matching
- **Espelhamento Fiel das Filas e Casamento de Jobs de Runners (`src/catalog.rs`, `src/forges.rs`, `src/repo_top.rs`, `tests/catalog_ci_ui_test.rs`, `tests/repo_top_test.rs`)**:
  - **Diferenciação Granular de Estados**: Substitui o rótulo genérico `~ pending` pelos estados reais da interface web das forjas: `~ running`, `~ waiting`, `~ blocked` e `~ pending` (todos com ícone amarelo mono-largura ASCII).
  - **Casamento de Contextos Compostos (`pipeline_matches_job_name`)**: Normaliza e cruza nomes compostos de status de commits do Forgejo/GitHub Actions (no padrão `"<Workflow> / <Job Name> (<event>)"`) com nomes puros retornados pelos runners (`"<Job Name>"`), eliminando duplicações artificiais de pipelines.
  - **Precedência Estrita de Fila Ativa**: Garante que jobs em fila (`waiting`, `running`, `blocked`) tenham precedência sobre falhas de execuções anteriores, exibindo e categorizando repositórios como em fila em vez de falhados. (closes #120)

### Consolidated Live Runner Jobs Monitoring and Elimination of Status Flapping in repo top
- **Monitoramento Consolidado de CI e Fim da Redundância (`src/repo_top.rs`, `tests/repo_top_test.rs`)**:
  - **Eliminação de Varredura e Fetch Cego**: Substitui o polling sequencial de `git fetch` e requisições individuais a `/commits/main/statuses` em todos os repositórios por consulta consolidada e instantânea a `/api/v1/user/actions/runners/jobs`.
  - **Fim do Flapping de Estados**: Impõe precedência estrita dos jobs ativos dos runners sobre status históricos de commits via `apply_repo_ci_update`, impedindo que pipelines em execução sofram degradação indevida para falhas passadas.
  - **Convergência Imediata e Estável**: Assegura alcance instantâneo de convergência (< 200 ms) e previne concorrência de sincronizações, iniciando a contagem do intervalo apenas após a conclusão. (closes #119)

### Terminal Height Budgeting and Flicker-Free Redraw in repo top
- **Cálculo de Altura e Redesenho Sem Flickering (`src/repo_top.rs`, `tests/repo_top_layout_test.rs`)**:
  - **Orçamento de Linhas Fixas**: Define `FIXED_NON_DATA_ROWS = 5` cobrindo cabeçalho de convergência, títulos de colunas, separadores superior e inferior e barra de atalhos, alocando linhas de repositórios estritamente dentro da altura do terminal e evitando scroll acidental que ocultava o cabeçalho superior.
  - **Redesenho In-Place Livre de Cintilação**: Elimina a limpeza total de tela (`Clear(All)`) a cada tick de 100 ms no loop interativo, reposicionando o cursor em `(0, 0)` e limpando apenas eventuais linhas residuais inferiores com `\x1b[J`, garantindo atualização atômica e estável da interface. (closes #118)

### Disable git2 Default Features to Eliminate OpenSSL in Musl Builds
- **Desativação de Recursos de Rede C no git2 (`Cargo.toml`, `tests/ci_pipeline_test.rs`)**:
  - **Eliminação de Dependências C de Transporte**: Configura `git2 = { version = "0.20", default-features = false }`, removendo completamente os crates `openssl-sys` e `libssh2-sys` da árvore de compilação.
  - **Resolução de Linkagem Musl**: Elimina erros de símbolos indefinidos (`fopen64`) e incompatibilidades de TLS/CRT em ambientes musl, preservando integralmente todas as operações de manipulação local de repositório, commits e objetos via `git2`. (closes #117)

### Multi-Language Manifest Synchronization (Cargo, package.json and composer.json)
- **Sincronização Unificada de Manifestos Multi-Linguagem (`src/semver_calc.rs`, `src/hook_runner.rs`, `src/release.rs`, `tests/multi_manifest_sync_test.rs`)**:
  - **Varredura Recursiva e Monorepos**: Escaneia todo o repositório em busca de manifestos (`Cargo.toml`, `package.json`, `composer.json`), ignorando pastas de compilação e dependências (`target/`, `node_modules/`, `vendor/`, etc.).
  - **Node/Bun e Composer**: Sincroniza a chave `version` no `package.json` e garante a presença e atualização do campo `version` no `composer.json`, injetando-o caso esteja ausente. (closes #116)

### Override Musl AMD64 Linker to Prevent SIGSEGV in CD Container
- **Sobreposição de Linker Musl AMD64 (`.forgejo/workflows/ci.yml`, `tests/ci_pipeline_test.rs`)**:
  - **Eliminação de Conflito de CRT por Linker Global**: Define explicitamente `CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER = "x86_64-linux-gnu-gcc"` na etapa de compilação multiarch do pipeline de CD, neutralizando a variável de ambiente global da imagem Docker (`musl-gcc`) e prevenindo falhas de segmentação (*SIGSEGV* código 139) na execução do binário estático. (closes #115)

### Automatic Synchronization of Cargo.toml with VERSION
- **Sincronização Automática de Manifestos Cargo (`src/semver_calc.rs`, `src/hook_runner.rs`, `src/release.rs`, `tests/cargo_toml_sync_test.rs`)**:
  - **Sincronização em Mono-Pacotes e Workspaces**: Atualiza automaticamente a chave `version = "..."` em manifestos `Cargo.toml` (sob `[package]`, `[workspace.package]` e nos crates membros declarados em `members = [...]`) sempre que o arquivo `VERSION` é recalculado ou atualizado.
  - **Inclusão Automática no Stage**: Adiciona os arquivos `Cargo.toml` modificados ao stage do Git (`git add`) conjuntamente com o `VERSION` durante o hook de pre-commit, reconciliação pós-merge e criação de tags de release, assegurando que binários e o macro `env!("CARGO_PKG_VERSION")` sempre reflitam a versão real. (closes #114)

### Background Repository Sync and Convergence Status in repo top
- **Sincronização em Segundo Plano e Indicador de Convergência (`src/repo_top.rs`, `tests/repo_top_test.rs`)**:
  - **Thread Não-Bloqueante de I/O Remoto**: Dispara a sincronização de referências de tracking git e consulta periódica à API da forja em segundo plano via `mpsc`, mantendo a TUI responsiva a comandos e navegação interativa sem travamentos.
  - **Spinner e Badge de Convergência no Cabeçalho**: Exibe um spinner discreto animado durante checagens ativas de I/O e um indicador visual de convergência (`✓ convergente`) quando todos os repositórios monitorados estiverem com o estado atualizado. (closes #112)


### Support for Remote Repo Option and Positional Arguments in Ticket Divan
- **Desacoplamento de Git Local no Divan (`src/main.rs`, `tests/ticket_divan_remote_test.rs`)**:
  - **Execução Fora de Repositório Git**: Permite que o comando `cccp ticket divan` aceite a opção `-r` / `--repo <owner/repo>` ou argumento posicional indicando o repositório de destino sem exigir que o diretório atual de execução seja um repositório Git local.
  - **Validação Antecipada de Alvo**: Diante de execução fora de um repositório Git sem a especificação de um repositório alvo (nem por flags, nem por argumentos posicionais ou seleção de catálogo), emite mensagem de erro clara orientando o operador a utilizar `--repo <owner/repo>`. (closes #109)


### Word-Wrap Support in Integrated Text Editor
- **Quebra de Linha por Limites de Palavras no Editor (`src/editor.rs`, `tests/editor_test.rs`)**:
  - **Eliminação de Truncamento Abrupto de Palavras**: Substitui a quebra puramente por caracteres no modo `soft_wrap` por detecção de limites de palavras (word-wrap), preservando termos inteiros na linha subsequente e melhorando a legibilidade na edição de tickets e mensagens de commit.
  - **Tratamento Gracioso de Palavras Longas**: Palavras que excedem sozinhas a largura total da tela (`cols`) continuam sofrendo quebra particionada segura sem travamentos ou ciclos infinitos. (closes #110)


### Single-Width Monospace Symbol for Pending CI in repo top
- **Substituição da Ampulheta por Caractere de Largura 1 (`src/catalog.rs`, `tests/catalog_ci_ui_test.rs`)**:
  - **Eliminação de Desalinhamento Tabular**: Substitui o emoji de ampulheta `⏳` (de largura visual dupla em terminais modernos) pelo caractere ASCII padrão `~`, garantindo que o status `~ pending` ocupe exatamente 9 colunas e previna o deslocamento indesejado de colunas subsequentes no `cccp repo top` e bordas verticais no `cccp catalog list`.
  - **Padronização Visual**: Unifica os marcadores de pipelines pendentes ou em execução no catálogo expandido (`--ci-details`) para o símbolo monospaçado de largura 1 (`~`). (closes #113)


### Divan Editor Recovery Loop on AI Triage or Forge Creation Failure
- **Recuperação e Retorno ao Editor Interativo no Divan (`src/main.rs`, `src/editor.rs`, `tests/divan_recovery_test.rs`)**:
  - **Preservação de Prompt em Falha de IA**: Diante de erros na chamada à API Gemini, Ollama ou LocalAI durante o `cccp ticket divan`, oferece opção para reabrir o editor interativo preenchido com o texto digitado anteriormente, impedindo perda de dados ou cancelamento abrupto.
  - **Prevenção de Envio Cego na Forja**: Na falha de publicação de issues, prioriza o reenvio/revisão no editor (`[r] Retry in editor`) por padrão, bloqueando tentativas automáticas ou descartes silenciosos sem confirmação do operador. (closes #111)


### Precedence of CCCP_GEMINI_API_KEY in Configuration Files
- **Resolução e Precedência de Credenciais Gemini em Arquivos de Configuração (`src/config.rs`, `src/ai.rs`, `tests/ai_gemini_token_test.rs`)**:
  - **Precedência Normativa em Dotfiles**: Harmoniza o parsing de arquivos `.env`, `~/.env` e `.cccprc` para respeitar a ordem de prioridade definida no Ticket #79, garantindo que `CCCP_GEMINI_TOKEN` e `CCCP_GEMINI_API_KEY` tenham precedência sobre chaves genéricas como `GEMINI_API_KEY` e `GOOGLE_API_KEY`.
  - **Proteção contra Sobrescrita por Variáveis de Ambiente Genéricas**: Impede que uma variável genérica `GEMINI_API_KEY` presente no ambiente do sistema operacional sobreponha credenciais específicas do CCCP configuradas em arquivos dotfiles. (closes #108)


### Native Musl AMD64 Compilation Without musl-gcc and zigbuild
- **Compilação Estática Nativa para x86_64-unknown-linux-musl (`.cargo/config.toml`, `.forgejo/workflows/ci.yml`, `tests/ci_pipeline_test.rs`)**:
  - **Eliminação de Conflito de CRT**: Remove `CC_x86_64_unknown_linux_musl = "musl-gcc"` de `.cargo/config.toml` e substitui o uso de `cargo zigbuild` por `cargo build` padrão nativo para AMD64 Linux, prevenindo duplicação de inicialização de CRT e falhas de segmentação (SIGSEGV código 139).
  - **Validação de Fumaça em CI**: Adiciona execução determinística de `cccp --version` no executável gerado antes do empacotamento e publicação nos pacotes genéricos do Forgejo. (closes #107)

### Static Musl Compilation Without Dynamic Interpreter
- **Compilação Estática Pura para Alvos Musl (`.cargo/config.toml`, `.forgejo/workflows/ci.yml`, `tests/ci_pipeline_test.rs`)**:
  - **Injeção de `link-arg=-static`**: Configura `-C link-arg=-static` em conjunto com `-C target-feature=+crt-static` para alvos `x86_64-unknown-linux-musl` e `aarch64-unknown-linux-musl`, eliminando o cabeçalho dinâmico `INTERP` gerado por `cargo zigbuild`.
  - **Validação de Hermeticidade**: Adiciona asserção determinística via `readelf -l` no workflow de CI para bloquear a publicação de binários com dependência de `ld-musl`. (closes #106)


### Canonical Forgejo Endpoint for GOST Spec Resolution
- **Atualização de Endpoints Canônicos da Especificação GOST (`src/profile.rs`, `src/newrepo.rs`)**:
  - **Priorização do Domínio Gambi**: Atualiza a resolução remota de `SPEC.md` e recursos da norma GOST para priorizar o domínio canônico ativo `https://gambi.2lp.in/lumen/gost/`, mantendo fallbacks secundários e eliminando falhas de resolução DNS durante a montagem de perfis em containers de CI. (closes #88)


### Case-Insensitive Network and Proxy Error Handling in AI Layer
- **Normalização de Erros de Conexão e Proxy na Camada AI (`src/ai.rs`, `tests/ai_test.rs`, `.forgejo/workflows/ci.yml`)**:
  - **Tratamento Case-Insensitive**: Converte mensagens de erro de rede para minúsculas antes de verificar recusas de conexão, cobrindo `CONNECT proxy failed`, `connection refused` e códigos de erro de gateway.
  - **Consistência Multiprovedor**: Aplica o mesmo padrão de diagnóstico amigável para Ollama (`triage_ollama`) e servidores locais compatíveis (`triage_local`).
  - **Bypass de Proxy no CI**: Injeta `no_proxy`/`NO_PROXY` para `localhost,127.0.0.1,::1` no job de testes de integração da esteira.
  - **Testes de Contrato e Mutação**: Valida comportamento contra hosts inalcançáveis garantindo diagnósticos orientados à ação (`ollama serve`). (closes #87, closes #86)



### Explicit Remote Tracking Branch Sync in Parity Fetch
- **Atualização Explícita de Tracking Branch Remoto no Fetch (`src/push.rs`, `tests/git_locks_push_test.rs`)**:
  - **Sincronização com Refspec Canônica**: Utiliza refspec explícita (`+refs/heads/<branch>:refs/remotes/<remote>/<branch>`) no fetch silencioso de paridade com fallback gracioso, garantindo atualização do tracking branch em todas as versões do Git (incluindo Git 2.39 em containers Debian/CI).
  - **Rastreabilidade e Resolução de Divergência**: Assegura cálculo determinístico em `HEAD...<upstream>` para avanço por fast-forward e detecção de histórico divergente.
  - **Cobertura Contratual e de Mutação**: Adiciona testes contratuais e asserções de tratamento gracioso de remotos inválidos. (closes #85)



### Canonical Branch Initialization for Bare Remotes in Push Lock Tests
- **Padronização da Branch Main em Remotos Bare de Teste (`tests/git_locks_push_test.rs`)**:
  - **Inicialização Determinística de Branch**: Define explicitamente a branch padrão `main` na inicialização de repositórios remotos bare (`git init --bare -b main`), eliminando falhas intermitentes em ambientes de CI onde `init.defaultBranch` não está pré-configurado.
  - **Clonagem e Push Explícitos**: Garante que clones peer e comandos de push referenciem a branch `main` de ponta a ponta com asserções estritas de sucesso de execução. (closes #84)


### Complete Reconciliation of CLI Tests with CI Subcommands
- **Reconciliação Completa de Testes da CLI (`tests/cli_test.rs`)**:
  - **Eliminação de Asserção Obsoleta**: Substitui o teste legado `test_ci_command_removed` por validação abrangente de opções e subcomandos de `cccp ci` (`status`, `run`, `log`, `publish-artifacts`, `deploy-site`).
  - **Testes de Mutação**: Adiciona `test_mutation_ci_subcommands_reject_invalid` assegurando rejeição estrita de subcomandos e opções desconhecidos.
  - **Desbloqueio da Esteira e Banca**: Corrige a quebra do CI no Forgejo, destravando a execução do job `deploy-banca` e a distribuição contínua de binários multiarch.
  - **Publicação de Binário Nightly no Forgejo**: Adiciona etapa de publicação direta do binário Linux x86_64 compilado no registro de Generic Packages do Forgejo, viabilizando consumo imediato pelas imagens de CI. (closes #83)



### Reconciliation of CLI Consolidation Tests with CI Subcommand
- **Reconciliação de Testes de Consolidação da CLI (`tests/cli_domains_consolidation_test.rs`)**:
  - **Ajuste de Asserções para Subcomando Canônico**: Remove asserções obsoletas que rejeitavam `cccp ci` e proibiam sua exibição no help, refletindo sua reintrodução canônica pelo ticket #76.
  - **Validação de Subcomandos de Esteira**: Adiciona testes de contrato e mutação para `cccp ci status`, `cccp ci publish-artifacts`, `cccp ci deploy-site` e alias `cccp act`. (closes #82)



### Interactive Real-Time CI Monitoring with Repo Top
- **Subcomando `cccp repo top` para Monitoramento Interativo de CI (`src/repo_top.rs`, `src/cli.rs`)**:
  - **Interface TUI em Tempo Real**: Monitor interativo no estilo `top` para acompanhar o estado das esteiras de CI de todos os repositórios do catálogo/workspace.
  - **Filtros e Ordenação Dinâmicos**: Suporte a filtros de estado de CI (`all`, `ok`, `fail`, `queued`, `no-queue`) e critérios de ordenação configuráveis (`process`, `status`, `name`).
  - **Controles por Teclado e Atualização Periódica**: Navegação responsiva com atalhos de controle (`Ctrl+H` para ajuda, `Ctrl+F` para filtros, `Ctrl+S` para ordenação, `Ctrl+R` para recarregamento manual e `Ctrl+Q` para sair), dimensionamento pela altura do terminal e auto-refresh a cada 10 segundos. (closes #81)



### CI Pipeline Subcommands for Artifacts Publishing and Site Deployment
- **Subcomandos de Esteira CI (`publish-artifacts` e `deploy-site`) (`src/ci_pipeline.rs`, `src/cli.rs`)**:
  - **Subcomando `cccp ci publish-artifacts`**: Empacotamento e despacho determinístico de binários e manifestos para o Cloudflare R2 / Banca (`banca.2lp.in`), gerando árvore e manifesto com somas de verificação SHA-256.
  - **Subcomando `cccp ci deploy-site`**: Empacotamento da vitrine estática e publicação atômica em worktree órfã stateless `pages` para espelhos secundários sem inflação de histórico.
  - **Integração na CLI**: Expostos como subcomandos de esteira hermética sob `cccp ci` (com suporte a `--dry-run`, `--dist-dir`, `--site-dir` e `--banca-url`) e alias `cccp act`. (closes #76)



### Mirror Repository Filtering in Catalog and Repo Listing
- **Ocultação de Repositórios Espelho (`src/catalog.rs`, `src/cli.rs`)**:
  - **Omissão por Padrão**: O comando `cccp repo list` (e `cccp catalog list`) filtra e oculta automaticamente repositórios espelhos (`is_mirror = true`) da saída tabular do Gosplan.
  - **Flag `--include-mirrors` (alias `--mirrors`)**: Permite ao usuário exibir explicitamente espelhos secundários quando necessário.
  - **Detecção de Espelhos no Catálogo e Forjas**: Suporta `is_mirror` e `mirror` em `catalog.json` e reconhece repositórios espelhados em consultas de metadados das forjas remotas. (closes #80)


### Isolated Gemini Credentials and Token Precedence
- **Precedência de Variáveis de Ambiente do Gemini (`src/ai.rs`, `src/config.rs`)**:
  - **Isolamento de Credenciais**: Adiciona suporte prioritário a `CCCP_GEMINI_TOKEN` e `CCCP_GEMINI_API_KEY` para isolar cotas de acesso a modelos de IA dedicados ao CCCP sem colidir com variáveis globais do sistema.
  - **Ordem Canônica e DRY**: Estabelece `GEMINI_ENV_KEYS` e `resolve_gemini_env_key()` garantindo a cadeia sequencial: `CCCP_GEMINI_TOKEN`/`API_KEY` > `GEMINI_TOKEN`/`API_KEY` > `GOOGLE_API_KEY`.
  - **Diagnóstico Transparente**: Atualiza mensagens de ajuda em `check_access()` e `triage_gemini()` recomendando `CCCP_GEMINI_TOKEN`. (closes #79)

### Deterministic Site Open Graph Banner Generator
- **Gerador Determinístico de Banner Open Graph (`cccp site banner`, `src/site_banner.rs`)**:
  - **Subcomando `cccp site banner`**: Gera o banner Open Graph (`site/assets/og_preview.png`) em resolução padrão de 1200x630 com Safe Zone 4:3 centralizada, respeitando GOST-20, GOST-26 e Kollontai 2.0.
  - **Extração Automática de Metadados**: Lê título, slogan e paleta de cores a partir de `.gost/metadata.json` ou `README.md`, com suporte a overrides via flags de CLI (`--title`, `--tagline`, `--output`).
  - **Motor PNG e Tipografia Determinísticos**: Renderizador puro em Rust com matriz bitmap 8x8 e codificador RGB PNG RFC 2083 sem dependências externas de imagem. (closes #75)

### Persistent Epic Branches and Border Quarantine Governance
- **Governança de Branches Épicas e Quarentena de Contribuições (`src/governance.rs`, `src/cli.rs`)**:
  - **Subcomando `cccp epic`**: Permite gerenciar o ciclo de vida de branches persistentes de integração multi-ticket (`epic/<slug>`), suportando `start`, `list` e `finish` com validação de working tree limpa e integração na base.
  - **Subcomando `cccp inbox`**: Provê comandos para listar (`list`), inspecionar diff e histórico (`review`) e integrar (`accept`) contribuições externas recebidas no namespace de quarentena `refs/heads/inbox/*`.
  - **Proteção Remota GOST-25**: A aceitação de contribuições configura e garante automaticamente `pushurl = no_push` nos espelhos secundários públicos (`codeberg`, `github`), impedindo vazamento ou push não homologado. (closes #74)


### Profile Assemble GOST Specification and GOSTVER Synchronization
- **Sincronização de GOST e GOSTVER no Profile Assemble (`src/profile.rs`, `src/catalog.rs`)**:
  - **Atualização Canônica do GOSTVER**: O comando `profile assemble` (individual e batch) atualiza a versão GOST para a versão canônica ativa (`2.0.0`) no `GOSTVER` e manifesto `.gost/metadata.json`.
  - **Sincronização Abrangente de Recursos**: Durante o assemble, sincroniza regras e especificações de linguagem em `.gost/languages/` juntamente com a compilação de `.gost/GOST.md`.
  - **Auto-Commit e Tolerância a Falhas**: O auto-commit agora monitora e estagia alterações tanto no diretório `.gost` quanto no `GOSTVER`, com tolerância graciosa a repositórios sujos ou inacessíveis em lote. (closes #53)


### Developer Experience Enhancements for Init, Merge, and Audit
- **Aprimoramentos de DX no Scaffolding, Merge e Auditoria (`src/newrepo.rs`, `src/hook_runner.rs`, `src/audit.rs`)**:
  - **Licenciamento e CI Canônicos no `cccp init`**: Altera a licença padrão de `CC0-1.0` para `GPL-3.0`, atualiza a versão GOST padrão para `2.0.0` e gera o fluxo `.forgejo/workflows/ci.yml` limpo com runner `ubuntu-latest`.
  - **Eliminação de Chore Espúrio no Fast-Forward Merge**: Restringe a reconciliação automática de `VERSION` pós-merge exclusivamente a merge commits verdadeiros ($\ge 2$ pais), dispensando emendas em merges lineares.
  - **Isenção de Chores na Auditoria Estrita (`cccp check --strict`)**: Exclui commits com prefixo `chore:` / `chore(...)` da exigência normativa de rastreabilidade de tickets do requisito `GOST-04-TICKETS-COMMITS`. (closes #78)


### Discontinuation of Internal Auto-Update in Favor of Jornaleira
- **Descontinuação de Auto-Update Interno (`src/main.rs` / `src/update.rs`)**:
  - **Eliminação de Checagem no Startup**: Remove a rotina periódica de verificação de atualizações em background no arranque da CLI, garantindo latência zero e operação estritamente offline.
  - **Governança via Jornaleira**: Transfere a responsabilidade de ciclo de vida e distribuição para o gerenciador central Jornaleira, adicionando orientações explícitas nos comandos de atualização. (closes #57)


### Git Hooks Integrity Checksum and Canonical Version Fix
- **Correção de Checksum e Versão Canônica nos Git Hooks (`src/hooks_install.rs` / `src/update.rs`)**:
  - **Versão Canônica em Tempo de Instalação**: `install_hooks` passa a registrar `get_current_version()` em vez da constante estática `CARGO_PKG_VERSION`, sincronizando o cabeçalho com o runtime do binário.
  - **Extração Fiel de Checksum**: Extrator canônico que preserva comentários internos do script executável (`# 1.`, `# 2.`), eliminando falso-positivo de customização manual em repositórios gerenciados. (closes #77)


### Sovereign Forge Independence and Sovereign Default Host
- **Soberania de Forjas e Remoção de Fallbacks Hardcoded ao Codeberg (`src/forges.rs` / `src/catalog.rs`)**:
  - **Forja Padrão Soberana**: Define `git.2lp.in` como host canônico para `ForgeType::Forgejo` e como destino padrão para slugs curtos (`owner/repo`).
  - **Resolução de Tokens Soberanos**: Suporte nativo à variável `GIT_2LP_IN_TOKEN` derivada das regras de domínio.
  - **Desvinculação do Codeberg**: Substituição de referências e URLs base hardcoded no perfil, scaffolding e templates em favor do ecossistema soberano 2lp.in. (closes #54)


### Dynamic Autocompletion and Shell Profile Installer
- **Autocompletion Dinâmico e Instalador no Shell (`cccp completion` / `src/completion.rs`)**:
  - **Candidatos Dinâmicos do Catálogo**: Emite slugs, nomes e apelidos ativos do catálogo Gosplan via `cccp completion --candidates repos`.
  - **Instalador Automático e Idempotente**: Subcomando `cccp completion install` com suporte a `--bash`, `--zsh`, `--path` e `--dry-run`, injetando bloco delimitado em `.bashrc` ou `.zshrc` sem duplicar configurações existentes. (closes #68)


### Shell Prompt Integration Subcommand
- **Subcomando `cccp prompt` para Shell (`src/prompt.rs`)**: Fornece integrador em Rust de latência ultrabaixa para `PS1` e `PROMPT_COMMAND`:
  - **Status do Repositório**: Exibe branch ativa, indicador de working tree dirty (`*`) e contadores locais.
  - **Reconhecimento do Ciclo DD-TDD**: Deduz dinamicamente o ticket e a próxima fase do fluxo (`[#<id> ph<N>]`).
  - **Suporte Multi-Shell**: Suporta flags `--bash` (escape `\[ \]`), `--zsh` (escape `%{ %}`), `--json`, `--short` e `--status`. (closes #67)


### Divan Repository Argument and Workspace Context Forwarding
- **Parâmetro de Repositório e Contexto no Divan (`cccp divan` / `src/catalog.rs`)**: Permite especificar o repositório-alvo via argumento posicional ou `--repo <repo>`:
  - **Parsing Flexível**: Aceita tanto `cccp divan <repo>` quanto `cccp divan --repo <repo> [prompt]`, além de atalhos e seleção interativa.
  - **Encaminhamento de Contexto Real**: Localiza o workspace local do repositório alvo e vincula o `GitRepo` correto (git log, branches, AGENTS.md, rascunhos e checkpoints), sem contaminação pelo repositório do diretório de chamada. (closes #63)


### Canonical URL, Server Host, and Custom Catalog Aliases
- **URL Canônica, Host do Servidor e Apelidos Customizáveis (`src/catalog.rs` / `src/config.rs`)**: Expande a modelagem de dados do Gosplan State Catalog:
  - **Endereço Canônico e Host da Forja**: Armazena e deduz automaticamente `canonical_url` e `server_host` para cada repositório do catálogo.
  - **Atribuição Automática por Domínio**: Deriva apelidos automáticos qualificados (`{domain}:{repo}` e `{domain}/{repo}`) com base no host (utilizando o primeiro nome do domínio, ou o segundo se prefixado por `git.*`).
  - **Apelidos Customizados via Configuração**: Suporta o mapeamento de apelidos arbitrários via chaves `alias.<slug> = "..."` no `.cccprc` / `Config`. (closes #69)


### Remote and Upstream Repository Isolation
- **Isolamento de Repositórios Remotos e Upstream (`src/catalog.rs`)**: Protege repositórios marcados como upstream ou puramente remotos contra intervenções acidentais e mutações locais:
  - **Bloqueio de Assemble em Upstream**: Rejeita qualquer operação de assemble em repositórios com `is_upstream = true`, preservando a integridade das referências oficiais.
  - **Exclusão Segura em Lote**: Comandos em lote ignoram automaticamente repositórios upstream e sem workspace local de trabalho, registrando-os em `skipped_remote`. (closes #66)


### Selective Specification Assemble and Working Tree Protection
- **Assemble Seletivo por Repositório e Trava de Working Tree (`cccp repo assemble` / `src/catalog.rs`)**: Refina a compilação da especificação GOST (`.gost/GOST.md`):
  - **Flag `--repo <slug>`**: Permite compilar a especificação de um único repositório por slug, nome ou apelido, sem iterar por todo o catálogo.
  - **Trava de Working Tree Limpa**: Inspeciona a working tree antes da montagem e aborta a execução caso haja modificações pendentes não commitadas, prevenindo corrupção de arquivos locais.
  - **Automação de Ciclo GOST (`--auto-commit`)**: Cria automaticamente commit canônico (`docs(gost): atualizar especificacao gost compilada`) quando houver alterações geradas em `.gost/GOST.md`. (closes #65)


### Maestro Git Locks and Origin Push Parity
- **Travas contra Comandos Git Manuais e Paridade de Push (`cccp push` / `src/push.rs` / `src/hook_runner.rs`)**: Protege o fluxo de desenvolvimento contra desvios normativos e falhas concorrentes de sincronização:
  - **Travas nos Hooks Git**: Intercepta comandos diretos `git commit` e `git push` via hooks `pre-commit` e `pre-push`, bloqueando execuções manuais não orquestradas pelo Maestro CCCP (com bypass transparente em CI e `CCCP_BYPASS_LOCKS=1`).
  - **Paridade com Tracking Branch (`origin`)**: Inspeciona a branch remota antes de qualquer envio no `cccp push`, realizando reconciliação automática fast-forward quando local está atrasado (`behind > 0, ahead == 0`) e impedindo o push em caso de divergência real de histórico (`ahead > 0, behind > 0`). (closes #64)


### GOST 2.0 Architectural and Governance Audit Compliance
- **Expansão da Auditoria Canônica para GOST 2.0 (`cccp check` / `src/audit.rs`)**: Implementa a validação estrita das novas regras de arquitetura e governança da especificação GOST v2.0.0 e perfis Kollontai/Lilya:
  - `GOST-20-SITE-TYPE-AND-SSOT-DOCS`: Exige README enxuto com teto de até 50 linhas e presença de `site/index.html` para documentação detalhada.
  - `GOST-24-ZERO-BINARIES-IN-GIT`: Veta estritamente binários e pacotes compilados no repositório (`.exe`, `.so`, `.dll`, `.dylib`, `.tar.gz`, `.zip`, `.deb`, `.rpm`, `.apk`, etc.).
  - `GOST-26-METADATA-MANIFEST-SSOT`: Valida conformidade do manifesto `.gost/metadata.json` (campos obrigatórios como `slug`, `title`, `site_type`, `theme`) e proíbe jargão técnico promocional (`soberano`, `hexagonal`, `ssot`, `rust puro`, etc.).
  - `GOST-27-DDD-HEXAGONAL-PURITY`: Garante a pureza do núcleo de domínio (`src/domain/`), vetando I/O acoplado, redes e processos (`std::fs`, `std::net`, `tokio::fs`, `sqlx`, etc.). (closes #70)


### DD-TDD Phase 7 & 8 Verification Tools: Mutate and Fast Hygiene (GOST 2.0 / Kollontai 2.0)
- **Subcomandos de Validação Ativa Local (`cccp mutate` / `cccp hygiene` / `cccp fix`)**: Implementa a automação de verificação de qualidade nas Fases 7 e 8 do ciclo DD-TDD conforme Seções 7.3 e 8 da norma GOST v2.0.0 e perfil Kollontai v2.0.0:
  - `cccp mutate [--base <b>] [--dry-run]`: Resolve as ferramentas canônicas de teste de mutação declaradas no `GOSTVER` (`cargo-mutants --in-diff` para Rust, `infection --git-diff-lines` para PHP, `stryker run --diff` para JS/TS, etc.) restritas ao diff contra a branch base.
  - `cccp hygiene [--fix] [--lang <langs>]` / `cccp fix`: Executa verificação incremental rigorosa (`-D warnings`) e formatadores determinísticos das stacks declaradas, com suporte à correção automática de estilo quando acionado com `--fix` ou via alias `cccp fix`. (closes #73)


### DD-TDD Lifecycle Subcommands and Phase Progression (GOST 2.0 / Kollontai 2.0)
- **Subcomandos de Ciclo de Vida DD-TDD (`cccp start` / `cccp commit` / `cccp close` / `cccp status`)**: Implementa o fluxo determinístico das 9 fases DD-TDD do Maestro conforme a norma GOST v2.0.0 e perfil Kollontai v2.0.0:
  - `cccp start <id> [--base <b>]`: Valida working tree limpa, resolve metadados do ticket e cria/faz checkout automático da branch padronizada `<tipo>/<id>-<slug>`.
  - `cccp commit "<resumo>"`: Deduz deterministicamente o ticket e a fase atual (`ph3`..`ph8`) a partir do branch e histórico de commits, valida as travas de fase (bloqueia código em `ph3`, exige teste vermelho em `ph4`, sucesso em `ph5`, ordem `test` -> `refactor` em `ph7`) e formata `<tipo>(<escopo>): <resumo> (ref #<id> - ph<N>)`.
  - `cccp close "<resumo>"`: Exige Laudo Textual de Resolução no corpo do commit com cabeçalhos obrigatórios `[Resumo]:`, `[Solução]:`, `[Validação]:` (>= 80 caracteres) e formata `<tipo>: <resumo> (closes #<id> - ph9)`.
  - `cccp status`: Rastreador visual do progresso de fases DD-TDD no terminal com indicação da fase atual e próximo comando obrigatório. (closes #72)


### Libgit2 Engine Integration with SSL Support
- **Migração do Motor Git para Libgit2 com SSL Nativo (`src/git.rs`)**: Substitui o motor de leitura e inspeção do repositório baseado em Gitoxide (`gix`) pela biblioteca canônica `libgit2` (crate `git2`) com suporte completo a SSL/HTTPS e OpenSSL, fornecendo leitura ultrarrápida de tags SemVer, histórico de commits, detecção de branch e estado dirty. (closes #60)


### Tickets Divan CLI Parsing & Command Aliases
- **Parsing de Parâmetros e Aliases em `cccp ticket divan` (`cccp tickets divan` / `cccp divan`)**: Suporta o alias no plural `tickets` no subcomando de tickets e adiciona o comando direto `cccp divan` no nível raiz. Habilita o parsing de repositórios qualificados (`owner/repo`), repositórios locais e opções intercaladas no Clap sem falhas na CLI. (closes #52)


### CI Pipeline Permissions Sanitization
- **Forgejo Actions Permissions Directive Removal (`.forgejo/workflows/ci.yml`)**: Remove diretiva incompatível `permissions: contents: write` do fluxo de CI no Forgejo, eliminando advertências desnecessárias do runner e auditando a ausência contínua dessa diretiva via testes de conformidade. (closes #58)


### Canonical Version Injection and GOSTVER Display Sanitization
- **Canonical Version Injection from `VERSION` & Clean GOSTVER Parsing (`cccp version` / `cccp -V` / `cccp update`)**: Injeta a versão canônica e autoritativa do repositório (extraída de `VERSION` via `build.rs` em tempo de compilação com fallback para `CARGO_PKG_VERSION`) no binário `cccp`, garantindo que `cccp version`, `cccp -V`, `cccp --version` e `get_current_version()` reportem a versão real reconciliada (ex.: `3.2.0-dev.220+...`) em vez da tag estática desatualizada no `Cargo.toml`. Adicionalmente, higieniza a leitura do arquivo `GOSTVER` no comando `cccp version` para extrair estritamente o valor de `GOST_VERSION="..."` (ex.: `1.5.0`), eliminando a exibição incorreta do arquivo multilinha bruto. (closes #158)

### Domain-Driven CLI Consolidation and Standardization
- **Domain-Driven CLI Architecture & Command Consolidation (`cccp ticket` / `cccp repo` / `cccp sync` / `cccp check` / `cccp version` / `cccp gen-version`)**: Refatora e consolida a interface de linha de comando (`cccp`) orientada a domínios de negócio claros, reduzindo o menu de ajuda de 31 para 14 comandos canônicos essenciais:
  - **Domínio `ticket`**: Unifica todas as operações com tickets sob `cccp ticket` (`list`, `new`, `divan`, `sync`, `close`, `comment`). Permite criação direta de tickets na forja remota sem abrir editor via flags CLI (`cccp ticket new -t/--title -b/--body -l/--label -r/--remote`) essencial para agentes e automações, além de absorver o Divã (`cccp ticket divan`).
  - **Domínio `repo`**: Absorve operações de governança e inventário do catálogo e criação (`cccp repo init`, `list`, `add`, `rm`, `status`, `sync-tickets`, `assemble`).
  - **Comando `sync`**: Mantido na raiz como orquestrador único de sincronização completa de ecossistema (tickets da forja, especificação GOST via `GOSTVER`, diretivas `AGENTS.md` e catálogo).
  - **Separação de `version` e `gen-version`**: `cccp version` agora exibe as versões instaladas (binário CCCP, especificação GOST e versão do projeto) com suporte a `-f json/text`, enquanto `cccp gen-version` executa o cálculo preditivo SemVer 2.0.0 via histórico git com suporte a `--bump` e `--write`.
  - **Padronização Canônica e Limpeza da Raiz**: Padroniza `cccp check [--strict]` como comando canônico de qualidade GOST (eliminando aliases confusos `audit` e `gost`), remove comandos obsoletos da raiz (`editor`, `ci`, `serve`), absorve `set-av` em `cccp agent set`, `check-update` em `cccp update --check`, e camaradas em `cccp soviet --comrades`. (closes #156)

### Continuous Integration Pipeline Status Visualization and Filtering in Catalog
- **Catalog CI Pipeline Status Visualization & Filters (`cccp catalog list --ci <status>` / `--ci-details` / `--sort ci`)**: Apresenta de forma visual e padronizada a coluna `CI` na tabela do Catálogo Gosplan (`cccp catalog list`), com indicadores semânticos (`✓ pass`, `✗ fail`, `⏳ pending`, `-`) calculados a partir das esteiras sincronizadas no catálogo ou em cache local (`.antigravity/ci_status.json`). Introduz suporte ao filtro `--ci <pass|fail|pending|none>`, flag `--ci-details` para exibição expandida com nomes, status, datas e URLs de cada pipeline, e ordenação por prioridade de atenção via `--sort ci` (falhas no topo, seguidas de pendências e sucessos). (closes #155)

### Continuous Integration Pipeline Status Collection and Sync
- **CI Pipeline Status Collection & Sync (`cccp ticket` / `cccp sync` / `cccp catalog sync`)**: Adiciona coleta e sincronização contínua do status de execução da esteira de CI mais recente para todas as esteiras e fluxos configurados na forja remota (Codeberg, Forgejo, GitHub, GitLab) via `ForgeClient::fetch_ci_status`. Persiste os metadados das pipelines no cache local (`.antigravity/ci_status.json`) e na estrutura do catálogo (`CatalogEntry::ci_status`) de forma atômica e resiliente, com degradação graciosa em caso de ausência de esteiras ou falhas de conectividade. (closes #154)

### Banca Distribution Endpoints Migration and Configurable Update Channels
- **Banca Channels Migration & Config Support (`cccp update` / `cccp check-update` / `.cccprc`)**: Migra os endpoints de distribuição remota de binários para a infraestrutura soberana da Banca (`https://banca.2lp.in/downloads/cccp/cccp-stable` e `cccp-nightly`). Introduz suporte ao canal de distribuição configurável no arquivo de governança do projeto (`.cccprc` ou `.cccprs`) através da chave `channel = stable|nightly`, mantendo precedência com flags CLI (`-c, --channel`) e variáveis de ambiente (`UPDATE_CHANNEL`). Adiciona validação estrita que rejeita canais desconhecidos com mensagem de erro explícita e resolução graciosa e transparente no updater. (closes #157)

### Pipeline Compilation and Banca Binary Distribution
- **Pipeline Compilation & Banca Artifact Delivery (`cccp update` / `cccp check-update` / `cccp tag` / `cccp hook`)**: Adequação completa do CCCP à diretiva GOST v1.5.0 para compilação estrita na esteira e distribuição de binários pela Banca (`https://banca.2lp.in/downloads/cccp/`). Elimina a execução onerosa de `act` no git `pre-push` por padrão (mantendo apenas verificação semântica instantânea ou via `CCCP_ACT_FORCE=1`), transpondo a auditoria de CI em container exclusivamente como Pre-Tag Gate durante o comando `cccp tag`. Remove dependência e fallbacks a releases do Codeberg no mecanismo de auto-update, garantindo consumo atômico soberano dos canais estável e nightly da Banca. (closes #156)

### Direct Remote Forge Ticket Count Synchronization in Catalog
- **Direct Remote Forge Ticket Count Sync (`cccp catalog sync` / `cccp sync --catalog-tickets`)**: Permite sincronizar em lote a contagem de tickets abertos de todos os repositórios cadastrados no Catálogo do Estado Gosplan (`catalog.json`) através de requisições diretas às APIs REST remotas (Codeberg, Forgejo, Gitea, GitHub e GitLab) via `ForgeClient`, sem nenhuma dependência de utilitários locais (`tea`, `gh`, `glab`) e mesmo para repositórios não clonados em disco. Implementa o método leve `fetch_open_issues_count` com consulta otimizada aos metadados das forjas, o subcomando `cccp catalog sync` (com execução global padrão ao ser chamado sem argumentos), suporte à flag `--catalog-tickets` no comando `cccp sync`, degradação graciosa com preservação do cache em caso de forjas offline e persistência atômica no catálogo. (closes #151)

### Safe Catalog Repository Removal with Clean Directory Deletion
- **Catalog Safe Removal with Clean Directory Purge (`cccp catalog remove --delete-dir` / `cccp catalog rm --rm-dir`)**: Estende o comando de remoção de repositórios do Catálogo Gosplan com suporte opcional à deleção física do diretório local do repositório em disco (`--delete-dir` ou `--rm-dir`). Implementa validação estrita de segurança e falha atômica: se o diretório local possuir arquivos modificados, alterações não rastreadas (*untracked*) ou commits pendentes de envio upstream (`ahead > 0`), a operação inteira aborta com erro, preservando intactos tanto o diretório em disco quanto a entrada no `catalog.json`. Em caso de sucesso, exclui o diretório e atualiza o catálogo de forma consistente com feedback formatado Gosplan. (closes #152)

### Dirty and Unpushed Repository Filters in Catalog Listing
- **Catalog Status Filters for Dirty and Pending Push (`cccp catalog list --dirty` / `cccp catalog list --unpushed`)**: Adiciona flags dedicadas na CLI para filtragem rápida dos repositórios do Catálogo Gosplan de acordo com o estado do git local: `--dirty` filtra exclusivamente repositórios com alterações não commitadas no working tree, enquanto `--unpushed` (ou `--pending-push`) filtra exclusivamente repositórios limpos com commits locais pendentes de envio upstream. Inclui validação de exclusão mútua (`conflicts_with`), suporte completo na mesclagem de opções de filtro e exibição detalhada com contagem de arquivos modificados (`dirty [n*]`) e commits ahead (`clean [↑n]`). (closes #129)

### Repository Open Tickets Synchronization in Catalog
- **Catalog Open Tickets Synchronization (`cccp catalog update-tickets` / `cccp catalog sync-tickets`)**: Permite consultar e atualizar a contagem de tickets abertos armazenada nos metadados dos repositórios do Catálogo do Estado (`open_tickets`), suportando atualização em lote de todo o catálogo com a flag `-a, --all` ou repositórios específicos por slug, nome ou alias. Integra com as APIs remotas de forges (Codeberg, GitHub, GitLab, Forgejo) através do `ForgeClient`, oferecendo fallback gracioso para inventários locais (`tickets.md` / `.antigravity/tickets.md`) ou contagens prévias em caso de ausência de rede, persistindo as contagens atualizadas no `catalog.json` e refletindo diretamente na listagem do catálogo. (closes #127)

### Repository Removal from Catalog
- **Catalog Repository Removal (`cccp catalog remove` / `cccp catalog rm`)**: Permite remover entradas do Catálogo do Estado Gosplan através do subcomando CLI `cccp catalog remove <repo>` (ou atalho `cccp catalog rm <repo>`), identificando o repositório de forma flexível por slug, nome canônico ou apelidos registrados (com comparação insensível a maiúsculas/minúsculas). Valida existência prévia retornando erro claro com código de saída 1 caso o alvo não exista, e atualiza o arquivo de catálogo persistido com feedback formatado. (closes #126)

### Ticket Comments Support in CLI, Divan, and Sync
- **Ticket Comments Lifecycle & Context Integration (`cccp ticket comment` / `cccp divan -c` / `cccp sync`)**: Adiciona suporte completo ao ciclo de vida de comentários em tickets nas forges suportadas (Codeberg, Forgejo, GitHub e GitLab). Implementa o subcomando CLI `cccp ticket comment <id> [-m "texto"]` com fallback para o editor interativo quando a mensagem não for especificada via flag. Adiciona o modo comentário no Divã (`cccp divan -c <id>`), estruturando o contexto da IA com o corpo da issue e histórico cronológico de comentários para propor respostas técnicas revisáveis no editor antes do envio. Enriquece a sincronização de tickets (`cccp ticket` / `cccp sync`), baixando e formatando comentários em seções estruturadas no `.antigravity/tickets.md` com respeito estrito ao teto de 10 KB. (closes #148)

### Manual Session Drafts and Repository Management in Divan
- **Manual Session Drafts & Repository Isolation (`cccp divan` / `cccp editor`)**: Permite salvar rascunhos manuais e intencionais durante a redação do prompt ou durante a revisão de tickets no editor do Divã acionando o atalho `Ctrl+R`, com feedback visual imediato na barra de status (`★ Rascunho salvo com sucesso [Ctrl+R]`) e atalho documentado no rodapé de ajuda. Isola a persistência em cache do usuário (`$XDG_CACHE_HOME/cccp/drafts/`) por caminho canônico do repositório alvo sem poluir o working tree git. Ao iniciar uma nova sessão em repositório com rascunho salvo, exibe menu de decisão estilo Vim swap file com opções `[c]` Continuar, `[m]` Manter e novo, ou `[d]` Descartar e novo. (closes #135)

### Local AI Instance & OpenAI-Compatible Endpoint Support in Divan
- **Generic Local AI Provider & OpenAI-Compatible Integration (`cccp divan` / `cccp diva`)**: Adiciona suporte completo ao provedor `AiProvider::Local` com interface HTTP padrão OpenAI (`/v1/chat/completions`) no Divã, permitindo utilizar instâncias locais como LocalAI, llama.cpp server, vLLM, LM Studio ou sidecars Gosplan. Inclui resolução de configuração via `.cccprc` e variáveis de ambiente (`LOCAL_AI_HOST`, `OPENAI_BASE_URL`, `LOCAL_AI_MODEL`, etc.), flag de atalho `--local` / `--pl` na CLI, validação de conectividade em `check_access()` e padronização do modelo local padrão para `llama3.2:3b`. (closes #149)

### Initial Cursor Position Below Comments in Divan Editor
- **Initial Cursor Positioning Below Header Comments (`cccp divan` / `cccp editor`)**: Posiciona o cursor do editor interativo automaticamente na primeira linha livre após os blocos de comentários de cabeçalho (`#`), poupando o usuário de navegar manualmente linhas de instruções iniciais antes de digitar o prompt de triagem. Reconcilia offsets de tela e viewport de rolagem vertical via `clamp_cursor()`, assegurando fallback seguro e livre de pânico em buffers sem comentários ou puramente comentados. (closes #131)

### Soft Wrap Default and Toggle in CCCP Editor
- **Default Soft Wrap and Dedicated Toggle (`cccp editor` / `cccp edit`)**: Garante que o editor abra com quebra automática de linha (*soft wrap*) ativada por padrão, fornecendo método e atalho dedicado `Alt+W` para alternar o modo sob demanda. Reconcilia os offsets de rolagem horizontal e vertical na transição (zerando `col_offset` ao ativar wrap e alinhando `row_offset` ao desativar), com sinalização do indicador `[WRAP]` na barra de status. (closes #132)

### Divan Session Checkpointing and Crash Recovery
- **Session Checkpoints & State Recovery (`cccp divan` / `cccp diva`)**: Adiciona mecanismo automático de checkpoint indexado por repositório em cache de usuário (`$XDG_CACHE_HOME/cccp/checkpoints/`), salvando prompts de triagem e tickets pendentes de revisão gerados pela IA. Detecta sessões não finalizadas na inicialização, permitindo restaurar exatamente do ponto da interrupção (pulando nova chamada à IA caso os tickets já tenham sido gerados) ou descartar, e limpando o checkpoint após conclusão bem-sucedida. (closes #134)

### Ticket Review & Submission in CCCP Editor
- **Direct Ticket Review and Submission (`cccp divan` / `cccp editor`)**: Integra a revisão e submissão de tickets do Divã diretamente no CCCP Editor, suprimindo cartões e listas prolixas de 9 fases no terminal. A primeira linha do buffer é interpretada como título (com validação estrita segundo Conventional Commits) e o restante como corpo. Adiciona barra contextual (`★ [CCCP TICKET EDITOR]`) e atalho contextual de envio (`Ctrl+S Submit` / `F2`), permitindo abortar sem efeitos colaterais com `Ctrl+Q` / `Esc`. (closes #138)

### Repository Alias Management and Collision Safety
- **Repository Aliases Management (`cccp catalog alias` / `cccp catalog add -a`)**: Adiciona suporte completo para criação, associação, listagem e remoção de apelidos (*aliases*) para repositórios registrados no catálogo Gosplan. Inclui validação estrita contra colisões de identificador (bloqueando sobreposições com nomes canônicos, slugs e apelidos de outros repositórios), suporte ao argumento `-a, --alias` na adição de repositórios remotos e resolução unificada e transparente em comandos como `divan`, `ticket` e `catalog`. (closes #136)

### Soft Wrap Support in CCCP Editor
- **Soft Wrap Rendering & Cursor Mapping (`cccp editor` / `cccp edit`)**: Implementa motor de quebra suave de linha (*soft wrap*) com mapeamento bidirecional de coordenadas entre buffer real e linhas visuais da tela. Linhas com largura superior às colunas do terminal são visualmente divididas sem inserir caracteres `\n` no buffer real ou disco. Suporta navegação vertical/horizontal fluida através dos chunks visuais, rolagem vertical contínua, indicador `[WRAP]` na barra de status e alternância via atalho `Alt+W`. (closes #139)

### GOST Version Column in Catalog Listing
- **GOST Governance Version Column (`cccp catalog list`)**: Exibe uma coluna dedicada `GOST` na tabela do catálogo Gosplan indicando a versão ativa declarada em `GOSTVER` (ex.: `1.4.0`) para repositórios locais gerenciados, ou `-` para repositórios remotos ou sem governança GOST ativa. Suporta ordenação ascendente e reversa por versão GOST via flag `--sort gost` (com alias `--sort gostver`). (closes #146)

### Automatic VERSION Synchronization in Pre-Commit and Post-Merge
- **Automatic VERSION Sync in Pre-Commit & Post-Merge**: Restaura a sincronização automática e contínua do arquivo `VERSION` no hook `pre-commit` com a versão calculada (`dev_version`) colocada em stage para o commit nascente, e adiciona reconciliação inteligente no comando `cccp merge`, gerando um commit dedicado `chore(version)` apenas quando a versão factual do novo HEAD divergir da gravada em disco (cenário de branches paralelas). (closes #147)

### Batch GOST Specification Assembly
- **Batch GOST Specification Assembly (`cccp catalog assemble` / `cccp profile assemble -a`)**: Varre os repositórios registrados no catálogo Gosplan e compila em lote a especificação canônica `.gost/GOST.md` para todos os repositórios locais que possuem `GOSTVER`. Respeita camadas de herança em cascata (`extends`), perfis ativos e sobreposições locais soberanas (`CUSTOM.md`). Suporta pré-visualização segura com `--dry-run` / `-n`. (closes #145)

### Batch Push for Clean Repositories
- **Safe Batch Push for Clean Repositories (`cccp catalog push` / `cccp push -a`)**: Varre os repositórios registrados no catálogo Gosplan e envia em lote (`git push`) todos os repositórios locais limpos (`clean`) com commits pendentes (`ahead > 0`). Ignora com aviso de segurança repositórios sujos com alterações não commitadas (`dirty`), repositórios já sincronizados e clones remotos ausentes. Suporta `--dry-run` / `-n` para pré-visualização segura. (closes #128)

### Multi-Repository Ticket Cache Isolation
- **Target Repository Ticket Cache Isolation**: Garante que tanto o `divan` quanto o comando `cccp ticket` sincronizem e atualizem `.antigravity/tickets.md` estritamente na raiz do repositório alvo (via catálogo ou caminho local), impedindo a poluição indevida do diretório corrente (`cwd`) ao operar sobre repositórios externos. (closes #140)

### Local CI Runner & Pre-Push Pause Optimization
- **Isolate Test Jobs in Local CI (`act`)**: Filtra e isola exclusivamente jobs de teste/verificação (`test`, `lint`, `check`), descartando jobs de deploy, release e publicação do workflow temporário passado ao `act`, limpando dependências `needs:` obsoletas e evitando falhas de validação de CD no pre-push hook. (closes #130)
- **Auto-pause forgejo-runner during local CI (`act`)**: Congela via `docker pause` o container daemon do `forgejo-runner` durante a execução do CI local (pre-push hook e `cccp act run`), descongelando-o deterministicamente ao término via guard RAII para evitar contenção de CPU e RAM no host. (closes #144)

### Automated Merge Ticket Closing & Merge Lock Gate
- **Merge Lock Gate (`cccp merge <branch>`)**: Bloqueia a integração de branches que não contêm commits com a tag canônica `(closes #<id>)`, garantindo conformidade irrestrita com a Fase 9 do GOST DD-TDD. (closes #133)
- **Post-Merge Git Hook (`post-merge`)**: Hook nativo de Git que inspeciona `ORIG_HEAD..HEAD`, identifica tags `(closes #<id>)` e encerra automaticamente as issues na API remota do forge. (closes #133)
- **Ticket Closure CLI (`cccp ticket close <ids...> [-m <comment>]`)**: Encerramento direto de tickets via API do forge (Codeberg/Forgejo/GitHub/GitLab) sem depender de ferramentas de terceiros. (closes #133)

## [v3.1.0] - 2026-10-03

### Multilingual Support, Divan Context Injection & Catalog Aliases

CCCP 3.1.0 expands the native standalone Rust binary with embedded internationalization, intelligent codebase context extraction for AI triage, enhanced terminal aesthetics, source installation tooling, and flexible repository catalog aliases.

#### Key Features & Improvements
- **Embedded Multilingual Internationalization (i18n)**: Zero-overhead embedded localization system supporting `en-US` (default fallback), `pt-BR`, `ru-RU`, and `es-ES` across the entire CLI with 4-tier precedence cascade (`CLI --lang < Config < ENV < Defaults`). (closes #110, #118)
- **Automatic Project Context & Symbols Injection**: Built-in manifest scanner (`Cargo.toml`, `package.json`, `pyproject.toml`, etc.), exported symbol extractor, and Gosplan token-budgeted prompt injection for Divan with `.git/cccp-context.cache` caching. (closes #116)
- **Constructivist Card Visual Formatting for Tickets**: High-aesthetic box-drawing cards with ANSI-aware padding and word-wrapping for ticket reviews in Divan. (closes #119)
- **CLI Commands Overhaul & Rationalization**: Unified commands under clear mnemonic English (`commit`, `version`, `lint`, `audit`, `sync`, `divan`), deprecating redundant aliases and unifying synchronization. (closes #115)
- **Soviet Constructivist Terminology Restored**: Reinstated ideological Party Line compliance, Order No. 227 directives, and full 9-point GOST compliance audit. (closes #120)
- **Compilation & Installation Infrastructure**: Root `install.sh` and POSIX `Makefile` with automatic toolchain verification, custom prefix/bindir, staging destdir, and shell PATH validation. (closes #121)
- **Repository Aliases in Catalog**: Support for short aliases (`alias` and `aliases`) in `catalog.json` with safety collision detection, enabling fast repo references in CCCP commands and Divan. (closes #123)
- **Comprehensive Test Suite & Quality Inspectorate**: 27 test targets covering linting, cultural themes, command parsing, E2E binaries, i18n dictionaries, and installer verification with 100% pass rate. (closes #111, #112, #113, #114)

## [v3.0.0] - 2026-09-30

### Complete Rust Migration & Multiplatform Release

CCCP 3.0.0 is a complete, ground-up rewrite in high-performance Rust, replacing the legacy POSIX shell implementation with a single, statically linked binary with zero external runtime dependencies (no libc, no curl, no OpenSSL).

#### Architecture & Multiplatform Support (32-bit & 64-bit)
- **First-Class 32-bit & 64-bit Binaries**: Official static builds for Linux and macOS via `cargo-zigbuild`:
  - `linux-386` (`i686-unknown-linux-musl`) — 32-bit x86 systems
  - `linux-armv7` (`armv7-unknown-linux-musleabihf`) — 32-bit ARM (Raspberry Pi, embedded devices)
  - `linux-amd64` (`x86_64-unknown-linux-musl`) — 64-bit x86_64 systems
  - `linux-arm64` (`aarch64-unknown-linux-musl`) — 64-bit ARM (AArch64)
  - `darwin-amd64` (`x86_64-apple-darwin`) — macOS Intel
  - `darwin-arm64` (`aarch64-apple-darwin`) — macOS Apple Silicon
- **Universal POSIX Installer**: Automated bootstrap script (`site/install.sh`) detecting all 6 targets with SHA-256 verification and zero external tools.

#### Local Offline AI & Forge Integrations
- **Local Ollama Integration**: Added offline AI-driven ticket triage via local Ollama daemon (`cccp diva --provider ollama --model <model>`) alongside Google Gemini API (`cccp diva --provider gemini`) and direct manual triage (`--direct`).
- **Multi-Forge Tickets Synchronizer**: Unified issue synchronization (`cccp tickets`) supporting Codeberg, Forgejo, GitHub, and GitLab with embedded TLS (`rustls`).

#### Developer Experience & Performance
- **Sub-3ms Git Hooks**: Lightning-fast git hook execution (`cccp hook commit-msg` and `cccp hook pre-push`) with automated hook installation (`cccp hook install`).
- **Interactive Commit Wizard**: Terminal commit wizard (`cccp cz`) built with `inquire`, offering intuitive type/scope selection, breaking change prompts, and GPG/SSH signing passthrough.
- **Strict Linting & SemVer Calculation**: Conventional Commits 1.0.0 validator (`cccp lint`) and predictive SemVer 2.0.0 release calculator (`cccp semver`) with tag inspection via `gix`.
- **Gosplan Cultural Aesthetics & Config**: 4-tier hierarchical configuration (`.cccprc`, XDG, ENV, CLI flags), authentic ASCII banners, and strict `NO_COLOR` standard compliance.

#### Legacy Features & Tooling

  - (triage) adicionar opcao para postagem direta sem intermedio do gemini (closes #55)
  - (cli) aceitar repositorio como parametro posicional unico no diva (closes #54)
  - (deps) implementar gerenciador de dependencias com list, check e install (#61)
  - (cli) implementar comando newrepo para scaffolding de repositórios no modelo gost (closes #57)
  - (cockpit) unificar interface grafica no comando cockpit com selecao de tabs (closes #59)
  - (matraca) integrar matraca como web repl movil tolerante a falhas no cccp (closes #58)
  - (act,pre-push) implement pre-push hook with act: local CI gate, live spinner and structured logs (closes #37)
  - (repo) implementar visão geral e gestão unificada de múltiplos repositórios (closes #38)
  - (serve) implementar comando unificado cccp serve (estático, dev e demo) (closes #39)
  - (gost,check) suporte a conformidade GOST (leitura de GOSTVER, cccp gost sync, check e upgrade) (closes #47) (closes #42)
  - (cockpit) adicionar seletor de repositorio ativo e suporte global a -C (closes #43)
  - (repo,diva,catalog) unify forge identity by domain and software engine by forgeapp (closes #46) (closes #34)
  - (web) adotar opt-in --open, resolucao de chave via env/flag e autenticacao no cockpit (closes #44) (closes #45)
  - (web) merge web interface and mayak command bridge (closes #41)
  - (diva) add cccp ticket/issue command with branch suggestion (closes #36)
  - (comrades) support mayak (mk) static micro-server in comrades manager
  - (web) implement cccp web command and mayak command bridge (ref #41)
  - (comrades) support ARM32 architectures, 1960s-style raw bootstrap downloaders, and auto-recruitment
  - (deps) implement pure POSIX token reader for gh and issue url parser without jq (#33)
  - (diva) integrar editor kvant (kv) para edicao de tickets com navegacao por teclado
  - (llm) permitir rediscutir parametros e refinar triagem com a Gemini no diva
  - (ui) permitir edicao manual de titulo e corpo dos tickets no diva
  - (cli) suportar nome parcial de repositorio na opcao -r do diva

### Bug Fixes
  - (apps) corrigir identificacao de forge e metadados no app tickets e subapps (closes #48)
  - (diva) usar comrade kv (kvant) como editor de texto padrao (closes #50)
  - (act) assegurar extensao yml em workflow temporario para o act (#61)
  - (act) corrigir flag pull e compatibilidade com workflows forgejo no runner (#61)
  - (diva) validar existência local do repositório informado via flag -r (closes #35)
  - (diva,tickets) suporte a forgejo, persistencia de drafts e correcao de hosts hardcoded

## Previous Releases

### [v2.3.0] - v2.3.0

### Features
  - (tag) recompile and stage cccp.sh in release commit
  - (catalog) suporte a diretório padrão via config global, env e flags
  - (diva) display target repository and forge in prompts and ticket preview
  - (diva) update default gemini model to gemini-3.6-flash
  - (diva) fallback to ~/.env for gemini api key resolution when unset in memory
  - (tooling) establish POSIX shell formatting standards and linting automation
  - (diva) integrate gemini-powered interactive ticket triage bot into posix shell
  - (catalog) port catalog metadata engine and forge synchronizer to posix shell
  - (web) implement hashbang polyglot installer and dedications section
  - (update) refactor cccp update and install routines for cccp.2lp.in channels (closes #17)
  - (installer) polyglot html/shell installer and loving tribute to Lisi (closes #15) (closes #16)
  - (dist) configure stable and nightly release publishing on cccp.2lp.in (closes #14)
  - (ci) migrate cloudflare deployment to workers static assets with custom domain
  - (site) update header to standalone svg badge, add author and unlicense links
  - (site) add programmer credit with trans flag to footer (closes #9)
  - (site) adicionar site estatico bilingue, design sovietico e servidor de preview (closes #7)
  - (tickets) implement generic forge detection and multi-driver ticket sync (#5)
  - (tickets) add GitHub issues sync and Gosplan rate limiter
  - (agent) add fill subcommand and generate template despite missing variables
  - (codeberg) add cccp codeberg setup command (#4)
  - (agent) standardise command to singular with plural fallback
  - (hooks) add sync-tickets and sync-agents to post-push hook (#3)
  - (cli) wire agents command and autocompletion into cccp (#2)
  - (agents) implement dynamic AGENTS.md generator and variable manager (#2)
  - (cli) add dynamic codeberg tickets synchronization command
  - (hooks) implement optional post-push hook automation and cccp push command

### Bug Fixes
  - (generator) prevent truncation of long/tall tickets in output
  - (generator) fix ASCII table right border and text wrapping in columns
  - (install) prevent same-file error and prioritize workspace script in install -g
  - (bin) include catalog and diva in unbundled development runner
  - (hooks) respect XDG_BIN_HOME and CCCP_INSTALL_DIR when running as root
  - (site) restore standard html5 document structure and use worker content negotiation
  - (hooks) keep only the latest hook backup on install (closes #6)
  - (tickets) handle empty issue lists gracefully without false error warning
  - (agent) persist --url to .cccprc automatically when passed via CLI
  - (agent) correct URL resolution precedence and add content validation
  - (agents) align confirmation output and JSON handling (#2)
  - (agents) support multi-line variables and exact awk substring replacement (#2)
  - (hooks) allow non-semver utility tags and bypass remote sync in reference-transaction

### [v2.2.0]

### Features
  - (hooks) implement pre-push and reference-transaction tag guards and CI check

### [v2.1.0] - v2.1.0 - Gosplan State Inspection & SemVer Protocol

### Features
  - (config) enforce global-only scope for tool update directives
  - (version) absorb breaking changes in X.0.0 pre-releases and promote on non-zero pre-releases
  - (hooks) provide detailed hooks audit, diffing, and intervention guide
  - (update) add check-update command and version pinning support
  - (help) display active version in all help headers

### Bug Fixes
  - (version) target base version when latest tag is a pre-release
  - (core) establish single-source version injection and eliminate recursive invocations

### [v2.0.0] - disable update check in spec_helper and cli_spec to prevent test warnings

### Features
  - (validation) enhance prerequisite checks without awk dependency
  - (core) introduce modular dispatcher and development runner

### Bug Fixes
  - (core) ensure safe sourcing and robust configuration hierarchy across modules
  - (changelog) omit empty section headings and add default release fallback

### [v1.7.0] - v1.7.0 - Teleprinter Telegraph (Shell Autocompletion)

### Features
  - (completion) add shell autocompletion for bash, zsh, and fish

### [v1.6.0] - v1.6.0 - Soviet Assembly (Interactive Commit Wizard)

### Features
  - (interactive) add pure shell terminal commit wizard

### [v1.5.0] - v1.5.0 - Party Line Compliance (Commit Linting)

### Features
  - (lint) add history and pull request commit linting

### [v1.4.0] - v1.4.0 - State Inspection (Repository Status)

### Features
  - (status) add repository status and health diagnostic command

### [v1.3.0] - v1.3.0 - Gosplan Directive (Custom Types and Scopes)

### Features
  - (config) support custom types, scopes, and descriptor lookup

### [v1.2.0] - v1.2.0 - Sputnik Protocol

### Features
  - (tag) support release titles with -t and --title flags
  - (update) add update checking, release channels and hook version synchronization
  - (install) support global CLI installation to PATH with shell profile integration
  - (config) add hierarchical configuration system and cccp config CLI command
  - (hooks) use standalone portable wrapper scripts with version tracking
  - (config) standardize default flags to 0 and set base version to 0.0.1

### Bug Fixes
  - (tag) exclude VERSION and CHANGELOG.md from pre-tag dirty check
  - (ci) configure git default branch to silence hints during spec tests
  - (ci) install shellspec to user space and export PATH
  - (ci) correct YAML escaping for multiline release notes and quote workflow name

### [v1.1.0] - v1.1.0

### Features
  - (tag) automate release commit creation and working tree validation
  - (cli) add command-specific help and release tagging command
  - (version) implement predictive semantic versioning, prerequisite checks and scope validation fixes

### [v1.0.2] - test

- Routine maintenance, documentation updates, and operational improvements.

### [v1.0.1] - test

### Features
  - testttqwe
  - testttqwe
  - testttqwe
  - testttqwe
  - testttqwe
  - testttqwe
  - testttqwe
  - testttqwe
  - add updatescript function

### [v1.0.0] - first version

- Routine maintenance, documentation updates, and operational improvements.

### [v0.0.9] - test

- Routine maintenance, documentation updates, and operational improvements.

### [v0.0.8] - test

- Routine maintenance, documentation updates, and operational improvements.

### [v0.0.7] - test

- Routine maintenance, documentation updates, and operational improvements.

### [v0.0.6] - test

- Routine maintenance, documentation updates, and operational improvements.

### [v0.0.5] - test

- Routine maintenance, documentation updates, and operational improvements.

### [v0.0.4] - test

- Routine maintenance, documentation updates, and operational improvements.

### [v0.0.3] - test

- Routine maintenance, documentation updates, and operational improvements.

### [v0.0.2] - test

- Routine maintenance, documentation updates, and operational improvements.

### [v0.0.1] - test

### Features
  - testttqwe
  - testttqwe
  - testttqwe
  - testttqwe
  - testttqwe
  - testttqwe
  - testttqwe
  - testttqwe

### [nightly] - v2.2.0 - Gosplan Tag Defense & Gatekeeper Bureau

### Features
  - (hooks) implement pre-push and reference-transaction tag guards and CI check
  - (config) enforce global-only scope for tool update directives
  - (version) absorb breaking changes in X.0.0 pre-releases and promote on non-zero pre-releases
  - (hooks) provide detailed hooks audit, diffing, and intervention guide
  - (update) add check-update command and version pinning support
  - (help) display active version in all help headers
  - (validation) enhance prerequisite checks without awk dependency
  - (core) introduce modular dispatcher and development runner
  - (completion) add shell autocompletion for bash, zsh, and fish
  - (interactive) add pure shell terminal commit wizard
  - (lint) add history and pull request commit linting
  - (status) add repository status and health diagnostic command
  - (config) support custom types, scopes, and descriptor lookup
  - (tag) support release titles with -t and --title flags
  - (update) add update checking, release channels and hook version synchronization
  - (install) support global CLI installation to PATH with shell profile integration
  - (config) add hierarchical configuration system and cccp config CLI command
  - (hooks) use standalone portable wrapper scripts with version tracking
  - (config) standardize default flags to 0 and set base version to 0.0.1
  - (tag) automate release commit creation and working tree validation
  - (cli) add command-specific help and release tagging command
  - (version) implement predictive semantic versioning, prerequisite checks and scope validation fixes
  - add updatescript function
  - first version

### Bug Fixes
  - (version) target base version when latest tag is a pre-release
  - (core) establish single-source version injection and eliminate recursive invocations
  - (core) ensure safe sourcing and robust configuration hierarchy across modules
  - (changelog) omit empty section headings and add default release fallback
  - (tag) exclude VERSION and CHANGELOG.md from pre-tag dirty check
  - (ci) configure git default branch to silence hints during spec tests
  - (ci) install shellspec to user space and export PATH
  - (ci) correct YAML escaping for multiline release notes and quote workflow name

