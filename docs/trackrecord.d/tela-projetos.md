### 2026-12-26 — F31: consertos da tela de projetos depois do teste no PC (31.10, 31.12 e 31.13)

- 🟡 **31.12** Defeito 222: `projeto.listar_conversas` não entrega mais as arquivadas ao coordenador, a não ser que ele peça só elas (`apps/zylos-gateway/src/coordenador.rs`). aceite: repetir no PC com o coordenador real.
- 🟡 **31.13** Defeito 223: sem modelo padrão, o formulário avisa antes de criar e o chat diz o que falta e onde escolher, no lugar de "HTTP 422" (`apps/zylos-cockpit/src/components/projeto_novo.rs`, `apps/zylos-gateway/src/coordenador.rs`). aceite: repetir no PC sem modelo padrão.
- 🟡 **31.10** Defeito 224: a biblioteca aceita nomes com espaço e acento e diz quantos arquivos ficam de fora por causa do nome (`crates/zylos-empresa/src/projeto.rs`, `apps/zylos-cockpit/src/components/projeto_biblioteca.rs`). aceite: repetir no PC com os arquivos que não apareciam.

O coordenador também passa a ler os retornos que já marcou, para uma segunda tentativa não marcar o mesmo de novo. A causa dos dois retornos quase iguais vistos no teste não foi confirmada.

Evidência: testes de `zylos-empresa` e `zylos-gateway` (internos, `coordenador`, `projeto_novo`, `projetos_api`), com um teste novo para cada defeito, e o teste de navegador. Procedimento: `playbooks/pop-projeto-tela.md`.
