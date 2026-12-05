> Rascunho: z-ai/glm-5.3 com revisão provisória MiMo-V2.6-Pro. Revisão: claude-opus-5-5. Auditoria: claude-fable-5.2.

# microsoft/agent-governance-toolkit — relatório espectro

## Veredito (uma frase)
O código mostrado comprova um conjunto de hooks de governança por CLI (Claude Code, Codex, Copilot, Antigravity) com política em camadas, decisão fail-closed, log de auditoria com cadeia de hash à prova de truncamento, instaladores idempotentes com manifesto e um pipeline de fuzzing/CI maduro; o sanitizador de saída citado no rascunho não tem corpo mostrado e foi retirado.

## O que o repositório faz de verdade (lido no código)
1. Hooks do Codex espelham o esquema do Claude Code e só diferem no caminho de estado (`CODEX_HOME` em vez do diretório `~/.claude` do host Claude Code). Âncora: `agent-governance-codex-cli/hooks/pre-tool-use.mjs`, `pre-tool-use.mjs` (bloco inicial de imports).
2. Falha de política é fail-closed: qualquer erro no hook de ferramenta nega a chamada e encerra com código 2, não deixa passar. Âncora: `agent-governance-codex-cli/hooks/pre-tool-use.mjs`, bloco `catch` final.
3. Política em três camadas com rebaixamento gracioso: política do usuário (`USER_POLICY_RELATIVE_PATH = [".codex", "agt", "policy.json"]` resolvido sob `$CODEX_HOME`/home, ou env) → política padrão embutida → política mínima de fallback, e o resultado informa a fonte. Âncora: `agent-governance-claude-code/lib/policy.mjs`, `loadPolicy`.
4. Toda decisão de prompt e de ferramenta passa por `policyEngine.evaluateWithBackends` do SDK, com `deny`/`review`/`allow`, e cada decisão é registrada em auditoria. Âncora: `agent-governance-claude-code/lib/policy.mjs`, `evaluatePromptSubmission` e `evaluatePreToolUse`.
5. A mesma decisão `review` vira coisas diferentes por host: no Codex vira `deny` (o host não tem revisão interativa), no Claude Code vira `ask`. Âncora: `agent-governance-codex-cli/lib/policy.mjs` (`evaluatePreToolUse`, ramo `review`) contra `agent-governance-claude-code/lib/policy.mjs` (mesmo símbolo, ramo `ask`).
6. O log de auditoria é uma cadeia de hash SHA-256 com gênese `0…0`, verificada com `timingSafeEqual`; anexar falha fechado se a cadeia existente não verifica. Âncora: `agent-governance-codex-cli/lib/audit.mjs`, `appendAuditEntry` e `verifyAuditEntries`.
7. Rotação do log com "seam": ao exceder o teto (10.000 entradas), o hash da última entrada removida vira âncora da cadeia sobrevivente, para que truncamento não quebre a verificação permanentemente. Âncora: `agent-governance-codex-cli/lib/audit.mjs`, bloco de eviction em `appendAuditEntry`.
8. Formato legado (array puro) é sempre re-ancorado ao hash gênese, comentário explícito: derivar a âncora da cabeça permitiria apagar um prefixo do log sem detectar. Âncora: `agent-governance-claude-code/lib/audit.mjs`, `loadAuditFile` (comentário sobre `seamHash: null`).
9. Gravação atômica do log: escreve em `.tmp-<pid>` e faz `rename`. Âncora: `agent-governance-codex-cli/lib/audit.mjs`, `writeAuditFile`.
10. Injeção de contexto de defesa de prompt na abertura de sessão: lista fixa de instruções (tratar conteúdo externo como não confiável, homoglifos, limites de comprimento) mais relatório de "grade" de defesa de prompt. Âncora: `agent-governance-claude-code/lib/policy.mjs`, `PRODUCTION_GUARD_CONTEXT` e `buildSessionStartResult`.
11. Tokenizador de shell delimitado (não avaliador) para classificar `rm -rf`: detecta deleção recursiva+forçada e valida alvos de limpeza contra lista fixa (`node_modules`, `dist`, `target`…), marcando substituições `$()` como fragmento dinâmico opaco. Âncora: `agent-governance-claude-code/lib/recursive-delete.mjs`, `matchesRecursiveDeleteCommand`, `isSafeShellCleanupCommand`, `SAFE_CLEANUP_TARGETS`.
12. Servidor MCP local com dois só ferramentas de leitura (`agt_policy_status`, `agt_policy_check_text`), transporte stdio com delimitação por linha nova, limites de cabeçalho (8 KiB) e de quadro (5 MiB) e validação de `_meta` stateless. Âncora: `agent-governance-claude-code/server/agt-mcp.mjs`, `TOOL_DEFINITIONS`, `drainBuffer`, `validateStatelessRequestMeta`.
13. Instalador do Codex faz leitura de confirmação (`codex plugin list`) em vez de confiar no código de saída, e falha alto se o plugin não registrar; no Windows, passa argumentos por variáveis de ambiente dentro de aspas para o `cmd.exe` não reinterpretar metacaracteres. Âncora: `agent-governance-codex-cli/bin/agt-codex.mjs`, `readPluginState`, `codex` (ramo `IS_WINDOWS`).
14. Instaladores Antigravity/Copilot instalam em palco temporário com manifesto de instalação gerenciada (`INSTALL_MANIFEST_NAME = ".agt-install-manifest.json"`), recusam sobrescrever instalação não gerenciada sem `--replace-unmanaged` e fazem rollback se o `rename` falhar. Âncora: `agent-governance-antigravity-cli/lib/cli.mjs`, `installPackage` e `uninstallPackage`.
15. Build de fuzzing instala todos os pacotes antes de compilar os alvos e falha alto ("fuzzers que não exercem código nenhum"), pré-instala os pacotes consolidados v4 não publicados com `--no-deps` antes dos shims legados (`agent-os`, `agent-mesh`, `agent-compliance`) e usa atheris/maturin com versão fixada. Âncora: `.clusterfuzzlite/build.sh`, comentários e blocos `pip3 install`.

Nota de escopo: `.github/actions/ai-agent-runner/lib/sanitize.mjs` existe na árvore, mas o corpo não foi exibido — todas as afirmações do rascunho sobre o sanitizador de saída (NFKC, ANSI, bidi, OSC-8, mentions e teto de bytes) foram retiradas. Os perfis `advisory/balanced/strict` existem como arquivos de configuração nas extensões (âncora: `agent-governance-antigravity-cli/assets/extensions/agt-global-policy/config/profiles/`), sem corpo analisado aqui.

## Mecanismos que valem para o zylos
- **Auditoria com cadeia de hash à prova de truncamento.** Onde: `agent-governance-codex-cli/lib/audit.mjs`, `appendAuditEntry`/`verifyAuditEntries`/`loadAuditFile`. Por quê: o livro de evidências do zylos (14.4) persiste entradas, mas o mecanismo de âncora de gênese + seam na rotação + verificação fail-closed no anexo é um desenho completo e testado que impede apagar prefixo do histórico.
- **Fail-closed como padrão de hook, com degrade gracioso da política.** Onde: `agent-governance-codex-cli/hooks/pre-tool-use.mjs` e `agent-governance-claude-code/lib/policy.mjs`, `loadPolicy`. Por quê: o zylos tem trait de governança (14.1) e ganchos (37.3); o padrão "erro = negar + auditar a falha" e a cascata usuário→embutido→fallback mínimo são diretamente portáveis.
- **Mesma decisão semântica, adaptação por host.** Onde: ramo `review` em `agent-governance-codex-cli/lib/policy.mjs` contra `agent-governance-claude-code/lib/policy.mjs`. Por quê: o zylos fala com vários hosts (MCP 27A, ACP 27C, CLI 37.4); quando o host não tem revisão interativa, recusar é mais honesto que permitir.
- **Tokenizador de shell delimitado para classificar comandos perigosos.** Onde: `agent-governance-claude-code/lib/recursive-delete.mjs`. Por quê: o 34.1 prevê classificador por raio de explosão; um tokenizer que trata `$()` como fragmento opaco e valida alvos contra lista fixa é o alicerce correto, melhor que regex.
- **Instalação gerenciada com manifesto e leitura de confirmação.** Onde: `agent-governance-antigravity-cli/lib/cli.mjs`, `installPackage`; `agent-governance-codex-cli/bin/agt-codex.mjs`, `readPluginState`. Por quê: instaladores do desktop/CLI do zylos (F19/F20) podem adotar manifesto de propriedade + rollback + verificação por leitura, em vez de confiar em código de saída.
- **Fuzzing que falha alto quando o alvo não instala.** Onde: `.clusterfuzzlite/build.sh`. Por quê: o 26.2 planeja `cargo fuzz`; o detalhe operacional evita falsa cobertura.

## O que já existe no plano do zylos
- Trait de governança e ganchos antes/depois de ferramenta: 14.1, 14.2, 37.3 — o desenho de hooks do AGT serve de referência, não é item novo.
- Livro de evidências persistente e verificador independente: 14.4, 14.5, 14.6, 14.10.
- Recibos de execução com HMAC e anti-replay: 35.1 — cobre autenticidade por execução; a cadeia de hash do log é complementar, mas o aceite de "histórico íntegro" já tem lar no plano.
- Assinatura Ed25519 de plugins/skills com anti-replay: 35.4 — cobre o análogo do manifesto de instalação gerenciada.
- Classificador de risco de comando por raio de explosão: 34.1 — cobre o uso do tokenizer; a implementação dele deve partir de um tokenizer delimitado.
- Fuzzing e testes de propriedade: 26.2, 26.3.
- Quarentena de dependências, cargo deny, SBOM: 13.9, 35.11, 26.6.
- Crates órfãos e reorganização com shims: F24.
- Modelo de ameaças e SECURITY.md: 26.1.
- Modos de permissão nomeados (inclui modo automático e revisão): 37.4.

## O que construir no zylos (como e por quê)
Sobra o que o plano não cobre: o detalhe de implementação da integridade do histórico (o 35.1 autentica cada execução, mas ninguém define cadeia + seam + fail-closed no livro) e a primitiva de tokenização de shell como componente reutilizável do 34.1.

- **Cadeia de hash no livro de evidências**: módulo `crates/zylos-agente/src/livro_cadeia.rs`. Passos: gênese fixa; cada entrada carrega `previous_hash`; verificação com comparação em tempo constante; na rotação por teto, guardar o hash da última entrada removida como âncora junto das sobreviventes; ao abrir o livro, verificar antes de anexar e falhar fechado; gravação atômica tmp+rename. Complementa 35.1 (recibo por execução) e 14.4 (livro); não duplica nenhum. Riscos: baixo; decidir o que entra no hash (não incluir campos mutáveis).
- **Tokenizer de shell delimitado reutilizável**: `crates/zylos-sandbox/src/shell_tokenizer.rs`. Passos: portar a estrutura do `recursive-delete.mjs` (tokens, aspas, substituições como fragmento `\0` opaco, wrappers `sudo/env/nice/timeout`, detecção de `rm -rf`); expor para o classificador do 34.1 e para o filtro do egress (14.3) quando o argumento for comando de shell. Riscos: médio — shell não é grammar fechada; cobrir com os testes de propriedade do 26.3 e nunca usar para executar, só para classificar.

## Itens propostos
| Item | Prio | Esforço | O que muda para o usuário | Aceite verificável |
|---|---|---|---|---|
| F39.56 Cadeia de hash com âncora de gênese, seam na rotação e anexo fail-closed no livro de evidências | P1 | 2 d | O histórico de decisões não pode ser truncado ou remendado sem detecção, mesmo após rotação | Teste: apagar prefixo e re-ancorar falha; rotação além do teto mantém verificação válida; anexo sobre log corrompido nega a execução |
| F39.57 Tokenizer de shell delimitado (substituições opacas, wrappers sudo/env/nice/timeout, detecção de `rm -rf`) como primitiva do 34.1 e do egress | P1 | 3 d | Comandos com `$()`, aspas e wrappers deixam de ser classificados por regex enganável | Testes de propriedade: nenhuma entrada com substituição é classificada como alvo seguro; casos do recursive-delete.mjs portados e passando |

## Licença e riscos de reaproveitamento
MIT (raiz; cabeçalhos "Copyright (c) Microsoft Corporation, MIT License" nos arquivos lidos). Porta permitida com crédito; o `recursive-delete.mjs` ainda credita código de PRs terceiros sob MIT — manter a atribuição na porta. Riscos: o SDK `@microsoft/agent-governance-sdk` (motor de política real) não veio no código exibido — não afirmar o que `evaluateWithBackends` faz por dentro; o sanitizador de saída (`.github/actions/ai-agent-runner/lib/sanitize.mjs`) precisa ser reaberto antes de qualquer afirmação; o tokenizador é JS e a porta Rust exige recriar os casos de teste, não só o código.

## Recomendação (uma linha)
Assumir F39.56 e F39.57 (P1, 5 dias somados) e reabrir o `sanitize.mjs` e o SDK de política numa próxima campanha antes de citar qualquer mecanismo além dos hooks, auditoria e instaladores aqui verificados.

## Auditoria independente

Veredito da auditoria: APROVADO COM RESSALVAS
1. Todas as âncoras citadas existem na árvore e no código exibido (policy.mjs, audit.mjs, recursive-delete.mjs, agt-mcp.mjs, cli.mjs, agt-codex.mjs, build.sh); nenhum símbolo inventado.
2. A afirmação central "cadeia de hash à prova de truncamento" é exagerada: o próprio comentário "ponytail" em `agent-governance-claude-code/lib/audit.mjs` admite que a cadeia não tem chave e "cannot authenticate the format or detect an attacker who recomputes its anchor and hashes" — quem pode escrever o arquivo pode remontar o log inteiro sem detecção. O relatório omite isso no veredito, embora o código o declare.
3. Item 2 correto: o `catch` final dos hooks Codex escreve stderr e sai com código 2; `evaluatePreToolUse` nega em erro de política quando `denyOnPolicyError`.
4. Item 5 correto e verificado: ramo `review` vira `deny` no Codex e `ask` no Claude Code, exatamente como descrito.
5. Item 8 correto: `loadAuditFile` re-ancora array legado ao gênese, com o comentário citado.
6. Ressalva menor no item 12: o MCP não é "delimitação por linha nova" exclusiva — `drainBuffer` aceita também framing `Content-Length`; os limites de 8 KiB/5 MiB e `validateStatelessRequestMeta` conferem.
7. Sem duplicação com o plano: F39.56 complementa 35.1/14.4 (que cobrem recibo por execução e livro, não a cadeia/seam) e F39.57 se posiciona como primitiva do 34.1 — enquadramento honesto.
8. O relatório é transparente ao retirar o sanitizador (`sanitize.mjs` sem corpo) e o SDK `evaluateWithBackends` (importado, corpo não exibido); as afirmações sobre o motor não extrapolam o código.
9. Prioridade P1 para ambos os itens é razoável dado o risco apontado; esforço (2 d/3 d) plausível, com o risco correto de que a porta Rust exige recriar os testes.

## Conferência automática das âncoras

12 caminhos citados; não encontrados na árvore: `~/.claude`. 36 símbolos citados; todos achados nos arquivos lidos. Houve um passe de correção das âncoras.
