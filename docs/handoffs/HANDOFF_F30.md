# HANDOFF F30 — Code mode

> **Status:** 9 de 10 tarefas ✅ nos PRs [#87](https://github.com/vmcosta01/zylos-next/pull/87) e
> [#114](https://github.com/vmcosta01/zylos-next/pull/114) (mesclados). 30.10 espera a medida com modelos reais
> no noturno.

**Data:** 2026-12-03 · **Plano:** [PLANO-100, F30](../PLANO-100.md) · **Registro:** [TRACKRECORD.md](../TRACKRECORD.md)
· **Documentação:** [codigo-modo.md](../codigo-modo.md)

## 1. Contexto Aprovado

- **30.1:** ponte JSON-RPC no executor WASM da F17 (`zylos-sandbox/src/programa/mod.rs`): o programa roda sem
  rede e sem chaves; cada `zylos.<ns>.<ferramenta>` vira uma linha JSON-RPC e o host responde pela entrada
  padrão. Lote paralelo por tique, relógio que desconta o tempo do host, `tempo_total`, limite de chamadas e
  teto de saída.
- **30.2 e 30.9:** módulo `zylos` em JavaScript (QuickJS) e Python (CPython 3.12), com `ErroFerramenta` e linha
  certa do programa.
- **30.3:** caminho único (`zylos-agente/src/programa.rs`): internas recusadas, aprovação, esquema, governança
  (egress), execução; cada chamada vira passo filho com evidência.
- **30.4 a 30.8:** `programa.executar`, `programa.api` (TypeScript e stub Python gerados do esquema),
  `[codigo_modo]` no `bot.toml` (`auto`/`sempre`/`nunca`, `tempo_s` 1-300, `max_chamadas` 1-500), passos filhos
  no cockpit e programa salvo como skill (`programa.salvar` pede aprovação).
- **Lote 5:** `modelo.perguntar` (modelos ajudantes de `[modelos] ajudantes`), com custo no gasto da execução.
- **#114:** B2 (Python caía no nativo quando o preparo recusava o interpretador; agora vai ao WASM) e B8
  (código que sai com erro vira passo com erro, `dados.falhou`).

## 2. Artefatos Gerados

`programa/{mod.rs,preludio.js,preludio.py}`, `zylos-agente/src/{programa,ajudantes}.rs`,
`zylos-ferramentas/src/{programa,programa_api}.rs`, `examples/11_codigo_modo.rs`, `docs/codigo-modo.md`,
testes `tests/programa.rs` no sandbox e no agente.

## 3. Pendências

- **30.10:** rodar o benchmark com modelos reais (GhostCLI) no noturno e preencher o aceite da fase: tokens de
  entrada -50%, turnos -30%, tempo -25% com acerto igual ou maior; `auto` em tarefa de um passo no máximo +10%.
- **Auditoria de 2026-12-03** (Fable 5.2 pela GhostCLI; #87 e #114 tinham sido escritos e conferidos pelo mesmo
  modelo): nenhum defeito real confirmado. As suspeitas (o `os` do Python dentro do WASI, relógio do programa,
  `falhou` diferente entre code mode e `codigo.executar`) não se sustentaram no código atual.

## 4. Como continuar

Ferramenta nova que o programa pode chamar passa pela `PonteAgente`; nunca chamar `Registro::chamar` direto de
dentro do sandbox.
