# HANDOFF F54 — Ideias do gstack e do pstack

> **Situação em 2026-12-25:** 17 itens no registro: 5 concluídos ✅, 12 com código pronto e sem prova em uso real 🟡.

**Plano:** [PLANO-100](../PLANO-100.md) · **Registro:** [TRACKRECORD](../TRACKRECORD.md)

## 1. Contexto Aprovado

A fase F54 foi aprovada pelo Victor em 2026-12-11, com 17 itens, e traz o que o zylos ainda não tinha, conferido no código: proteção contra repositórios hostis e vazamentos, revisão que só aceita achado com prova e uma fila de merge mais barata e honesta. A análise está em `docs/reverse-engineering/gstack-pstack-2026-12-11.md` e o plano está na seção F54 (#253) de `docs/PLANO-100.md`.

O `garrytan/gstack` (Garry Tan, MIT) é a "fábrica" de PRs de agentes do presidente da Y Combinator e mede tudo em público: o guarda pegou 98,1% de 948 comandos destrutivos repassando 254 mil comandos reais, e o painel de revisão achou 78,9% dos bugs plantados contra 42,2% de uma leitura simples. O `cursor/plugins/pstack` (Lauren Tan / Cursor, MIT) é um método de trabalho para agentes. Só ideias foram trazidas: nenhum código foi copiado.

## 2. Artefatos Gerados

| Item | O que ficou pronto | Onde (arquivos citados no registro) |
|---|---|---|
| 54.1 | Scanner de repositório hostil antes de abrir repo de terceiros (`.git/config` fsmonitor/filter/alias `!`, hooks, `.gitattributes`, devcontainer privileged/docker.sock, settings com bypassPermissions); usado pelo assimilador e por `worktree.rs` | ver log 2026-12-11 (PR #257); falta uso real no PC |
| 54.2 | Guarda pre-push contra vazamento: só commits não publicados, caminhos de pasta pessoal, ids internos e segredos; repo público recusa, privado avisa; exceção só na base com SHA completo; recibos/relatórios varridos campo a campo (reusa gitleaks #208 e `zylos-egress/mascara.rs`) | ver log 2026-12-11 (PR #257); falta uso real no PC · aceite no PC 2026-12-23 (#508): envio com caminho pessoal recusado. |
| 54.3 | Recibo de saída gravado ANTES de cada envio (destino, bytes, hash, consentimento real), encadeado ao anterior, no `zylos-evidence-ledger`; destino sensível sem recibo não envia; teste de CI contra destino de rede novo sem recibo (completa 14.3/35.1) | ver log 2026-12-11 (PR #257); falta uso real no PC · aceite no PC 2026-12-24 (#531): recibos da linha de comando e do gateway na mesma corrente, mais de 3.500 sem elo quebrado |
| 54.4 | Disfarces que faltam em `zylos-risco-comando` (`${IFS}`, `base64 -d \| sh`) + bancada que repassa comandos reais anonimizados e publica a taxa de acerto do guarda (reforça 34.1) | `zylos-risco-comando` (`$IFS`, shell lendo do pipe) e `zylos-bancada-risco`; testes `disfarces_54_4_tests`, `tests/bancada_disfarces.rs` |
| 54.5 | Identidade de processo (id de boot + hora de início + pid + linha de comando) no supervisor do daemon; ocupado ≠ morto, nunca mata sozinho processo lento (F20, 37.15) | `zylos-daemon` `processo::Assinatura`, `encerrar_se_mesmo`; teste `pid_reaproveitado_nao_e_morto_e_o_certo_e` |
| 54.6 | Skill/regra aprendida nasce em quarentena: ativa só após 3 usos sem alerta e nota positiva de verificador; host sempre derivado do contexto real, nunca do argumento do agente (F33 A, 34.8, 52.1) | `zylos-evolucao` `Motor::liberar_quarentena`, `crates/zylos-ferramentas/src/skills.rs`; 2 testes |
| 54.7 | Bloqueador de revisão só com evidência literal: `caminho:linha` conferido no arquivo, citação exata, gatilho; recusa tipada (speculative_what_if, style_or_nit, defensive_null_paranoia, low_confidence); depende de 50.2 | `zylos-prs::achados::ancorar` (`Recusa::AncoraFalsa`/`CitacaoInexistente`); testes `ancorar_*`, `tipo_de_recusa_do_revisor_vira_detalhe` |
| 54.8 | Revisor cola `HEAD^{tree}` na 1ª linha; árvore diferente = revisão inválida e refeita (37.17) | `zylos-prs` (`PedidoRevisao.arvore`, `achados::conferir_arvore`); teste `arvore_errada_refaz_e_a_certa_vale` |
| 54.9 | Decisão de gancho lida por JSON estrito; resposta ilegível = negar (37.3) | `zylos-ganchos` (`Saida::Ilegivel`, `Resposta::de_texto_estrito`); teste `dez_respostas_malformadas_negam` |
| 54.10 | Cartão de valor de cada teste gerado (protege o quê, que erro quebraria, por que os atuais não bastam, o que um verde NÃO prova); sem cartão ou repetido = podado (34.2) | `zylos-regressao` `Cartao`, `conferir_cartao`; `tests/minerador.rs` |
| 54.11 | Trem de merge: até 5 PRs dividem 1 rodada de CI pesado no topo, `--match-head-commit`, merge em memória (`git merge-tree`), regra da árvore (só carimbo de versão/CHANGELOG reusa o verde) e carimbo só na hora do merge (estende 37.1) | ver log 2026-12-12 (PR #271); falta uso real no PC |
| 54.12 | Trem vermelho: testes que falharam rodados por prefixo para apontar o culpado; teste instável ganha exatamente 1 nova tentativa e vai para registro de instáveis; passada diária corrige a pior causa (37.1) | ver log 2026-12-12 (PR #271); falta uso real no PC |
| 54.13 | Verde de CI só do commit exato: rodada mais nova vermelha veta; tentativa herdada não conta; 0 testes executados = falha (ZERO-RUN); falha do ambiente separada da falha do código (37.1) | ver log 2026-12-12 (PR #271); falta uso real no PC |
| 54.14 | Fila congela quando o master fica vermelho e avisa (37.1) | ver log 2026-12-12 (PR #271); falta uso real no PC |
| 54.15 | Palavras do Victor como fonte da direção: contrariar pedido ou cortar escopo exige citar a frase exata dele (casar ≥60% dos termos com mensagem gravada); "faça" só cobre itens automáticos (37.8, F42) | `zylos-agente::objetivo::corte_sem_citacao`; teste `corte_sem_citar_e_barrado_e_com_citacao_passa` |
| 54.16 | Reproduzir o erro 2 vezes pela interface real antes do conserto e 2 vezes sem o erro depois (33.15, 42.12) | `zylos-prs::reproducao`; teste `conserto_do_zylos_sem_as_quatro_rodadas_fica_fora_da_fila` |
| 54.17 | Subagente começa lendo `worker.md`; veredito sempre de quem não escreveu; lições do mattpocock (entrevista só termina com fatos conferidos, não perguntar com subagentes explorando, passagem de bastão com data/hora e conferência de branches/PRs, pai delega até a depuração) (37.13, 34.9) | `zylos-agente::subagentes::com_regras_do_projeto`, `skills/coordenar-subagentes`; teste `filha_comeca_pelo_worker_md_do_projeto` |

## 3. Blockers Conhecidos

- 54.1 (🟡): falta uso real no PC.
- 54.2 (✅): sem pendência registrada.
- 54.3 (✅): sem pendência registrada.
- 54.4 (🟡): falta aceite: bancada com os comandos reais do PC e placar publicado.
- 54.5 (✅): sem pendência registrada.
- 54.6 (🟡): falta aceite: skill aprendida de execução real passando pela quarentena.
- 54.7 (🟡): falta aceite: medir com revisões reais quantos achados caem.
- 54.8 (🟡): falta aceite: revisão real com os modelos no PC.
- 54.9 (✅): sem pendência registrada.
- 54.10 (🟡): falta aceite: minerador real gravando casos com cartão.
- 54.11 (🟡): falta uso real no PC.
- 54.12 (🟡): falta uso real no PC.
- 54.13 (🟡): falta uso real no PC.
- 54.14 (🟡): falta uso real no PC.
- 54.15 (🟡): falta aceite: conversa real em que o agente corta escopo.
- 54.16 (🟡): falta aceite: PR de conserto real com as 4 rodadas gravadas.
- 54.17 (✅): sem pendência registrada.

## 4. Próximo Passo Esperado

1. Rodar 54.1, 54.11, 54.12, 54.13 e 54.14 em uso real no PC da pessoa dona do sistema, para confirmar o comportamento registrado.
2. Executar o aceite de 54.4: bancada com os comandos reais do PC e placar publicado.
3. Executar o aceite de 54.6: skill aprendida de execução real passando pela quarentena.
4. Executar o aceite de 54.7: medir com revisões reais quantos achados caem.
5. Executar o aceite de 54.8: revisão real com os modelos no PC.
6. Executar o aceite de 54.10: minerador real gravando casos com cartão.
7. Executar o aceite de 54.15: conversa real em que o agente corta escopo.
8. Executar o aceite de 54.16: PR de conserto real com as 4 rodadas gravadas.

## 5. Perguntas Abertas

Nenhuma no registro.
