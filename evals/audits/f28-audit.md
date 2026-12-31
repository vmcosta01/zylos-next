# Auditoria isolada da F28 "Provedores e integrações"

| Campo | Valor |
|---|---|
| Data | 2026-12-24 e 2026-12-25 |
| Auditor | Fable 5.2 pela GhostCLI, em conversa nova, sem histórico de quem escreveu. Duas passadas: a primeira levantou os achados, a segunda deu a tabela por tarefa |
| Código lido | master `e0896b3d` com o lote 70 (`56aed08a`) e os PRs abertos em 24/12 |
| Escopo | Tarefas 28.1 a 28.10: linhas do TRACKRECORD (como alegação) e os arquivos que elas citam |
| Conferência | Cada achado foi conferido no código depois, por outro modelo; o que não se confirmou está em "Becos" |
| Limites | Auditoria de leitura. Não houve mutação nem execução com modelo real. O auditor só viu os arquivos anexados |

## 1. Veredito por tarefa

"Auditor" é o veredito da tabela do Fable; "Final" é o veredito depois da conferência no código. NÃO-REFUTADO não quer dizer confirmado.

| Tarefa | Auditor | Final | Evidência |
|---|---|---|---|
| 28.1 | NÃO-REFUTADO | NÃO-REFUTADO | `provedores.rs::Provedor.nome_chave` é opcional |
| 28.2 | NÃO-REFUTADO | REFUTADO EM PARTE | `conferir_endereco` exige `rede_interna`; ver achado 1 |
| 28.3 | NÃO-REFUTADO | NÃO-REFUTADO | `cerebro.rs::sondar` guarda o suporte por endereço e modelo |
| 28.4 | NÃO-REFUTADO | NÃO-REFUTADO | `ferramentas_texto.rs::extrair` valida o esquema |
| 28.5 | NÃO-REFUTADO | NÃO-REFUTADO | `descoberta.rs::descobrir` varre as portas |
| 28.6 | NÃO-REFUTADO | NÃO-REFUTADO | `provedores.rs::de_fabrica` |
| 28.7 | NÃO-REFUTADO | NÃO-REFUTADO | `http.rs::enviar` só troca o segredo depois da conferência de saída; ver achado 2 |
| 28.8 | NÃO-REFUTADO | NÃO-REFUTADO | `openapi.rs::importar`; ver achado 3 |
| 28.9 | NÃO-REFUTADO | NÃO-REFUTADO | `composio.rs::ClienteComposio`; não há tela no cockpit |
| 28.10 | NÃO-REFUTADO | NÃO-REFUTADO | as três rotas de teste usam o mesmo `resultado_teste` |

## 2. Comandos rodados

Nenhum teste foi rodado nesta auditoria; os resultados citados no registro são do CI e não foram repetidos.

## 3. Achados

1. **Baixa. 28.2.** Com `rede_interna`, só endereços `http://` têm o IP conferido e preso; `https://` passa sem essa conferência.
2. **Baixa. 28.7.** Os limites de 2 MB e 30 s são fixos, o bot não consegue mudar.
3. **Baixa. 28.8.** A importação descarta parâmetros `Authorization`, `Content-Type` e `Accept` sem avisar.

## 4. Becos

Nenhuma suspeita descartada.

## 5. Situação

Só achados baixos. Refutadas em parte: 28.2. 

Veredito: APROVADO COM RESSALVAS.
