> Rascunho: z-ai/glm-5.3. Revisão provisória: XiaomiMiMo/MiMo-V2.6-Pro. Revisão Opus e auditoria Fable: pendentes.

O relatório corrigido está pronto. Como não há ferramentas externas necessárias, devolvo o relatório completo com as correções aplicadas:

# microsoft/agent-governance-toolkit — relatório espectro

## Veredito (uma frase)
O código exibido comprova um sanitizador de saída de agente de alta qualidade e um pipeline de fuzzing/CI de cadeia de suprimentos maduro; nada além disso é afirmado neste relatório.

## O que o repositório faz de verdade (lido no código)
1. Trata a saída do agente de IA como conteúdo não confiável por padrão: o cabeçalho do sanitizador lista explicitamente ANSI, controles bidi, zero-width, injeção HTML/Markdown, comandos de workflow do GitHub/Azure, @-mentions, OSC-8 e payloads de injeção de prompt como ameaças. Âncora: `.github/actions/ai-agent-runner/lib/sanitize.mjs`, símbolo `sanitizeForComment`.
2. Normaliza NFKC antes de filtrar, para que variantes de compatibilidade (largura cheia, ligaduras) não contornem os filtros de classe de caractere. Âncora: `.github/actions/ai-agent-runner/lib/sanitize.mjs`, `sanitizeForComment`.
3. Remove sequências ANSI CSI, códigos de controle C1 (U+0080–U+009F) e hyperlinks OSC-8 (vetor de link clicável para host controlado por atacante). Âncora: `.github/actions/ai-agent-runner/lib/sanitize.mjs`, constantes `ANSI_CSI`, `ANSI_C1`, `OSC8`.
4. Remove controles invisíveis (bidi LRE/RLE/PDF/LRI/RLI/FSI/PDI, zero-width ZWSP/ZWNJ/ZWJ/WJ/BOM) que reordenam texto renderizado e quebram `@user` em pedaços que sobrevivem a regex ingênua. Âncora: `.github/actions/ai-agent-runner/lib/sanitize.mjs`, constante `INVISIBLE_CONTROLS`.
5. Remove comentários HTML em laço até não sobrar marcador, porque uma passada única reduzida de comentários aninhados volta a produzir `<!-- ... -->`. Âncora: `.github/actions/ai-agent-runner/lib/sanitize.mjs`, função `stripHtmlComments`.
6. Neutraliza @-mentions em todas as codificações que o GitHub renderiza: `@` ASCII, `＠` (U+FF20), entidades decimais e hexadecimais; remove os controles invisíveis antes, para impedir `@<ZWSP>user` se recompor depois. Âncora: `.github/actions/ai-agent-runner/lib/sanitize.mjs`, função `neutralizeMentions`.
7. Filtra comandos de workflow do GitHub (`::error::` etc.) e marcadores de resumo (`##[...]`) linha a linha, e escapa `<` e `>` no final. Âncora: `.github/actions/ai-agent-runner/lib/sanitize.mjs`, `sanitizeForComment`.
8. Separa dois caminhos de consumo: texto para comentário/summary passa por `sanitizeForComment` (com teto de bytes, 60.000 e 180); texto para bloco `run:` de shell passa **somente** por `toShellSafe` (base64), porque sanitizado ainda contém backticks, expansões `$` e substituição de comando. Âncora: `.github/actions/ai-agent-runner/lib/sanitize.mjs`, `toShellSafe` e `truncateUtf8`.
9. O arquivo é testável por terceiros: testes em Python importam as exportações nomeadas via processo Node filho, e `action.yml` concatena o arquivo à frente do corpo gerado do runner. Âncora: `.github/actions/ai-agent-runner/lib/sanitize.mjs`, comentário de cabeçalho.
10. O build de fuzzing instala todos os pacotes de governança antes de compilar os targets e falha alto se qualquer instalação falhar, para não produzir fuzzers que não exercitem código nenhum. Âncora: `.clusterfuzzlite/build.sh`, loop `for fuzzer in $(find ... -name 'fuzz_*.py')` (os próprios arquivos de target não estão na árvore exibida; só o script que os descobre está).
11. O pacote Python do SDK nativo (motor de política) é construído com maturin a partir do caminho `./policy-engine/sdk/python` referenciado no script, e o fuzzing de Python usa atheris com target explícito para não instrumentar macros procedurais com flags de sanitizer. Âncora: `.clusterfuzzlite/build.sh`, linhas iniciais.
12. Empacotamento em camadas: pacotes consolidados `agent-governance-toolkit-{core,cli,integrations,protocols}` ainda não publicados no PyPI, mais pacotes legados `agent-os`, `agent-mesh`, `agent-compliance`, `agt-policies` que dependem deles; os consolidados são pré-instalados com `--no-deps` a partir do checkout local. Âncora: `.clusterfuzzlite/build.sh`, bloco `pip3 install --no-deps`.
13. CI extenso de cadeia de suprimentos e qualidade visível na árvore: SBOM (`sbom.yml`, `sbom-diff.yml`, `sbom-diff-comment.yml`), Scorecard (`scorecard.yml`), CodeQL, secret-scanning, gitleaks (config `.gitleaks.toml`), license-headers, policy-validation, redteam-benchmark, dependency-review, weekly-security-audit. Âncora: `.github/workflows/supply-chain-check.yml` e demais arquivos da árvore `.github/workflows/`.
14. Governança formal do próprio repositório como projeto: CHARTER.md, GOVERNANCE.md, MAINTAINERS.md, TRADEMARKS.md, ANTITRUST.md, SECURITY.md na raiz. Âncora: `GOVERNANCE.md`.

Nota de escopo: a árvore exibida não inclui `agent-governance-rust/agentmesh/src/lib.rs`, `agent-governance-opencode/src/index.mjs` nem `agent-governance-claude-code/lib/poisoning.mjs`, e nenhum dos símbolos `execute_with_governance`, `HashChainVerifier`, `EUAIActRiskClassifier`, `RingEnforcer`, `KillSwitch`, `PromptInjectionDetector`, `AgtGovernance` aparece nos arquivos exibidos. Afirmações sobre eles e sobre perfis advisory/balanced/strict foram retiradas deste relatório. Reabrir esses arquivos antes de citar qualquer símbolo.

## Mecanismos que valem para o zylos
- **Sanitização de saída de agente como superfície de ataque de primeira classe.** Onde: `.github/actions/ai-agent-runner/lib/sanitize.mjs`, `sanitizeForComment`. Por quê: o zylos devolve saída de modelo ao humano no cockpit e no Telegram e hoje não trata bidi, ANSI, OSC-8, C1 nem @-mentions; a sequência documentada (NFKC → invisíveis → OSC-8/CSI/C1 → comentários HTML em laço → filtro de comandos de workflow → escape → mentions → teto de bytes) é portável quase literal.
- **Dois canais de consumo com regras distintas.** Onde: `.github/actions/ai-agent-runner/lib/sanitize.mjs`, `toShellSafe`. Por quê: no zylos, saída que volta para humano e saída que vira argumento de comando/deep link são caminhos diferentes; sanitizar para exibição não qualifica para injeção em shell.
- **Fuzzing que não pode ser vazio.** Onde: `.clusterfuzzlite/build.sh`, loop de targets. Por quê: o zylos planeja fuzzing no 26.2; falhar alto quando o pacote alvo não instala evita falsa sensação de cobertura.
- **Camadas de empacotamento com shims legados.** Onde: `.clusterfuzzlite/build.sh`, bloco `--no-deps`. Por quê: o zylos tem vários crates órfãos (F24); o padrão "pacote consolidado + shims temporários" é referência para a reorganização.
- **Governança do repositório como artefato formal.** Onde: `GOVERNANCE.md`. Por quê: barato de imitar; o zylos não tem SECURITY.md/CHARTER equivalentes como compromisso versionado.

## O que já existe no plano do zylos
- Sanitização/egress básico: 14.3 (egress de verdade) e 32.1 (marcador de conteúdo não confiável com nonce) já cobrem filtragem na ida; o sanitizador de saída complementa, não substitui.
- Fuzzing e testes de propriedade: 26.2 (cargo fuzz para egress e parser de argumentos) e 26.3 (proptest para mascaramento de chaves) já cobrem a prática; o detalhe "instalar o alvo antes de fuzzar" é ajuste operacional, não item novo.
- SBOM, proveniência e auditoria de dependências: 26.6 (cargo cyclonedx, atestado) e 13.9 (cargo deny) e 35.11 (quarentena de dependências novas).
- Reorganização de crates órfãos: F24.
- Documentação de segurança e modelo de ameaças: 26.1.

## O que construir no zylos (como e por quê)
Só o que não está no índice: sanitizar a **saída** do agente voltada ao humano (o 14.3/32.1 tratam a entrada).

- **Sanitizador de saída de agente**: `crates/zylos-egress/src/sanitizador_saida.rs`. Passos: portar a sequência do sanitize.mjs (NFKC → controles invisíveis → OSC-8/ANSI CSI/C1 → comentários HTML em laço → filtro de comandos tipo `::`/`##[...]` → escape de `<`/`>` → neutralização de mentions em todas as codificações → teto de bytes), com dois modos: texto para exibição (cockpit, Telegram) e texto que vira argumento de comando (reduzir a alfabeto fixo, como o base64 de `toShellSafe`). Ligar no caminho de resposta do agente (14.5/14.6) para que cada saída exibida passe pelo filtro. Testes de propriedade no 26.3 com um payload de cada classe. Riscos: baixo; cuidado apenas para não corromper Markdown legítimo (o escape de `<`/`>` afeta blocos de código — decidir se escapa só fora de code fence).

## Itens propostos
| Item | Prio | Esforço | O que muda para o usuário | Aceite verificável |
|---|---|---|---|---|
| F39.59 Sanitizador de saída de agente (NFKC, controles bidi/zero-width, ANSI CSI/C1, OSC-8, comentários HTML, comandos de workflow, @-mentions, teto de bytes) aplicado a toda resposta exibida no cockpit e canais | P1 | 2 d | Nenhuma saída de modelo reordena texto renderizado, abre link fantasma ou injeta comando de terminal no cockpit/Telegram | Testes de propriedade: nenhum payload das classes documentadas sobrevive ao filtro; caso de teste por classe; snapshot de comentário legítimo com code fence não corrompido |

## Licença e riscos de reaproveitamento
MIT (na raiz do repositório) e o sanitize.mjs tem cabeçalho de licença MIT da Microsoft. Porta do sanitizador permitida com crédito. Riscos: o restante do monorepo (SDK nativo, motor de política, hooks por CLI) não estava no código exibido — não citar símbolos nem desenhar mecanismos a partir dele sem reabrir os arquivos. O sanitizador é JS/Node; a porta para Rust precisa recriar os casos de teste, não só o código.

## Recomendação (uma linha)
Assumir F39.59 (P1, 2 dias, risco baixo) e reabrir num próximo campanha os diretórios que não vieram na árvore (`policy-engine/`, `agent-governance-python/` com os targets de fuzz, e os hooks por CLI) antes de avaliar quaisquer mecanismos de governança além do sanitizador.

---

Resumo das correções: (1) removida do veredito a menção ao SDK Rust `agentmesh`; (2) âncora do item 10 deixou de citar `fuzz_*.py` como arquivo e descreve o `find` no `build.sh`; (3) item 11 passou a citar o caminho como referência dentro do script, não como arquivo da árvore; (4) nota de escopo agora lista também os símbolos inexistentes; (5) recomendação final não cita mais `agentmesh/src/lib.rs`. Nada mais foi alterado.

## Conferência automática das âncoras

13 caminhos citados; todos encontrados na árvore do repositório. 17 símbolos citados; não achados nos arquivos lidos: `execute_with_governance`, `HashChainVerifier`, `EUAIActRiskClassifier`, `RingEnforcer`, `KillSwitch`, `PromptInjectionDetector`, `AgtGovernance`. Houve um passe de correção das âncoras.
