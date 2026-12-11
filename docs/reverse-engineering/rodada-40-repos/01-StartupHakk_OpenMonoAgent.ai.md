## StartupHakk/OpenMonoAgent.ai (commit 82104c5, 2026-12-10; C#/.NET 10 + shell/Python; AGPL-3.0)

**O que é:** Agente de código local-first: CLI .NET 10 com laço agêntico (21 ferramentas, 5 subagentes) servido por llama.cpp em Docker. TUI, extensão VS Code/Cursor via ACP, sandbox Docker e modo "Agent Host" opcional para rodar na máquina real.

**Como funciona por dentro:**
- `src/OpenMono.Cli/Session/ConversationLoop.cs` + `DoomLoopDetector.cs`: laço de até 1.000 iterações com detecção de loop por assinatura de lote de ferramentas (períodos 1–4, args normalizados), escalando aviso → aviso forte → fim do turno.
- `src/OpenMono.Cli/Session/MessageSanitizer.cs`: sanitiza o histórico a cada pedido (repara JSON de tool-call truncado, remove mensagens vazias que dão 400 no llama.cpp, promove tool órfão) sem mudar a sessão.
- `src/OpenMono.Cli/Tools/ArtifactReadGuard.cs`: conta falhas `artifact_not_found` (IDs inventados pelo modelo) entre lotes e encerra o turno com mensagem honesta.
- `src/OpenMono.HostBridge/HostExecOrchestrator.cs` + `HostExecInteraction.cs`: execução na máquina real com política allow/deny/ask, sudo verificado no daemon, detecção de prompts de stdin (senha/confirmação) e pareamento AskUser↔prompt.
- `docker/docker-compose.yml` + `entrypoint.sh`: config só leitura, `host-bridge.json` sombreado por `/dev/null`, logs em tmpfs.

**Ideias que o zylos ainda NÃO tem:**
- Guarda de ID inventado (`ArtifactReadGuard.cs`): complementa 34.18/52.5.
- Fallback de visão (`ModelVision.cs`): por (endpoint, modelo) troca imagens por nota textual em vez de falhar; estende 28.3.
- Pareamento FIFO AskUser↔prompt de stdin (`HostExecSuppressionTracker.cs`): estende 35.3.
- Sanitizador de histórico por pedido (`MessageSanitizer.cs`), histórico imutável.

Já coberto: sandbox Docker (F17), compactação (35.8/44.5), governança de saída (F14).

**Veredito:** garimpar — mecanismos pequenos e portáveis para o laço do zylos.
