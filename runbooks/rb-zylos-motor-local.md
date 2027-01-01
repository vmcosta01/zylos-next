# Runbook: modelo local e motor próprio, medições na placa (zylos)
**Versão:** 1.0.0 · **Data:** 2026-12-25 · **Pacotes:** `crates/zylos-agente`, `crates/zylos-pensar`, `crates/zylos-assimilator`, `crates/zylos-bancada`, `crates/zylos-gabarito`, `crates/zylos-motor`, `xtask`

## 1. O que é

Este runbook trata do modelo local e do motor próprio do zylos. O motor próprio roda em Rust e é conferido camada por camada contra um gabarito lento e simples. A bancada mede quantas palavras por segundo um modelo local roda neste PC sem a GPU, e com quequalidade.

A hibernação de sessões ociosas libera apenas caches derivados, como abas e índices, e preserva o histórico canônico. O provedor local dorme ao encerrar e acorda ao voltar, liberando a memória da placa de vídeo sem fechar o programa. As medições usam contadores de instruções, trocas de contexto e alocações, e comparam duas versões na mesma máquina para separar o efeito da mudança do ruído da própria máquina.

## 2. Nível Júnior: passo a passo

Para quem não programa. Faça uma coisa por vez. Se algo não aparecer como descrito, pare e peça ajuda.

1. Abra um terminal no PC Windows.
2. Rode `zylos-cli provedores descobrir`.
3. Confira se o comando mostra os provedores locais desta máquina. Se não mostrar nada, pare e peça ajuda.
4. Rode `zylos-cli provedores listar`.
5. Confira se os provedores aparecem e se a chave de cada um está pronta. Se algum não aparecer, pare e peça ajuda.
6. Rode `zylos-cli modelos estado`.
7. Confira se o modelo local está instalado e qual embedder o gateway vai usar. Se não estiver instalado, pare e peça ajuda.
8. Rode `zylos-cli status`.
9. Confira se o gateway responde. Se não responder, pare e peça ajuda.

Não rode comandos de medição de desenvolvedor se o passo 8 falhar. O código não oferece um comando para isso.

## 3. Nível Pleno: comandos, variáveis e falhas

### Comandos da CLI

| Comando | Para que serve |
|---|---|
| `zylos-cli provedores descobrir` | Procura Ollama, LM Studio, vLLM, llama.cpp, LocalAI e Jan nesta máquina, e na rede local com `--rede`. Com `--adicionar`, grava no `provedores.toml` as fichas que ainda não existem. |
| `zylos-cli provedores listar` | Lista os provedores e se a chave de cada um está pronta. |
| `zylos-cli provedores modelos <NOME>` | Lista os modelos que o provedor oferece, perguntando a ele. |
| `zylos-cli modelos estado` | Mostra se o modelo local está instalado e qual embedder o gateway vai usar. |
| `zylos-cli modelos baixar` | Baixa os modelos da busca (multilingual-e5-large e o reordenador), cerca de 875 MB, para `~/.zylos/modelos`, conferindo o SHA-256 de cada arquivo. |
| `zylos-cli status` | Confere o gateway e a saúde dos subsistemas. |
| `zylos-cli doutor` | Diagnóstico desta máquina: executores de código, agentes de código externos e integridade dos bancos do zylos. |

### Comandos de medição

| Comando | Para que serve |
|---|---|
| `cargo xtask orcamento` | Mede o gateway e o daemon de fora do processo e reprova se alguma métrica passar do alvo de `docs/orcamentos.toml`. |
| `cargo xtask orcamento --antes PASTA --depois PASTA` | Compara duas versões na mesma máquina, alternadas, e mostra a diferença de cada métrica contra o ruído da própria máquina. |
| `cargo xtask orcamento --antes PASTA --depois PASTA --rodadas N` | A mesma comparação, com o número de rodadas pedido. |
| `cargo run -p zylos-assimilator --example gravar_qwen_mm_core` | Grava o comportamento das partes puras do `core` do Qwen-MM-Plugins. Precisa de `python3` com `pydantic`. |
| `cargo run -p zylos-assimilator --example gravar_qwen_mm_edu` | Grava os checks de texto do `edu-agent`. Precisa de `python3`. |
| `cargo run -p zylos-assimilator --example gravar_qwen_mm_edu2` | Grava mais 5 checks de texto do `edu-agent`. Precisa de `python3`. |
| `cargo run -p zylos-assimilator --example gravar_qwen_mm_edu3` | Grava mais 15 checks de texto do `edu-agent`. Precisa de `python3`. |

### Servidor do motor próprio

`crates/zylos-motor` abre o Qwen4 em GGUF e responde no formato do llama-server. Ouve só nesta máquina, em `127.0.0.1`. Hoje é ligado à mão; o aplicativo ainda não o liga sozinho.

```text
cargo run --release -p zylos-motor --bin zylos-motor-servidor -- --modelo <arquivo.gguf>
```

| Opção | Para que serve | Sem ela |
|---|---|---|
| `--modelo` | Arquivo GGUF do modelo. | obrigatória |
| `--tabela-ple` | Arquivo GGUF com a tabela de n-gramas, quando ela vem separada. | sem arquivo à parte |
| `--porta` | Porta do servidor. | 8090 |
| `--cache-mb` | RAM para os especialistas mais usados. Em `auto`, usa a que sobra e encolhe quando outro programa precisa. | `auto` |
| `--folga-mb` | RAM que o `auto` tenta deixar livre. | 5120 |
| `--comecos-mb` | RAM para os começos de conversa já lidos. | 1024 |
| `--conversas` | Pasta onde as conversas ficam no SSD. | nada é gravado |
| `--conversas-gb`, `--gravar-por-dia-gb` | Tamanho da pasta e limite de gravação por dia, para poupar o SSD. | 20 e 10 |
| `--juntas` | Conversas atendidas ao mesmo tempo. | 4 |
| `--nucleos` | Linhas de execução. | uma por núcleo físico |
| `--perfil`, `--aquecer` | Arquivo com os especialistas mais usados e quantos por camada ler antes do primeiro pedido. | sem perfil; 32 |
| `--max-ler`, `--max-gerar` | Limites de palavras (tokens) por pedido. | 32768 e 4096 |
| `--conta-exata` | Troca a conta rápida pela exata. Serve para conferir. | conta rápida |
| `--placa`, `--placa-folga-mb`, `--placa-max-mb` | Usa a placa NVIDIA, com a folga e o teto dados. Pede o motor compilado com `--features cuda`. | desligada; 512; sem teto |
| `--placa-especialistas-mb` | Sobe para a placa os especialistas mais usados do perfil, até este tamanho. Pede `--placa` e `--perfil`. | nenhum |
| `--rascunho` | Palpites adiantados por palavra. | 0 |

| Rota | Para que serve |
|---|---|
| `GET /health` | Diz se o servidor está no ar. |
| `GET /v1/models` | Nome do modelo aberto. |
| `POST /v1/chat/completions` | Conversa. O campo `user` separa os donos. |
| `POST /esquecer` | Apaga o que o motor guardou de um dono. |
| `POST /descansar` | Grava no SSD as conversas que só estão na RAM. Pede `--conversas`. |

### Variáveis

| Variável | Para que serve |
|---|---|
| `ZYLOS_NAVEGADOR_PERFIL` | Perfil persistente do navegador, com logins guardados. |
| `ZYLOS_CHROME` | Executável do Chrome, Edge ou Chromium usado pelo navegador. |
| `ZYLOS_NAVEGADOR_JANELA=1` | Abre o navegador com janela. |
| `ZYLOS_MODELOS_DIR` | Pasta onde o modelo local é baixado, em vez de `~/.zylos/modelos`. |

### Rotas

| Rota | Para que serve |
|---|---|
| `/desempenho` | Desempenho das sessões. |
| `/desempenho/varrer` | Varre as sessões para hibernação. |
| `/desempenho/latencia` | Latência das sessões. |
| `/` | Rota do navegador. |

### Ferramentas do navegador

| Ferramenta | Para que serve |
|---|---|
| `navegador.abrir` | Abre uma aba. |
| `navegador.ler` | Lê a página. |
| `navegador.retrato` | Retrato da página. |
| `navegador.clicar` | Clica na página. |
| `navegador.digitar` | Digita na página. Escrita externa, pede aprovação. |
| `navegador.tecla` | Pressiona uma tecla. |
| `navegador.captura` | Captura a página. |
| `navegador.fechar` | Fecha a aba. |

### Falhas e consertos

| Sintoma | Causa provável | Conserto |
|---|---|---|
| `provedores descobrir` não mostra o provedor local | O provedor não está rodando nesta máquina | Ligue o provedor e rode o comando de novo |
| `modelos estado` mostra modelo não instalado | O modelo local ainda não foi baixado | Rode `zylos-cli modelos baixar` |
| `status` não responde | O gateway não está no ar | Rode `zylos-cli doutor` e veja o diagnóstico |
| `cargo xtask orcamento` reprova sem motivo claro | A máquina estava ocupada por outros programas | Rode de novo; a rodada é repetida sozinha quando a máquina está ocupada |
| `zylos-motor-servidor` não abre a porta | Outro programa usa a mesma porta | Use `--porta` com outro número |
| `zylos-motor-servidor` diz que `--placa` pede `--features cuda` | O motor foi compilado sem a placa | Compile com `--features cuda` ou tire `--placa` |
| O PC fica com pouca RAM durante a conversa | A folga do cache automático é pequena para o que está aberto | Aumente `--folga-mb` ou fixe `--cache-mb 2048` |
| Uma resposta parece errada | Conta rápida, placa ou defeito novo | Repita com `--conta-exata` e sem `--placa`, e compare |
| Comparação mostra "dentro do ruído" | A diferença é menor que o dobro da variação, e nunca menos que 10.0 | Não conclua que houve melhora ou piora |
| Comparação avisa que os binários são idênticos | As duas pastas têm o mesmo binário | Use pastas de versões diferentes |
| `gravar_qwen_mm_*` falha | Falta `python3` | Instale o `python3` e rode de novo |
| `gravar_qwen_mm_core` falha | Falta `pydantic` no `python3` | Instale o `pydantic` e rode de novo |

## 4. Nível Sênior: decisões, limites e riscos

A hibernação libera apenas caches derivados e preserva o histórico canônico. Sessões com turno ativo, ferramenta em andamento ou compactação em curso são protegidas. O monitor usa guardas e o RSS do processo. As abas do navegador hibernam com `navegador::todas` e `Sessoes::hibernar`.

A detecção de hardware está em `crates/zylos-pensar/src/hardware.rs`, com `detectar`, `sugerir`, `texto` e `CATALOGO`. Ela usa só a biblioteca padrão, lê RAM, núcleos e GPU, e sugere até 3 tags do Ollama que cabem. Falta ligar ao `zylos-cli provedores descobrir` e ao cockpit, e conferir no PC.

O provedor local dorme ao encerrar e acorda ao voltar, liberando a memória da placa de vídeo sem fechar o programa. O código não oferece um comando para isso.

A bancada em `crates/zylos-bancada` mede contra qualquer servidor compatível com OpenAI, em stream. Ela separa o tempo de leitura da entrada, o prefill, do tempo de geração. O enchimento imita o contexto longo de um agente. O corpus dourado tem 36 tarefas em português com verificador automático, sem juiz por modelo. A estatística usa mediana, intervalo por bootstrap, McNemar exato e alerta de piora acima de 2%. O planejador responde "cabe / não cabe" antes de baixar um modelo.

A medição sem ruído em `xtask/src/orcamento.rs` e `xtask/src/orcamento/comparar.rs` mede as duas versões alternadas, antes, depois, antes, depois, para que uma máquina que fica mais lenta no meio pese igual nos dois lados. Uma diferença menor que o dobro da variação, e nunca menos que `RUIDO_MINIMO` de 10.0, é marcada "dentro do ruído". O orçamento noturno roda toda noite no runner do PC, no job "Orçamento de desempenho" de `noturno.yml`.

O gabarito em `crates/zylos-gabarito` usa contas lentas e simples, em f32, para conferir o motor próprio camada por camada. Clareza vale mais que velocidade. A maior diferença por camada contra a referência em CPU do loopy foi 0,0000022, com limite 0,001. O hash de n-gramas usa contexto de até 3 tokens cortado no EOS, mistura por multiplicação e XOR em u64 com wrapping, 8 linhas para 2-gramas e 8 para 3-gramas.

O motor em `crates/zylos-motor` deixa os especialistas no arquivo e os lê sob demanda, com um cache na RAM. Dividir as contas entre núcleos não muda a resposta. A placa, na última medida, empatou com o processador; por isso vem desligada. Conversas guardadas no SSD ficam em 16 bits, e a conversa retomada pode diferir da original em detalhes.

Os portes Rust nativos das lógicas puras do Qwen-MM-Plugins usam plugin wasm32-wasip2. Os lotes 1 e 4 passam no portão 100%. Os lotes 2 e 3 estão gravados e faltam passar. O lote 5 e o lote 6 têm exemplos de gravação com `python3`.

Limites: os itens marcados 🟡 têm código pronto, mas ainda sem prova em uso real. Não se afirma que algo foi testado, medido ou está em produção. O repositório é público: nada de nomes de pessoas, caminhos de disco de alguém, chaves ou dados pessoais.

## 5. Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 34.13 | Meta de RAM e latência por sessão com hibernação de sessões ociosas e teste de velocidade no desktop | `zylos-agente/src/hibernacao.rs`; rotas `/desempenho`, `/desempenho/varrer`, `/desempenho/latencia` |
| 34.17b | Detectar o hardware e sugerir o modelo local que cabe | `crates/zylos-pensar/src/hardware.rs` |
| F39.29 | Provedor local dorme ao encerrar e acorda ao voltar, liberando a memória da placa de vídeo sem fechar o programa | PR merged no master |
| F39.109 | Portes Rust nativos das lógicas puras do Qwen-MM-Plugins | `crates/zylos-assimilator` |
| 62.8 | Medir desempenho sem ruído: contadores de instruções, trocas de contexto e alocações | `xtask/src/orcamento.rs`; `xtask/src/orcamento/comparar.rs` |
| 68.1 | Bancada de medição e planejador "cabe ou não cabe" para modelos locais | `crates/zylos-bancada` |
| 81.1 | Gabarito do Qwen 4. Portar para Rust as contas de conferência do LiteRT | `crates/zylos-gabarito` |
| 68.4 | Leitor de GGUF e armário de especialistas com manifesto e SHA-256 | `crates/zylos-motor` (carregador, armário) |
| 68.5 | Cache de especialistas com orçamento de RAM; `--cache-mb auto` usa a RAM que sobra | `crates/zylos-motor/src/memoria_livre.rs` |
| 68.6 | Adivinhar os especialistas da próxima camada e lê-los do disco antes da conta | `crates/zylos-motor/src/adivinho.rs`, `sob_demanda.rs` |
| 68.8 | Rascunho MTP (`--rascunho k`, desligado por padrão) | `crates/zylos-motor/src/especular.rs`, `adiante.rs` |
| 68.9 | Foto do estado, cache KV em páginas, começo comum e conversas no SSD (`--conversas`) | `crates/zylos-motor/src/foto.rs`, `paginas.rs`, `prefixo.rs`, `conversas.rs`, `guarda.rs` |
| 78.12 | Rascunho pelo próprio texto repetido, com regulador | `crates/zylos-motor/src/rascunho.rs` |
| 81.4 | Planejador do que vai para a placa, com folga de 512 MB | `crates/zylos-motor` (planejador) |
| 81.7 | Leitura em blocos de até 256 palavras | `crates/zylos-motor/src/leitura.rs` |
| 81.8 | Troca de especialistas numa única operação | `crates/zylos-motor` (armário) |

Itens 🟡 têm código pronto, mas ainda sem prova em uso real: 34.13, 34.17b, F39.29, F39.109, 68.1, 68.4, 68.5, 68.6, 68.8, 68.9, 78.12, 81.1, 81.4, 81.7 e 81.8.

## Ver também

- [POT: medir motor local](../playbooks/pot-motor-local-medir.md)
- [Runbook: zylos-bancada (F68.1)](rb-zylos-bancada.md)
- [Runbook: skills: criar, instalar, quarentena, assinatura, varredura (zylos)](rb-zylos-skills.md)
