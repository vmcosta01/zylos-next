# Fase 3 do nosso Qwen4: o motor em Rust (F81.4, F81.8, 68.4, 68.5)

Plano aprovado: [`plano-qwen4-conselho-2026-12-23.md`](plano-qwen4-conselho-2026-12-23.md), Fase 3.
Entrega da fase: motor Rust rodando o Qwen4 em 4 bits no PC, com trava de um processo por vez. A placa começa
desligada; se falhar, o motor passa para a CPU e não tenta de novo até reiniciar. Especialistas pouco usados vêm
do SSD sob demanda (é o padrão). CPU com `maddubs` (AVX2); o i5-13420H não tem AVX-512 VNNI.

Régua (medições de 24/12, llama.cpp b13494, QUASAR Q4_K_M): 22 tokens/s com a placa, 10 só na CPU,
75,6 s até a 1ª palavra com 16 mil tokens. Juízes: o gabarito (Fase 1) e os alarmes (Fase 2).

Cada tarefa: rascunho na GhostCLI (GPTAstra), revisão por outro modelo (Opus 5.5), testes antes de seguir.

| # | Tarefa | Aceite | Estado |
|---|--------|--------|--------|
| 1 | `zylos-motor::gguf`: leitor de GGUF v3 (cabeçalho, metadados, índice de tensores, alinhamento), lendo por posição no arquivo, sem carregar tudo. | arquivo sintético escrito no próprio teste é lido de volta; arquivo truncado dá erro, não pânico | feito |
| 2 | `zylos-motor::armario` (68.4 + 81.8): nosso arquivo de especialistas, um bloco contínuo por especialista, manifesto com versão, posição, tamanho e SHA-256; gravação em arquivo provisório e troca numa única operação; ao abrir, confere versão e os primeiros e últimos 4 KB de cada parte. | gravação interrompida no começo, no meio, no fim e na troca sempre deixa um arquivo que passa no SHA-256 | feito |
| 3 | `zylos-motor::quant`: desempacotar Q4_K, Q6_K e Q8_0 (referência escalar) e produto matriz-vetor Q4_K × Q8_K com AVX2 (`maddubs`), com caminho escalar de reserva. | AVX2 igual ao escalar; escalar igual ao desempacotado em f32 com erro ≤ 1e-5 | feito (AVX2 com reserva escalar; falta o caminho AVX-VNNI) |
| 4 | `zylos-motor::cache` (68.5): cache de especialistas por camada com orçamento de RAM, LRU, contagem de acertos; leitura do armário sob demanda. | orçamento nunca estourado; taxa de acerto medida em sequência sintética | feito (revisado por Opus 5.6) |
| 5 | `zylos-motor::placa` (81.4): planejador do que vai para a placa, com folga de 512 MB; poucas combinações testa todas, muitas usa regra rápida. | nenhum plano simulado invade a folga | feito (revisado por Opus 5.6) |
| 6 | `zylos-motor::trava`: um processo por vez (arquivo de trava), placa desligada por padrão, queda para a CPU sem nova tentativa até reiniciar. | segundo processo recusado; falha simulada da placa cai para a CPU | feito (revisado por Opus 5.6) |
| 7 | Passada completa na CPU com pesos quantizados, reaproveitando as contas do gabarito; conferida contra o gabarito na miniatura e pelos alarmes. | alarme passa sem aviso contra o gabarito em f32 dentro do ruído da quantização | 7a feita (quantizador Q4_K, `passada.rs`; revisado por Opus 5.6): 1º token com cosseno ≥ 0,9 contra o f32; a miniatura ao acaso fica caótica do 2º token em diante, então a 7b confere o motor contra a própria miniatura em 4 bits. 7b feita: passada inteira do próprio motor (`tronco.rs` com MoE, GDN, atenção cheia, hiper-conexões e PLE), com os mesmos pesos em 4 bits do gabarito; cada bloco fica a menos de 10% do gabarito nos 3 primeiros tokens e o argmax bate nos 4; erros plantados (MoE da camada 2, hiper-conexão trocada, PLE pulado, posição errada) são pegos. Revisão: Opus 5.6 (2ª metade) e Fable 5.2 (1ª metade); aplicado: `escolher` confere o tamanho de `x`. QSA feita em 28/12 (`indexador.rs`, igual ao gabarito, também no corte do rascunho e na foto) |
| 8 | Medição no PC contra a régua (bancada 68.1), só na CPU primeiro. | números em `medicoes-68-2.md` | a fazer |
| 9 | Caminho da placa (CUDA), atrás da trava da GPU. | só depois da 8 | a fazer |

Ponto em aberto: o formato ternário do Pack of Pups (Loyal) pode virar uma opção do armário; ver o relatório
sobre o Loyal quando sair.

## Notas de outras frentes (Soup, Apache-2.0, medições deles em outras máquinas, 24/12)

- Rotação em 4 bits: Hadamard na largura toda com grupo de 128 foi melhor que em blocos de 128; a última camada é a
  mais sensível (eles subiram as ativações dela de 4 para 16 bits; os pesos ficaram em 4). Testar no nosso 3 bits:
  rotação na largura toda; proteger os pesos da última camada é hipótese nossa.
- Cache de especialistas (tarefa 4): "encher uma vez e nunca trocar" ganhou do LRU no treino do Moonlight. Medir as
  duas políticas. Os especialistas mais usados mudam muito em prosa e pouco em código (afeta o adivinhador 68.6).
- SSD no Windows: leitura direta sem cache 3,5 a 5,65 GB/s contra 1,25 a 2,9 da comum; melhor com 2 a 4 leituras de
  100 MiB em paralelo (8 piorou). Houve quedas intermitentes para uns 2,5 GB/s, em trechos de segundos, sem
  conclusão; não é limite do SSD.
- Memória no Windows: mapear arquivo em modo privado reserva memória do tamanho do arquivo inteiro. Para especialistas
  e tabela de n-gramas, só leitura direta ou mapeamento só leitura, conferindo a memória reservada.
- Rascunho (68.8): 81% de aceitação e mesmo assim 0,48x da velocidade. Medir antes de ligar.

## Notas do estudo do Betelgeuse (outra frente, 24/12)

Relatório na pasta do projeto (betelgeuse/relatorio-betelgeuse-2026-12-24.md). O que entra aqui:
- Tarefa 3: o i5-13420H tem AVX-VNNI (`vpdpbusd` de 256 bits); depois do AVX2, um caminho VNNI.
- Hash de n-gramas: sem sinal no llama.cpp oficial e no loopy → tendência a `Modulo::SemSinal`; confirmar com o GGUF real.
- Armário: um bloco por especialista alinhado em 4 KiB (bom para leitura direta sem buffer).
- 81.3/81.5: teste de que cortar e restaurar o estado dá resultado idêntico (eles tiveram defeito aí).
- Próxima janela de placa (b13494): leitura de 16 mil tokens com `-b/-ub` 2048 e 4096; cache de
  especialistas `--n-cpu-moe 40 --moe-cache-mib 1000/2000/3000` com `--load-mode mmap` e Q2_K_XL primeiro.

## Nota sobre a segunda pergunta (24/12)

A bancada envia `cache_prompt: false` (crates/zylos-bancada/src/medicao.rs), então os 75,6 s até a
primeira palavra com 16 mil tokens são só da primeira leitura. Falta medir a segunda pergunta da mesma
conversa (prefixo em cache). Quatro cenários (ver f68-tarefas.md, "Ajustes aprovados em 24/12")
entram na próxima janela de placa, junto com os testes do Betelgeuse.

## Notas do estudo do MFlashKV (outra frente, 24/12; sugestão, Victor ainda não opinou)

- 68.9: estado da conversa em três níveis (placa; RAM em 8 bits; SSD só para conversas pausadas), com um
  espaço único na placa para todas as vagas, e índice só com a chave resumida de cada bloco de 4.
- 68.5: simular espaço único contra vagas por camada antes de programar.
- Licença: o kv-resident.cu do fork da Unsloth é AGPL; não copiar código dele.
