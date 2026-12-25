# Notas de leitura do portão e do laço (71.27)

O que `crates/zylos-evolucao/src/portao.rs` e `laco.rs` faziam antes da F71 e o que mudou. Leitura
feita por um modelo que não escreveu o código, com os pontos em aberto conferidos no código depois.
A leitura foi registrada junto com a mudança, e não antes dela como o item pedia.

## 1. Antes da F71

- **Comparação de nota entre atual e candidata:** sim, em `decidir` (versão anterior). Ela calculava `ganho = novo.taxa(so_comuns) - base.taxa(so_comuns)` e recusava se `ganho <= r.ruido` (banda de ruído). Também havia regressões: `base.passou` verdadeiro e `novo.passou` diferente de `Some(&true)` (ou caso induzido) gerava recusa, contando quantos eram do conjunto separado (`k.separado`).
- **Reversão para a versão anterior:** não vi em `decidir` nem em `rodar_laco`/`rodadas` (versão anterior). A reversão de uma mudança já gravada é por `git revert`, em `conhecimento.rs` (`desfazer`), que faz `git revert --no-commit` e grava um novo commit `Desfaz: ...`. O laço só grava o texto se a candidata passou no portão (via `adotar` em `modos::rodar_com_base`).
- **Comparação com o conjunto vazio:** não vi. Não havia `vazio`, `medir_vazio` nem `placar_vazio` na versão anterior.

## 2. O que a F71 acrescentou

- `portao::medir_vazio` e `portao::placar_vazio` (usa `av.rodar_vazio`, `r.k` rodagens, `indisponiveis` quando o juiz falha).
- `portao::decidir_com_vazio`: `decidir` virou delegação com `vazio: None`; a nova função, quando há vazio, exige `novo.taxa(so_comuns) > v.taxa(so_comuns)` (empate não basta) — a taxa a bater é o maior entre o vazio e o atual.
- `Laco.vazio: Option<Placar>` (campo novo, `#[serde(default)]`).
- `rodar_laco` mede o vazio uma vez, só se `cfg.regras.exigir_ganho_sobre_vazio` e `laco.vazio.is_none()` (retomada traz a medida pronta).
- `rodadas` para cedo (`FimLaco::Parou`) quando a base já tem todos os casos passando (`b.taxa(|_| true) >= 1.0` e `!b.passou.is_empty()`), sob a mesma flag.

- `decidir_com_vazio` recebe a medida do vazio em `portao::avaliar` e nos dois modos de
  `modos.rs`. O gateway liga a regra com `ZYLOS_PORTAO_VAZIO=1` (`Regras::vazio_do_ambiente`).
- O laço tem teste de que uma skill que não supera o vazio é recusada e nada é adotado
  (`quem_nao_supera_o_vazio_e_recusado_e_nada_e_adotado`).

## 3. O que ainda falta

- O laço não desfaz sozinho uma mudança que piorou depois de gravada: isso é `desfazer`, pedido
  por uma pessoa.
- Um avaliador que não sabe medir sem a skill (`rodar_vazio` padrão) deixa a regra sem efeito.
