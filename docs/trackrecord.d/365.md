### 2026-12-16 — F50: duas cópias do revisor (50.7) e lentes de revisão (50.5)

Continua os PRs #333 e #337 (base deste ramo).

| Item | Status | Evidência |
|---|---|---|
| 50.7 Duas cópias do revisor | 🟡 | `Revisor::copias()` (padrão 1) e `"copias": 1\|2` em `revisao_codigo` (fora disso a configuração é recusada). `revisao::juntar_copias`: achados das cópias unidos pelo sintetizador, com a cópia nas fontes (`modelo#1`, `modelo#2`, mantidas no sintetizador seguinte); cópia que não revisou não deixa a outra aprovar; reprovação no formato antigo não se perde. O orçamento tem de cobrir todas as cópias antes da primeira chamada. Testes `uma_copia_que_reprova_bloqueia_e_aparece_como_fonte`, `duas_copias_com_o_mesmo_achado_viram_um_so_com_duas_fontes`, `copia_pulada_nao_deixa_a_outra_aprovar`, `orcamento_que_nao_cobre_as_duas_copias_nao_chama_nenhuma`, `copias_fora_de_1_a_2_e_erro`. Falta: rodar de verdade no PC. |
| 50.5 Lentes próprias | 🟡 | `crates/zylos-prs/lentes/*.md` (zoom_out, compreensao, critico, prontidao, codigo, estrutura, estilo, triz; texto próprio, ideias do EGM, Apache-2.0) e `zylos_prs::lentes`. `lente_autor`/`lente_auditor` na configuração (nome desconhecido recusa); a lente entra no prompt de sistema; estilo só dá detalhe e TRIZ nunca bloqueia (teto aplicado aos achados lidos). Testes em `lentes.rs` e `corpo_leva_a_lente_do_papel`, `lente_estilo_rebaixa_o_bloqueador_lido_para_detalhe` (servidor falso), `lente_desconhecida_na_config_e_erro`. Falta: lentes no juiz e na revisão de plano (zylos-agente) e medida com modelo real. |

Documentação: seção "Revisão de código por dois modelos (F58, F50)" em `docs/fila-de-prs.md`.

Escrita na GhostCLI em conversas novas: GLM-5.3 (50.7 e os textos das lentes; um caractere chinês no meio do texto foi trocado) e DeepSeek-V4.1-Flash (código das lentes; resposta sem quebras de linha, reescrita). Simplificador Hy4-preview: 1 bloco, recusado (clonaria o diff inteiro em toda revisão). Revisão MiMo-V2.6-Pro, 8 achados conferidos:
- Corrigidos: cópia paga perdia os achados quando a segunda estourava o orçamento (agora o orçamento é conferido para todas antes); cópia no formato antigo apagava os achados estruturados da outra; `copias` fora de 1..2 era corrigido em silêncio (agora recusa a configuração); faltava teste de ponta a ponta do teto da lente.
- Descartados: testes dependem da ordem autor → auditor (é a ordem fixa de `revisar`); `Aprova` não tem dados a perder; deduplicação de fontes em dois lugares (cada um cobre um caminho).

Testes: zylos-prs 283 + 5 + 4 + 1; clippy `-D warnings` em zylos-prs e zylos-cli limpo.
