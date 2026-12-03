> Rascunho: z-ai/glm-5.3. Revisão provisória: XiaomiMiMo/MiMo-V2.6-Pro. Revisão Opus e auditoria Fable: pendentes.

# ai-openshell/openshell — relatório espectro

## Veredito (uma frase)
O que há de Rust na triagem não aparece no código fornecido; o que foi mostrado é um subsistema Python (`.agents/agents/labeler/`) de triagem de issues/PRs por agente LLM remoto, com evidências verificadas por digest e checkpoints — infraestrutura de automação de repositório da NVIDIA, não plataforma de agentes como o zylos, mas com dois mecanismos (pacote de evidências com teto e checkpoint com digest canônico) que valem olhada.

## O que o repositório faz de verdade (lido no código)
Nota de triagem: os fatos prévios citam `crates/openshell-*` (procfs, credential-issuer, gRPC, Podman), mas nenhum desses arquivos consta no código entregue. Julgo apenas o que foi mostrado.

- `run.py` orquestra em fases (prepare → classify → expand → preview → apply) com orçamento em centavos, teto de 1 a 8 rodadas e diretório de artefatos novo com permissão `0o700` — `run.py` (`run`)
- O classificador roda como "Managed Agents" da Anthropic com instruções confiáveis fixadas pelo chamador e a mensagem do usuário tratada só como evidência não confiável — `bin/classifier.py` (`CLASSIFIER_BOUNDARY`, `session_request`)
- Orçamento dividido por rodada (`config.budget_cents // max_rounds`) e prazo por invocação com `time.monotonic` — `bin/classifier.py` (`classify`), `run.py` (`run`)
- Evidência é coletada como fatos somente leitura, com índice de fontes, digests de origem e distinção entre "buscado" e "inspecionado" (`inspected` só fica true quando o conteúdo foi exposto) — `bin/evidence.py` (`preflight`, `_semantic`), `bin/policy.py` (`is_inspected_source`)
- Expansão de evidência é limitada: 1 a 16 IDs por pedido, repetição sem progresso falha, e o pacote de entrada tem teto de 2 MiB (`MAX_INPUT_BYTES`); o `evidence_index` entregue não inclui `content` — `run.py` (`evidence_payload`), `bin/evidence.py` (`expand_evidence`, importado e usado)
- Todo rótulo proposto precisa citar evidência inspecionada e substantiva; razões sem referência verificável falham na validação — `bin/policy.py` (`validate_result`, `_references`)
- Checkpoint v2 grava em até 280 bytes um fingerprint SHA-256 do material canônico + digest das operações ordenadas + contagem limitada de eventos — `bin/checkpoint.py` (`fingerprint`, `encode_checkpoint`, `_canonical`)
- Derivados tipo `text:(parent):(digest):(start):(end)` só são aceitos se o pai existe no índice com o mesmo `source_digest` — `bin/checkpoint.py` (`_verified_derivative`)
- Transporte GitHub é limitado em tempo, tentativas, páginas e bytes, e mutação incerta nunca é repetida às cegas: erros carregam `uncertain_write` — `bin/github.py` (`GitHubError`, `_run_bounded`, `GitHubClient`), `bin/reconciliation.py` (`_failure`)
- Aceite de trabalho é verificado por fato atual (roster de mantenedores lido via API, permissão `write/maintain/admin`, ou issue aceita com `state:accepted` que fecha o PR) — `bin/acceptance.py` (`acceptance_evidence`, `evaluate_pr_accepted_work`)
- Fechamento por stale-bot não conta como resolução (o item volta a ser elegível); item fechado exige disposição humana com evidência de autoridade — `bin/evidence.py` (`preflight`, `_closure_evidence`, `_authority`)
- Invocação do agente só é aceita de humano com permissão `write/maintain/admin` ou pelo evento de rótulo `state:accepted`; associação de autor no payload não é autorização — `bin/events.py` (`select_invocation`, `HUMAN_PERMISSIONS`)
- Remoções de rótulo exigem allowlist preparada (`malformed_classification_labels`) e rótulos de workflow são protegidos por prefixo — `bin/policy.py` (`PROTECTED_PREFIXES`, `validate_result`)
- Falha do classificador interrompe, arquiva a sessão remota e distingue "arquivado" de "limpeza não confirmada" (com aviso de execução remota possível) — `bin/classifier.py` (`archive_failed_session`, `classify`)

## Mecanismos que valem para o zylos
1. **Pacote de evidências com teto e índice por digest** (`bin/evidence.py`, `preflight`/`_semantic`; `run.py`, `evidence_payload`): o conteúdo entregue ao modelo é fatiado, limitado (2 MiB) e indexado por hash, com separação entre "buscado" e "exposto para inspeção". Importa para o zylos: o RAG e a memória do F22 e o rastro do F14 podem citar fatos por digest, tornando a resposta auditável e reprodutível.
2. **Checkpoint com digest canônico e prova de operações** (`bin/checkpoint.py`, `fingerprint`/`encode_checkpoint`): estado + operações ordenadas viram hash canônico curto (JSON com chaves ordenadas, sem floats) gravado no próprio artefato. Importa para o zylos: dá um formato compacto e verificável para os recibos de execução (35.1) e para o livro de evidências (14.4).
3. **Erro com `uncertain_write`** (`bin/github.py`, `GitHubError`; `bin/reconciliation.py`, `_failure`): mutação externa não idempotente nunca é re-tentada às cegas; o erro carrega se o efeito é incerto. Importa para o zylos: é a mesma ideia já desenhada no 32.4 (aí com o nome `resultado_desconhecido`); o equivalente no código mostrado é o campo `uncertain_write`. Serve de confirmação, não de peça nova.
4. **Instruções confiáveis separadas de conteúdo não confiável** (`bin/classifier.py`, `CLASSIFIER_BOUNDARY`; `run.py`, `instructions`): só arquivos do checkout alimentam as instruções; o item classificado é dado, não ordem. Importa para o zylos: reforça o 32.1 (nonce por chamada) com um padrão concreto de "boundary prompt".

## O que já existe no plano do zylos
- Sandbox/containers e egress: F17 (17.1–17.12), 14.3, 32.5 — cobre o lado de execução descrito na triagem.
- Cofre de credenciais por tenant: 16.5, 16.6 — cobre o credential issuer citado.
- Integridade de plugins/skills: 32.9 e 35.4 (SHA-256 + Ed25519) — cobrem a ideia de identidade por hash citada na triagem.
- Idempotência de ações externas com resultado desconhecido: 32.4 — cobre o mecanismo 3 por inteiro; não duplicar.
- Conteúdo não confiável com nonce: 32.1 — cobre o mecanismo 4.
- Livro de evidências e verificação: 14.4, 14.5, 14.10 — cobrem o espírito do checkpoint; falta só o formato canônico.
- Recibos de execução: 35.1 — já pede recibo por execução; o que falta nele é o fingerprint canônico do material citado.

## O que construir no zylos (como e por quê)
Só os mecanismos 1 e 2 têm peça não desenhada: um módulo `crates/zylos-evidencia/` (ou extensão do `zylos-rag` e do verificador do 14.10) que produza **pacotes de evidência canônicos** — cada fatia citada vira `text:(pai):(sha256):(inicio):(fim)`, o pacote inteiro tem um fingerprint canônico (JSON com chaves ordenadas, sem floats, `allow_nan=false`), e o recibo do 35.1 passa a incluir esse fingerprint. Passos: (1) serializador canônico com teste de propriedade (`proptest`, já previsto no 26.3); (2) indexador de fatias que exige o pai no índice com o mesmo digest; (3) acoplar ao livro de evidências (14.4/14.5) e ao verificador independente (14.10). Riscos: custo de hashing em volume alto; drift entre digest e conteúdo após edição do arquivo (mitigar: a citação vale no momento da leitura, como no original).

## Itens propostos
| Item | Prio | Esforço | O que muda para o usuário | Aceite verificável |
|---|---|---|---|---|
| F39.59 | P1 | 3 d | Respostas e recibos citam fatos por digest verificável, não por texto solto | Verificador independente (14.10) reconfirma o fingerprint de 100 recibos gravados |

(O mecanismo de escrita incerta e o boundary prompt não geram item: 32.4 e 32.1 já os cobrem.)

## Licença e riscos de reaproveitamento
Apache-2.0 (cabeçalhos NVIDIA no código); uso e adaptação permitidos com atribuição no `NOTICE`. Código é Python, não Rust — só o desenho se transfere, não o código. Risco: a parte citada na triagem (crates Rust, procfs) não pôde ser confirmada no código entregue; qualquer item baseado nela precisaria de nova leitura.

## Recomendação (uma linha)
Não é domínio do zylos, mas copie o padrão de evidência com digest canônico para os recibos (F39.59) e deixe o resto de lado.

## Conferência automática das âncoras

9 caminhos citados; todos encontrados na árvore do repositório. 38 símbolos citados; não achados nos arquivos lidos: `resultado_desconhecido`. Houve um passe de correção das âncoras.
