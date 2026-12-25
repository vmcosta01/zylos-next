# HANDOFF F50 — Ideias do elephant-goldfish-model: revisão com gravidade, sintetizador e laço com parada

> **Situação em 2026-12-25:** 12 itens no registro: 7 concluídos ✅, 5 com código pronto e sem prova em uso real 🟡.

**Plano:** [PLANO-100](../PLANO-100.md) · **Registro:** [TRACKRECORD](../TRACKRECORD.md)

## 1. Contexto Aprovado

A fase F50 foi aprovada pela pessoa dona do sistema em 2026-12-10, com 12 itens. O objetivo é adaptar ao zylos ideias do EGM (google/elephant-goldfish-model, Apache-2.0, commit 449cda0): separar quem escreve o plano, com todo o contexto, de revisores que nascem sem a conversa, e juntar os achados por gravidade.

O zylos já isolava o revisor e exigia modelo diferente; faltavam gravidade em cada achado, sintetizador, triagem do autor, laço de revisão com parada, lentes de revisão, revisão de plano grande em estágios, duas cópias independentes do revisor, relatório de desvio plano × código, prova de isolamento, revisor sem bajulação, roteador de fluxos e documentação inicial por pasta.

## 2. Artefatos Gerados

| Item | O que ficou pronto | Onde (arquivos citados no registro) |
|---|---|---|
| 50.1 | Gravidade em cada achado (Bloqueador/Maior/Detalhe) no veredito de `zylos-prs`; base para a 48.3. | `zylos-prs` (ver log PR #287) |
| 50.2 | Sintetizador: junta achados de vários revisores, tira repetidos, padroniza `caminho:linha`, grava relatório em arquivo e devolve só status + contagem; revisor que falha tenta 1 vez e vira "não rodou" (nunca "zero achados"). | `zylos-prs` (ver log PR #287) |
| 50.3 | Triagem do autor por achado: consertar / contestar / escalar / recusar; gravidade não se rebaixa; contestação aceita não volta e vira lição (48.2). | `zylos_prs::triagem_autor`, `zylos-cli prs triar` |
| 50.4 | Laço de revisão com parada: 2 rodadas limpas seguidas (sem Bloqueador/Maior pendente); na 5ª rodada ou quando um achado exige desfazer conserto anterior, pergunta à pessoa dona do sistema. | `zylos_prs::laco::Laco::registrar` ligado em `revisao::revisar` |
| 50.5 | Lentes de revisão com instruções próprias (zoom out, compreensão com paráfrase primeiro, crítico, prontidão, código, estrutura, estilo, TRIZ que responde "nenhum falso compromisso") como juízes. | `crates/zylos-agente/src/juiz.rs` |
| 50.6 | Revisão de plano grande em estágios (opcional), cada estágio com o recorte certo do documento, a partir de `zylos-agente/src/afiar.rs`. | `crates/zylos-agente/src/estagios_plano.rs` |
| 50.7 | Duas cópias independentes do mesmo revisor, achados unidos pela 50.2. | `crates/zylos-prs/src/revisao.rs` (`juntar_copias`) |
| 50.8 | Relatório de desvio plano × código (função ausente, modelo incompleto, atalho/simulação, arquitetura diferente). | `crates/zylos-evolucao/src/desvio.rs` (`zylos-cli evolucao desvio`) |
| 50.9 | Prova de isolamento do revisor por marcador aleatório plantado na conversa do autor. | `crates/zylos-prs/tests/prova_pronto.rs` |
| 50.10 | Revisor sem bajulação: começa pelo erro; elogios e desculpas proibidos, conferidos pela lista da 45.7. | `crates/zylos-prs` (`achados::bajulacao` e `tirar_bajulacao`) |
| 50.11 | Roteador de fluxos (ideia, rascunho, revisão, execução); texto dentro de documento nunca escolhe a rota. | `crates/zylos-agente/src/rota_fluxo.rs` |
| 50.12 | Documentação inicial por pasta com leitores só de leitura; >15 pastas pede confirmação; falha de leitor aparece escrita. | `crates/zylos-documentos/src/doc_pasta.rs` (`_visao.md` por pasta, `zylos-cli evolucao pastas --bot`) |

## 3. Blockers Conhecidos

- 50.3 🟡: código pronto, falta prova em uso real; aceite é uso real na fila do PC. Testes `contestacao_aceita_libera_e_vira_licao` e `contestacao_perdida_continua_aberto_e_pergunta` já existem.
- 50.4 🟡: código pronto, falta prova em uso real; aceite é uso real na fila do PC. Testes `cinco_rodadas_com_o_mesmo_achado_perguntam_na_quinta` e `rodada_pulada_nao_conta_no_laco` já existem.
- 50.7 🟡: código pronto, falta prova em uso real; aceite é revisão com modelo real.
- 50.10 🟡: código pronto, falta prova em uso real; aceite é a lista geral da 45.7. Quatro testes já existem.
- 50.12 🟡: código pronto, falta prova em uso real; aceite é rodada com modelo real.

Os itens ✅ já têm aceite no PC registrado: 50.1 e 50.2 em 2026-12-18 (#438); 50.5, 50.6, 50.8 e 50.11 em 2026-12-23 (#508); 50.8 também em 2026-12-19 (#455); 50.11 também em 2026-12-19 (#455); 50.9 tem teste `revisor_nao_ve_a_conversa_do_autor`.

## 4. Próximo Passo Esperado

1. Rodar a 50.3 em uso real na fila do PC e confirmar que achado contestado e aceito não reaparece na rodada seguinte.
2. Rodar a 50.4 em uso real na fila do PC e confirmar parada por 2 rodadas limpas, por limite de 5 rodadas e por achado oscilante.
3. Rodar a 50.7 com modelo real e confirmar união sem duplicatas entre as duas cópias.
4. Rodar a 50.10 contra a lista geral da 45.7 e confirmar que saída com elogio proibido é barrada.
5. Rodar a 50.12 com modelo real e confirmar que falha de leitor marca a pasta como não lida.

## 5. Perguntas Abertas

Nenhuma no registro.
