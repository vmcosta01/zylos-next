<!-- modelo: XiaomiMiMo/MiMo-V2.6-Pro[1m] via GhostCLI (claude-opus-5-5 e claude-fable-5.2[1m] falharam: instáveis) -->

**Revisão do relatório** (conferido contra as 10 respostas, o PR #290 e o plano)

1. **Duplicação / sobreposição com o plano**

- **Item 8 (convergir sem reescrever)** — p1 recomenda o mesmo comando; não duplica item do plano, mas duplica **33.16** (auditor de deriva doc × código) e **50.8** (desvio plano × código) em parte. O relatório já lista 33.16 como "o zylos já tem", mas o item 8 ainda entra separado. Ação: fundir no item 1 (plano e tarefas) como sub-modo de retomada, ou citar explicitamente a diferença ("33.16 só relata; o 8 gera tarefas"). Cortar sozinho não vale 3 dias.
- **Item 3 (conferência de consistência)** — parcialmente coberto por **48.3** (portão de gravidade) e **50.1/50.2** (gravidade/sintetizador). A diferença real é o cruzamento spec × plano × tarefas, que o plano não tem. Ação: reescrever o texto para citar 50.1/50.2 como base e o que é novo.
- **Item 5 (arquivos com dono)** — sobrepõe **51.4** (`skills.lock` com impressão digital) e **46.10** (`zylos-artefatos` com SHA-256). O relatório não cita nenhum dos dois. Ação: reescrever como extensão do 51.4/46.10 para todo artefato gravado fora do zylos (incluindo o "desinscrever" da 57.1), senão parecerá coisa nova.
- **Item 13 (erros iguais em todo lugar)** — parcialmente coberto por **27.1** (núcleo MCP compartilhado). O relatório p9 diz isso claramente ("parcialmente em 27.1"). Ação: citar 27.1 e focar só na enum fechada de erros + `retryable` + versão de contrato.
- Nenhum item duplica outro item da própria lista 1–14 de forma grave; o 11 (skill com volta atrás) é bem delimitado como "o que os mods já fazem, levado às skills".

2. **Afirmações erradas ou exageradas**

- **"O catálogo de mods (41.14) é assinado, mas não separa 'só listar' de 'pode instalar'"** — correto, mas o relatório omite que **35.4** já dá assinatura Ed25519 com anti-replay; a lacuna real é só a política por fonte. Reescrever.
- **Item 5 do relatório diz que `export.rs` "não guarda dono nem hash"** — conferido no arquivo anexo: correto (não há manifesto/hash), mas ele grava sob `.cursor/`, `.clinerules/`, `.claude-plugin/` sem marca de autoria — vale citar que também não há **marca de origem** (p5 mostrou que sem `metadata.source` a desinstalação apaga skill alheia).
- **"As confirmações do CLI leem a entrada sem ver se há tela"** — plausível, mas nenhum anexo confirma isso diretamente (não há trecho de `ganchos.rs`/`mods.rs`/`login.rs` anexado). Marcar como "a verificar" ou citar a evidência.
- **"Não há camadas de texto com envolver/trocar seção (41.9 só decide qual mod vence)"** — ok, mas **37.2** (hierarquia por pasta, `@import`) já dá parte da pilha; a lacuna é só `wrap`/`replace-section`. Enfraquecer a afirmação.
- **"HTTP sem seguir redirecionamento... o vazamento não acontece"** — correto para o `zylos-ferramentas`, mas o p10 levantou **pin de conexão anti-DNS-rebinding**, que é lacuna mesmo com redirect `none`. Não é erro, mas a lista de lacunas pode dar a impressão de que HTTP está resolvido.
3. **Ideias fortes que ficaram de fora (escolher no máximo 3)**

- **Condição de fluxo com diagnóstico que prediz o runtime e recusa sugerir correção que inverte o resultado** (p3) — barato, encaixa em `zylos-fluxos`/45.3, complementa a F21.1 que o relatório diz que o zylos já tem.
- **Override de arquivo válido-todo-ou-nada (fail-closed)** (p9) — o relatório diz que os ganchos já valem inteiros, mas o padrão vale para qualquer arquivo declarativo do usuário (`politicas.toml` 32.8, `integration-events`); a regra "inválido = ignora o arquivo inteiro, não aplica pela metade" generaliza a F21.1.
- **Seletor/prompt que falha rápido sem TTY** (p8) — é praticamente o item 14, mas p8 adiciona o detalhe que o item 14 não tem: **modo não-interativo global com defaults documentados**, não só mensagem apontando a flag. Fundir no 14.

(Outras boas — extração com limites duros, journal de escrita com rollback, escudo de redirect com scrub de credencial — já têm análogos no plano: 46.10, 46.4, 26.4/35.7; não entrar.)

4. **Prioridades e dias**

- Ordem sugerida (2 e 4 → 1 e 3 → 5 → 6 → resto) faz sentido e respeita a dependência do PR #290.
- Dias parecem calibrados para itens análogos do plano, com dois ajustes: - **Item 1 (plano e tarefas) em 4 dias** está otimista: ligar tarefa a requisito, [P] e execução pelo coordenador (F31) toca mais código que itens de 3 dias vizinhos. 5–6 dias.
 - **Item 6 (registro de agentes) em 4 dias** está otimista: p5 mostra que cada agente tem peculiaridades (separador, frontmatter, envelope, timeout em ms); 4 dias cobre 3–4 agentes, não "e outros". Dizer "3–4 agentes na primeira passada".
- Item 14 em 1 dia: ok, mas incluir o modo não-interativo global (ver correção acima) pode levar a 1,5–2.
- "Sem P0" é coerente: nada da lista bloqueia segurança ou correção de falha existente.

**Correções numeradas (resumo)**

1. Item 8: fundir no item 1 ou citar a diferença para 33.16/50.8.
2. Item 3: citar 50.1/50.2/48.3 como base e delimitar o que é novo.
3. Item 5: reescrever como extensão de 51.4 + 46.10; citar falta de marca de origem no `export.rs`.4. Item 13: citar 27.1 e focar só em erros tipados + `retryable` + versão de contrato.
5. Lacuna de catálogo: citar 35.4 e restringir a lacuna à política por fonte.
6. Lacuna de camadas: reconhecer que 37.2 já dá a pilha; a falta é `wrap`/`replace-section`.7. Item 14: fundir o modo não-interativo global do p8.
8. Itens 1 e 6: rever dias para 5–6 e escopo "3–4 agentes".
9. Afirmação sobre CLI sem tela: marcar como "a verificar" ou anexar evidência.
10. Acrescentar aos itens fortes: diagnóstico de condição (p3), override fail-closed (p9) — como itens curtos ou notas dentro da fase.

— XiaomiMiMo/MiMo-V2.6-Pro via GhostCLI · entrada 54484 / saída 1635 tokens
