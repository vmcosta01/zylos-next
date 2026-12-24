### 2026-12-24 — F72: não perder, não repetir, não vazar (14 itens)

Ideias do future-agi/omega (Apache-2.0, commit c076780f), sem código copiado.

- 72.1 ✅ `crates/zylos-egress/src/jsonl.rs` e `crates/zylos-pensar/src/escrita_segura.rs`: a pasta também é gravada no disco depois da troca do arquivo; linha cortada numa queda vira a marca `truncada`; anexo incerto para. Usam: livro de evidências, porta do GitHub, rastro de pedidos, diário de recusas, registro de projetos e recibos de saída.
- 72.2 🟡 `crates/zylos-agente/src/lib.rs` (estado Travada): sem conseguir anotar uma ação no mundo externo, a execução para e só a pessoa destrava, pelo servidor, terminal, Telegram, Discord ou WhatsApp. aceite: destravar uma execução de verdade no PC.
- 72.3 🟡 `crates/zylos-egress/src/redator_fluxo.rs` e `apps/zylos-gateway/src/filtro_eventos.rs`: segredo do cofre partido em vários pedaços não sai no fluxo de eventos nem nos canais. aceite: conversa com modelo real e segredo de teste no cofre.
- 72.4 ✅ `crates/zylos-agente/src/selo_aprovacao.rs`: o sha256 dos argumentos mostrados à pessoa é conferido antes de executar; diferente, nega.
- 72.5 🟡 `crates/zylos-agente/src/duravel.rs`: cada execução tem um dono, conferido a cada gravação; ao reabrir, o plano de volta sai só do diário e não repete a mesma recuperação. aceite: fechar o servidor no meio de uma execução real no PC e reabrir.
- 72.6 ✅ `crates/zylos-agente/src/recibos.rs` e `crates/zylos-egress/src/recibo.rs`: forma canônica única, recusa quebra de linha e NUL, comparação em tempo constante e começo de cadeia fixo. Recibos antigos continuam válidos.
- 72.7 🟡 `crates/zylos-memory-system/src/lapides.rs`: o que a limpeza automática apaga pode voltar; o que a pessoa manda esquecer some com as cópias. aceite: a limpeza automática ainda não é iniciada por nenhum app.
- 72.8 🟡 `crates/zylos-ferramentas/src/pastas_protegidas.rs`: impressão digital das pastas de `ZYLOS_PASTAS_PROTEGIDAS` antes e depois de cada ação na tela, com o que mudou no resultado. aceite: controle do computador real no PC.
- 72.9 ✅ `crates/zylos-memory-system/src/tempo.rs`: o que era visível numa data, com o texto da época, sem apagar nada.
- 72.10 🟡 `crates/zylos-egress/src/proxy_saida.rs`: o nome é resolvido uma vez, endereço interno é recusado e a conexão vai para o endereço conferido; cada redirecionamento é julgado. aceite: navegação real no PC.
- 72.11 🟡 `crates/zylos-egress/src/abrir_seguro.rs`: leitura que recusa atalho no arquivo, com teto de tamanho e conferência de identidade; usada em `arquivos.ler`. aceite: conferir com atalho real no Windows.
- 72.12 ✅ `crates/zylos-egress/src/ambiente_filho.rs`: variáveis que injetam código saem do ambiente dos programas filhos (MCP, ganchos, LSP, programador).
- 72.13 🟡 `crates/zylos-egress/src/programa_fixo.rs`: git e Docker/Podman conferidos por caminho e sha256 antes de cada chamada. aceite: rodar com o git e o Docker do PC.
- 72.14 ✅ `apps/zylos-gateway/src/execucoes_api.rs`, `canais_nativos.rs` e `canais_api.rs`: resposta a um pedido que já passou é recusada, inclusive em botão antigo do Discord e do WhatsApp.
