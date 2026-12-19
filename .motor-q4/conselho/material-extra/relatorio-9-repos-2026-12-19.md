# 9 repositórios para o nosso Qwen4-35B-A3B próprio e o motor Rust (F68) — 2026-12-19

Método: clonei os 9 na nuvem, montei 17 pacotes de código (~545 KB) e a GhostCLI (Opus 5.5) leu um pacote por vez. Os pontos onde as leituras discordavam eu conferi direto no código. Respostas completas em `/mnt/project-files/r9/respostas/`.

## Resumo em uma linha por repositório

| Repositório | Licença | O que é | Serve para nós? |
|---|---|---|---|
| itsthecsguy/loopy | MIT/Apache | Motor Rust GGUF com especificação completa do Qwen4-35B-A3B, referência em CPU e especulação | **Sim, o mais útil.** A especificação e a referência em CPU viram nosso gabarito de paridade |
| tetherto/qvac-grid | Apache-2.0 | Porte em C++ do SGLang com o Qwen4 completo (PLE, QSA, GDN, MTP) | **Sim.** É a segunda fonte independente para conferir cada fórmula |
| V3sr/chonk.cpp | MIT | llama.cpp com cache de experts na VRAM e cópias PCIe sobrepostas | **Sim, para a parte de GPU** (Qwen4 na A4000: 4,39x contra o llama.cpp normal) |
| marcin-titkin/dynamic-engram-engine | Apache-2.0 | Qwen4 em CPU fraca (Intel N100): experts quentes na RAM, frios no NVMe | **Sim, para a parte CPU+SSD** e para a memória do usuário |
| lucasjinreal/Crane | MIT | Motor Rust sobre Candle, já roda a família Qwen3.8/Qwen4 e ternário | Só ideias (fusão de normas, KV int8/int4) |
| chang416/Qwen4-Max-Astra | Apache-2.0 | Qwen4 modificado para GPU de 8 GB (também remove recusas: isso **não** vamos usar) | Só 3 técnicas legítimas |
| Forward-Future/loopy | MIT | Skill de "laços" para agentes | **Para o zylos**, não para o motor |
| inducer/loopy | MIT | Gerador Python de kernels (só tem o mesmo nome) | Não |
| ultralytics/inference | AGPL | YOLO (visão) em Rust | Não (AGPL; no máximo ideias de organização) |

## 1. Dois erros que evitamos (conferidos no código)

1. **O roteador do MoE usa softmax, não sigmoid.** Nossa nota anterior dizia sigmoid. O loopy (`qwen4_cpu_ref.rs:1467-1473`) e o qvac (`topk_softmax(..., renormalize=true)`) concordam: softmax sobre os 256 experts, pega os 8 maiores (empate fica com o de número menor) e divide pela soma deles (mínimo 2⁻¹⁴). O expert compartilhado tem um portão sigmoid separado.
2. **A forma de casar as "cabeças" do Gated DeltaNet depende de onde vieram os pesos.** Nos arquivos GGUF (formato do llama.cpp) a cabeça V número h usa a cabeça K número h%16. Nos pesos originais (safetensors), usa h/2. O conversor do GGUF reordena as cabeças. Se o nosso motor ou o nosso "decompilador" errar isso, o modelo responde lixo sem dar erro nenhum. **Regra para a F68:** todo arquivo no nosso formato próprio grava de que layout veio, e há um teste que falha se o layout for trocado.

## 2. Especificação exata do Qwen4 (para o motor e para o decompilador, 68.4)

Duas fontes independentes (loopy e qvac) concordam em:
- **Hyper-connections (4 fluxos):** antes do bloco, RMSNorm agrupada com peso (1+w), um portão sigmoid por fluxo e média dos 4 fluxos. Depois do bloco, cada fluxo soma a saída multiplicada por um **número único por fluxo**: 2·σ(inject).
- **Gated DeltaNet (30 camadas):** decaimento g = −exp(A_log)·softplus(a + dt_bias). Por token: estado ×exp(g), lê, corrige com β, escreve e lê a saída já com o estado novo. Q e K normalizados por L2 (não RMSNorm). Saída: RMSNorm·σ(z) (sigmoid, não SiLU). Antes disso há uma convolução curta. Estado: 2 MiB por camada, 60 MiB no total.
- **QSA (10 camadas):** 16 cabeças de consulta e 2 de chave, cabeça de 256, RoPE só nas 64 primeiras dimensões. Um "indexador" escolhe os 512 melhores blocos de 4 tokens. **Com até 2051 tokens é igual à atenção normal**, então os testes precisam usar prompts maiores para exercitar o indexador.
- **PLE (tabela de n-gramas, só na camada 1):** 16 índices por token, calculados por hash dos últimos 3 tokens. Detalhe que quebra fácil: o resto da divisão é feito **com sinal** (converte para i64 antes). O fim de texto (EOS) reinicia o n-grama, e o histórico é atualizado depois da busca. O portão σ(sinal·√|produto|) foi confirmado nos dois códigos. A convolução tem dilatação igual ao tamanho do n-grama (3).
- **MTP:** junta [embedding normalizado ; estado normalizado], nessa ordem. Para verificar K tokens é preciso desfazer o estado recorrente.
- **Aviso:** o próprio loopy **não chegou à paridade** com a referência em f64 (1 de 4). Os dois recomendam testar kernel por kernel com um GGUF minúsculo sintético. Nosso plano de testes da 68.1/68.4 deve começar por aí.

## 3. O que copiar para o motor (por máquina)

**GPU pequena (RTX 3050 6 GB), do chonk.cpp:**
- Cache de experts na VRAM com política LRU+frequência e dois bancos alternados.
- **Pré-busca guiada pelo roteador:** enquanto a camada j calcula, copia só os experts que a camada j+1 vai usar. Em 8 pedidos simultâneos, isso baixou o tráfego PCIe de 161,5 para 47,8 MiB por token.
- Calcular o expert compartilhado (que é denso) enquanto os experts faltantes ainda estão chegando.
- Limitar o número de vagas pelo tamanho disponível, para não estourar a VRAM.
- Limite: nada foi medido com 6 GB nem com SSD. A medição mais próxima é 12 GB a 18,3 tok/s.

**CPU + RAM + SSD, do dynamic-engram-engine:**
- Fixar na RAM de 144 a 152 dos 256 experts mais usados (pelo perfil de uso) e ler os outros do NVMe em blocos alinhados. Resultado medido: 0 de swap e cerca de 7 GiB de RAM.
- **Peneira do lm_head:** uma pré-seleção barata de 1 bit escolhe 1024 candidatos e só esses são calculados em 8 bits. Mediram 19,7% a menos de tempo por token (mas com um prompt só).
- PLE em 4 bits com instruções VNNI: 40% a menos no tempo dessa parte.
- Threads que esperam sem girar (passivas): 7,3 a 7,7 tok/s contra o modo que gira.
- Isolar o código com instruções especiais de CPU (AVX2/VNNI) atrás de uma interface de backend.

**Especulação (68.8), do loopy + qvac:**
- Modo automático: liga e desliga o rascunho MTP conforme a taxa de acerto (desiste quando a média aceita fica em 1,65 ou menos e reduz K de 6 para 3). Alterna com rascunho por n-gramas.
- Regra de ouro do qvac: **a verificação nunca mexe no estado vivo.** Ela trabalha numa área de rascunho, e só o que foi aceito é gravado.
- Os bugs que eles têm e que devemos evitar: estatística inflada, índice sem checagem, pausa que não conta passos do MTP e gerador aleatório próprio, que quebra a reprodutibilidade.

**Do Crane:** fundir cadeias de normalização (foi o maior ganho deles: 35,7 → 63 tok/s), KV em int8/int4, quantizar no carregamento e guardar o embedding quantizado, convertendo só as linhas usadas.

## 4. O que copiar para o NOSSO modelo (68.3, 68.11-68.13)

- **Bits por expert com teto de tamanho (Astra):** o tamanho das vagas de VRAM é ditado pelo maior expert. Limitar o tamanho máximo de cada expert faz caber 1.922 vagas em vez de 1.374. Isso entra na escolha de bits da 68.3, junto com a proteção do roteador, da atenção e do expert compartilhado.
- **Correção de vazamento de idioma por LoRA no lm_head (Astra):** eles corrigem chinês tradicional que vaza na resposta. Para nós serve contra vazamento de inglês ou chinês nas respostas em português.
- **Fusão dos nossos adaptadores (Astra, método TSV-M):** quando dois adaptadores mexem na mesma matriz, combina sem que um apague o outro. Não mexe no roteador nem nos experts, protege camadas sensíveis e quantiza o resultado em int8 preservando a direção da mudança. Serve para juntar os adaptadores SDS, AES e "ensino zylos" num modelo só.
- Os números de qualidade do Astra não valem como prova: testes com 4 a 6 perguntas, sem base de comparação.

## 5. Ideias que valem para o zylos (fora do motor)

- **Memória do usuário dentro do motor (engram):**
  - Guardar a atenção de documentos já lidos **sem a posição aplicada** (`.qsa_kv`) e reposicionar ao reutilizar. Assim um documento já lido entra no contexto sem ser processado de novo.
  - "Impressão digital" do roteador (160 bytes por texto) como busca barata por assunto, que funciona até entre idiomas (8 de 8 nos testes deles, mas só com 8 documentos).
  - Isso conversa com a memória do zylos (F22, F52).
- **Laços limitados (Forward-Future/loopy):** cada laço tem verificação objetiva, limite de passadas, recibo e catálogo `LOOPS.md`. É parecido com o que a F45 e a F54 já fazem. Fica como ideia para conferir depois, não como item novo.

## 6. Proposta

**Nenhuma fase nova.** Tudo cabe em itens já aprovados da F68:
- 68.1/68.4: especificação e testes de paridade, incluindo o layout das cabeças.
- itens do motor (cache e pré-busca de experts na GPU e na CPU, peneira do lm_head e threads passivas).
- 68.8: especulação com portão automático.
- 68.3/68.12: bits por expert com teto e fusão TSV-M.
- 68.11: LoRA contra vazamento de idioma.

Vou passar a lista para a thread que implementa a F68. A ideia de memória (KV reposicionável e impressão digital do roteador) fica anotada para quando o motor existir.
