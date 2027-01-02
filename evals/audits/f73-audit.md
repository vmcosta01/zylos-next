# Auditoria isolada da F73 "Ponte para programas sem API"

| Campo | Valor |
|---|---|
| Data | 2027-01-01 |
| Auditor | Fable 5.2 pela GhostCLI, uma conversa nova por item, sem histórico de quem escreveu |
| Código lido | master `8de42c5f` (lote 83) |
| Escopo | Tarefas 73.1 a 73.14: linhas do TRACKRECORD (como alegação) e trechos dos arquivos que elas citam |
| Conferência | Cada achado foi conferido depois no código pelo Opus 5.6; o do 73.3 foi repetido com um PostgreSQL de verdade, e o do 73.14 com um agente de verdade |
| Limites | O auditor só viu trechos dos arquivos, sem o corpo de todos os testes. O veredito que vale é o da coluna "Final" |

## 1. Veredito por tarefa

"Final" é o resultado depois da conferência. NÃO-REFUTADO quer dizer que nada do que foi levantado se confirmou, e não que está provado.

| Tarefa | Auditor | Final | Evidência |
|---|---|---|---|
| 73.1 | REFUTADO EM PARTE | NÃO-REFUTADO | O plano recusa quando furar licença é a única entrada; no pedido misto, a entrada ilícita é tirada. Sem dado pessoal declarado, o documento traz a pendência de confirmar. A oferta do fabricante não é conferida, só registrada |
| 73.2 | REFUTADO EM PARTE | NÃO-REFUTADO | `.cdx` e `.fpt` são acompanhantes; quem identifica o motor é o `.dbf`. O registro do Windows foi provado no piloto |
| 73.3 | REFUTADO EM PARTE | REFUTADO EM PARTE | Ver achado 1. O caso do auditor (tabela truncada) não se confirma: em arquivo, a impressão é o hash do conteúdo |
| 73.4 | REFUTADO EM PARTE | NÃO-REFUTADO | Reabrir um item cria versão nova, e a história fica, como está escrito em `desconhecidos.rs` |
| 73.5 | REFUTADO EM PARTE | NÃO-REFUTADO | As provas só entram pelas ferramentas da própria ponte. `.jar` não é lido, e é marcado como não lido |
| 73.6 | REFUTADO EM PARTE | NÃO-REFUTADO, com ressalva | A troca por marca depende de o campo estar declarado como pessoal; texto solto sem declaração e imagem não são mascarados |
| 73.7 | REFUTADO | NÃO-REFUTADO | A leitura é numa cópia privada; `WITHOUT ROWID` sempre tem chave primária; views e tabelas virtuais são recusadas em `definicao` |
| 73.8 | REFUTADO EM PARTE | NÃO-REFUTADO, com ressalva | Ver achado 2 |
| 73.9 | REFUTADO EM PARTE | NÃO-REFUTADO | No Postgres, `has_table_privilege` com lista responde sim se houver qualquer um dos privilégios; no Firebird, `G` é uso de gerador |
| 73.10 | REFUTADO EM PARTE | NÃO-REFUTADO | Os testes que o auditor não achou existem e não foram no pedido dele: 49 arquivos comparados com o Jackcess (13 deles no CI) e 2.000 cópias estragadas sem queda. Também leu 6 bancos reais e públicos do Epi Info igual ao mdbtools. Ver achado 3 |
| 73.11 | REFUTADO | NÃO-REFUTADO, com ressalva | A gravação abre transação `IMMEDIATE`, e os gatilhos são os do próprio banco. `conferir` compara o efeito declarado com a diferença observada. Ver achado 4 |
| 73.12 | REFUTADO EM PARTE | NÃO-REFUTADO, com ressalva | Ver achado 5 |
| 73.13 | REFUTADO EM PARTE | NÃO-REFUTADO | `truncado` é a classe do arquivo de banco cortado, produzida em `dbf.rs` e `access/arquivo.rs`; resposta grande demais não é erro e leva aviso. O aviso conta os caracteres guardados, e não o total, então não manda pedir posição que falha |
| 73.14 | REFUTADO EM PARTE | NÃO-REFUTADO | O auditor tinha razão em que nenhum agente tinha usado a ponte pelo laço do zylos. Feito nesta conferência: um Qwen4 local leu a ponte de um Fossil 2.23 e acertou as duas perguntas, a segunda depois de um chamado mudar no programa. A varredura levou 4 ms, e o piloto inteiro usou 31 MB de RAM no Linux. O Joplin não foi repetido com agente |

## 2. Comandos rodados

Nenhum pelo auditor. Na conferência:

- PostgreSQL local, com e sem o conserto do achado 1; com ele, `cargo test -p zylos-ponte` deu 154 testes passando e 2 ignorados.
- Gateway com um bot só com `ponte.consultar` e `ponte.contrato`, Qwen4-35B-A3B (Q2_K_XL, llama-server) e Fossil 2.23 com 5 chamados inventados. Na primeira pergunta o bot filtrou por um campo que não existe, leu o erro e acertou consultando sem filtro.
- `piloto_fossil` de `crates/zylos-ponte/tests/piloto.rs`, medindo tempo e memória: passou em 3,6 s.

## 3. Achados

1. **Alta. 73.3.** Com banco em servidor (ou pasta de dBase), a impressão digital cobre só o endereço e a estrutura. `comparar_bancos` vê duas impressões iguais, sai cedo e responde "nada mudou" mesmo quando o programa gravou. Repetido num PostgreSQL de verdade. Conserto escrito, provado no mesmo PostgreSQL e revisto por outro modelo. Ainda fora do master.
2. **Baixa. 73.8.** Índice `.ndx` ou `.cdx` estragado some da lista sem aviso. O índice é só informação; as linhas lidas não mudam. Aberto.
3. **Baixa. 73.10.** Bytes que sobram de uma última página cortada são ignorados ao abrir. Aberto.
4. **Baixa. 73.11.** A simulação confere quantas linhas cada instrução muda, mas não mede de novo o efeito por tabela. Gatilho criado no banco depois da observação agiria sem aparecer no plano mostrado a quem aprova. Aberto.
5. **Baixa. 73.12.** Quando nenhum degrau serve, os que nunca foram avaliados não aparecem em `pendentes`. Quando um serve, aparecem. Aberto.

## 4. Situação

O item 73.10, que só esperava esta auditoria, passa. O 73.3 depende de o conserto do achado 1 entrar.

Veredito: APROVADO COM RESSALVAS.
