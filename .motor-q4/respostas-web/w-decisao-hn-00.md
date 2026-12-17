<!-- modelo: claude-fable-5.2 -->
# Nota metodológica (importante)
O material recebido é **só uma lista de títulos + URL + pontos + data do HN** — não há o corpo dos posts, nem comentários, nem tabelas de benchmark. Consequência direta: **não existe nenhum número de desempenho** (tokens/s, KLD, PPL, RAM) neste lote. Os únicos números presentes são *pontos de HN* (engajamento, não performance). Não vou fabricar métricas. Além disso, o lote cobre **apenas o pilar "roteador/decisão"**; não há nada sobre quantização ~4-bit de MoE, speculative decoding ou descompiladores.

## 1) Técnicas/ideias que aparecem (com fonte)

- **Modelos de decisão pequenos e dedicados**: "Nvidia Nemotron 3.5 Decision Brings Fast, Accurate Decisions to AI Agents" (blog Nvidia developer, 2 pts em 2026-12-17; reapostado 1 pt em 2026-12-15) e o repositório `NVIDIA-Nemotron-3.5-Decision-8B-NVFP4` (HuggingFace, 1 pt, 2026-12-15). O nome indica **8B de parâmetros em NVFP4 (4-bit)** — útil como prova de que existe um formato 4-bit já empacotado para inferência.
- **Roteamento de prompts "decisão rápida e baixo custo" como produto GA**: "Microsoft-Decision-1.1 is now GA for fast, low-cost decision making" (commandline.microsoft.com, **8 pts em 2026-11-17** e 2 pts em 2026-11-19) — o item com mais engajamento fora do Grad.
- **Roteadores por regra/preference**: "Show HN: NadirClaw, LLM router that cuts costs by routing prompts right" (github.com/doramirdor/NadirClaw, 1 pt); "RouteGPT – model routing on ChatGPT aligned to user preferences" (2 pts); "Claude Code 2.0 router – preference-aligned routing" (github.com/katanemo/archgw/.../claude_code_router, 4 pts). Padrão comum: **rotear por preferência/alinhamento, não só por dificuldade**.
- **Stack de pós-treinamento**: "Show HN: Grad – open-source post-training stack" (github.com/gradiated/grad, **230 pts, 2026-12-14**) — o mais quente do lote, e o único que toca em produção de modelo próprio.
- **Rust no caminho crítico de latência**: "Show HN: We dropped Go for Rust in our real-time telephony AI media plane" (3 pts, url null).
- **Infra de agentes/gateway**: InsForge (62 pts), LLM-Gateway zero-trust (7 pts), Chamber YC W26 (26 pts).
- **Hardware doméstico**: "Ask HN: Frontier Capability on Average Computers" (3 pts, sem URL) e "Story of How I'm Running an Unlimited $6/Month AI Provider on 4x RTX 3090s" (8 pts, sem URL).

## 2) O que funciona de verdade na prática (e o que falhou)
**Não é possível afirmar nada.** Não há relato de usuário, comentário nem medição no material. O que se pode ler com segurança é apenas a *sobrevida do tema*: roteamento/referência a modelos de decisão reaparece em três datas diferentes (Nemotron em 12-15 e 12-17; Microsoft-Decision em 11-17 e 11-19), sinal de interesse recorrente, não de validação. Qualquer lista de "o que funcionou" baseada nisso seria inventada.
## 3) O que o zylos deve copiar/combinar

- **Copiar o *padrão* Microsoft-Decision-1.1 + Nemotron-Decision, mas em escala muito menor** (fontes acima). Um roteador de 8B NVFP4 compete por VRAM com o MoE; o zylos should tratar o roteador como **classificador externo** (regras + embeddings), como em NadirClaw/RouteGPT/archgw, e só escalar para um modelo pequeno se houver ganho demonstrado.- **Combinar roteamento por preferência (archgw/RouteGPT) com gating de custo (NadirClaw)**: um gate de 3 saídas — *responder direto* / *rascunho especulativo* / *ferramenta (decompilador)* — é exatamente o "routing right" que os dois Show HNs propõem.
- **Rust já no caminho de latência** (post Go→Rust, 3 pts): é o mesmo argumento do zylos — manter o roteador e o scheduler em Rust, com o modelo em mmap da RAM/NVMe e o KV em VRAM.
- **Usar Grad (230 pts) como referência de stack para os adaptadores do ~4-bit**, já que o lote não traz nada específico de quantização de MoE.

## 4) Hype / não serve para o PC
- **4x RTX 3090 a $6/mês** (8 pts): irrelevante — é o oposto exato de 6 GB de VRAM.
- **LLM-Gateway zero-trust, InsForge, Chamber** (7/62/26 pts): orquestração de servidor/nuvem; não resolvem orçamento de memória.
- **"Frontier Capability on Average Computers"** (3 pts, sem URL): o título é o tema do zylos, mas sem conteúdo não embasa decisão nenhuma.
- **NVFP4 8B do Nemotron** como roteador: plausível, mas é aposta, não comprovação — o material não traz número de RAM nem latência.

**Lacuna crítica:** para os pilares *~4-bit MoE*, *rascunho especulativo* e *decompilador* este lote é 0% relevante. Recomendo coletar material específico desses três temas antes de fechar a arquitetura.

— claude-fable-5.2 via GhostCLI · entrada 1570 / saída 2910 tokens
