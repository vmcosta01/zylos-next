# HANDOFF F57 — context-mode por completo

> **Situação em 2026-12-25:** 16 itens no registro: 12 concluídos ✅, 4 com código pronto e sem prova em uso real 🟡.

**Plano:** [PLANO-100](../PLANO-100.md) · **Registro:** [TRACKRECORD](../TRACKRECORD.md)

## 1. Contexto Aprovado

Afase F57 foi aprovada pela pessoa dona do sistema em 2026-12-12, com 16 itens, e tem como objetivo aproveitar o resto do context-mode (mksglu/context-mode @714a05e, Elastic-2.0, só ideias): as 27 decisões de arquitetura, o doutor e a operação, as medições e o processo, que a F44 não cobriu.
A análise está em `docs/reverse-engineering/context-mode-completo-2026-12-12.md` e o plano está na seção F57 (#272) de `docs/PLANO-100.md`. Conferido no master 0cea186: o zylos já tem SSRF com IP fixo, ambiente limpo no sandbox, parser de shell (34.1), recusa de banco mais novo, kill de árvore no Windows e ZERO-RUN (54.13); esses ficaram de fora.
Achado principal: no teste do próprio context-mode, depois de compactar, o acerto caiu de 72% para 6%, por isso o 57.7 vem antes de ligar 44.5, 44.6 e 56.4. A ordem do plano é: 57.7 e 57.12 antes de qualquer item da F44 entrar em uso (são a régua); depois 57.1 e 57.2; 57.8, 57.9 e 57.11 junto com a 44.1; o resto: 57.5, 57.6, 57.3, 57.4, depois 57.15, 57.16, 57.10, 57.13 e 57.14.

## 2. Artefatos Gerados

| Item | O que ficou pronto | Onde (arquivos citados no registro) |
|---|---|---|
| 57.1 | Escrita segura em arquivos de config de outros programas (Claude Code, Codex, Zed, VS Code): cópia temporária + troca, nova tentativa no Windows com arquivo preso, original guardado e devolvido em falha, BOM/CRLF mantidos, muda só o trecho (comentários JSONC e tabelas TOML intactos), relê e confere | PR #278; `mcp inscrever`; aceite 100 edições com arquivo preso (ver log PR #278) |
| 57.2 | `zylos-cli doutor` roda `PRAGMA integrity_check` em cada banco; cura sem perda (VACUUM INTO, reindex, confere, remove -wal/-shm antes da troca) se ninguém usa, senão renomeia `.<data>.bak`; -wal/-shm órfãos vão para `orfao-<data>/`; só o doutor conserta, o programa em uso só avisa | PR #278; `zylos_migracoes::saude` + `doutor --curar` (ver log PR #278) |
| 57.3 | Troca de versão que sobrevive a queda no meio (amplia 20.6): ponteiro `atual` trocado em duas renomeações e arrumado na próxima se parou no meio; arquivos conferidos contra lista de hashes (link simbólico = falha); doutor avisa versão atrasada por canal, sem rede usa tags do git | `apps/zylos-daemon/src/troca.rs` (`arrumar_troca_pela_metade`, `conferir_somas`) e `apps/zylos-cli/src/versao.rs`; testes `troca::testes` e `versao::testes` · aceite no PC 2026-12-18 (#438): testes do master 1d1a44d9: Testes da troca cobrem queda entre renomeacoes, corte no meio e volta ao anterior; todos passaram. |
| 57.4 | Remoção limpa (amplia 18.7 e 39.55): desligar o daemon por marcador em disco após a resposta em curso; só apaga pasta provadamente do zylos; varredura só de leitura de restos de instalações antigas (aviso, não falha) | PR #324; marcador `parar-daemon` no daemon, `zylos-cli desinstalar` (plano, `--sim`, `--apagar-dados` com `.zylos-pasta`); teste `tirar_a_entrada_mantem_o_resto_do_arquivo` e seção "Restos de instalações" do doutor · aceite: instalar → desinstalar no Windows real |
| 57.5 | Doutor prova que cada gancho roda e quanto custa: pedido de exemplo gravado, pasta pessoal temporária, formato da resposta conferido, custo descontado do processo vazio (3 a 9 pares, limite max(40 ms, metade do processo vazio)); índice vazio aparece como vazio | PR #278; doutor prova cada gancho e o custo (ver log PR #278) |
| 57.6 | Relatório de problema pronto e sem dados pessoais: campos tipados, valor inválido vira `<invalido>` inteiro, caminho vira só forma, segredo mascarado, ≤ 4 KB, código do erro para juntar repetidos; nada é enviado sem a pessoa dona do sistema apertar (repositório público) | PR #278; `zylos-cli problema`, teste com dados plantados: nenhum aparece (ver log PR #278) |
| 57.7 | Teste duro de compactação como condição para ligar 44.5, 44.6 e 56.4: valores únicos com semente, lê, apaga o arquivo, compacta, pergunta; nota exata; plano gravado antes de rodar (no context-mode caiu de 72% para 6%) | PR #278; régua dura com modelo real: 36/36 nas duas pontas → LIGA (ver log PR #278) |
| 57.8 | Limpeza do índice da 44.1: último uso renovado a cada acerto, fonte de execução viva nunca sai, teto 500 MB por projeto (sai o menos usado), projeto inteiro só sai parado > 14 dias conferido na mesma transação, banco com defeito pulado, id desconhecido devolve vazio (nunca a última execução) | PR #293; ver log 2026-12-14 (PR #293) |
| 57.9 | Ler de volta saída guardada inteira e em ordem: páginas com "bytes a-b de N", juntas = texto exato; ler > 50% marca aposta perdida (44.8); comando `zylos-cli contexto ler <id> [a partir de]` para quem só tem terminal | PR #293; ver log 2026-12-14 (PR #293) |
| 57.10 | Decisão reconhecida pela forma, não por palavras: resposta a pergunta de múltipla escolha ou opção oferecida repetida no pedido seguinte (texto, "1.", "A)"); com origem; entra no estado da 44.5 e na memória | PR #278, #334; `decisao_forma` pronta e ligada ao estado da 44.5 (`zylos-agente/src/estado_compacto.rs`, linha `decidido:`) |
| 57.11 | Cache de prompt que não quebra (travas para 37.7 e 39.19): ferramentas e instruções idênticas byte a byte entre inícios; portão de CI contra valor variável no texto montado; bloco pós-compactação calculado uma vez por turno; medida de prefixo reescrito (> 1.024 tokens = quebra) a partir dos registros existentes | PR #278; travas de cache prontas; falta comparar com o master (ver log PR #278) |
| 57.12 | Nota de economia com travas (régua de F44, F52, 56.4): M1 reprocessa execuções gravadas (saídas > 4 KB em faixas, coluna "custo de reler"); M2 com modelo real com e sem; travas: nenhuma tarefa passa a falhar, saídas pequenas não pioram > 1%, tokens de tarefas pequenas ≤ 102%, tarefa que falha conta ≤ 0; scripts travados por hash; linhas negativas ficam | PR #278; `nota_economia` + bin `zylos-nota-economia`, M1/M2 sobre execuções reais (ver log PR #278) |
| 57.13 | Receita fixa de A/B com modelo real: pontas intercaladas por semente, pasta pessoal nova por sessão, tokens e custo da resposta do provedor, ponta conferida pelo registro de início, gabarito por tarefa, conjunto separado nunca usado para ajustar, plano escrito antes | PR #278; `receita_ab` pronta; falta rodada real (ver log PR #278) · aceite no PC 2026-12-18 (#438): exemplo 21_compactacao_dura com modelo real (nuvem), 18/12: Rodada real completa: pontas sem/com intercaladas por semente, 12 validas cada, 36/36 nas duas e decisao calculada. |
| 57.14 | Busca medida de verdade (aceite da 44.1): acerto nos 5 primeiros e posição do primeiro acerto com respostas tiradas da fonte; segundo conjunto escrito por outro modelo; 37 entradas hostis sem erro; tempo com 1 MB a mais; uso da busca medido por bytes (≤ 2 em 20 por modelo) | PR #293; ver log 2026-12-14 (PR #293) · aceite no PC 2026-12-18 (#438): teste `busca_medida`: busca_medida aprovado |
| 57.15 | O zylos comenta pouco e só fecha issue quando a correção chegou (amplia 37.1 e 43.1): um comentário por issue/PR editado no lugar, quieto se a pessoa dona do sistema comentou; repetida aponta para a mais antiga; `fix: #N` marca "corrigido no master", revert desmarca; fecha só quando a correção está numa versão instalável | PR #278, #327; `zylos_prs::conversa::falar` (`Forja::comentarios_com_autor`, `Forja::editar_comentario`); testes `falar_cria_um_comentario_edita_e_cala_quando_o_dono_fala`, `comentario_do_dono_com_a_marca_nao_e_editado` |
| 57.16 | Teste escolhido pelo que mudou: casos ao vivo com `cobre: [arquivos]`, noturno e portão do laço (43.14) rodam só os tocados pelo diff; saídas fixas trocam data, PID, caminho e id por marcas (`<sid:1>` pela ordem); mudam só com revisão | PR #278 #362; Em `.github/workflows/noturno.yml`: nos dias de semana só os exemplos afetados (`cargo xtask casos --desde`), domingo todos |

## 3. Blockers Conhecidos

- 57.10 (🟡): código pronto e ligado ao estado da 44.5; falta prova em uso real — aceite: ligar à memória.
- 57.11 (🟡): travas de cache prontas; falta comparar com o master (ver log PR #278).
- 57.15 (🟡): `falar` pronto com testes; falta prova em uso real — aceite: a porta do GitHub (F43) usar `falar` e fechar issue só com a correção numa versão.
- 57.16 (🟡): seleção por diff pronta em `.github/workflows/noturno.yml`; falta prova em uso real — aceite: uma noite de semana e um domingo rodados.
- 57.13: o registro traz "falta rodada real" no log do PR #278, mas o aceite no PC de 2026-12-18 (#438) já registra a rodada real completa (12 válidas cada ponta, 36/36 nas duas e decisão calculada); o item está marcado ✅ no registro.
- 57.3 e 57.4: aceites registrados no PC em 2026-12-18 (#438) e no Windows real, respectivamente; não há pendência de prova no registro.

## 4. Próximo Passo Esperado

1. Rodar o aceite de 57.10: ligar a decisão reconhecida pela forma à memória e confirmar em uso real.
2. Comparar o cache de 57.11 com o master e registrar o resultado, para fechar a prova em uso real.
3. Fazer a porta do GitHub (F43) usar `falar` e fechar issue só com a correção numa versão, fechando o aceite de 57.15.
4. Deixar rodar uma noite de semana e um domingo do noturno com seleção por diff, fechando o aceite de 57.16.
5. Com 57.10, 57.11, 57.15 e 57.16 provados, marcar os quatro como ✅ no registro e atualizar a contagem da situação.

## 5. Perguntas Abertas

- Nenhuma no registro.
