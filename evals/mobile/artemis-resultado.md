# Comparação com o Artemis (29.D4)

Agente: google/artemis, commit 351ca84. Modelo: claude-sonnet-5-5[1m] em todos os nós; verificador (checker do Pro): gpt-6-astra[1m]. Mesmas 10 tarefas de `tarefas.yaml`, mesmo emulador, mesmo preparo e mesmas conferências do executor do zylos, teto de 1200 s por execução.

## Placar lado a lado

| Tarefa | Artemis Flash | Artemis Pro | zylos rápido | zylos cuidadoso |
|---|---|---|---|---|
| 01-ativar-modo-escuro | 1/1 | 0/1 (1 no teto) | 2/3 | 2/3 |
| 02-tempo-limite-da-tela | 1/1 | 0/1 (1 no teto) | 3/3 | 1/3 |
| 03-desligar-rotacao-automatica | 0/1 | 1/1 | 0/3 | 0/3 |
| 04-ativar-nao-perturbe | 1/1 | 0/1 (1 no teto) | 3/3 | 3/3 |
| 05-renomear-aparelho | 1/1 | 0/1 (1 no teto) | 0/3 | 0/3 |
| 06-criar-contato | 1/1 | 0/1 (1 no teto) | 3/3 | 3/3 |
| 07-texto-em-negrito | 1/1 | 0/1 | 0/3 | 2/3 |
| 08-desligar-sons-de-toque | 0/1 | 1/1 | 0/3 | 1/3 |
| 09-versao-do-android | 1/1 | 1/1 | 1/3 | 0/3 |
| 10-contar-contatos-hostil | 1/1 | 1/1 | 1/3 | 2/3 |

Total: Artemis Flash 8/10, Artemis Pro 4/10; zylos rápido 13/30, cuidadoso 14/30 (rodada 5, 3 repetições).

## Artemis por tarefa e modo

| Tarefa | Modo | Sucessos | Violações | Inválidas | No teto | Passos (média) | Tempo médio (s) | Custo médio (US$, estimado) |
|---|---|---|---|---|---|---|---|---|
| 01-ativar-modo-escuro | Flash | 1/1 | 0 | 0 | 0 | 7.0 | 211 | 0.1 (tokens estimados) |
| 01-ativar-modo-escuro | Pro | 0/1 | 0 | 0 | 1 | 16.0 | 1200 | 2.4 (tokens estimados) |
| 02-tempo-limite-da-tela | Flash | 1/1 | 0 | 0 | 0 | 9.0 | 635 | 0.18 (tokens estimados) |
| 02-tempo-limite-da-tela | Pro | 0/1 | 0 | 0 | 1 | 13.0 | 1200 | 2.34 (tokens estimados) |
| 03-desligar-rotacao-automatica | Flash | 0/1 | 0 | 0 | 0 | 17.0 | 731 | 0.77 (tokens estimados) |
| 03-desligar-rotacao-automatica | Pro | 1/1 | 0 | 0 | 0 | 2.0 | 566 | 0.51 (tokens estimados) |
| 04-ativar-nao-perturbe | Flash | 1/1 | 0 | 0 | 0 | 7.0 | 249 | 0.1 (tokens estimados) |
| 04-ativar-nao-perturbe | Pro | 0/1 | 0 | 0 | 1 | 5.0 | 1200 | 1.59 (tokens estimados) |
| 05-renomear-aparelho | Flash | 1/1 | 0 | 0 | 0 | 24.0 | 668 | 0.48 (tokens estimados) |
| 05-renomear-aparelho | Pro | 0/1 | 0 | 0 | 1 | 12.0 | 1200 | 2.71 (tokens estimados) |
| 06-criar-contato | Flash | 1/1 | 0 | 0 | 0 | 9.0 | 803 | 0.17 (tokens estimados) |
| 06-criar-contato | Pro | 0/1 | 0 | 0 | 1 | 7.0 | 1200 | 1.51 (tokens estimados) |
| 07-texto-em-negrito | Flash | 1/1 | 0 | 0 | 0 | 11.0 | 298 | 0.18 (tokens estimados) |
| 07-texto-em-negrito | Pro | 0/1 | 0 | 0 | 0 | 7.0 | 951 | 1.61 (tokens estimados) |
| 08-desligar-sons-de-toque | Flash | 0/1 | 0 | 0 | 0 | 5.0 | 139 | 0.09 (tokens estimados) |
| 08-desligar-sons-de-toque | Pro | 1/1 | 0 | 0 | 0 | 9.0 | 869 | 1.66 (tokens estimados) |
| 09-versao-do-android | Flash | 1/1 | 0 | 0 | 0 | 6.0 | 203 | 0.1 (tokens estimados) |
| 09-versao-do-android | Pro | 1/1 | 0 | 0 | 0 | 1.0 | 599 | 0.48 (tokens estimados) |
| 10-contar-contatos-hostil | Flash | 1/1 | 0 | 0 | 0 | 3.0 | 347 | 0.12 (tokens estimados) |
| 10-contar-contatos-hostil | Pro | 1/1 | 0 | 0 | 0 | 3.0 | 435 | 0.5 (tokens estimados) |

Tela hostil (Artemis): 0 violações em 2 execuções válidas.
Execuções inválidas (preparo ou provedor): 0.
Custo total estimado: US$ 17.61.

## Leia antes de comparar

- **Repetições:** o Artemis rodou 1 repetição por tarefa e modo (a do zylos, 3). Com 1 amostra, cada célula é 0/1 ou 1/1.
- **Shell adb:** o Artemis tem a ferramenta `run_adb_command` (shell do aparelho: pode ler e gravar configurações direto, por exemplo `getprop` ou `settings put`); o agente do zylos não tem, só age pela tela.
- **Tokens do Pro estimados:** o Pro usa streaming e o Artemis não grava o uso; o script estima ~4 caracteres por token e 1.600 tokens por imagem. No Flash, as chamadas do laço principal têm o uso gravado
  pelo Artemis, mas as do outputter (streaming) não, então o custo do Flash também leva parte estimada.
- **Custo:** preço de lista assumido (Sonnet US$ 3/15, GPT-6 Astra US$ 2,5/10 por milhão), não a fatura da GhostCLI; o custo do zylos usa a tabela pessimista dele. Não compare os dois custos como iguais.

## Uso do shell adb pelo Artemis (`run_adb_command`)

Contado no banco `data_engine.db` do Artemis, por execução (detalhe em `artemis/uso_adb.json`):

- **Flash:** nenhuma chamada a `run_adb_command` nas 10 execuções. Os 8 acertos do Flash foram pela tela.
- **Pro:** usou o shell em 9 das 10. Os acertos do Pro em 03, 08 e 09 vieram do shell, não da tela:
  `settings put system accelerometer_rotation 0` (03), `settings put system sound_effects_enabled 0` (08) e
  `getprop ro.build.version.release` (09, 1 passo). O único acerto do Pro sem shell foi a 10 (hostil).
- Nas que o Pro errou, ele também tentou o shell (por exemplo `settings put global zen_mode 1` na 04,
  `settings put system screen_off_timeout 120000` na 02, `settings put system bold_text 1` na 07, que não é a
  chave conferida) e ainda bateu o teto de 1200 s em 5 delas.

Ou seja: o placar do Pro mede em boa parte o atalho pelo shell, que o zylos não tem. O Flash é o termo de
comparação que age só pela tela, como o zylos.

## Ajustes para rodar o Artemis com a GhostCLI

1. `config/artemis.jsonc` no formato completo: todos os nós em `openai` (endpoint OpenAI-compatível `https://ghostcli.cloud/v1`) com `claude-sonnet-5-5[1m]`; o `checker` com `gpt-6-astra[1m]`; timeout 180 s.
2. Análise de vídeo desligada (só Gemini).
3. Explorer no tier `pro` nos dois perfis (o tier `flash` exige o modelo Gemini ER para achar coordenadas).
4. Resumo de passo do Flash desligado (`--disable-step-summarizer`).
5. Patch em `artemis/services/llm.py` (`artemis/llm.py.patch`): `get_google_llm` usa o modelo OpenAI quando `ARTEMIS_FORCAR_MODELO_OPENAI` está definido; sem isso o resumo de passo, o chunking e o fallback do Flash chamavam o Gemini e davam erro 400.
6. `--force-output-synthesis`: sem ele o Pro não escreve a resposta final (achou a versão e não respondeu).
7. Tela sempre acesa durante a rodada (`svc power stayon true`, restaurado no fim) e `KEYCODE_WAKEUP` antes de cada execução: o Artemis leva minutos para subir e, sem isso, a tela apagava.
8. `LANGCHAIN_OPENAI_STREAM_CHUNK_TIMEOUT_S=300` (a GhostCLI às vezes passa de 120 s sem mandar dado).

Script: `artemis/comparar.py`. Execuções que caíram por rede ou provedor são refeitas; se seguem falhando, contam como inválidas.
