## ai-openshell/openshell (238e7ad, Rust, Apache-2.0)
**O que é:** OpenShell (NVIDIA): runtime seguro para agentes com sandbox no kernel (Landlock/seccomp), proxy de rede com política L4/L7, gateway de controle e troca de credenciais na saída. Já tinha triagem no catálogo (03/12); agora lido no código atual.
**Como funciona:**
- `crates/openshell-supervisor-network/` + `crates/openshell-policy-*`: toda conexão avaliada por política (Cedar) antes de sair; L7 com método+caminho e `deny_rules`.
- `crates/openshell-core/src/proposals.rs` + `openshell-prover`: mudança de política passa por verificação formal antes de valer.
- `crates/openshell-credential-issuer/` + `openshell-driver-vault`: credencial nunca chega ao agente; o supervisor injeta e renova (ex. GitHub App) por endpoint.
**Ideias novas para o zylos:**
- Verificação formal de mudança de política antes de aplicar — novo; estende 32.8.
- `deny_rules` por cima de permissões amplas — estende 28.7.
- Auditoria OCSF ligando cada decisão à versão da política — estende 14.5/16.8.
- Aviso quando uma credencial passaria por tráfego não inspecionado — estende 14.3.
**Veredito:** garimpar (forte; Rust, mesma linguagem do zylos).
