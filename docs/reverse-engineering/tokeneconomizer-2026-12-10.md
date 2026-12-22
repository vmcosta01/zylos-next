# TokenEconomizer (Microsoft) — análise e proposta F52

Fonte: github.com/microsoft/TokenEconomizer, commit 7993da5 (2026-11-30), licença MIT. Trabalho da Microsoft Research com a UC Berkeley. Usamos só ideias; nenhum código foi copiado (o original é Python, o zylos é Rust).
Método: código do núcleo (~18,6 mil linhas) lido em 4 pacotes por GLM-5.3 via GhostCLI; cada lacuna conferida no código do zylos (master aec7fc0); rascunho GPTAstra; revisão Opus 5.5.

## O que é
Um complemento para agentes de código (Claude Code, Codex, Copilot CLI, Pi) que deixa cada nova sessão mais barata usando o que as sessões anteriores no mesmo repositório ensinaram. Medido no SWE-Bench: custo médio 18,4% a 30,9% menor em 5 combinações agente-modelo, mais barato em 30 de 30 casos, e taxa de acerto subiu em 4 de 5.

Três mecanismos:
1. **Micro-skills (fatos do repositório).** Aprende fatos como "aqui `pytest` não existe, use `python -m pytest`". Uma parte é sem modelo nenhum (compara a forma de comando que falhou com a que funcionou entre sessões); outra usa um modelo a cada 8 sessões, que propõe o fato e um detector simples que o computador confere de graça. Um fato só entra depois de confirmado em 3 sessões, cai quando é contradito (contradição pesa 5 vezes mais), e só é posto no começo da sessão se de fato evitou desperdício em pelo menos 40% das vezes. Teto: 4 fatos, 150 tokens.
2. **Poda de ferramentas.** Toda ferramenta carregada tem a descrição enviada em todo pedido. A que não é usada por 10 pedidos em 2 sessões (ou 5 sessões) sai das próximas. Ler, editar, terminal e busca nunca saem; usada uma vez fica para sempre. De tempos em tempos volta tudo para medir de novo. Só troca a lista depois de ~1 h parada, para não perder o cache.
3. **Guarda de laço.** Percebe quando o agente repete as mesmas falhas (mede a fração de falhas iguais a uma anterior, o que separa "travado" de "trabalho difícil que avança"). Compara com quantos passos uma tarefa que deu certo costuma levar naquele repositório. Só então chama um juiz barato, que vê um resumo sem conteúdo de arquivos e responde "preso, com X% de certeza". Com 70% ou mais, manda ao agente um recado curto para tentar outro caminho (no máximo 1 por turno, nunca a solução, nunca "pare"). Se continuar preso, avisa a pessoa; nunca para sozinho.

Engenharia que vale copiar: falha do mecanismo nunca quebra a sessão; cada ação é anunciada numa linha; modo sombra (calcula e registra sem agir); importa sessões antigas para não começar do zero; desconta da economia o custo do próprio mecanismo.

## O que o zylos já tem (conferido no código)
- Assinaturas de falha normalizadas e agrupadas entre execuções, aviso após erros seguidos e limite de repetição (`assinaturas.rs`, F40.1).
- Conselheiro: modelo forte após 2 falhas seguidas, até 3 vezes (`conselheiro.rs`, F37.9).
- Memória experiencial: 1 nota por execução, as parecidas voltam como pista (`experiencia.rs`, F40.4) — sem ciclo de vida nem contradição.
- Esquema compacto de ferramentas (`economia.rs`, F25.2) — mas sempre manda todas; só `programa.*` fica de fora até ser preciso (F30).
- Custo com cache lido/escrito, cache de prefixo (F39.19), economia de contexto do grupo A da F39 (medida real: 10x mais barato).

## O que falta → proposta F52 (8 itens, ~34 dias)
| Item | O que muda para o Victor | Como, no zylos | Prior. | Dias |
|---|---|---|---|---|
| 52.1 | O zylos aprende sozinho fatos do projeto ("o teste aqui roda assim") e esquece os que ficaram errados | Ciclo candidato → ativo → aposentado sobre `experiencia.rs`: confirmação em 3 execuções, contradição pesa 5x, decaimento, portão "só entra se evitou desperdício ≥40%", teto 4 fatos/150 tokens, recusa fatos do tipo "pule a verificação", esquecer por pedido | P0 | 6 |
| 52.2 | Os erros de "comando certo escrito do jeito errado" viram fato sem gastar modelo | Detectores sem modelo (forma que falhou × forma que funcionou, grafia de teste, variável de ambiente, host recusado) alimentados por `assinaturas.rs`; viram fatos do 52.1, não correção automática | P0 | 5 |
| 52.3 | Menos texto enviado a cada passo: ferramentas que o bot nunca usa deixam de ir | Contagem de uso por ferramenta entre execuções (por bot/projeto) em `economia.rs`; protegidas, reauditoria periódica, troca só após ~1 h parada, um comando desfaz, falha = manda todas | P1 | 5 |
| 52.4 | O zylos percebe espiral de erro mais cedo e com menos alarme falso | Estagnação (fração de falhas repetidas) em `assinaturas.rs`; edições feitas pelo terminal contam como edição; "envelope" = passos típicos das execuções que deram certo no projeto (≥5 amostras); limite duro de 2,5x | P1 | 5 |
| 52.5 | Quando travar, o bot recebe um recado curto para mudar de rumo antes de gastar mais | Juiz de "preso" (módulo novo que reusa a chamada do conselheiro): resumo sem conteúdo, resposta {preso, certeza, motivo}, age com ≥70%, 1 recado por turno, roda em segundo plano; se seguir preso, avisa você (não para sozinho) | P1 | 5 |
| 52.6 | Você vê numa linha cada coisa que o mecanismo fez, e tudo pode rodar "só observando" | Modo sombra em cada item acima, linha de anúncio, custo do próprio mecanismo descontado da economia mostrada | P0 | 2 |
| 52.7 | O aprendizado começa já com o que os bots fizeram antes | Ler rastros antigos guardados (mais antigos primeiro) para aquecer fatos e envelope | P2 | 3 |
| 52.8 | Nada liga por padrão sem prova de que economiza sem piorar | Benchmark A/B real (custo e acerto) com e sem cada item, no PC via GhostCLI, como o exemplo 18 da F39 A | P0 | 3 |

Ordem sugerida: 52.6 + 52.8 (base para medir) → 52.1 + 52.2 → 52.4 + 52.5 → 52.3 → 52.7.

## O que não copiar
- O código Python (regra do projeto: tudo em Rust).
- Escrever nas configurações de outros agentes (Claude Code, Codex): o zylos controla a própria lista de ferramentas.
- Chamar o modelo auxiliar pelo CLI de outro agente: o zylos já chama modelos por conta própria e contabiliza o custo.
- Mandar logs crus ao modelo: só resumos sem conteúdo.
