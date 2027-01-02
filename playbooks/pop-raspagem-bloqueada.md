# POP — Página não veio ou bloqueou (Procedimento Operacional Padrão)
**Versão:** 1.0 / **Data:** 2026-12-25 / **Runbook relacionado:** runbooks/rb-zylos-rastreador.md / **Público:** a pessoa dona do sistema e o próprio agente / **Tempo estimado:** depende do tamanho do caso

## 1. Objetivo

  Ler uma página que não veio ou que bloqueou.
  Usar primeiro o caminho simples e só depois o navegador.
  Guardar o que foi lido em Markdown.

## 2. Pré-condições

- [ ] O gateway está rodando.
- [ ] A URL da página foi anotada.
- [ ] Se a página pede login, o perfil de login já foi criado.
- [ ] Se a página pede login, o nome do perfil foi anotado.
- [ ] Se o navegador for preciso, um Chrome, Edge ou Chromium está instalado.

## 3. Procedimento

1. Tente ler a página sem navegador.
  O que fazer: use `web.ler` na URL.
  O que deve aparecer: o texto principal da página.
 Se não aparecer: vá ao passo 2.

2. Tente rastrear a página.
  O que fazer: use `zylos-cli crawl <URL>`.
  O que deve aparecer: as páginas gravadas em Markdown.
  Se não aparecer: vá ao passo 3.

3. Abra a página no navegador.
  O que fazer: use `navegador.abrir` na URL.
  O que deve aparecer: a página aberta numa aba.
  Se não aparecer: confira se o Chrome, o Edge ou o Chromium está instalado e vá ao passo 6.

4. Leia a página aberta.
  O que fazer: use `navegador.ler` na aba aberta.
  O que deve aparecer: o texto da página.
  Se não aparecer: vá ao passo 5.

5. Veja a página como o agente vê.
  O que fazer: use `navegador.retrato` na aba aberta.
  O que deve aparecer: a árvore de acessibilidade com refs, como `@e1`.
  Se não aparecer: vá ao passo 6.

6. Faça o que a página pede.
  O que fazer: use `navegador.clicar` ou `navegador.digitar` com a ref da ação.
  O que deve aparecer: a ação feita na página.
  Se não aparecer: pare e peça ajuda. Não invente outra ref.

7. Guarde a prova da página.
  O que fazer: use `navegador.captura` na aba aberta.
  O que deve aparecer: a captura da página.
  Se não aparecer: pare e peça ajuda.

8. Feche a aba.
  O que fazer: use `navegador.fechar` na aba aberta.
  O que deve aparecer: a aba fechada.
  Se não aparecer: pare e peça ajuda.

9. Se a página pede login, crie o perfil antes de rastrear.
  O que fazer: use `POST /api/v1/crawl/perfis` com `nome`, `url`, `acoes` e `verificar`.
  O que deve aparecer: o perfil criado, com o login conferido.
  Se não aparecer: confira as ações de digitar e de clicar e vá ao passo 6.

10. Rastreie com o perfil de login.
  O que fazer: use `POST /api/v1/crawl` com `"sessao": {"perfil": "nome"}`.
  O que deve aparecer: o rastreamento começando em segundo plano.
  Se não aparecer: confira o nome do perfil e vá ao passo 6.

11. Confira o andamento do rastreamento.
  O que fazer: use `GET /api/v1/crawl/:id`.
  O que deve aparecer: o progresso e as páginas.
  Se não aparecer: confira o `crawl_id` e vá ao passo 6.

12. Pare o rastreamento se ele travar.
  O que fazer: use `POST /api/v1/crawl/:id/cancelar`.
  O que deve aparecer: o rastreamento cancelado.
  Se não aparecer: pare e peça ajuda.

## 4. Validação

  A página foi lida ou rastreada.
  O texto principal aparece em Markdown.
  Se houve login, o perfil foi usado no rastreamento.
  A aba foi fechada.

## 5. Como voltar atrás

  O código não oferece um comando para isso.
  Se o rastreamento travar, cancele com `POST /api/v1/crawl/:id/cancelar`.
  Se o perfil de login estiver errado, apague com `DELETE /api/v1/crawl/perfis/:nome`.

## 6. Quando parar e pedir ajuda

  A página não veio e o navegador não abriu.
  A página pede login e o perfil não foi conferido.
  A ação com a ref não apareceu.
  O rastreamento não mostra progresso.

## 7. Itens cobertos

  25.1a — crawl4AI: login/sessões, XPath, rolagem/cliques, esquema JSON, filtro BM25+embedding, deep crawl; benchmark 50 páginas reais. 🟡 Código pronto, ainda sem prova em uso real.
  34.6 — Operações de leitura aprendidas para sites sem API, no `zylos-rastreador`, com classificador de injeção por pedaços sobrepostos. 🟡 Código pronto, ainda sem prova em uso real.
  34.24 — Página como árvore de acessibilidade com refs (@e1), motor leve opcional e fase de exploração que gera o manual do app. 🟡 Código pronto, ainda sem prova em uso real.

## Ver também

- [Runbook: raspagem, rastreio, pesquisa na web, pesquisa profunda (zylos)](../runbooks/rb-zylos-rastreador.md)
