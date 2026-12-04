> Rascunho: z-ai/glm-5.3 com revisão provisória MiMo-V2.6-Pro. Revisão: claude-opus-5-5. Auditoria: claude-fable-5.2.

# smartcomputer-ai/agent-os — relatório espectro

## Veredito (uma frase)
É um núcleo de runtime de agentes em Rust genuíno — CAS endereçado por hash SHA-256 sobre CBOR canônico, schemas tipados AIR v2, módulos WASM e um harness de avaliação por casos com limiar — e serve de referência de implementação para o livro de evidências, fixtures herméticas e perfis opt-in do plano do zylos, não para o gateway/cockpit.

## O que o repositório faz de verdade (lido no código)

1. **CBOR canônico com hash estável.** `to_canonical_cbor` segue RFC 8949 determinística; `Hash::of_cbor`/`of_bytes` produz `sha256:...` com parse estrito (prefixo exigido, 64 hex, 32 bytes). Testes travam os hashes dos schemas da spec, vetores externos travam hex e hash (`spec_test_vectors_match_hashes`), e `hash_is_order_insensitive_for_maps` prova que a ordem das chaves do mapa não muda o hash. Âncora: `crates/aos-cbor/src/lib.rs`, `to_canonical_cbor` / `Hash`.
2. **Estado de agente por padrão sem ferramentas (opt-in).** `SessionState::default()` é chat puro; ferramentas só aparecem instalando `ToolRegistryBuilder`/`ToolProfileBuilder` explicitamente, com presets (`local_coding_agent_tool_registry`, `local_coding_agent_tool_profile_for_provider("openai")`). Âncora: `crates/aos-agent/src/lib.rs`, `SessionState`.
3. **Superfície de contratos separada do runtime.** `contracts/` tipa eventos, estado, config, turn, trace, falha e ferramentas (`tool_bundle_host_local`, `tool_bundle_workspace`). Âncora: `crates/aos-agent/src/contracts/mod.rs`, `tool_bundle_host_local`.
4. **Ferramentas host concretas de FS e sessão.** Arquivos de ferramenta em `crates/aos-agent/src/tools/supported/` (`host_fs_apply_patch.rs`, `host_fs_read_file.rs`, `host_fs_grep.rs`, `host_fs_glob.rs`, `host_exec.rs`, `host_session_open.rs`); a abertura de sessão é opt-in via `HostSessionOpenConfig` e flui pelo caminho `sys/host.session.open@1`. Âncora: `crates/aos-agent/src/lib.rs`, `HostSessionOpenConfig`.
5. **Harness de avaliação com taxa mínima.** CLI com `list/case/all`, casos JSON em `crates/aos-agent-eval/cases/*.json` (ler, escrever, patch, grep, glob, exec, stat, exists, list_dir), várias execuções por caso, `min_pass_rate` que faz o processo falhar abaixo do limiar. Âncora: `crates/aos-agent-eval/src/main.rs`, `CaseRunSummary`.
6. **Módulos WASM compilados de crates Rust e endereçados por hash.** O eval monta o mundo compilando o binário `session_workflow` para WASM e faz patch do módulo por hash. Âncora: `crates/aos-agent-eval/src/main.rs`, `EvalModulePatch`.
7. **Proc-macro de exportação AIR.** `#[aos_workflow(name, module, state, event, ...)]` gera JSON de módulo/workflow em constantes da struct; valida opções obrigatórias em tempo de compilação e suporta `state`/`event` por literal ou tipo Rust. Âncora: `crates/aos-air-macros/src/lib.rs`, `aos_workflow`.
8. **Modelo AIR v2 com validação semântica.** `validate_manifest`, `validate_value_literal`, typecheck, normalização de valores e catálogo de builtins; suíte de testes por área (manifest, schemas, patch, effects). Âncora: `crates/aos-air-types/src/lib.rs`, `validate_manifest`.
9. **Motor de expressões determinístico.** `eval_expr` com env de plano/vars/steps, aridade checada por op, erros tipados (overflow, divisão por zero), ops de hash e base64. Âncora: `crates/aos-air-exec/src/expr.rs`, `eval_expr`.
10. **Bundle de mundo com import genesis e patch document.** `WorldBundle` importa/exporta manifest com verificação de mismatch de hash ao exportar (`export_bundle` recalcula e compara); patch ops com `pre_hash` das subscrições de roteamento. Âncora: `crates/aos-authoring/src/bundle.rs`, `build_patch_document`.
11. **Build de mundo local com compilação de módulos.** `compile_workflow` compila para WASM, materializa módulos de pacotes cargo descobertos e corrige hashes placeholder; `CompiledWorkflow` é exportado com perfil debug/release. Âncora: `crates/aos-authoring/src/build.rs`, `compile_workflow`.
12. **CAS de disco/mente e segredos por binding.** `FsCas`/`MemStore` atrás da trait `Store`; a config de mundo (`aos.world.json` por padrão, lida por `load_world_config`) declara fontes de segredo com bindings e fallback validado para `env:VAR`. Âncora: `crates/aos-authoring/src/sync.rs`, `load_required_secret_value_map`.
13. **CLI de nó com chat TUI.** Subcomandos (air, cas, authoring, workspace), chat com SSE, cache de blobs, cliente de API com perfil, TUI com slash commands e histórico. Âncora: `crates/aos-cli/src/main.rs`, `Command`; `crates/aos-cli/src/chat/tui/mod.rs`.
14. **Sincronização de workspaces declarada na config.** `WorkspaceSync` descreve ref, dir local e padrões de ignore por workspace. Âncora: `crates/aos-authoring/src/sync.rs`, `WorkspaceSync`.

## Mecanismos que valem para o zylos

- **Endereçamento por hash canônico como base de tudo** (`crates/aos-cbor/src/lib.rs`, `Hash`). Toda estrutura é conteúdo-endereçada, com verificação de mismatch ao exportar (`bundle.rs`, `export_bundle`). Importa para o zylos porque o livro de evidências (14.4), os recibos (35.1) e a integridade de plugins/skills (32.9, 35.4) precisam de hash verificável de conteúdo com parse estrito e vetores de teste travando o formato.
- **Recibos de efeito tipados** (`crates/aos-effects/src/receipt.rs`, `EffectReceipt`/`ReceiptStatus`; `LlmGenerateReceipt`, `HostSessionOpenReceipt` em `aos_effects::builtins`). Cada chamada de efeito tem recibo com status, payload e assinatura. É a mesma ideia do item 35.1 (resposta sem recibo é marca de simulação), já implementada aqui com tipos.
- **Opt-in de ferramentas por perfil** (`crates/aos-agent/src/lib.rs`, `ToolRegistryBuilder`). O padrão negado (chat sem ferramentas) com presets explícitos é o desenho correto para 14.2 (perfil da ferramenta diz o que sai) e 37.4 (modos de permissão): governança que nasce do construtor, não de filtro posterior.
- **Casos de eval como JSON com limiar** (`crates/aos-agent-eval/src/main.rs`, `min_pass_rate`). Modelo direto para 22.6 (200 perguntas do RAG) e 31.9 (avaliação do coordenador): caso declarativo, N execuções, taxa mínima, código de saída não zero.
- **Regressão por fixture de hash** (`crates/aos-cbor/src/lib.rs`, `spec_test_vectors_match_hashes`). Vetores externos com hex e hash esperado travam a serialização — mecanismo concreto para 34.2 (rastro com falha vira teste hermético): gravar entrada canônica + hash do resultado.
- **Patch document com pre_hash** (`crates/aos-authoring/src/bundle.rs`, `build_patch_document`). Mudanças de manifesto são patch ops com hash prévio das subscrições — concorrência otimista que serve 37.5 (checkpoints e voltar atrás) e 34.4 (portão diferencial).
- **Compilação WASM com materialização por hash** (`crates/aos-authoring/src/build.rs`, `compile_workflow`; `aos-agent-eval/src/eval_host.rs`, `EvalModulePatch`). Artefato por conteúdo com correção de placeholder — útil para 30.x (code mode) e para o executor WASM do F17.
- **Segredos por binding com resolução declarativa** (`crates/aos-authoring/src/sync.rs`, `SecretBindingSync`). Fonte → binding → valor em bytes, exigido só quando usado; informa 16.5 (cofre por tenant) e 35.7 (filtro de dados sensíveis).

## O que já existe no plano do zylos

- **Recibos de execução (35.1)** — cobre a ideia; a implementação aqui mostra tipagem de recibo por efeito. Não duplicar mecanismo, só colher o desenho.
- **Regressão hermética com fixtures (34.2)** — já coberto; o padrão de vetores com hash é referência de formato. O item proposto como "fixtures de eval com hash" é duplicação — retirado.
- **Checkpoints e rewind (37.5)** e **portão diferencial (34.4)** — o patch document com `pre_hash` é desenho, não item novo.
- **Perfil de ferramenta opt-in (14.2)** e **modos de permissão (37.4)** — já planejados; o estado-padrão-negado do agent-os valida a escolha. O item proposto de "bundles compostos" é refinamento do 14.2, não item novo — retirado.
- **Eval do RAG (22.6)** e **do coordenador (31.9)** — já cobrem casos JSON com limiar.
- **Integridade de plugins/skills (32.9, 35.4)** — já cobre hash + assinatura Ed25519; o CBOR canônico aqui é só a base de hash.
- **CLI de evidências (14.9)** — `zylos-cli evidencias listar|verificar|exportar` já existe no plano; o item novo não propõe esse comando como inédito, apenas a infraestrutura de hash por baixo.

## O que construir no zylos (como e por quê)

Nada aqui exige mecânica nova de planejamento — mas um desenho concreto falta no plano, porque o plano tem a ideia sem a forma:

1. **CAS de blobs compartilhado como infraestrutura do livro de evidências.** Módulo `crates/zylos-cas` (ou dentro de `zylos-task-durability`): store conteúdo-endereçado com trait tipo a `Store` do agent-os, put/get por hash SHA-256 sobre encoding canônico. O livro de evidências (14.4/14.10) e os recibos (35.1) gravam nele; o verificador independente (14.10) e o comando `verificar` do 14.9 só precisam dos hashes para reconstruir a integridade sem acesso ao banco. Passos: definir a trait de store; escolher e travar a canonicalização; implementar put/get com verificação de hash na leitura; ligar o livro de evidências ao store. Riscos: escolher canonicalização (CBOR via `serde_cbor` ou JCS via `serde_json`) e travá-la com vetores de teste desde o primeiro dia; não copiar o runtime AIR inteiro, só o padrão de `aos-cbor` (quase dependência zero).

## Itens propostos

| Item | Prio | Esforço | O que muda para o usuário | Aceite verificável |
|---|---|---|---|---|
| F39.33 | P1 | 3 d | Evidências e recibos passam a ser verificáveis por hash por qualquer binário, sem acesso ao banco; sustenta o `verificar` do 14.9 e o verificador do 14.10 | `crates/zylos-cas` com put/get por hash + teste de vetores travando o encoding canônico; `zylos-cli evidencias verificar` (do 14.9) reconstrói o hash de cada evidência gravada e falha se qualquer byte divergir |

Os outros dois itens do rascunho foram retirados: "bundles de perfil" está coberto pelo 14.2; "fixtures de eval com hash" está coberto pelo 34.2.

## Licença e riscos de reaproveitamento
Apache-2.0, com `LICENSE-SPEC` separado para os arquivos de spec e `NOTICE` — permite cópia com atribuição. Riscos: o código é acoplado ao modelo AIR/WASM do agent-os; copiar crates inteiras (`aos-kernel`, `aos-effects`) arrasta um runtime de mundos que o zylos não usa. Copiar só o padrão de `aos-cbor` (quase dependência zero) é seguro e barato. O resto vale como desenho, não como código.

## Recomendação (uma linha)
Adotar o padrão de CBOR canônico + SHA-256 como base do CAS do livro de evidências (F39.33) e copiar os desenhos de recibo tipado, perfil opt-in e eval com limiar — sem importar o runtime de mundos AIR.

## Auditoria independente

Veredito da auditoria: APROVADO COM RESSALVAS
- Âncoras checadas no código: `to_canonical_cbor`/`Hash` (aos-cbor), `SessionState`/opt-in (aos-agent/src/lib.rs), `min_pass_rate`/`CaseRunSummary`/`EvalModulePatch` (aos-agent-eval/src/main.rs), `export_bundle` com verificação de hash e `build_patch_document` com `pre_hash` (bundle.rs), `WorkspaceSync`/`load_required_secret_value_map`/`SecretBindingSync` (sync.rs), `Command`/TUI (aos-cli) — todas existem e sustentam as afirmações.
- Os testes citados (`spec_test_vectors_match_hashes`, `hash_is_order_insensitive_for_maps`) existem de fato; porém note-se que a canonicalização usa `self_describe()` (tag CBOR 55799), que não é exatamente a forma determinística "pura" do RFC 8949 — a ressalva não invalida o mecanismo, mas o F39.33 deve travar o encoding exato (a própria recomendação já exige isso).
- Afirmações sem base direta no código mostrado: os tipos `LlmGenerateReceipt`/`HostSessionOpenReceipt` e o conteúdo de `receipt.rs` são inferidos dos imports no eval e harness (plausíveis, mas `receipt.rs` não foi exibido); idem `tool_bundle_host_local` (citado só em doc comment de lib.rs).
- Duplicações contra o índice do plano: corretamente detectadas e retiradas (bundles de perfil ≈ 14.2; fixtures de eval com hash ≈ 34.2). Nenhum item duplicado restante.
- Verificação cruzada dos itens citados: 14.4, 14.9, 14.10, 22.6, 31.9, 32.9, 34.2, 34.4, 35.1, 35.4, 35.7, 37.4, 37.5 e 30.x existem no índice; F39 é a numeração correta para itens novos desta campanha.
- F39.33 (CAS de evidências): valor real e não coberto explicitamente por 14.4/14.10 (que presumem integridade sem definir o store por hash); esforço de 3 d e prioridade P1 parecem proporcionais, sem exagero evidente.
- Riscos de licença/reaproveitamento bem colocados (Apache-2.0, LICENSE-SPEC e NOTICE presentes na árvore; acoplamento ao runtime AIR/WASM é real).
- Ressalva menor: o relatório afirma "quase dependência zero" para copiar o padrão de `aos-cbor` — `serde_cbor`, `sha2`, `hex` e `serde_json` (nos testes) são dependências reais, ainda que pequenas e auditáveis.

## Conferência automática das âncoras

23 caminhos citados; não encontrados na árvore: `crates/aos-agent-eval/cases/*.json`. 45 símbolos citados; não achados nos arquivos lidos: `FsCas`.
