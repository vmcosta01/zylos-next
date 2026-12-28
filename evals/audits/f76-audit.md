# Auditoria isolada da F76 "Agir na tela sem susto"

| Campo | Valor |
|---|---|
| Data | 2026-12-25 e 2026-12-26 |
| Auditor | Fable 5.2 pela GhostCLI, em conversas novas, sem histórico de quem escreveu |
| Código lido | master `de8dc2d9` (lote 73) |
| Escopo | Tarefas 76.1 a 76.10: linhas do TRACKRECORD (como alegação) e os trechos dos arquivos que elas citam |
| Conferência | Cada achado foi conferido no código depois, por outro modelo; o que não se confirmou está em "Becos" |
| Limites | Auditoria de leitura, sem mutação. O auditor só viu os trechos anexados. O uso no Windows (76.2, 76.3, 76.6, 76.7 e 76.9) foi provado à parte, no PC, e está no TRACKRECORD |

## 1. Veredito por tarefa

"Auditor" é o veredito do Fable; "Final" é o veredito depois da conferência no código. NÃO-REFUTADO não quer dizer confirmado.

| Tarefa | Auditor | Final | Evidência |
|---|---|---|---|
| 76.1 | REFUTADO EM PARTE | REFUTADO EM PARTE | `lib.rs::seguir_do_checkpoint` confere quem estava rodando; ver achado 1 |
| 76.2 | REFUTADO EM PARTE | NÃO-REFUTADO | `entrada.rs::Diario` anota antes e depois; sem desfecho gravado, a entrada volta como incerta e trava a próxima |
| 76.3 | REFUTADO EM PARTE | NÃO-REFUTADO | `conferencia.rs::conferir_ao_vivo`, `hash_plano` e `Prazo` |
| 76.4 | REFUTADO EM PARTE | REFUTADO EM PARTE | `mcp.rs::ConfigServidor::impressao`; ver achado 2 |
| 76.5 | REFUTADO EM PARTE | NÃO-REFUTADO | `copiar.rs::publicar` usa `hard_link` ou `create_new`, nunca sobrescreve; ver achado 4 |
| 76.6 | REFUTADO EM PARTE | NÃO-REFUTADO | `computador/mod.rs` devolve a origem e a escala do recorte; `elementos.rs` confere token e cursor |
| 76.7 | REFUTADO EM PARTE | NÃO-REFUTADO | `mcp_lancamento.rs::conferir_processo`; ver achado 5 |
| 76.8 | REFUTADO EM PARTE | REFUTADO EM PARTE | `pacote_papel.rs::eh_parcial`; ver achado 3 |
| 76.9 | REFUTADO EM PARTE | NÃO-REFUTADO | `comando.rs::rodar`; no cmd o código de saída é lido em linha separada |
| 76.10 | REFUTADO EM PARTE | NÃO-REFUTADO | `honesto.rs::Limpeza::combinar` e `sem_dados`; ver achado 6 |

## 2. Comandos rodados

Nenhum pelo auditor.

## 3. Achados

1. **Média. 76.1.** A execução que estava esperando uma pessoa quando o processo caiu perdia as aprovações antigas, mas não conferia modelo, ferramentas nem limites. A pessoa podia aprovar e ela seguir com outra configuração. **Consertado:** `lib.rs::conferir_depois_da_queda` vale para as duas, com teste no agente e em `restaurar`.
2. **Baixa. 76.4.** A impressão da configuração MCP deixava de fora `exigir_identidade`, `oauth_cliente_arquivo` e `codigos`. Mudar um deles não pedia aprovação nova. Os valores de ambiente, cabeçalhos e campos extras de OAuth continuam de fora de propósito, porque podem ser segredo. **Consertado:** os três entram, com teste.
3. **Média. 76.8.** Só duas das marcas de texto cortado eram reconhecidas; as de leitura por linhas, saída de programa, página, mapa e grafo passavam como texto inteiro para os ajudantes. **Consertado:** `MARCAS_CORTADAS`, com teste de cada marca.
4. **Baixa. 76.5.** Se o destino virou um arquivo entre a queda e a retomada, a mensagem de erro é confusa. Nada é sobrescrito.
5. **Baixa. 76.7.** Quando o sistema não deixa ler o processo (sempre no macOS), a conferência do executável responde "não sei" e o servidor é aceito, salvo com `exigir_identidade`. Num interpretador, o hash protege o programa, não o script.
6. **Baixa. 76.10.** `sem_dados` não reconhece um segredo solto, sem `=` nem `:` antes dele.

## 4. Becos

- 76.1: ferramenta nova que não existia antes da queda não barra a retomada. É o desenho: só a troca ou a falta do que foi fixado importa.
- 76.2: falha ao gravar o desfecho ou o "olhou" não libera ação; ao religar, a entrada segue como incerta.
- 76.5: `copiar.rs::resolver` recusa nomes reservados do Windows em cada parte do caminho.
- 76.6: o recorte devolve origem e escala, e o ponto é convertido com elas.
- 76.9: a marca de fim é única por chamada, então a saída de um comando anterior não é confundida.
- 76.10: `pasta_dados` aparece só na rota de saúde do administrador e não é texto de erro.

## 5. Situação

Os achados 1 a 3 foram consertados no mesmo PR deste relatório; o código foi escrito pelo GPTAstra e revisado pelo Opus 5.5. Os achados 4 a 6 são baixos e ficam registrados como limites.

Veredito: APROVADO COM RESSALVAS.
