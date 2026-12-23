# RB-zylos-juridico: rotinas jurídicas (F64 e F66)

**Versão:** 1.0
**Data:** 2026-12-18
**Fase:** F64 (porte das rotinas jurídicas do CÓRTEX) e F66 (melhorias)
**Componentes:** `crates/zylos-juridico`, `crates/zylos-word`, `crates/zylos-minutas`, `apps/zylos-cli` (`citacoes.rs` e os subcomandos jurídicos), `apps/zylos-gateway` (`intencao.rs`)
**Status:** [TRACKRECORD](../docs/TRACKRECORD.md)

---

## 1. O que é

- **Pedido sem a barra (F64.0).** O gateway reconhece o comando que a pessoa pediu sem digitar `/`
  ("revisa o código do PR 12" vira `/revisao ...`). É conservador: exige que a mensagem cite o nome
  do comando, ignora texto longo e, em empate, não escolhe e deixa uma nota para o agente
  perguntar. `ZYLOS_INTENCAO=0` desliga.
- **Conferência de citações (F64.1).** `zylos citacoes <arquivo|->` confere artigo e súmula contra
  o acervo de normas local, sem rede e sem modelo. Sai com 1 quando alguma citação aponta artigo
  que não existe (🔴), para servir de portão antes de mandar uma peça.
- **Contratos em Word (F83).** `zylos contrato` e as ferramentas `contrato.*` dos bots leem,
  comparam, marcam e montam contratos em .docx. As marcas saem no nome de `--autor` ou
  `ZYLOS_AUTOR_MARCAS`. Sem `ZYLOS_CORPUS_LEIS`, o relatório avisa que nenhuma base foi conferida.

## 2. O acervo de normas

- Pasta só de leitura, passada por `--acervo` ou `ZYLOS_CORPUS_LEIS`:
  `jsonl/<categoria>/<norma>.jsonl` (ou o `.jsonl` solto em `jsonl/`), uma linha por dispositivo
  com `{"artigo": "...", "texto": "..."}`. O id da norma é o nome do arquivo.
- Opcional: `corpus-baseline.json` com `{"normas": {"<id>": <verbetes>}}`, a contagem de quando a
  coleção estava completa.
- O zylos nunca grava nem apaga nada no acervo.

## 3. Quando o veredito parece errado

1. **Tudo saiu ⚠️, nada 🔴.** O acervo está abaixo do piso (ausente, vazio ou pasta errada). Confira
   `--acervo` / `ZYLOS_CORPUS_LEIS` e se a pasta tem `jsonl/`.
2. **Uma norma inteira saiu ⚠️.** Ela está abaixo da linha de base do `corpus-baseline.json`, é
   edição datada (constituição estadual, lei orgânica) ou o artigo cai na faixa da norma que ela
   substituiu. É de propósito: 🔴 só vale com a norma completa. Atualize o acervo, não o código.
3. **Súmula sempre ⚠️.** As compilações de súmulas são parciais; a ausência não prova nada.
4. **Apelido de norma não reconhecido.** Vira ⚠️, nunca 🔴. Inclua o apelido na tabela de
   `crates/zylos-juridico/src/normas.rs` e um teste.

## 4. Pedido sem a barra que não foi reconhecido (ou foi demais)

1. Mensagem longa ou que não cita o nome do comando não é reconhecida: é o comportamento esperado.
2. Se uma conversa comum virou comando, desligue com `ZYLOS_INTENCAO=0` e abra item no
   TRACKRECORD com a frase (anonimizada). O conserto é subir o mínimo de pontos ou o exemplo do
   comando, sempre com teste que reproduza.
