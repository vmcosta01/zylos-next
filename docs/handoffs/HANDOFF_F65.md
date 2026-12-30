# HANDOFF F65 — Robusto no PC, entrega sem duplicar, navegador e juízes medidos

> **Situação em 2026-12-25:** 21 itens no registro: 11 concluídos ✅, 10 com código pronto e sem prova em uso real 🟡.

**Plano:** [PLANO-100](../PLANO-100.md) · **Registro:** [TRACKRECORD](../TRACKRECORD.md)

## 1. Contexto Aprovado

A fase F65 foi aprovada pela pessoa dona do sistema em 2026-12-16, com 21 itens, apartir de uma rodada de 35 links: 30 repositórios e 4 artigos lidos pelo código, com análise em `docs/reverse-engineering/rodada-35-links-2026-12-16.md`. O objetivo é trazer as melhores ideias dessas fontes para o zylos, cobrindo robustez no PC, entrega sem duplicar, navegador e juízes medidos.

O plano já tinha conferido no master 43ea450 que a retomada sem repetir efeito, o catálogo único de operações e a espera por cabeçalho `retry-after` já existiam e ficaram de fora. Um defeito foi achado no caminho: o Telegram guardava só na memória até onde já leu, o que entrou na tarefa 65.7. Licenças GPL e AGPL foram usadas só como ideia, sem copiar código.

## 2. Artefatos Gerados

| Item | O que ficou pronto | Onde (arquivos citados no registro) |
|---|---|---|
| 65.1 | Windows sem travar: Job Object no Windows e grupo de processos no unix, mata a árvore e para de ler 150 ms depois; gravação atômica com nova tentativa nos erros 5, 32 e 33. Aceite no PC em 2026-12-23: neto morto em até 0,94 s ao cancelar; leitura terminou até 21 ms após o filho sair; gravação esperou um arquivo preso por 0,9 s e concluiu. | `crates/zylos-sandbox/src/arvore.rs`; `zylos_pensar::escrita_segura` |
| 65.2 | Orçamento único de processos pesados: vagas presas por trava de arquivo, padrão 3, com fila visível na API. | `crates/zylos-sandbox/src/pesados.rs`; `GET /api/v1/sistema/pesados` |
| 65.3 | PC acordado enquanto o laço noturno roda: pedido ao Windows para não dormir durante execução longa. | `crates/zylos-sandbox/src/acordado.rs` |
| 65.4 | Hora de liberação da cota lida no texto do erro, só em recusa de cota, taxa ou sobrecarga sem cabeçalho. | `espera::espera_do_texto` (zylos-pensar) |
| 65.5 | Bateria de testes de quem pode entrar: gateway real em 127.0.0.1, anônimo 401, token forjado, papel trocado e cookie recusados, Host e Origin estranhos 403. | `apps/zylos-gateway/tests/quem_entra.rs` |
| 65.6 | Tarefa só começa com briefing completo: briefing incompleto recusado sem criar a filha. | `crates/zylos-agente/src/briefing.rs`; `agente.delegar`; `tests/briefing_delegar.rs` |
| 65.7 | Mensagem nunca vai duas vezes: `update_id` do Telegram gravado em disco, reenvio só em 429 com `retry_after`, marcação vazada sai do texto. | `canais_api` (gateway) |
| 65.8 | Relatório publicado sem segredo, nem por hash: mascara chaves, segredos do cofre e o SHA-256 deles antes de publicar. | `crates/zylos-egress/src/publicar.rs` |
| 65.9 | Memória das tentativas do laço noturno: lida antes da primeira ação, `manha.md` lista os palpites primeiro. | `experimento::memoria` (`memoria.jsonl`); `tests/experimento.rs` |
| 65.10 | Juízes medidos com matriz de acerto: matriz, precisão e revocação, varredura de limiar; detector de injeção com limiar 1 e checagem por modelo. | `crates/zylos-avaliacao/src/matriz.rs`; `tests/juizes_medidos.rs`; `zylos_agente::classificador_injecao` |
| 65.11 | Foto de tela sem vazamento: tudo fora da janela em foco fica preto, sem mudar o tamanho; recorte impossível = nada enviado. | `apps/zylos-desktop/src-tauri/src/computador/recorte.rs` |
| 65.12 | Comandos instantâneos sem modelo no controle do PC: "rolar", "voltar", "próxima aba" etc. viram `computador.tecla`/`digitar` sem chamar o modelo, passando pela aprovação. | `crates/zylos-agente/src/comando_rapido.rs` |
| 65.13 | Navegador que acha o botão mesmo quando a página muda: até 5 seletores alternativos por passo e condição de fim tipada. | `reproduzir_aprendendo` (navegador); teste `seletor_trocado_termina_pela_condicao` com Chrome real |
| 65.14 | Pedir aprovação pelo campo, não pelo nome da ação: senha, cartão e botões de pagar, excluir, publicar pedem aprovação mesmo com `nunca`. | `aprovacao_pelo_alvo_na_execucao` (navegador); `tests/navegador_confirmacao.rs` (Chrome real) |
| 65.15 | Extração de página conferida na fonte: valor que não está na página vira nulo; página de desafio vira `ERRO_DESAFIO`. | `crates/zylos-rastreador/src/ancoragem.rs` |
| 65.16 | Grafo de código não esquece função por engano: símbolo só sai quando some do texto; texto cortado mantém a versão antiga. | `crates/zylos-grafo-codigo/src/lib.rs` (`atualizar`) |
| 65.17 | Gravação de tela vira roteiro: pausas, marcas e roteiro em Markdown a partir da transcrição. | `crates/zylos-gravacao/src/roteiro.rs` |
| 65.18 | Modo de resposta direto: instrução, `conferir` e `aparar`. | `crates/zylos-agente/src/modo_direto.rs` |
| 65.19 | Skill "web moderna" para o bot que faz sites, com crédito ao modern-web-guidance, CC-BY-4.0, e passa no lint. | `skills/web-moderna/SKILL.md` |
| 65.20 | zword como servidor MCP opcional: preset `zword` com `--sha256`; o binário é conferido antes de iniciar. | `apps/zylos-cli/src/mcp.rs` |
| 65.21 | Comparar telas por números: `comparar_png` por grade de zonas com tolerância. | `crates/zylos-visual-qa/src/zonas.rs` |

## 3. Blockers Conhecidos

- 65.3: código pronto, falta prova em uso real — conferir no PC real.
- 65.4: código pronto, falta prova em uso real — o plano pede 20 textos reais e os testes cobrem 17.
- 65.10: código pronto, falta prova em uso real — medir com o modelo de resumo real dos bots e os juízes com modelo (52.5, F36).
- 65.12: código pronto, falta prova em uso real — falta o celular (`mobile.*`).
- 65.15: código pronto, falta prova em uso real — extração com modelo real.
- 65.16: código pronto e ligado ao indexador do mapa do código; falta prova em uso real.
- 65.17: ligado à gravação e ao whisper local (`crates/zylos-gravacao`); a gravação também vira guia com prints em Word ou PDF, com pausa, corte e tarja (`guia.rs`, `cortar.rs`, `tarja.rs`, tela em Documentos no app); falta a prova com gravação real no Windows.
- 65.18: código pronto, falta prova em uso real — ligar ao chat e ao Telegram.
- 65.20: código pronto, falta prova em uso real — hash da versão real no PC.
- 65.21: código pronto, falta prova em uso real — ligar ao fluxo de QA visual.

## 4. Próximo Passo Esperado

1. Conferir 65.3 no PC real, com o laço noturno rodando.
2. Completar 65.4 com 20 textos reais de erro, cobrindo os 3 que faltam além dos 17 testados.
3. Medir 65.10 com o modelo de resumo real dos bots e os juízes com modelo (52.5, F36).
4. Completar 65.12 com o celular (`mobile.*`).
5. Ligar 65.15 à extração com modelo real 65.18 ao chat e ao Telegram, 65.20 ao hash da versão real no PC e 65.21 ao fluxo de QA visual.

## 5. Perguntas Abertas

Nenhuma no registro.
