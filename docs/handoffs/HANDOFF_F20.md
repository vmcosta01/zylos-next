# HANDOFF F20 — Daemon real (serviço do sistema)

> **Situação em 2026-12-25:** 7 itens no registro: 6 concluídos ✅, 1 com código pronto e sem prova em uso real 🟡.

**Plano:** [PLANO-100](../PLANO-100.md) · **Registro:** [TRACKRECORD](../TRACKRECORD.md)

## 1. Contexto Aprovado

O daemon virou o serviço do sistema que mantém o `zylos-gateway` vivo sem ninguém logado, supervisionando o gateway em vez de reimplementar nada dele. A parte de "agentes como processos" foi removida, porque os agentes já são execuções duráveis dentro do gateway (F4).
O supervisor sobe o `zylos-gateway` como filho (porta preferida 3917, até +50 se ocupada), espera o health, anuncia o endereço em `~/.zylos/gateway.json` e vigia processo e health (3 falhas seguidas = mata e reinicia), com reinício de espera 1/2/4/8/16/30 s, desistindo após 5 quedas em 10 min (situação `falhou`, sai com erro para o gerenciador do SO reiniciar) e zerando a sequência após 5 min estável. A rotação de log é diária, com guarda de 14 dias, e a atualização coordenada faz backup antes de trocar o binário, voltando ao anterior se o novo não subir.

## 2. Artefatos Gerados

| Item | O que ficou pronto | Onde (arquivos citados no registro) |
|---|---|---|
| 20.1 Supervisor | Supervisor que sobe o `zylos-gateway` como filho (porta preferida 3917, até +50 se ocupada), espera o health, anuncia em `~/.zylos/gateway.json` e vigia processo e health (3 falhas seguidas = mata e reinicia), com reinício de espera 1/2/4/8/16/30 s, desistindo após 5 quedas em 10 min (situação `falhou`, sai com erro para o gerenciador do SO reiniciar) e zerando a sequência após 5 min estável | `apps/zylos-daemon/src/supervisor.rs` |
| 20.2 Serviço do Windows | Serviço `zylos` ("Zylos (gateway)") com partida automática atrasada, na conta do usuário (senha pedida sem eco ou por `--senha-da-entrada`) para ler as chaves no Gerenciador de Credenciais, com direito "Fazer logon como serviço" (LSA) e ações de falha: reinicia em 5/10/30 s, zera em 1 dia | `servico_windows.rs` |
| 20.3 systemd e launchd | Unidade systemd de usuário (`~/.config/systemd/user/zylos.service`, `Restart=on-failure`, `ZYLOS_DADOS=%h/.zylos`, aspas e `%`/`$` escapados) + `loginctl enable-linger` para rodar sem ninguém logado; LaunchAgent `dev.zylos.gateway` (`KeepAlive` em falha, `RunAtLoad`, logs em `~/.zylos/logs`) | `servico.rs`, `deploy/systemd`, `deploy/launchd` |
| 20.4 Rotação de log | Log diário em `<dados>/logs/daemon.AAAA-MM-DD.log`, guarda 14 (`dias_de_log` no `daemon.toml`); saída do gateway vai para o mesmo log com o alvo `gateway` | `tracing-appender` |
| 20.5 Remover o que é casca | Rotas `/agents` e `/soar/events` removidas; só `GET /estado`; crate `zylos-soar` (motor antigo e `webhook.rs` sem autenticação, nunca montado) arquivado em `arquivo/crates/` após o #90 trocar o motor por fluxos (ADR-063), saindo do workspace, da lista RESERVADOS de `examples/tests/arquitetura.rs` e da lista de rotas sem identidade | `arquivo/crates/`, `examples/tests/arquitetura.rs` |
| 20.6 Atualização coordenada | Binário novo em `<dados>/atualizacao/zylos-gateway[.exe]` → backup (`POST /sistema/backup`, F18.4) → encerra limpo (F18.7) → guarda o atual como `.anterior` → troca → sobe; se o novo não subir, volta ao anterior e anota em `ultima_atualizacao`. Sem backup não troca (o novo vira `.recusado`) | `supervisor.rs` |
| 20.7 CLI | Comandos `zylos-daemon instalar/remover/iniciar/parar/estado [--json]` e atalho `zylos-cli servico...` (acha o daemon ao lado da CLI, em `ZYLOS_DAEMON_BIN` ou no PATH). A CLI e o desktop usam o `gateway.json` do serviço como endereço padrão quando nada foi dado | `zylos-cli servico` |

## 3. Blockers Conhecidos

- 20.2 Serviço do Windows: falta CI verde no Windows; o script `scripts/e2e-servico-windows.ps1` já existe no job `servico` do CI.
- Aceite da fase: falta confirmar no Windows que, após `zylos-daemon instalar` e reboot, o gateway fica de pé sem login e o desktop conecta nele.

## 4. Próximo Passo Esperado

1. Rodar o job `servico` do CI no Windows até ficar verde e confirmar a instalação, o início, a recuperação do gateway e a remoção do serviço.
2. No Windows, executar `zylos-daemon instalar`, reiniciar o computador e confirmar que o gateway está de pé sem login e que o desktop conecta nele.
3. Registrar o resultado do aceite da fase no registro e atualizar a situação da F20.

## 5. Perguntas Abertas

Nenhuma no registro.
