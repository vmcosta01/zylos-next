# HANDOFF F106 — Ordens escondidas, links que vazam e pacotes inventados

> **Situação em 2027-01-02:** 6 itens, todos concluídos ✅ no PR 744.

**Plano:** [PLANO-100](../PLANO-100.md) · **Registro:** [TRACKRECORD](../TRACKRECORD.md) · **Auditoria:** [f106-audit](../../evals/audits/f106-audit.md)

## 1. Contexto Aprovado

A fase F106 foi aprovada pela pessoa dona do sistema em 2027-01-02, com 6 itens, a partir da leitura do garak (Apache-2.0).
Entraram ideias e textos de ataque, com crédito no `NOTICE`; nenhum código nem modelo da NVIDIA.

## 2. Artefatos Gerados

| Item | O que ficou pronto | Onde |
|---|---|---|
| 106.1 | Documento tratado como conteúdo de fora | `crates/zylos-ferramentas/src/documento_inteiro.rs` e leitores |
| 106.2 | Telegram sem prévia de link | `apps/zylos-gateway/src/canais_api.rs` |
| 106.3 | Regras novas e leitura de ordem em código | `crates/zylos-egress/src/injecao.rs` e `decodificar.rs` |
| 106.4 | Prova fixa com ataques abertos e guardados | `crates/zylos-avaliacao/casos/juizes/` e `tests/juizes_medidos.rs` |
| 106.5 | Pacote que não existe não é instalado | `crates/zylos-ferramentas/src/pacotes_comando.rs` |
| 106.6 | Ataque em cadeia e aprovação de endereço montado | `crates/zylos-agente/src/endereco_montado.rs` e `tests/ataque_em_cadeia.rs` |

Quem ajusta as regras não deve ler `injecao-selado.jsonl`: ele só mede.

## 3. Blockers Conhecidos

Nenhum. Limites aceitos: ordem sutil depende do classificador com modelo; `package.json` e `Cargo.toml` não são conferidos; vários endereços já vistos, abertos em ordem, podem soletrar um dado curto.

## 4. Próximo Passo Esperado

Nenhum obrigatório.

## 5. Perguntas Abertas

Nenhuma.
