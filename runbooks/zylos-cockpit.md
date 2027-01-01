# Runbook: Zylos Cockpit — Frontend WASM, PWA e Temas

**Versão:** 1.0
**Data:** 2026-11-05
**Autor:** Hermes Agent
**Gatilho:** UI não carrega, tema quebrado, SSE desconecta, ou problema de performance no frontend
**Público-alvo:** Frontend Dev / Support / QA
**Pré-requisitos:** Browser moderno (Chrome/Firefox/Edge), DevTools, acesso ao cockpit URL

---

## 1. Arquitetura

O Cockpit é o painel web do Zylos:
- **WASM core**: Lógica de renderização compilada de Rust para WebAssembly
- **PWA**: Service Worker para offline-first e caching
- **SSE**: Server-Sent Events para updates em tempo real
- **Temas**: CSS variables com suporte a dark/light/custom
- **State**: Reactive store sincronizado com gateway via SSE

## 2. Verificação de Saúde

```bash
# Health check do frontend
curl -s https://cockpit.example.com/health

# Versão do build
curl -s https://cockpit.example.com/version.json | jq .

# WASM bundle size
curl -sI https://cockpit.example.com/pkg/zylos_cockpit_bg.wasm | grep Content-Length
```

No browser DevTools:
- Console: zero erros críticos
- Network: SSE connection aberta (EventStream)
- Application > Service Workers: ativo e sem erros
- Performance: FCP < 2s, TTI < 3s

## 3. Troubleshooting

### 3.1 Tela branca / WASM não carrega
```
DevTools > Console:
- "Failed to fetch WASM" → Verificar CDN/network
- "RuntimeError: unreachable" → Bug no Rust code, abrir issue
- "WebAssembly.instantiateStreaming failed" → MIME type incorreto

Fix:
1. Hard refresh (Ctrl+Shift+R)
2. Clear cache + service worker unregister
3. Verificar Content-Type: application/wasm no server
```

### 3.2 SSE desconecta frequentemente
```
DevTools > Network > EventStream:
- Verificar retry interval
- Checar se há proxy/load balancer bufferizando SSE

Configurar no gateway:
  sse.keepalive_interval: 15s
  sse.retry_timeout: 30s

Workaround client-side:
  localStorage.setItem('zylos_sse_fallback', 'polling')
```

### 3.3 Tema não aplica / cores erradas
```css
/* Verificar CSS variables no DevTools > Elements > Computed */
--zylos-bg-primary
--zylos-text-primary
--zylos-accent

/* Reset tema para default */
localStorage.removeItem('zylos_theme')
location.reload()

/* Aplicar tema custom */
document.documentElement.setAttribute('data-theme', 'custom')
```

### 3.4 PWA não funciona offline
```
DevTools > Application > Service Workers:
- Verificar status "activated"
- Checar cache storage

Re-registrar SW:
navigator.serviceWorker.register('/sw.js').then(r => console.log(r))

Clear caches:
caches.keys().then(ks => ks.forEach(k => caches.delete(k)))
```

### 3.5 Performance degradada
```
DevTools > Performance:
- Record 10s de interação
- Verificar long tasks (>50ms)
- Checar memory leaks (Heap snapshot diff)

WASM profiling:
- Habilitar chrome://flags/#enable-webassembly-profiling
- Usar perf-record no Rust side
```

## 4. Build e Deploy

```bash
# Build WASM
cd apps/zylos-cockpit
wasm-pack build --target web --release

# Preview local
npm run dev

# Production build
npm run build
# Output: dist/ (static files)

# Deploy
rsync -avz dist/ deploy@cdn:/var/www/cockpit/
```

## 5. Validação Final

- [ ] Cockpit carrega em < 3s (Lighthouse Performance > 90)
- [ ] SSE mantém conexão estável por > 1h
- [ ] Tema dark/light troca instantaneamente
- [ ] PWA funciona offline (cache hit)
- [ ] Zero console errors em fluxo normal
- [ ] WASM bundle < 500KB gzipped

## 6. Referências

- Playbook: `arquivo/operacao/playbooks/deploy-release.md` (para frontend releases)
- SOAR: `runbooks/zylos-cockpit.md`
- Runbook relacionado: `runbooks/fase6-cockpit-wasm.md` (build detalhado)

## Complemento de 2026-12-25: telas e abas do cockpit

### Como usar (passo a passo simples)

1. Abra o cockpit no navegador. A barra lateral mostra as abas agrupadas em 7 áreas: Conversar, Agentes, Trabalho, Conhecimento, Qualidade, Governança e Sistema.
2. Clique numa aba na barra lateral. O painel da aba abre echama o gateway em 127.0.0.1:3000.
3. Se a aba é experimental (avatares, temas, reações, voz, colaboração, federação), ela só aparece com o Modo avançado ligado. O Modo avançado também mostra as experimentais na paleta de comandos.
4. Para ver o inventário das abas, rode o teste de navegador com `--inventario docs/cockpit-abas.md`. Ele abre cada aba e grava as rotas que ela chamou de verdade, o status e o que aparece.
5. Para conferir uma aba sem abrir o navegador, use `zylos-cli status` e veja se o gateway responde.
6. Para ver o que o zylos aprendeu sozinho, abra a aba Evolução ou rode `zylos-cli evolucao resumo`.

### Comandos, variáveis e falhas

| Comando | O que faz |
|---|---|
| `zylos-cli status` | Check gateway and subsystem health |
| `zylos-cli servico estado` | Mostra se o serviço está instalado e rodando, e como está o gateway |
| `zylos-cli servico iniciar` | Inicia o serviço já instalado |
| `zylos-cli logs` | Acompanha os eventos do gateway ao vivo (o mesmo fluxo do cockpit) |
| `zylos-cli execucao listar` | Lista as execuções mais recentes |
| `zylos-cli execucao descrever <ID>` | Mostra os detalhes de uma execução pelo id |
| Variáveis do teste de navegador | `ZYLOS_NAV_DIST`, `ZYLOS_NAV_GATEWAY`, `ZYLOS_NAV_SAIDA`, `ZYLOS_NAV_ABAS`, `ZYLOS_NAV_DALTONISMO`, `ZYLOS_NAV_AXE`, `ZYLOS_NAV_SEM_AXE`, `ZYLOS_NAV_INTERATIVO_MS` |
| Variáveis de idioma | `zylos-idioma` (localStorage), `zylos-modo-avancado` (localStorage), `zylos-sidebar-collapsed` (localStorage), `zylos-sidebar-area-<area>` (localStorage) |
| Variáveis de gateway | `ZYLOS_SEARXNG_URL` |
| Arquivos de dados | `data/personalities.db`, `data/goals.db`, `~/.zylos/conhecimento`, `~/.zylos/cli.toml`, `~/.zylos/modelos`, `apps/zylos-cockpit/abas_rotas.txt`, `docs/cockpit-abas.md`, `apps/zylos-cockpit/dist`, `target/debug/zylos-gateway`, `target/navegador`, `apps/zylos-cockpit/src/components/projetos_panel.rs`, `apps/zylos-cockpit/src/components/evolucao_panel.rs`, `apps/zylos-gateway/tests/evolucao_api.rs`, `apps/zylos-cli/src/evolucao.rs`, `apps/zylos-gateway/src/rotas_abas.rs`, `apps/zylos-cockpit/src/components/personalities_panel.rs`, `apps/zylos-cockpit/src/components/skills_panel.rs`, `apps/zylos-cockpit/src/components/goals_panel.rs`, `apps/zylos-cockpit/src/components/swarm_dag_panel.rs`, `apps/zylos-cockpit/src/components/tasks_dag.rs`, `apps/zylos-cockpit/src/components/rastro_visual.rs`, `apps/zylos-cockpit/src/components/linha_do_tempo.rs`, `apps/zylos-cockpit/src/components/rastreios_panel.rs`, `apps/zylos-cockpit/src/components/linha_do_tempo.rs`, `apps/zylos-cockpit/src/components/vivo.rs`, `apps/zylos-cockpit/src/components/collapsible_sidebar.rs`, `apps/zylos-cockpit/src/components/collab_panel.rs`, `apps/zylos-cockpit/src/components/auth_login.rs`, `apps/zylos-cockpit/src/tabs.rs`, `apps/zylos-cockpit/src/i18n.rs`, `apps/zylos-cockpit/navegador/src/main.rs`, `apps/zylos-cockpit/navegador/src/relatorio.rs`, `crates/zylos-evolucao/src/resumo.rs`, `crates/zylos-regressao/src/repetir.rs` |
| Rotas do gateway | `GET /api/v1/bots`, `POST /api/v1/presenca`, `GET /api/v1/personalities`, `POST /api/v1/personalities`, `GET /api/v1/personalities/:slug`, `DELETE /api/v1/personalities/:slug`, `GET /api/v1/skills/instaladas`, `GET /api/v1/skills/instaladas/:nome`, `GET /api/v1/skills/contracts`, `GET /api/v1/goals`, `POST /api/v1/goals`, `POST /api/v1/goals/:id/status`, `POST /api/v1/goals/:id/krs`, `POST /api/v1/goals/krs/:kr`, `GET /api/v1/goals/:id/detalhe`, `GET /api/v1/execucoes?limite=100`, `GET /api/v1/empresas`, `GET /api/v1/empresas/:nome/quadro`, `GET /api/v1/execucoes/:id/rastro`, `GET /api/v1/execucoes`, `GET /api/v1/execucoes/:id`, `POST /api/v1/execucoes/:id/bifurcar`, `GET /api/v1/crawl`, `GET /api/v1/projetos`, `GET /api/v1/evolucao/resumo`, `GET /api/v1/evolucao/propostas`, `GET /api/v1/evolucao/historico`, `POST /api/v1/evolucao/desfazer`, `GET /api/v1/crdt/sync/:doc_id`, `/rotas/abas` |
| Ferramentas | `skills.listar`, `skills.ler`, `zylos.custo_usd`, `zylos.passo`, `web.ler`, `humano.perguntar` |
| Constantes | `TEMPO_PAINEL: Duration = Duration::from_secs(20)`, `TEMPO_PARADO: Duration = Duration::from_secs(12)`, `TOTAL: usize = 300`, `ABAS_ROTAS: &str = include_str!("../abas_rotas.txt")`, `CHAVE_MODO_AVANCADO: &str = "zylos-modo-avancado"`, `CHAVE_IDIOMA: &str = "zylos-idioma"`, `PERIODO_SEGUNDOS: u64 = 3`, `REACOES_RAPIDAS: [&str; 3] = ["👍", "✅", "👀"]`, `PASTA_SEGUNDOS: u64 = 300`, `DESVIO_SEGUNDOS: u64 = 600`, `DESVIO_TETO: usize = 150_000` |
| Sintoma | Causa provável | Conserto |
|---|---|---|
| Aba não aparece na barra lateral | A aba é experimental e o Modo avançado está desligado | Ligue o Modo avançado |
| Aba abre mas não mostra nada | A aba é local (Logs, Voz, Temas, Colaboração) e não chama rota do gateway | Verifique se a aba é local; senão, rode o teste de navegador com `--inventario docs/cockpit-abas.md` |
| Erro no console ou requisição 4xx/5xx | O gateway não respondeu ou a rota falhou | Rode `zylos-cli status` e confira o gateway em 127.0.0.1:3000 |
| Painel fica consultando sem parar depois de trocar de aba | Laço antigo sem fim (antes do F23.5) | Atualize o cockpit; os laços param com `Vivo` |
| Aba Evolução não abre ou resumo não vem | Código pronto, sem prova em uso real (🟡) | Abra a aba no app e confira o resumo pelo canal; pendente para ✅ |
| Aba Projetos não mostra selo ou cartões | Código pronto, sem prova em uso real (🟡) | Abra um projeto e confira o resumo de fora |
| O menu do celular não abre | O WebView do Android é anterior ao 114, que não tem menu nativo | Atualize o "Android System WebView" na loja do aparelho |
| Texto aparece só em inglês | Idioma guardado em `zylos-idioma` | Troque o idioma no navegador; a página recarrega |

### Limites e riscos

- O inventário `docs/cockpit-abas.md` é gerado pelo teste de navegador; não edite à mão.
- Abas experimentais só aparecem com o Modo avançado; fora dele, a paleta de comandos também as esconde.
- O teste de navegador mede o tempo até interativo com CPU 4x mais lenta e rede de 20 Mbit/s/40 ms; acima de 3 s (`ZYLOS_NAV_INTERATIVO_MS`) a linha `abertura` vira erro.
- O CI segue barrando módulo principal acima de 1 MB gzip.
- As janelas usam o `<dialog>` do próprio navegador e o menu do celular usa `popover` (85.12). O `<dialog>` existe desde o WebView do Android 37 e o Edge 79; o `popover`, desde o 114 nos dois. Não há plano B abaixo disso.
- Itens 🟡 têm código pronto, mas ainda sem prova em uso real: 31.7, 33.7 e 85.12.
- O código não oferece um comando para isso: gerar o inventário é pelo teste de navegador, não pela CLI.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 23.1 | Inventário das abas | `docs/cockpit-abas.md` gerado pelo teste de navegador (`--inventario`): rotas que cada aba chamou de verdade, status, o que aparece e a situação (real / sem rota / erro; o SOAR sai como "sem rota", junto com as abas locais Logs, Voz, Temas e Colaboração) |
| 23.2 | Consertar as três conhecidas | Personalidades: `GET/POST /personalities`, `GET/DELETE /personalities/:slug`, registro em disco (`data/personalities.db`) com as padrão; painel lista, filtra, cria e apaga, sem "Sprint". Skills: `GET /skills/instaladas(/:nome)` (as mesmas pastas de `skills.listar`), painel com instruções e "Testar no chat"; o painel de benchmark falso (`benchmarks.rs`) saiu. Documentos (cortado) |
| 23.3 | Reduzir as abas | `tabs::Area` com 7 áreas (Conversar, Agentes, Trabalho, Conhecimento, Qualidade, Governança, Sistema); 6 experimentais (avatares, temas, reações, voz, colaboração, federação) só com "Modo avançado"; teste `cada_aba_mora_em_uma_area_so`; a paleta de comandos também esconde as experimentais fora do Modo avançado, lido ao carregar a página (`build_static_index_has_pages_and_commands`) (cortado) |
| 23.4 | Teste de navegador por aba | crate `zylos-cockpit-navegador` (Rust, WebDriver no chromedriver): gateway real com dados vazios, abre cada aba pela barra, falha com erro de console (SEVERE) ou requisição 4xx/5xx/falha de rede, salva captura por aba e relatório; job `navegador` no CI |
| 23.5 | Remover simulação | Metas com escrita real (`POST /goals`, `/goals/:id/status`, `/goals/:id/krs`, `/goals/krs/:kr`, `GET /goals/:id/detalhe`; em disco `data/goals.db`) e painel de OKRs; Tarefas = quadro de todas as empresas; DAG do Swarm = árvore real de execuções e subagentes (`pai_id` no resumo da execução); laços de consulta param ao fechar a aba (`components/vivo.rs`); o teste de navegador ganhou (cortado) |
| 23.6 | Acessibilidade | axe-core (baixado no teste, conferido por sha256) roda em cada aba do teste de navegador e cada violação WCAG 2.1 A/AA vira erro; corrigidos: `aria-*` proibido no contêiner de avisos, contraste do texto apagado, `select` sem nome, região rolável sem foco, lista com `div`; jornada "aprovação pelo teclado" cria um pedido, vai com Tab até "Permitir uma vez" e aperta Enter, e confere no (cortado) |
| 23.7 | Desempenho | O teste de navegador mede o tempo até interativo com CPU 4x mais lenta e rede de 20 Mbit/s/40 ms: frio (primeira visita, sem cache) até a casca montar, quente até barra lateral e painel sem esqueleto; acima de 3 s (`ZYLOS_NAV_INTERATIVO_MS`) a linha `abertura` vira erro. Abas pesadas já vão no módulo `extras` carregado sob demanda; o CI segue barrando módulo principal acima de 1 MB gzip (cortado) |
| 23.8 | i18n completa | Texto de tela com as duas línguas lado a lado: `t!("Salvar", "Save")` e `tf!("{n} casos", "{n} cases")` (esquecer o inglês não compila); cerca de 1.100 textos das telas, avisos, erros e rótulos traduzidos, e os painéis que estavam em inglês (Segurança, Consciência dos agentes, Evolução de skills, Governança, Auditor da frota) ganharam o português. O idioma fica no navegador (`zy (cortado) |
| 23.9 | Rastro visual estilo LangSmith | Aba Execuções: cascata de spans (`GET /execucoes/:id/rastro`) com início e duração em escala, tokens e custo por passo; subagentes aninhados depois do passo que os criou; abrir um span mostra os atributos e "Bifurcar daqui (passo N)"; "Comparar com..." põe duas execuções lado a lado (tabela B − A e as duas cascatas). Código em `components/rastro_visual.rs` + `linha_do (cortado) |
| 30.7 | Cockpit: programa e chamadas filhas | `linha_do_tempo.rs`: passo do programa mostra linguagem, número de chamadas e o código; filhos com "↳ … (no programa do passo N)"; teste `programa_e_chamadas_filhas` |
| 31.7 | Cockpit: aba Projetos com testes de navegador | `apps/zylos-cockpit/src/components/projetos_panel.rs` (`PainelProjetos`, na aba que passou a se chamar Projetos, com Empresas embaixo): lista com selo "precisa de você" e cartões abertos; ao abrir avisa `/presenca` e mostra o resumo de fora; barra de conversas (32.10) ordenada por estado com checklist x/y, Parar (lembra em 1 h) e Retomar; chat princi (cortado) |
| 33.7 | Aba Evolução no cockpit e resumo diário | `apps/zylos-cockpit/src/components/evolucao_panel.rs` (Evolução, área Conhecimento) com gasto, propostas, histórico e Desfazer; CLI `zylos-cli evolucao` (resumo, histórico, propostas, aprovar, rejeitar, desfazer); `ResumoDiario` gravado quando o dia vira |
| F39.76 | Abas do painel deixam de ser fachada: o que o servidor não tem não aparece para o usuário | `toda_aba_tem_rota_no_gateway` |
| 85.12 | Janelas e menus nativos: abrir, percorrer e fechar só com o teclado, e o foco volta ao botão | `apps/zylos-cockpit/src/components/janela.rs`; jornadas `janela_pelo_teclado` e `menu_do_celular` em `apps/zylos-cockpit/navegador/src/main.rs` |

## Ver também

- [PB-Cloudflare-Pages-Setup — Configuração de Deploy Preview e Produção](../playbooks/pb-cloudflare-pages-setup.md)
- [PB-E2E-Test-Setup — Testes E2E do Cockpit no Navegador (Headless)](../playbooks/pb-e2e-test-setup.md)
- [POP-Critical-CSS-Extraction — Caminho Crítico de Renderização do Cockpit](../playbooks/pop-critical-css-extraction.md)
- [POP-Image-Optimization — Ícones, WebP e Lazy Loading do Cockpit](../playbooks/pop-image-optimization.md)
- [POP-Resource-Hints — Preload, Preconnect e Cache do Cockpit](../playbooks/pop-resource-hints.md)
- [POP: Resetar Layout da Topologia do Swarm](../playbooks/pop-topology-reset-layout.md)
- [Runbook — Fase 6: LIVE_COMMUNICATION](fase6-live-communication.md)
