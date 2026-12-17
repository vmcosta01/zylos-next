<!-- modelo: claude-opus-5-5 -->
## (1) Técnicas concretas com números (só o que está no material)

**`romanvrable/mai-decision-xbox-demo`** — "SystemOne" não-generativo: `choice` + `score` (0–3) + `noul` **num único forward pass, zero decoding autoregressivo**. Replay medido de 605 itens: **15,6 s, p50 = 141 ms, $0,0165**, vs. 67 itens do `GPT-6.1 Sol` em 15,7 s, **p50 = 1.626 ms, $0,1085** → **9,1× throughput, 59× custo menor**. Abstenção calibrada ("sei quando dizer não sei") + entrada multimodal (`assets` base64).

**`romanvrable/mai-decision-retail-demo`** — mesmo desenho, **605/605 em 10,85 s com `concurrency=8`, p50 = 128 ms vs. 1.231 ms (9,6×)**; acurácia **99,0% vs. 100,0%**; **$0,039 por 1.000 sinais vs. $2,137 (54,6× menos)**; ~$39 vs. ~$2.137 por 1M itens.

**`Salamandastron1/sharepoint-foundry-decision-intake`** — padrão mais rico para o roteador do zylos: `state` **estruturado** (não concatenação de texto), 4 tipos de pergunta (`noul`→p∈[0,1], `score`→E[S]∈[0,3], `choice`) **avaliadas em um passe paralelo de ~123 ms, 0 tokens de saída**; latência mediana **123 ms**, **$0,042/1M tokens de entrada**, contexto **32.000**. Fila **SQLite WAL + pool de workers c=8**, leitura determinística do PDF **<20 ms sem LLM**, guard de re-loop por eTag, `strict=true` JSON Schema, fallback determinístico quando o modelo falha.

**`cheolmin/decision-playwright`** — o modelo pequeno escolhe cada clique (**0,15 s/chamada no servidor**) e o LLM grande só escreve texto; tokens de saída **389 vs. 968 (−60%)**. Contrato de estados `NEEDS_TYPING / NEEDS_VERIFICATION / BLOCKED / STEP_LIMIT`; regra explícita: *"Decision output is never proof"* → verificação por `snapshot`.**`nshkrdotcom/trinity_coordinator`** (79★, único com comunidade) — roteador **local** de verdade: `Qwen3-0.6B` ajustado por SVD da Sakana, esconde o **vetor de hidden state da camada 26**, uma **router head** mapeia para logits de agente/papel, dispatch numa **provider boundary**; orquestração **Thinker/Worker/Verifier** + policy loop. Bundle **~624 MB**, SHA-verificado; **eval 37/37 em CUDA**; **302 testes, 0 falhas (24 excluídos)**; provedores reais atrás de *gates* explícitos, mocks determinísticos por padrão; perfis CUDA/CPU/Apple Silicon; `XLA_TARGET=cuda13` rejeitado no preflight.

**`jspoelstra/msft-decision`** — *news lean* ponderado por impacto (High=1, Medium=2/3, Low=1/3, Cannot tell=0), gauge −100..+100, **sem corte de confiança**; respostas inválidas ficam **"Unscored"**, nunca neutras.

## (2) O que funciona e o que falha
- Funciona: passe único + `state` estruturado + batch (10,85–15,6 s / 605 itens); gate-determinístico antes do modelo (<20 ms); fila com c=8; roteador de hidden state em 0,6B local com eval reproduzível (trinity, 37/37).
- Falha/alerta: no retail, 99,0% vs. 100,0% — velocidade/custo vêm com perda de acurácia. `makautzn/microsoft-decision-lab` **adverte que nada ali faz benchmark**: números são de dados sintéticos e da sua própria deployment. `phenixita/decisionplayground` só reproduz exemplos gravados; live exige chave.
- **Este bloco não tem nenhum número de KLD, PPL, tok/s ou RAM local** — nada sobre quantização, offload SSD/RAM/GPU, speculative decoding ou descompilação.

## (3) O que o zylos deve copiar/combinar
1. **Roteador = trinity_coordinator, não a API**: hidden state de uma camada intermediária de um modelo minúsculo + head linear para logits de rota. Em Rust isso vira ~624 MB de pesos (ou menos), cabe na GPU sobrando folga para o MoE; e o padrão *mock provider + gates* + suite reprodutível (37/37, 302 testes) é a forma de provar qualidade sem gastar nuvem.
2. **Contrato do roteador = intake_gate**: saída `choice`/`noul`/`score` com **abstenção calibrada e limiar configurável** (retail/xbox), `state` estruturado, JSON `strict`, e **caminho determinístico de fallback**. "Unscored ≠ neutro" (jspoelstra) evita contaminação silenciosa.
3. **Passe único + batch c=8 + SQLite WAL** (intake) para decidir rota/rascunho sem decoding — é o que dá 9,6× sobre o baseline generativo (retail).
4. **Divisão papéis do trinity (Thinker/Worker/Verifier) + "decision não é prova"** (decision-playwright): o rascunho especulativo propõe, o roteador escolhe, e um verificador determinístico confirma antes de aceitar — exatamente o *policy loop* de aceitação que eles usam.
5. **Honestidade de medição**: publicar protocolo como `microsoft-decision-lab` faz (nada在此 faz benchmark; números sintéticos rotulados) — diferencial de credibilidade que ninguém aqui tem.

## (4) Hype / o que não serve ao PC

- **Todo o `Microsoft-Decision-1.1` é nuvem paga** (Azure Foundry, `$/1M tokens`, RBAC, Container Apps, `minReplicas:1`): os 123–141 ms são **de servidor**, não replicáveis num RTX 3050 6 GB. Copiar padrão, não o serviço.
- Bicep/`azd`/managed identity/PIN de apresentador/budget guard de $5: irrelevante para o zylos.
- O primeiro item do JSON é **spam de relatório de mercado** ("Application Monitoring Software", Adroit Market Research) — descartar.
- Vision/multimodal e SSE/canvas 60fps: custo de VRAM e complexidade sem ganho para 4-bit MoE.
- Playgrounds estáticos e `node --test`: só demonstração.**Lacuna a fechar fora deste bloco:** nenhum dado sobre offload híbrido SSD/RAM/GPU, KLD de quantização ou descompilação de binários.

— claude-opus-5-5 via GhostCLI · entrada 11872 / saída 3290 tokens
