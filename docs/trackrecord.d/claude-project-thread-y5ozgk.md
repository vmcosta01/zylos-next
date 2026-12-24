### 2026-12-24 — F71: recuperação do trabalho anterior, juiz confiável e linhagem dos nós (45 itens)

Nada muda sem configuração: `[contexto] recuperacao` no bot.toml, `ZYLOS_ENVELOPE_SUBAGENTE`, `ZYLOS_PORTAO_VAZIO`, `ZYLOS_EVOLUCAO_AGREGAR`, `ZYLOS_EVOLUCAO_PROPOSITOR` e `reuse` no pedido do DAG nascem desligados. Todas as provas abaixo usam modelo falso; nenhuma chave foi ligada ainda com modelo real.

**Recuperação e compactação**
- 71.1 ✅ `recuperacao.rs` + `recuperacao_fonte.rs`: teste `a_primeira_volta_ja_recebe_o_trabalho_anterior`.
- 71.2 ✅ O endpoint devolve o mesmo texto que entrou na conversa (`execucao_nova_da_mesma_conversa_recebe_o_resumo_da_anterior`) e o `/estado` do chat o mostra (`comandos_contexto.rs`).
- 71.3 ✅ 71.5 ✅ Memória caída, vazia e travada dão três avisos e a execução segue (`memoria_fora_do_ar_e_nada_a_recuperar_nao_derrubam_a_execucao`, `tres_situacoes_com_tres_avisos`, bateria de recuperação).
- 71.4 ✅ 71.6 ✅ Corte em item inteiro com o limite citado, e o complemento nunca tira nem passa à frente dos itens (`limite_de_itens_cita_o_limite`, `complemento_nao_tira_itens_e_vem_depois`).
- 71.7 ✅ `compactacao_reversivel.rs`: volta igual byte a byte, recusa o resumo que não encolhe e só ensaia sem modelo barato.
- 71.8 ✅ Só repete 429, 5xx e prazo; cancelar no meio não abre tentativa nova e os tokens ficam medidos (`cancelar_no_meio_do_resumo_nao_tenta_de_novo`).
- 71.9 ✅ 71.10 ✅ `desfecho.rs` no daemon: código estável no lugar do texto livre; três respostas de erro iguais escalam, erro que muda tem o triplo da paciência e gateway lento não é morto.
- 71.11 ✅ `bateria_de_recuperacao_todas_passam` em `compactacao_dura.rs`.
- 71.19 ✅ `filha_com_historico_maior_que_a_janela_termina_com_o_resumo`: a compactação que já existia cobre a filha; só faltava a prova.

**Juiz**
- 71.13 ✅ 71.15 ✅ `prompt_juiz.rs`: passos antes da nota, com reuso por tipo de caso, e pedido em três blocos com uma escala só.
- 71.14 ✅ `JuizAmostrado`: média das amostras só no caminho offline; `objetivo.rs` segue com uma chamada.
- 71.16 ✅ 71.17 ✅ `meta_avaliacao.rs`: ρ, τ e viés a favor de texto de modelo, conferidos com rótulos sintéticos. Ainda não há rótulos humanos reais para medir o nosso juiz.
- 71.43 ✅ Resposta ilegível sai como indisponível, com a instância registrada, e nunca como 0 ou reprovado (`judge.rs`, `portao.rs`, `avaliacao.rs`, painel do DAG).

**Subagentes**
- 71.20 ✅ `material_delegado.rs`: o pedido leva só a ficha e a filha lê o conteúdo por ferramenta.
- 71.21 ✅ `lote_modelo.rs` e `prompts` em `modelo.perguntar`: ordem mantida, limite de paralelismo e uma falha não derruba as outras.
- 71.44 ✅ `max_tokens` e teto de custo por filha; para no teto e diz o motivo (`delegacao_para_no_teto_de_tokens_e_o_pai_nao_abre_outra`).
- 71.45 ✅ `envelope_final.rs`: com a chave ligada, sem `ready` não conta como concluído.

**Evolução e wiki**
- 71.22 ✅ 71.23 ✅ 71.26 ✅ `agregacao.rs`: 100 reflexões viram 10 fatias e uma junção (11 chamadas), embaralhamento com duplicação e semente fixa, e a reflexão rara volta na segunda passada.
- 71.24 ✅ `lote_plateau.rs`: para no platô e guarda a curva entre reinícios.
- 71.25 ✅ `nota_mudanca.rs`: cobertura e especificidade no resumo diário e no painel. O custo dessa chamada ainda não entra no teto diário da evolução.
- 71.27 🟡 `docs/f71-notas-do-portao.md`: as notas foram escritas e revisadas junto com a mudança, e não antes dela como o item pedia. aceite: não dá mais para cumprir a ordem; fica o registro.
- 71.28 ✅ 71.29 ✅ `patch_wiki.rs` e `indice_padroes.rs`: três tipos de remendo com alvo exato, e um padrão por linha sem repetir.
- 71.30 🟡 `skills.rs`, `evolution.rs`: a skill guarda os padrões que a motivaram e o grafo lê as arestas de volta. aceite: o teste passa, mas nenhuma tela ou rotina chama `grafo_de_proveniencia` ainda.
- 71.31 ✅ 71.32 ✅ `amostra_rastros.rs`, `propositor_leitor.rs`, `manutencao_wiki.rs`: até 5 falhos e 3 aprovados, logs cortados em 15.000 caracteres, segredo mascarado, pelo menos 4 rastros lidos e uma mudança por dia, dentro do teto da evolução.
- 71.33 ✅ `quem_nao_supera_o_vazio_e_recusado_e_nada_e_adotado`.
- 71.39 ✅ `estado_mantido.rs`: quatro medidas no replay e no painel. Na wiki só preservação e alteração dizem algo, porque lá não há marcas nem citações para medir contaminação e consistência.

**Linhagem dos nós**
- 71.35 ✅ 71.37 ✅ `linhagem_nos.rs`: identidade pelas entradas de verdade e estado em três classes.
- 71.36 ✅ `quem_vem_depois_so_ve_a_saida_autoritativa_do_no`.
- 71.38 ✅ `mudar_so_a_sintese_nao_refaz_busca_nem_analise` e `ramos_independentes_rodam_em_paralelo` (tempo simulado, abaixo de 70% do sequencial).
- 71.40 ✅ Sem mudança em `zylos-fluxos`: a identidade do 71.35 já usa a entrada resolvida, então entradas diferentes não se confundem.
- 71.42 ✅ `comparar_so_executa_so_os_invalidados` no assimilador.

**Licenças**
- 71.12 ✅ 71.18 ✅ 71.34 ✅ 71.41 ✅ ADR-064: beads e rlm são MIT, o artigo 2605.06365 não declara licença de conteúdo, e nenhum trecho de código, prompt ou texto foi copiado.

Rascunho pela GPTAstra e revisão pelo Opus, com segunda leitura em seis das nove partes. Os 15 pareceres foram conferidos no código: 7 achados procediam e foram corrigidos.
