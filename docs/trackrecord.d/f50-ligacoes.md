## F50: ligações que faltavam (50.8 com modelo, 50.11 no cockpit, 50.12 comando)

Junta os PRs #370 e #371 (base deste ramo).

| Item | Status | Evidência |
|---|---|---|
| 50.8 Desvio plano × código | 🟡 | `zylos evolucao desvio <plano.md> --bot <nome>`: além das regras, um bot em modo plano (só leitura) recebe o plano e o código (teto de 150 mil caracteres) e devolve os desvios em JSON (`desvio::pedido_modelo` / `ler_resposta`); desvio sai com código 2; modelo que não verificou (resposta cortada, fora do formato, erro) sai com código 3 e o `--json` traz `modelo_verificou: false`. Helper `sem_tela::resposta_do_bot` com teste. Falta: rodar no fim do laço de revisão da fila e rodada com modelo real. |
| 50.11 Roteador de fluxos | 🟡 | Cockpit: seletor de fluxo no chat (`components/seletor_fluxo.rs`), padrão "Entender pelo texto"; escolher Ideia, Rascunho, Revisar ou Executar põe `/ideia`, `/rascunho`, `/revisar` ou `/executar` na frente da mensagem; mensagem que já começa com `/` sai como está. Teste `aplica_o_fluxo_escolhido`; `cargo check --target wasm32-unknown-unknown` limpo. Falta: rodada com modelo real. |
| 50.12 Documentação por pasta | 🟡 | `zylos evolucao pastas --bot <nome> [--raiz .] [--profundidade 2] [--teto-bytes 16384] [--sim] [--sem-gravar]`: resume cada pasta pelo bot (modo plano), mostra o relatório (pasta não lida aparece com o motivo) e grava `_visao.md` sem sobrescrever arquivo escrito à mão; mais de 15 pastas pede `--sim`. `doc_pasta::pedido_leitor` com teste. Falta: rodada com modelo real. |

50.6 (revisão do plano em estágios) não ganhou seletor no cockpit: o cockpit não tem tela de planejamento; a escolha fica na API (`estagios`, `bot_revisor` em `POST /api/v1/planos/plano`).

Código escrito por Claude (coordenação), revisado na GhostCLI por MiMo-V2.6-Pro, 6 achados conferidos:
- Corrigidos: `--json` do desvio não dizia que o modelo não verificou; teto padrão por arquivo baixou de 64 KB para 16 KB (a pasta leva no máximo 10 vezes isso).
- Descartados: `block_in_place` em runtime de uma linha (a CLI usa runtime multi-thread); código 2 com sentidos diferentes em comandos diferentes; erro HTTP sem corpo JSON (mesmo padrão do `zylos -p`); laço sem fim para estado desconhecido (`codigo_saida` trata estado desconhecido como falha).

Testes: `sem_tela` 3/3, `doc_pasta` 8/8, `seletor_fluxo` 1/1; clippy `-D warnings` em zylos-cli, zylos-documentos e zylos-cockpit limpo.
