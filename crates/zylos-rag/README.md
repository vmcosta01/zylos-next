# zylos-rag

Busca por significado do zylos: embeddings (locais ou por API compatível com OpenAI), pedaços com sobreposição, índice SQLite com busca híbrida (BM25 + vetor, fusão RRF) e leitura de Markdown, texto, HTML, DOCX e PDF.

## O que tem dentro

- `cache_modelos`: Cache dos modelos do RAG local (F39.65).
- `codigo`: Código cortado por função e classe (F74.5), com o tree-sitter do `zylos-grafo-codigo`.
- `contexto`: O texto que o modelo recebe de uma busca nos documentos.
- `corte`: A receita do corte (F74): como um documento vira pedaços.
- `descrever`: O que há dentro das figuras de um documento (34.7): o texto escrito nelas, lido pelo `tesseract` no próprio computador, e a descrição de um bot que enxerga, se houver um ligado.
- `embeddings_onnx`: Embeddings locais (F22.1)
- `enxugar`: Enxuga os trechos achados (F39.27): só as frases que respondem à consulta vão ao modelo.
- `fala`: Os modelos de fala para texto (F97): onde ficam e como se baixam.
- `formatos`: Lê documentos para texto
- `marcar`: Põe cada tabela, figura e equação num bloco marcado, junto da legenda (34.7).
- `pdf_pagina`: Remonta a página do PDF com as tabelas e as vagas das figuras no lugar certo (34.7).
- `pdf_tabela`: Acha tabelas numa página de PDF pela posição dos textos (34.7).
- `pdf_xml`: As posições do texto e das imagens de um PDF (34.7) e os títulos que o tamanho da letra e o negrito mostram.
- `por_modelo`: Corte por modelo de linguagem (F74.9), desligado por padrão: o modelo lê trechos numerados e só responde em qual o assunto muda.
- `regras`: Regras de corte como dados (F74.10): níveis de delimitadores num TOML, do mais natural (parágrafo) ao mais forçado (palavra).
- `semantico`: Corte onde o assunto muda (F74.7): os vetores das frases dizem quanto cada janela se parece com a seguinte; a curva é suavizada (Savitzky-Golay) e os vales mais fundos viram cortes.
- `tabela`: Tabela cortada sem perder o nome das colunas (F74.4): cada pedaço repete a legenda e o cabeçalho.
- `ver`: Ver os pedaços de um documento numa página (F74.11): cor por pedaço, tokens e o trecho que se repete do anterior.
- `voz`: A voz do zylos: texto em português vira áudio nesta máquina, sem rede e sem Python.

## Testar

```sh
cargo test -p zylos-rag
```

## Documentos

- [RB-zylos-memoria-semantica: Memória Semântica Local (F22)](../../runbooks/rb-zylos-memoria-semantica.md)
- [Runbook: raspagem, rastreio, pesquisa na web, pesquisa profunda (zylos)](../../runbooks/rb-zylos-rastreador.md)
- [POT: qualidade da busca](../../playbooks/pot-busca-medir.md)
- [Runbook: janela de contexto, compactação, retenção de saída de ferramentas, busca em saídas antigas, economia de tokens (zylos)](../../runbooks/rb-zylos-contexto.md)
