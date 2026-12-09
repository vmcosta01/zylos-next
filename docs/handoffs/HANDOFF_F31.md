# HANDOFF F31 — Projetos com coordenador (lotes 1 e 2)

> **Status:** 31.1 e 31.2 🟡 no [#84](https://github.com/vmcosta01/zylos-next/pull/84) (mesclado). Viram ✅
> quando a API e o cockpit usarem o núcleo de ponta a ponta. 31.3 a 31.9 seguem em outros PRs.

**Data:** 2026-12-03 · **Plano:** [PLANO-100, F31](../PLANO-100.md) · **Registro:** [TRACKRECORD.md](../TRACKRECORD.md)

## 1. Contexto Aprovado

- Decisão do Victor (2026-12-01): projeto e Empresa (F9) são uma coisa só, tudo em `zylos-empresa`. O
  coordenador é o chefe geral e cada conversa é uma tarefa do quadro com a sua execução.
- **31.1:** núcleo `zylos-empresa::projeto` (estados, checklist, chat, cartões, avisos e resumo, memória por
  assunto, lembretes). Empresa antiga sem os campos novos continua abrindo.
- **31.2:** `/api/v1/projetos/:nome/...` com tenant: lista, projeto com conversas e estado, chat, cartões (só
  quem aprova escolhe, e uma vez), parar com lembrete e retomar, memória e presença com resumo.

## 2. Artefatos Gerados

`crates/zylos-empresa/src/projeto.rs`, `apps/zylos-gateway/src/projetos_api.rs`,
`apps/zylos-gateway/tests/projetos_api.rs`, `docs/empresa.md`.

## 3. Pendências

- **Auditoria de 2026-12-03** (Fable 5.2, código escrito e conferido pelo mesmo modelo): o número de cada
  mensagem do chat sai da última linha do arquivo, e o `POST .../chat` não pegava a trava do quadro. Com 24
  mensagens ao mesmo tempo, saíam só 11 números diferentes. Corrigido pondo a trava no `POST .../chat`; o teste
  `mensagens_ao_mesmo_tempo_tem_numeros_diferentes` reproduz o defeito e passa com a correção. A mensagem do
  cartão no chat, se falhar, agora fica no log em vez de sumir.
- 31.3 a 31.9 (ferramentas do coordenador, laço acordado por evento, cartões no Telegram, cockpit, desktop e
  avaliação) e o aceite da fase.

## 4. Como continuar

Seguir os lotes 3 a 5 (PR #93) e depois 6 a 10. Toda escrita nova no chat ou no quadro passa pela mesma trava
(`st.empresas.trava`).
