# HANDOFF F66 — Jurídico mais seguro: prazos, processos e peças

> **Situação em 2026-12-25:** 16 itens no registro: 1 concluídos ✅, 15 com código pronto e sem prova em uso real 🟡.

**Plano:** [PLANO-100](../PLANO-100.md) · **Registro:** [TRACKRECORD](../TRACKRECORD.md)

## 1. Contexto Aprovado

A fase F66 foi aprovada pela pessoa dona do sistema em 2026-12-16, com 16 itens, incluindo a nota fiscal.
O objetivo é fechar as lacunas que a leitura do código de 13 repositórios jurídicos e do tópico
`processos-judiciais` do GitHub achou nas rotinas jurídicas que vieram do CÓRTEX (F64, crate
`zylos-juridico`, PRs #390 a #403). O zylos já era melhor em conferência de citações, DJEN por OAB,
sigilo, prova de leitura e arco do ato; faltava o que está descrito nos itens desta fase.
O ato continua decidido pela IA, de forma imparcial, sem decisão humana obrigatória. Nada usa serviço
pago, raspagem com captcha ou código de licença fechada ou não comercial; as ideias são reescritas do
zero em Rust. A análise está em `docs/reverse-engineering/juridico-2026-12-16.md`.

## 2. Artefatos Gerados

| Item | O que ficou pronto | Onde (arquivos citados no registro) |
|---|---|---|
| 66.1 | Calendário forense com dias úteis do CPC, feriados fixos e móveis, recesso e feriados locais. | `crates/zylos-juridico/src/calendario.rs` |
| 66.2 | Dígito verificador módulo 97, tribunal e índice do DataJud, com 2 testes. | `crates/zylos-juridico/src/cnj.rs` |
| 66.3 | `zylos-cli processo` com recibo de saída e movimentações vistas. | `apps/zylos-cli/src/processo.rs` e `crates/zylos-juridico/src/datajud.rs` |
| 66.4 | DJEN por nome da parte (`zylos-cli djen-parte`), com recibo de saída de rede. | `crates/zylos-juridico/src/djen_parte.rs` e `apps/zylos-cli/src/djen_parte.rs` |
| 66.5 | Acervo de leis no formato ctresb/leis. | `crates/zylos-juridico/src/acervo_ctresb.rs` |
| 66.6 | Importar e verificar citações com índice FTS5. | `crates/zylos-juridico/src/importar.rs`, `crates/zylos-juridico/src/indice.rs` e `apps/zylos-cli/src/citacoes.rs` |
| 66.7 | `ForaDaVigencia` quando a redação é posterior ao ano dos fatos (`verificar_na_data`, `--ano-fatos`, `zylos ato fatos`, `ano_fatos` no grafo do `exner`), quando a norma ainda não valia ou quando o texto só foi revogado depois. Leis de processo ficam de fora. | `crates/zylos-juridico/src/vigencia.rs` |
| 66.8 | Número, data ou valor sem apoio vira aviso no ato (`numeros_sem_apoio`). | `crates/zylos-juridico/src/prosa.rs` |
| 66.9 | Exceções forenses na voz. | `crates/zylos-juridico/src/voz.rs` |
| 66.10 | Rodada e resposta no `zylos-cli ato` e portão do protocolo. | `crates/zylos-juridico/src/contraditorio.rs` e `crates/zylos-juridico/src/protocolo.rs` |
| 66.11 | Processo em segredo vira marcas antes de sair. | `crates/zylos-egress/src/anonimizar.rs` e `crates/zylos-agente/src/mascara_provedor.rs` |
| 66.12 | SHA-256 dos autos e das fontes consultadas. | `crates/zylos-juridico/src/hashes.rs` |
| 66.13 | Índice dos autos com `--achar`. | `crates/zylos-juridico/src/indice_autos.rs` |
| 66.14 | Prazo de guarda, apagar só com `--sim`, registro mínimo. | `crates/zylos-juridico/src/guarda.rs` |
| 66.15 | `zylos-cli provas-juridicas` com 10 casos embutidos. | `crates/zylos-juridico/src/comportamento.rs` e `apps/zylos-cli/src/provas_juridicas.rs` |
| 66.16 | DPS e cancelamento assinados (RSA-SHA256), mTLS, credenciais no cofre, aprovação digitada a cada emissão. | `crates/zylos-juridico/src/nfse.rs` e `apps/zylos-cli/src/nfse.rs` |

## 3. Blockers Conhecidos

- 66.1 🟡: falta prova em uso real — aceite: prazo real conferido contra o calendário do tribunal.
- 66.2 🟡: falta prova em uso real — aceite: números reais de vários tribunais.
- 66.3 🟡: falta prova em uso real — aceite: consulta real ao DataJud com chave.
- 66.4 ✅: concluído com prova — aceite no PC 2026-12-23 (#508): consulta real ao DJEN.
- 66.5 🟡: falta prova em uso real — aceite: rodada com modelo real e casos reais do dono.
- 66.6 🟡: falta prova em uso real — aceite: rodada com modelo real e casos reais do dono.
- 66.7 🟡: falta prova em uso real, com o acervo completo do PC e um caso de fatos antigos.
- 66.8 🟡: falta prova em uso real — aceite: rodada com modelo real e casos reais do dono.
- 66.9 🟡: falta prova em uso real — aceite: rodada com modelo real e casos reais do dono.
- 66.10 🟡: falta prova em uso real — aceite: rodada com modelo real e casos reais do dono.
- 66.11 🟡: falta prova em uso real — aceite: caso real em segredo com modelo remoto.
- 66.12 🟡: falta prova em uso real — aceite: rodada com modelo real e casos reais do dono.
- 66.13 🟡: falta prova em uso real — aceite: rodada com modelo real e casos reais do dono.
- 66.14 🟡: falta prova em uso real — aceite: rodada com modelo real e casos reais do dono.
- 66.15 🟡: falta prova em uso real — aceite: rodada com modelo real e casos reais do dono.
- 66.16 🟡: falta prova em uso real — aceite: teste real em produção restrita com o certificado A1 do dono.

## 4. Próximo Passo Esperado

1. Conferir o prazo real do item 66.1 contra o calendário do tribunal.
2. Conferir números reais de vários tribunais no item 66.2.
3. Fazer uma consulta real ao DataJud com chave no item 66.3.
4. Rodar os itens 66.5, 66.6, 66.8, 66.9, 66.10, 66.12, 66.13, 66.14 e 66.15 com modelo real e casos
reais da pessoa dona do sistema.
5. Rodar `zylos-cli ato fatos <ANO>` e `zylos-cli ato pronto` num caso de fatos antigos (66.7).
6. Testar um caso real em segredo com modelo remoto no item 66.11.
7. Fazer um teste real em produção restrita com o certificado A1 da pessoa dona do sistema no item 66.16.

## 5. Perguntas Abertas

Nenhuma no registro.
