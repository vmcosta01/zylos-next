### 2026-12-28 — 85.11: conectores prontos e o tipo de cada ação

- 🟡 **85.11** Catálogo de 17 serviços (`crates/zylos-ferramentas/src/presets/conectores.toml`), classificação de toda ação em lê, escreve ou apaga (`crates/zylos-ferramentas/src/conectores.rs`), rotas `/api/v1/conectores` (`apps/zylos-gateway/src/conectores_api.rs`) e a tela em Integrações (`apps/zylos-cockpit/src/components/conectores_painel.rs`). Os 11 arquivos de `crates/zylos-integrations/specs` passam a exigir o tipo da ação.
  - Aceite, com servidor simulado (`apps/zylos-gateway/tests/conectores_api.rs`): os 17 conectam, com login nos 15 que o pedem; nenhuma ação fica sem tipo; a que apaga pede aprovação a cada uso; desconectar tira o serviço e o login.
  - A tela foi conferida no Chrome sem janela, com o gateway de verdade e as respostas de login simuladas: conectar, código, ligado e desconectar, sem erro no console.
  - Mudança em servidor que já existia no `mcp.toml`: ação com nome ou dica de apagar passa a pedir aprovação a cada uso, salvo se `efeitos` disser outra coisa; e `mcp.chamar` recusa essa ação enquanto ela não for ferramenta própria.
  - Falta: login com conta real em todos os 17. Conta Azul ficou fora: só há servidor de terceiros. GitHub e ElevenLabs também: não aceitam o registro automático de login.
