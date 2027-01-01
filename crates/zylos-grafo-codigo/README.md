# zylos-grafo-codigo

Mapa de código com ligações (quem chama quem) e raio de impacto, por árvore sintática (F38.5, F38.6)

Mapa de quem chama quem no repositório, com arquivo e linha de cada ligação.

## O que tem dentro

- `atualizar`: F65.16: atualização incremental do grafo; um símbolo só some com prova de que foi apagado.
- `caminho`: Caminho de chamadas entre símbolos do grafo (F85.10).
- `empacotar`: Pacote de contexto de código (F39.73, ideia do cxpak): monta, a partir de símbolos já ranqueados, um pacote que cabe no orçamento de tokens do turno.
- `explicacao`: O que uma página da explicação do projeto afirma (F92.4): em que partes o projeto se divide, em que ordem lê-las, o que o modelo recebe de cada uma e o que se aproveita da resposta.
- `impacto`
- `impacto_docs`: F45.10: impacto de mudar um documento.
- `lote`: Divisor de lote sem conflito (F47.3): antes de rodar N tarefas em paralelo, prevê os arquivos que cada uma toca (arquivos e símbolos citados + raio de impacto, 38.5/38.6) e monta ondas: dentro de uma onda as tarefas não se cruzam e rodam em paralelo (cada uma no seu worktree); as que se cruzam vão para ondas seguintes.
- `manual`: Manual de comportamentos (F40.8, do paper "Harness Handbook"): liga cada comportamento do harness aos pontos do código (arquivo:linha, seguindo as chamadas) e aos campos do estado da execução que ele lê e escreve.
- `pagina`: O texto de uma página da explicação do projeto (F92.4)
- `partes`: Fatias de um arquivo de código que seguem a árvore sintática (F74.5): o corte dos documentos usa para não partir uma função no meio.
- `ranking`: Ranking de símbolos para uma pergunta (F39.72)
- `relevancia`: Relevância de arquivos e símbolos para uma pergunta (F39.74): o texto do código (BM25), os nomes e o caminho dizem do que cada arquivo trata; o grafo diz o que é central e o git diz o que mudou há pouco.
- `reversa`: 63.20 — Varredura reversa do grafo de código.
- `sentido`: Achar o código pelo sentido da pergunta (F92.1): os pedidos que vão a um modelo e a leitura das respostas.
- `simbolo`: Uma pergunta, uma resposta (F39.47): onde um símbolo é definido, quem quebra se ele mudar e quais testes o cobrem.

## Testar

```sh
cargo test -p zylos-grafo-codigo
```

## Documentos

- [Runbook: mapa de código, LSP, revisão de código, modo programador, code mode (zylos)](../../runbooks/rb-zylos-mapa-codigo.md)
- [RB-zylos-memoria-semantica: Memória Semântica Local (F22)](../../runbooks/rb-zylos-memoria-semantica.md)
- [Runbook: documentos do manifesto, deriva e correção (F33 trilha C)](../../runbooks/rb-zylos-documentos.md)
- [Runbook: fluxos, gatilhos, rotinas, etapas com contrato, execução em leque (zylos)](../../runbooks/rb-zylos-fluxos.md)
