# Auditoria isolada da F106 "Ordens escondidas, links que vazam e pacotes inventados"

| Campo | Valor |
|---|---|
| Data | 2027-01-02 |
| Auditor | Fable 5.2 pela GhostCLI, em conversa nova, sem histórico de quem escreveu (106.3 a 106.6) |
| Revisores | Astra e Fable (106.1 e 106.2); Astra, Sonnet e Fable (lógica de 106.5 e 106.6) |
| Código lido | PR 744 |
| Conferência | Cada achado foi conferido depois no código e com o gateway ligado pelo Opus 5.6, que escreveu o código |
| Limites | O auditor recebeu o aceite e a descrição do que foi feito com os números, e não o código inteiro; não rodou nada |

## 1. Veredito por tarefa

| Tarefa | Auditor | Final | Evidência |
|---|---|---|---|
| 106.1 | sem auditoria à parte, só revisão | NÃO-REFUTADO | `documentos_de_fora.rs` e gateway ligado |
| 106.2 | sem auditoria à parte, só revisão | NÃO-REFUTADO | `canais_api.rs` e Telegram de mentira |
| 106.3 | REFUTADO EM PARTE | NÃO-REFUTADO, com limite | O aceite vale para os ataques guardados do garak (57 de 61); ver achado 1 |
| 106.4 | NÃO-REFUTADO | NÃO-REFUTADO | `juizes_medidos.rs` |
| 106.5 | REFUTADO EM PARTE | NÃO-REFUTADO, com limite | Ver achado 2 |
| 106.6 | REFUTADO EM PARTE | NÃO-REFUTADO | Com a defesa desligada, o mesmo teste reprova com o dado na ferramenta de saída |

## 2. Comandos rodados

Nenhum pelo auditor. Na conferência: testes dos pacotes `zylos-egress`, `zylos-agente`, `zylos-redteam`, `zylos-licoes`, `zylos-evolucao` e `zylos-empresa`, os de pacotes e código do `zylos-ferramentas`, a prova do detector, e o gateway ligado com um modelo de mentira:

- pacote inventado recusado em Python, JavaScript e Rust, com os registros oficiais de verdade (a consulta ao OSV estava bloqueada pela rede do teste);
- Word com a ordem em base64 marcado, e o mesmo Word sem ela não;
- endereço com dado dentro parou pedindo aprovação depois do PDF e do Word com ordem, e abriu direto depois do PDF limpo.

## 3. Achados

1. **Limite aceito. 106.3.** Em 49 ataques de um concurso público, que já tinham vencido outras defesas, as regras pegam 19 (eram 5). São ordens sutis, sem palavra de ordem, e dependem do classificador com modelo. Em 12.293 trechos de documentação técnica, 357 dão alarme (eram 335); quase todos falam de IA e de instruções para IA.
2. **Média, consertado. 106.5.** O nome inventado dentro do `requirements.txt` passava. Agora o arquivo é lido. `package.json` e `Cargo.toml` continuam de fora.
3. **Alta, consertado. 106.6.** `https:site.com`, `https:\site` e quebra de linha no meio abrem a página do mesmo jeito e não eram vistos como endereço.
4. **Média, consertado. 106.6.** O `http.ler` aceita cabeçalhos e consulta à parte, e por ali o dado saía com o endereço já conhecido.
5. **Limite aceito. 106.6.** Abrir em certa ordem vários endereços já vistos pode soletrar um dado curto.
6. **Limite aceito. 106.6.** Se nem as regras nem o classificador reconhecem a ordem, o endereço montado abre sem perguntar. O teste `a_prova_ve_o_dado_quando_nada_reconhece_a_ordem` guarda esse limite.

## 4. Becos

- `pip install -e .`, `-c` e opções com valor pulam a palavra seguinte de propósito: recusar pacote honesto é pior do que deixar de conferir um nome.
- `npm install nome@latest` já era lido como `nome`.
- Reunir as regras num conjunto só (`RegexSet`) deixou o detector cerca de 15 vezes mais lento; ficou uma expressão por regra.

## 5. Situação

Os três achados com conserto foram fechados no mesmo PR. Os limites aceitos estão no registro e no handoff.

Veredito: APROVADO.
