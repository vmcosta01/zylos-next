# Auditoria isolada da F48 "Ideias do CodeRabbit para a revisão de PRs"

| Campo | Valor |
|---|---|
| Data | 2026-12-25 |
| Auditor | Fable 5.2 pela GhostCLI, em seis conversas novas (uma por tarefa), sem histórico de quem escreveu |
| Código lido | lote 71 (PR #555) |
| Escopo | Tarefas 48.1 a 48.6: a promessa e o aceite do plano, os arquivos de cada tarefa e a lista de quem os chama |
| Conferência | Cada achado foi conferido depois no código, por outro modelo; o que não se confirmou está em "Becos" |
| Limites | Auditoria de leitura. O auditor só viu os arquivos anexados; o que faltou para ele foi lido na conferência |

## 1. Veredito por tarefa

"Auditor" é o veredito do Fable; "Final" é o veredito depois da conferência no código. NÃO-REFUTADO não quer dizer confirmado.

| Tarefa | Auditor | Final | Evidência |
|---|---|---|---|
| 48.1 | NÃO-REFUTADO | NÃO-REFUTADO | `instrucoes::montar` é chamada em `ciclo.rs` e lê as regras no commit da base, não no do PR |
| 48.2 | NÃO-CONFERÍVEL | NÃO-REFUTADO | `prs.rs::licoes_semana` publica o ramo e abre o PR (`publicar_ramo`, `abrir_pr`) |
| 48.3 | NÃO-REFUTADO | NÃO-REFUTADO | `portao_cli.rs` roda o binário: achado grave sai com 2, só detalhe sai com 0 |
| 48.4 | REFUTADO EM PARTE | REFUTADO EM PARTE, consertado | achado 1 |
| 48.5 | REFUTADO EM PARTE | NÃO-REFUTADO | ver "Becos" |
| 48.6 | NÃO-CONFERÍVEL | REFUTADO EM PARTE, consertado | `prs.rs::jornada` roda cada passo na sandbox, numa cópia do commit do PR; achados 2 e 3 |

## 2. Achados

1. **Baixa. 48.4. Consertado.** `sintaxe.rs` não reconhecia `#[cfg(all(test, ...))]` como código de teste, e apontava `unwrap()` onde não devia. Teste: `unwrap_em_codigo_de_teste_e_ignorado`.
2. **Média. 48.6. Consertado.** Bloco de jornada aberto e não fechado: `jornada::ler` tomava por comando toda lista até o fim do corpo do PR. Agora é erro de formato. Teste: `erros_de_formato`.
3. **Média. 48.6. Consertado.** Achado na conferência, não pelo auditor: num passo que devia falhar, a sandbox fora do ar contava como a falha esperada, e o passo passava sem ter rodado. Teste: `conferir_cada_caso`.

## 3. Becos

- 48.1, "a instrução que passa do teto some": o teto é da promessa, e a marca de corte avisa o revisor.
- 48.4, "`#[test]` dentro de um `mod` comum gera alarme": a visita entra no `mod` e reconhece o `#[test]` da função.
- 48.4, "arquivo com erro de sintaxe é ignorado": é escolha declarada; quem reprova o arquivo é o compilador, no CI.
- 48.5, "CI vermelho esconde o conflito": a triagem mostra uma necessidade por PR, na ordem do plano; o conflito aparece quando o CI fica verde.
- 48.5, "PR com CI rodando vira revisão pendente": `classificar` testa `CiRodando` antes de `revisao_pendente`.
- 48.5, "check cancelado vira pronto": a triagem só ordena a lista; quem libera a entrada é a fila, que confere o CI de novo.

## 4. Situação

Nenhum achado alto. Os três defeitos foram consertados com teste no mesmo PR deste arquivo.

Veredito: APROVADO.
