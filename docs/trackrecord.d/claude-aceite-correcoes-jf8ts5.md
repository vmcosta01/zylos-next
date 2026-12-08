### 2026-12-08 — Correções achadas no aceite com modelo real (rodada 1)

Defeitos que a rodada de aceite com modelo real achou (registro completo no PR da rodada, o
#210). Cada correção foi conferida de novo no
mesmo PC, com modelo real (NVIDIA Nemotron), depois do teste automático.

| Item | Defeito | Correção | Evidência |
|---|---|---|---|
| 37.8 / F40.3 | Tarefa cumprida terminava `falhou / sem_evidencia`: o aviso da verificação antes de encerrar entra como fala da pessoa e o juiz só olhava as chamadas depois dele | As notas do próprio laço (verificação, antes de encerrar, objetivo, conselho, formato, aviso) não abrem turno novo para o juiz | `cargo test -p zylos-agente --lib aviso_antes_de_encerrar` (mordida: com a regra antiga falha na asserção da escrita, sha conferido antes e depois); com modelo real o pedido com `--objetivo` terminou `concluida` |
| 37.11 | `/comando` do usuário só expandia no cockpit; `zylos -p`, canais e ACP mandavam o `/nome` cru ao modelo | `POST .../executar` expande os comandos do bot e da casa com a mesma regra do cockpit | `cargo test -p zylos-gateway --lib comandos_api` (4 ok); `zylos -p "/sauda Victor"` devolveu o texto do comando |
| 27.14 / 27.10 | No Windows o Codex do npm (`codex.cmd`) não era achado (`program not found`) | O caminho padrão de `claude` e `codex` varre o PATH na ordem do `PATHEXT` | `cargo test -p zylos-ferramentas --lib programa_padrao`; `zylos doutor` mostra `codex-cli 0.147.0: pronto` |
| 27.21 | No ACP o raciocínio do modelo saía como `agent_message_chunk` e a resposta final repetia | Raciocínio vai como `agent_thought_chunk`; o texto da resposta não inclui as partes `raciocinio` | `cargo test -p zylos-cli raciocinio_nao_vira_resposta`; prompt ACP real mandou um pensamento e um só `144` |
| 37.20 | Linhas `mensagem` do `--saida fluxo` vinham sem o texto | Campo `texto` em cada linha (sem o raciocínio) | `zylos -p ... --saida fluxo` traz `"texto":"pronto"` |
| F22 (RAG) | Com um ambiente sem a casa, a pasta dos modelos de embedding virava `.zylos\modelos` relativo à pasta atual | Cai na casa do processo antes do caminho relativo | `cargo test -p zylos-rag --lib pasta_padrao` |

Clippy `-D warnings` limpo em zylos-rag, zylos-ferramentas, zylos-cli e zylos-gateway (todos os
alvos) e na lib do zylos-agente. Rust: ok.

#### Rodada 2 (mesmo dia)

| Item | Defeito | Correção | Evidência |
|---|---|---|---|
| 37.14 | No Windows `testes.rodar` num projeto npm dava "program not found" (`npm` é `npm.cmd`); a prévia do app (`npm run dev`) tinha o mesmo problema | `NPM` = `npm.cmd` no Windows; `pytest` usa `python` no Windows (o `python3` costuma ser o atalho da loja) | `cargo test -p zylos-ferramentas --lib descobre_o_corredor` e `previa`; com modelo real, `testes.rodar` foi para o fundo e terminou com `FIM-LENTO`, código 0 |
| F40.4, F40.10, F40.12 | Memória experiencial, catálogo da memória e limites do ambiente nunca chegavam ao modelo nas execuções do gateway (só `Agente::executar` chamava esses passos; o gateway usa `executar_existente`) | `executar` passa a chamar `executar_existente`, que faz os três passos | `cargo test -p zylos-agente --test laco limites_do_ambiente` (mordida: sem a correção os dois falham; sha conferido antes e depois); pelo eco, o pedido ao provedor passou a levar o bloco `[limites do ambiente]` |

#### Rodada 3 (mesmo dia)

| Item | Defeito | Correção | Evidência |
|---|---|---|---|
| 30.10 | O benchmark `11_codigo_modo` "completo" (padrão de 20 tarefas) media só 17: `20.div_ceil(3)` = 7 cortava 3 das 10 tarefas de vários passos | Com 20 ou mais, roda todas | Depois da correção, as tarefas 13, 14 e 15 rodaram com o modelo real nos dois modos |
