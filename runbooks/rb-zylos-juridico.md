# RB-zylos-juridico: rotinas jurídicas (F64, F66 e F82)

**Versão:** 1.1
**Data:** 2026-12-23
**Fase:** F64 (porte das rotinas jurídicas do CÓRTEX), F66 (melhorias), F82 (prazos e peças certos) e F83 (contratos em Word)
**Componentes:** `crates/zylos-juridico`, `crates/zylos-juridico-ferramentas`, `crates/zylos-word`, `crates/zylos-minutas`, `apps/zylos-cli` (`citacoes.rs` e os subcomandos jurídicos), `apps/zylos-gateway` (`intencao.rs`)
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

## 5. As ferramentas dos bots (F82.7)

O crate `zylos-juridico-ferramentas` dá aos bots dez ferramentas, registradas pelo gateway:

- **Sem rede:** `juridico.citacoes`, `juridico.prazo`, `juridico.prescricao`, `juridico.ficha`,
  `juridico.estrategia`, `juridico.autos` e `juridico.caso`.
- **Com consulta a tribunais:** `juridico.processo` (DataJud), `juridico.djen` e
  `juridico.jurisprudencia` (TJES).

Configuração: `ZYLOS_CORPUS_LEIS` (acervo), `ZYLOS_DATAJUD_CHAVE`, `ZYLOS_DJEN_OAB` e
`ZYLOS_DJEN_UF`. A chave do DataJud nunca é argumento da ferramenta.

Quando algo parece errado:

1. **"A consulta falhou ou ficou incompleta."** Não quer dizer que não há intimação nem decisão.
   Repita; a jurisprudência por período continua de onde parou.
2. **"O processo tem nível de sigilo."** É de propósito: o relatório fica em
   `.zylos/juridico/processos`, no espaço de trabalho do bot, e não vai para o modelo.
3. **A mesma intimação aparece no bot e no comando.** O estado do bot é separado do de
   `zylos djen`, para a leitura do bot não marcar como lido o que a pessoa ainda não viu.

## 6. Pontos e processos de um caso (F82.9 e F82.10)

- `zylos caso frentes [arquivo.json]` grava e mostra os processos do caso; sai com 1 se houver algo
  a corrigir.
- `zylos caso pontos [arquivo.json]` grava os pontos analisados e mostra os que voltam para análise.
  Gravar um ponto de novo o tira dessa lista.
- `zylos caso impacto <documento>` mostra o pedido para o modelo; com `--resposta <arquivo>`, reabre
  só o que o documento muda. "Documento já analisado" quer dizer que o mesmo texto já passou por ali.
