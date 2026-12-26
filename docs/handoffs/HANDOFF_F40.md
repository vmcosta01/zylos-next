# HANDOFF F40 — Papers de harness

> **Situação em 2026-12-25:** 13 itens no registro: 11 concluídos ✅, 2 com código pronto e sem prova em uso real 🟡.

**Plano:** [PLANO-100](../PLANO-100.md) · **Registro:** [TRACKRECORD](../TRACKRECORD.md)

## 1. Contexto Aprovado

A fase F40 foi aprovada em 2026-12-04, com todos os 13 itens, para trazer ao zylos as técnicas de harness de agentes de longa duração lidas em 11 textos de 2025 e 2026, incluindo materiais da Anthropic, Google, Microsoft Research e Tencent, só onde o plano e a F39ainda não cobrem.
O objetivo é aplicar essas técnicas onde o plano e a F39 ainda não cobrem, com 1 item P0, 9 itens P1 e 3 itens P2, em cerca de 36 dias, com leitura completa, cruzamento com o plano e auditoria em `docs/reverse-engineering/papers-2026-12-04.md`.
A ordem de trabalho é: F40.3 primeiro, por ser P0; depois F40.13 e F40.5, para medir e verificar o "pronto"; F40.1 e F40.2, para o laço de melhoria; F40.4, F40.9 e F40.10, para memória e skills; F40.6 e F40.7, para multiagente e chamadas arriscadas; F40.12; por fim F40.8 e F40.11, como P2.

## 2. Artefatos Gerados

| Item | O que ficou pronto | Onde (arquivos citados no registro) |
|---|---|---|
| F40.1 | Detecção de assinaturas de falha no laço (loops, erros consecutivos de ferramenta, args repetidos) | `crates/zylos-agente/src/laço/` (junto ao 34.18) |
| F40.2 | Acesso estruturado do otimizador a trajetórias cruas (`getEvents` por fatia), não só pontuações | `crates/zylos-agente/src/rastro.rs`, laço 34.18 |
| F40.3 | Hooks pré-parada determinísticos sobre o mecanismo do 37.3 (bloquear `finish` com diff vazio; compilar+testar antes de encerrar) | `crates/zylos-agente/src/governanca.rs` (37.3) |
| F40.4 | Memória experiencial separada da de trabalho, com resumos head-tail de observações antigas e medição antes/depois | `crates/zylos-rag`, `crates/zylos-ferramentas/src/memoria.rs` (34.20) |
| F40.5 | Subagente verificador leve que revisa o patch antes da terminação do coordenador (F31) | `crates/zylos-agente/src/subagentes.rs`, F31 |
| F40.6 | Log append-only tipado entre agentes (OBSERVED/FACT/FAIL/CLAIM) com busca estilo grep | `zylos-empresa::projeto` (31.1/31.3) |
| F40.7 | Atributo `risky: true` obrigatório em chamadas sensíveis + juiz por spawn (instância limpa julga) | `zylos-ferramentas`, `zylos-approval` (F15, 32.2) |
| F40.8 | Handbook do próprio zylos (grafo de chamadas via rust-analyzer + visão leitura/escrita de estado) | `crates/zylos-mapa-codigo` (38.5/38.6, F39.47) |
| F40.9 | Skills versionadas como código com taxa de sucesso medida antes/depois da atualização | `zylos-ferramentas/src/skills` (34.20, 37.12) |
| F40.10 | Catálogo de memórias no prompt (IDs/títulos) com métrica de taxa de reuso | `memoria.rs` (34.20) |
| F40.11 | Ablações do harness registradas no SOAR: remover componente por vez e medir por modelo | `zylos-soar`, `docs/benchmarks` (F39.46) |
| F40.12 | Descrever os limites da sandbox ao agente + ferramenta de reportar fragilidade (tentativas viram auditoria) | `crates/zylos-sandbox`, cockpit |
| F40.13 | Métrica de primeira classe de falsa conclusão de tarefa (alegou "feito" sem verificação) no cockpit | `apps/zylos-cockpit`, `docs/benchmarks` |

## 3. Blockers Conhecidos

F40.1: falta uso real no PC; os testes do módulo no `zylos-agente` foram registrados no log de 2026-12-05.
F40.2: falta uso real no PC; os testes do módulo no `zylos-agente` foram registrados no log de 2026-12-05.
F40.3: falta uso real no PC; os testes do módulo no `zylos-agente` foram registrados no log de 2026-12-05.
F40.4: falta uso real no PC; os testes do módulo no `zylos-agente` foram registrados no log de 2026-12-05.
F40.5: falta uso real no PC; os testes do módulo no `zylos-agente` foram registrados no log de 2026-12-05.
F40.6: falta uso real no PC; os testes do módulo no `zylos-agente` foram registrados no log de 2026-12-05.
F40.7: falta uso real no PC; os testes do módulo no `zylos-agente` foram registrados no log de 2026-12-05.
F40.8: código pronto, falta prova em uso real; os testes do módulo no `zylos-agente` foram registrados no log de 2026-12-05.
F40.9: falta uso real no PC; os testes do módulo no `zylos-agente` foram registrados no log de 2026-12-05.
F40.10: falta uso real no PC; os testes do módulo no `zylos-agente` foram registrados no log de 2026-12-05.
F40.11: código pronto, falta prova em uso real; os testes do módulo no `zylos-agente` foram registrados no log de 2026-12-05.
F40.12: falta uso real no PC; os testes do módulo no `zylos-agente` foram registrados no log de 2026-12-05.
F40.13: falta uso real no PC; os testes do módulo no `zylos-agente` foram registrados no log de 2026-12-05.

## 4. Próximo Passo Esperado

1. Confirmar o uso real no PC dos itens ✅ que ainda só têm testes de módulo, começando por F40.1, F40.2, F40.3 e F40.4.
2. Confirmar o uso real no PC de F40.5, F40.6, F40.7, F40.9, F40.10, F40.12 e F40.13, mantendo as evidências já registradas.
3. Provar em uso real F40.8 e F40.11, que estão 🟡, para que possam passar a ✅.
4. Manter a ordem do plano: F40.3 primeiro, depois F40.13 e F40.5, F40.1 e F40.2, F40.4, F40.9 e F40.10, F40.6 e F40.7, F40.12, e por fim F40.8 e F40.11.

## 5. Perguntas Abertas

Nenhuma no registro.
