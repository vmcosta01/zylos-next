# zylos-rastreador

Rastreador de sites do zylos: BFS, DFS e por relevância, Markdown limpo, extração estruturada, cache condicional e retomada.

## O que tem dentro

- `adaptativo`: Seletores que se reencontram quando o site muda (F69.4).
- `ajuste`: Relevância a uma consulta
- `ancoragem`: F65.15: dado extraído por LLM só fica se estiver na página.
- `aprender`: A parte pura do aprendizado de sites sem API (F34.6): preencher a receita, escolher a chamada que traz os dados, conferir se a repetição é fiel e guardar por dono.
- `catalogo`: Catálogo de extratores por site
- `clonar`: Módulo de clonagem estática de sites próprios ou autorizados.
- `clone_cache`: Refazer o clone de um site não carrega o original de novo (F39.103): a foto do original e cada arquivo baixado ficam em disco por 2 dias.
- `clone_fotos`: As fotos do original e do clone, e os estilos de cada elemento, para a comparação (F39.102).
- `clone_igual`: Deixa o clone igual ao original: compara as fotos das duas páginas e ajusta até três vezes (F39.102).
- `clone_pasta`: A pasta do clone: o que é dele, e como trocar sem estragar o que já estava lá.
- `clone_previa`: Servidor da prévia do clone (F39.98): serve a pasta do clone em 127.0.0.1.
- `extrair`: O que se tira de uma página HTML
- `ferramenta`: `web.rastrear`: o agente rastreia um site e recebe os textos no espaço de trabalho.
- `ferramenta_aprender`: `web.aprender` e `web.consultar` (F34.6): o bot mostra duas vezes como se consulta um site sem API, o zylos descobre a chamada que traz os dados, prova que sabe repeti-la e depois a usa com outros valores, do jeito mais barato que funcionar.
- `ferramenta_clonar`: `web.clonar`: o agente copia um site da própria pessoa, abre a prévia no computador e compara a cópia com o original (F39.98 a F39.103).
- `operacoes`: Operações de leitura aprendidas para sites sem API.
- `rastrear`: O rastreamento: fila (BFS, DFS ou melhor primeiro), filtros, `robots.txt`, `sitemap.xml`, limite por domínio, cache condicional (ETag / Last-Modified) e checkpoint em disco para retomar do ponto em que parou.
- `trechos_web`: 104.9: a busca que já traz o texto.

## Testar

```sh
cargo test -p zylos-rastreador
```

## Documentos

- [Runbook: raspagem, rastreio, pesquisa na web, pesquisa profunda (zylos)](../../runbooks/rb-zylos-rastreador.md)
- [📚 Runbooks — Zylos-Next](../../runbooks/README.md)
- [Runbook: risco de comandos, repositório hostil, segredos, recibos de saída, injeção (zylos)](../../runbooks/rb-zylos-risco-e-vazamento.md)
- [POP — Página não veio ou bloqueou (Procedimento Operacional Padrão)](../../playbooks/pop-raspagem-bloqueada.md)
