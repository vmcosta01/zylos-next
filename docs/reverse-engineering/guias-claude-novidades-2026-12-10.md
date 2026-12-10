# PDFs 5 e 6: o que serve para o zylos (2026-12-10)

Fonte: 2 guias em PDF (vibehub), enviados pelo Victor. Só ideias: nenhum texto dos guias é copiado. Eram imagens; texto por OCR.
Análise: GPTAstra via GhostCLI; conferido no PLANO-100 (master) e no código.

## PDF 5 — "35 complementos que o Claude Code comanda"
Lista 35 skills/plugins/MCPs/CLIs em 10 funções (engenharia, QA, design, vídeo, pesquisa, marketing, operações, documentos, social, financeiro).
- Já estudados ou cobertos: mattpocock/skills, superpowers, graphify, gstack (rodada F38/34.9), Codex (27.10), Playwright (34.24/35.9), claude-mem (34.20/32.6), Zapier/Notion/Drive/Apify/Stripe (via Composio 28.9 e HTTP 28.7), Caveman (economia de tokens já tratada em 25.2/44.5).
- Fora do escopo: ferramentas de vídeo, imagem, SEO, marketing, "humanizador", contabilidade.
- Útil: **MarkItDown** (converte PDF/Word/Excel/PPT em markdown). No código, `zylos-rag/src/formatos.rs` já lê DOCX e PDF de texto (pdftotext), mas **não lê XLSX/PPTX nem PDF que é só imagem** — exatamente o caso destes 6 PDFs.

## PDF 6 — "10 novidades do Claude (9-24 nov 2026)"
| Novidade | No plano? |
|---|---|
| Code Mode | Sim, F30 |
| /ship e /steward (PR até o merge, vigia 7 dias) | Sim, 37.1 (falta o prazo de vigia e os comandos curtos) |
| Fable como conselheiro (`/advisor`) | Sim, 37.9 |
| MCP: tarefas e elicitation | Sim, 37.16 |
| MCP: skills servidas pelo servidor e upload de arquivo grande fora do contexto | **Não** |
| Artifact vira app desktop com permissões | **Não** (F41 mods e 42.14 artefatos são parentes) |
| Claude Data: pergunta em português vira consulta e painel | **Não** |
| Resumo do mês (dia/hora de pico, temas, sugestões) | **Não** (44.11 é outra coisa) |
| Sheets (planilha), Whiteboards (quadro), Meetings (Google Meet) | Não — grandes, deixados de fora por ora |

## Propostas novas (F47, aprovadas em 2026-12-10)
| # | Prior. | Esforço | O quê |
|---|---|---|---|
| 47.5 | P1 | ~3 d | Ler mais formatos em Rust no `zylos-rag`: XLSX/CSV (calamine), PPTX (zip+xml) e PDF só de imagem por OCR (crate ocrs em Rust, ou tesseract se instalado), com aviso quando cair no OCR |
| 47.6 | P1 | ~3 d | MCP: usar as skills que um servidor MCP oferece (`servidor:skill`) e passar arquivo grande por referência (hash), sem entrar no contexto do modelo (amplia 37.16) |
| 47.7 | P2 | ~3 d | "Meu mês" no cockpit: dia e hora de pico, temas, custo por bot, 2 sugestões; 1/3/6/12 meses; só contadores do rastro |
| 47.8 | P2 | ~8 d | Perguntar aos dados: `dados.perguntar` sobre SQLite/Postgres/CSV vira SQL só de leitura, mostra a consulta e gera um painel como artefato (42.14) |
| 47.9 | P2 | ~5 d | Artefato instalável como app (janela própria pelo Tauri, ícone, permissões pedidas uma a uma, aproveita o manifesto de mods da 41.1) |
| 47.10 | P2 | ~1 d | Comandos curtos `/enviar` (PR até o merge, com prazo de vigia, padrão 7 dias), `/vigiar` (só vigia PR aberto) e `/conselheiro <modelo>` sobre 37.1 e 37.9 |

Total ~23 dias. Deixados de fora: planilha, quadro branco e reuniões no Meet (10-25 dias cada, longe do foco), ferramentas de mídia/marketing.

## Depois da aprovação (2026-12-10)
- **47.11 planilha própria completa** — pedida pelo Victor. Base: IronCalc (motor de planilha em Rust, MIT/Apache-2.0, lê e grava `.xlsx`, roda em wasm). ~12 dias, P2. Detalhes no PLANO-100.
- Quadro branco: dispensado pelo Victor.
- Reuniões: viram outra frente (reuniões próprias, com base no crossdesk), fora desta análise.
