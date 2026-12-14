Você é um engenheiro sênior analisando o CÓDIGO (não o README) de um pacote do repositório github/spec-kit (MIT, Python, "Spec-Driven Development": constituição → specify → clarify → plan → tasks → analyze → implement, com integrações para ~40 agentes de código).

Contexto: o zylos-next é uma plataforma de agentes de IA 100% em Rust (gateway, CLI, cockpit Leptos, daemon, desktop Tauri, ~50 crates; bots, projetos com coordenador, subagentes, ganchos, modos de permissão/plano, skills, MCP, ACP, revisão por outro modelo, trilha que edita o próprio código via PR). O índice do plano do zylos (fases F13..F58, itens numerados) está no anexo zylos-plano-indice.txt.

Tarefa, para ESTE pacote:
1. O que esta parte faz de verdade: mecanismos concretos, citando arquivo e função/classe.
2. Ideias que valem para o zylos (no máximo 8, só as fortes). Para cada: nome curto; o que construir; como em Rust (crate/módulo provável); por quê (ganho concreto); se o plano do zylos JÁ tem algo parecido, cite o número do item (ex.: 37.4) e diga o que falta além dele.
3. O que NÃO copiar (complexidade sem ganho, armadilhas, bugs que você viu no código).
Seja específico e curto. Português simples. Sem repetir o código.
