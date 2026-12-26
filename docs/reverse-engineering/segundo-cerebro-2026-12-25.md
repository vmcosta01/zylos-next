# Segundo cérebro: o que o zylos já guarda e o que falta (25/12/2026, virou a F89)

Leitura do código do zylos e de projetos abertos do mesmo tipo. Nada foi construído. Os itens estão em `docs/PLANO-100.md`, seção F89.

O dono não usa programa de anotações e quer anotar dentro do zylos. Por isso o 89.3 é um caderno próprio, e não a leitura de uma pasta de fora.

Base conferida: master 2ee12a9c e lote 71 (PR #555, que leva a F72 e a F74).

## O que existe hoje (conferido no código)

| Lugar onde o zylos guarda coisas | Onde | Quem lê ao responder |
|---|---|---|
| Lembranças de cada bot, com origem, validade, força e "antes X, agora Y" | `memoria.db`; `zylos-ferramentas/src/memoria.rs`, `zylos-memory-system` | o próprio bot |
| O que ele aprende da pessoa depois de cada conversa, com recibo da fala | `~/.zylos/conhecimento/memoria/`; `zylos-evolucao/src/memoria.rs`, `revisor.rs` | todos os bots, no começo da conversa (até 4.000 caracteres) |
| Perfil da pessoa com origem | `perfil.db`; `zylos-fatos/src/perfil.rs` | só o coordenador de projetos |
| Memória de cada projeto, um arquivo por assunto | `zylos-empresa/src/projeto.rs` | só aquele projeto |
| Documentos entregues, com busca por palavra e sentido | `zylos-rag`; `documentos.buscar` | o bot, se chamar a ferramenta; fontes clicáveis no chat (22.7) |
| Notas dos Spaces | `memory_api.rs`, `zylos-memory-sync` | ninguém: nenhuma leitura fora da própria tela |
| Conversas antigas | `busca_conversas.rs` (79.9) | só a pessoa; de propósito não é ferramenta de bot (35.6) |
| Caso jurídico: quem disse o quê, contradições | `zylos-juridico/src/caso.rs` | comandos jurídicos |
| `wiki/` | `manutencao_wiki.rs`, `indice_padroes.rs` | não é sobre os assuntos da pessoa: guarda problema, causa e correção de execuções; desligada de fábrica (`ZYLOS_EVOLUCAO_PROPOSITOR=1`) |

Não existe: página por assunto, `[[ligação]]` entre notas, caderno de anotações de verdade (só uma caixa de texto simples nos Spaces, sem editar depois de salva), tela que navegue por assunto, busca única em todos os lugares acima.

Obstáculo achado: `mascara_provedor.rs` esconde o número do processo só quando o texto diz que há segredo. Nos outros, a trava 63.10 RECUSA o envio a modelo de fora. Um segundo cérebro de advogado pararia o tempo todo aí.

## Decisões de desenho

1. As páginas ficam numa pasta própria (`<dados>/cerebro/<tenant>/`), em Markdown que abre no Obsidian. NÃO usam a `wiki/` da evolução: ela é sobre erros do zylos e o executor não a lê (34.20).
2. O histórico das páginas NÃO fica em git: git guarda para sempre o que a pessoa mandou esquecer. Versões em SQLite, reusando lápides (72.7) e tempo (72.9).
3. A nota do caderno é da pessoa: o zylos lê, liga e cita, mas não muda o texto dela.
4. A página é o mapa; a prova é o original. Resposta cita sempre o original, e uma página nunca é fonte de outra página.
5. A pessoa manda: trecho escrito ou corrigido por ela não é reescrito pelo zylos.
6. O cérebro é separado por cliente/caso; bot em canal externo não o lê sem liberação (35.6).
7. A busca por sentido das notas usa só o modelo local, mesmo que `ZYLOS_EMBEDDINGS_URL` aponte para fora.

## Por que assim (referências lidas)

- Página compilada ajuda a ligar assuntos e perde detalhe: 100 perguntas, assuntos cruzados 9,96 x 9,49 a favor das páginas; num assunto só, empate (arXiv 2612.02851). Em outro estudo pequeno (13 perguntas) a busca nos originais teve mais afirmações com apoio e as páginas gastaram ~21x mais tokens (arXiv 2605.18490). Resumo de uma linha por página + busca cortou ~30% do custo sem perda clara (arXiv 2607.04576). Por isso: página como mapa, original como prova, resumo de uma linha.
- Método das três camadas (originais, páginas, regras; ingerir, perguntar, revisar): gist de Karpathy.
- `akitaonrails/ai-memory` (MIT, Rust): revisão de saúde sem modelo, origem por versão de página. Pode ser portado com crédito.
- `zoni/obsidian-export` (BSD, Rust): leitura de `[[nota#seção|nome]]` e `![[...]]`.
- `green-dalii/obsidian-llm-wiki-cli` (Apache-2.0, catálogo lote 47): duplicatas, contradição, centralidade das ligações.
- basic-memory, khoj, reor (AGPL-3) e open-knowledge (GPL-3): só ideias, nenhum código.
- Antes de programar cada item portado, leitura do código da origem com o método espectro.

## Revisão por outro modelo (GPTAstra, 2026-12-25)

12 achados, veredito "aprovar com consertos". 11 incorporados acima. Recusado: trocar a junção por posição por junção por nota. Notas de buscas diferentes não têm a mesma escala; posição (RRF) é o método já usado e medido na 22.3.

O caderno (89.3) e a anotação sem conexão (89.12) entraram depois e passaram por uma segunda revisão do mesmo modelo, no mesmo dia. Ela deixou medíveis os aceites do 89.2 e do 89.3. Recusados: ligação por identificador no texto (a pasta deixaria de ser legível no Obsidian; em vez disso, o nome antigo vira nome alternativo) e guardar só 20 versões por 30 dias (apagaria trabalho da pessoa sem ela pedir).
