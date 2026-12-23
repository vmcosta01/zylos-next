# LiteRT do Google: o que serve para o zylos

Análise de 23/12/2026, sobre a versão bb5f52c3 do repositório google-ai-edge/litert (licença Apache 2.0, que permite reaproveitar o código citando a origem).

## Resumo

O LiteRT é o programa do Google que roda modelos de IA dentro do próprio aparelho: celular, computador e placas menores. **A recomendação é não colocar o LiteRT dentro do zylos, mas usar partes dele como referência para o nosso motor próprio (F68).**

O motivo é uma surpresa boa. O Google publicou nesse repositório, em código aberto, as contas internas do Qwen 4, a família do modelo que você escolheu para ser o nosso. Várias estão em versão simples, feita só para conferir se a versão rápida acerta. É o que falta para sabermos se o nosso motor está calculando certo, e não só escrevendo um texto que parece bom.

A proposta é a fase **F81, "Motor que se confere sozinho"**, com 8 itens e cerca de 22 dias de trabalho estimados. Nada foi programado.

## Por que não usar o LiteRT direto

- **Quebraria a regra de tudo em Rust.** O LiteRT é feito em C++. A parte em Rust que ele oferece é só uma casca: ela baixa o programa pronto do Google e exige outras ferramentas de C++ para montar.
- **No Windows, a versão Rust não usa a sua placa pelo caminho da NVIDIA.** As opções são sem placa ou pelo caminho genérico (WebGPU).
- **Não achamos prova de ganho no seu PC.** Não há, no que lemos, medição do Qwen4-35B em placa de 6 GB. Algumas das partes mais rápidas foram feitas para placas mais novas que a RTX 3050.
- **Celular (F29 e F53) e busca (F22):** nada ali é melhor do que o que já foi aprovado. Não há item para essas fases.

## O que construir (F81)

Os dias são estimativas. Onde aparece "palavra", o modelo na verdade conta pedaços de palavra. P0 é o que vem primeiro, P1 é importante.

### 81.1 Gabarito do Qwen 4 (P0, cerca de 5 dias)
**O que é:** uma versão lenta e simples das contas do Qwen 4, escrita em Rust, usada só para conferir o motor rápido.

**Como:** passar para Rust as versões de conferência do Google (a memória das camadas, a atenção que escolhe trechos do texto, as ligações entre camadas e a escolha dos especialistas, que são as partes do modelo chamadas só quando o assunto pede), mais a fórmula da tabela de sequências de palavras, e montar um Qwen 4 em miniatura, com números sorteados. O motor e o gabarito rodam a mesma entrada, e o teste aponta a primeira camada que ficou diferente. O Google compara só o resultado final; apontar a camada é acréscimo nosso.

**Por quê:** hoje o plano usa como referência um projeto que não chegou a bater os resultados do original. Com uma segunda referência, independente da primeira, um erro de conta aparece no teste da peça, e não semanas depois num texto estranho.

**Limite:** a miniatura do Google inclui o rascunho rápido, mas não os especialistas. Eles serão conferidos em teste separado, com a regra que já confirmamos. A miniatura usa números sorteados, então prova que a conta está certa, não que o modelo responde bem.

**Pronto quando:** cada peça bate com o gabarito dentro de um erro máximo definido antes de programar (o Google usa 0,001 nas contas de precisão normal), os especialistas passam no teste separado, e um erro posto de propósito é apontado na camada certa.

**Origem:** `litert/vendors/nvidia/trtllm/*_reference.h`, `ple_tail.h`, `tools/qwen4_artifact.cc`.

### 81.2 Alarme de piora palavra por palavra (P1, cerca de 4 dias)
**O que é:** a cada mudança no motor, comparar a lista das 32 próximas palavras que o modelo considera mais prováveis, antes e depois.

**Como:** ampliar a bancada de medição que já existe (68.1). O teste tem três respostas: passou, aviso e reprovado. Reprova quando a lista muda além do limite, quando o texto se separa antes da oitava palavra, quando o modelo entra em repetição, quando a velocidade cai mais de 7% ou quando o uso de memória cresce mais de 256 MB. Os limites do Google servem de ponto de partida e serão recalibrados.

**Por quê:** a bancada atual diz se a resposta final foi boa. Ela não percebe um estrago pequeno que só vira erro numa conversa longa.

**Pronto quando:** duas execuções da mesma versão passam sem aviso e uma compressão exagerada de propósito é reprovada.

**Origem:** `litert/vendors/nvidia/benchmark/guard`.

### 81.3 Teste da conversa limpa (P1, cerca de 1 dia)
**O que é:** fazer a mesma pergunta em duas conversas seguidas, sem fechar o programa, e exigir a mesma resposta.

**Por quê:** se a segunda sair diferente, sobrou algo da primeira conversa. O Google achou um defeito real assim. Para o zylos, isso também é privacidade: uma conversa não pode influenciar outra.

**Pronto quando:** o teste roda sempre e reprova quando deixamos sobra de propósito.

### 81.4 Planejador do que vai para a placa (P1, cerca de 2 dias)
**O que é:** decidir, antes de carregar, quais grupos de especialistas ficam na placa e quais ficam na memória do PC, sempre deixando uma folga.

**Como:** contar também a memória que o motor vai precisar depois de carregar, guardar uma folga (o Google usa 512 MB) e pesar o custo de trazer da memória, a cada uso, o que ficou fora da placa. Quando há poucas combinações, testar todas; quando há muitas, usar uma regra rápida. O que não couber fica na memória do PC. No Windows, conferir depois quanto da placa o motor realmente usou.

**Por quê:** os 6 GB da sua placa são o aperto principal, e enchê-la por completo é um dos riscos que o 68.10 quer evitar.

**Pronto quando:** nenhum plano simulado invade a folga e, no PC, o uso real fica no máximo 10% diferente do previsto.

**Origem:** `compiler/moe_placement.h`, `litert/core/util/memory_profiling/accelerator_memory_windows.cc`. Reforça 68.5 e 68.10.

### 81.5 Regra justa para o rascunho rápido (P1, cerca de 1 dia)
**O que é:** só dizer que o rascunho piorou quando a queda for maior que a variação normal.

**Como:** medir quantas palavras do rascunho são aproveitadas em várias perguntas (3 é o mínimo absoluto; a meta é 20). Só reprovar se a queda passar de 5 pontos ou da variação normal, o que for maior. A variação normal será medida no nosso modelo, porque a do Google é de outro.

**Por quê:** evita desligar por engano algo que ajuda, ou manter ligado algo que atrapalha. Na nossa medição na CPU, 86% das palavras do rascunho foram aproveitadas, e mesmo assim ele deixou o modelo mais lento. Por isso, o que decide ligar ou não continua sendo a velocidade.

**Pronto quando:** 20 perguntas repetidas na mesma versão não disparam alarme, e uma piora de 10 pontos posta de propósito dispara.

**Origem:** seção `[acceptance]` do `nvguard.toml`. Reforça 68.8.

### 81.6 Busca automática de quanto comprimir cada parte (P1, cerca de 4 dias)
**O que é:** um programa que experimenta quais partes do modelo aguentam 4 bits e quais precisam de 8.

**Como:** para modelos grandes como o nosso, o roteiro do Google começa com tudo em 4 bits e devolve 8 bits só às partes mais frágeis, medindo após cada mudança e desfazendo o que não ajuda. No fim, testa se alguma proteção cara pode sair sem piorar o resultado.

**Por quê:** troca o palpite por medição, no nosso modelo. Usa o alarme do 81.2 como juiz.

**Pronto quando:** a receita muda menos as respostas do que a de 4 bits por igual, medida pelo 81.2, com o arquivo no máximo 10% maior.

**Limite:** os 4 dias são para fazer o programa. Cada busca pode levar horas de PC, e isso só será conhecido depois da primeira medição.

**Origem:** `litert_quantizer/litert_quantizer/experimental/skills/auto_quant`. É um roteiro escrito para um assistente de IA, não um programa pronto. Reforça 68.3.

### 81.7 Ler textos longos mais rápido (P1, cerca de 3 dias)
**O que é:** quando várias palavras pedem o mesmo especialista, buscar esse especialista uma vez só e atender todas juntas.

**Como:** agrupar as palavras por especialista em cada bloco de leitura, testar blocos de até 256 palavras na CPU (o teto que o Google usa em modelos largos) e prever a próxima palavra só no fim do texto, não a cada palavra lida.

**Por quê:** é a nossa maior lentidão medida. Na CPU, a leitura fica entre 31 e 46 palavras por segundo, e uma conversa de 8 mil levou 4,9 minutos até a primeira palavra da resposta.

**Limite:** o ganho no seu PC é desconhecido e o llama.cpp já faz parte disso. Se a medição não mostrar ganho, o item é descartado.

**Pronto quando:** a leitura de 8 mil palavras fica pelo menos 15% mais rápida no seu PC, com as mesmas respostas.

**Origem:** `trtllm/int4_block_gemv.h` e `tensor/models/common/text_decoder_runtime.h`.

### 81.8 Arquivo do modelo que não se estraga (P1, cerca de 2 dias)
**O que é:** gravar primeiro num arquivo provisório e só trocar pelo definitivo no fim, numa única operação, e fazer uma conferência rápida ao abrir.

**Como:** a conferência rápida olha os primeiros e os últimos 4 KB de cada parte e confirma que o arquivo é da versão certa. A completa (SHA-256, já prevista no 68.4) continua valendo antes do primeiro uso de cada especialista.

**Por quê:** o arquivo tem mais de 20 GB. Uma queda de energia no meio da gravação não pode inutilizar o modelo.

**Pronto quando:** interromper a gravação em vários pontos, inclusive na hora da troca, sempre deixa um arquivo inteiro e utilizável.

**Origem:** `tensor/runners/ml_drift/persistent_weight_cache.cc`. Reforça 68.4.

## Ordem sugerida

1. 81.1, porque os outros dependem de o cálculo estar certo.
2. 81.2 e 81.3, os alarmes.
3. 81.4 e 81.8, junto com a construção do motor (68.4 e 68.5).
4. 81.7, 81.5 e 81.6, cada um só continua se a medição mostrar ganho.

Os itens 81.4 a 81.8 são reforços de itens da F68 e devem ser feitos com eles. As partes que usam a placa continuam esperando a conferência do disco que você pediu.

## Uma correção ao relatório de 18/12

Em 18/12, ao analisar o LiteRT-LM (projeto irmão), escrevi que não havia divisão de especialistas entre a placa e a memória. Isso valia para aquele repositório. Neste aqui a divisão existe, e é a origem do 81.4.

## O que não verifiquei

- Li as partes ligadas ao motor, à compressão, à medição e ao Rust, não o repositório inteiro. De 96 blocos separados, 90 foram lidos.
- Não rodei o LiteRT nem medi nada no seu PC. Nenhum ganho de velocidade está prometido.
- O relatório foi revisado por dois outros modelos (Opus 5.5 e Fable 5.2), e as correções que se confirmaram no código já estão aqui.
- Os números do Google vieram de outros modelos e placas, então são ponto de partida.
