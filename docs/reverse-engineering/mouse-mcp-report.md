# Relatório de engenharia reversa por leitura: SonicloudTech/mouse-mcp
> Gerado por agente-analisador-espectro (método espectro + GhostCLI), só lendo o clone local raso em 02/12/2026. Nenhum código do repo foi executado.
> Caminhos relativos à raiz do clone. "O README diz" = texto do autor; "o código faz" = lido no fonte. [NÃO-VERIFICADO] = não conferido no código.

## 1. Identificação

| Campo | Valor |
|---|---|
| Repo | SonicloudTech/mouse-mcp |
| Commit | 279feeb486c40b6fa0fbfc1b816637f0a427c901 (2026-10-31) |
| Licença | MIT (`LICENSE:1`) |
| Linguagens | TypeScript (58), JavaScript/MJS (53+2), C++ (14), C/C++ headers (11+3), Python (3), C# (3), Rust (2) |
| Arquivos versionados | 193 |

O repositório **não é trivial**: contém 193 arquivos com servidor MCP completo, daemon compartilhado, host nativo C++, plugin ABI, sistema de voz com ASR plugável, testes unitários e laboratório de aceitação. A rodada esperava "MCP para mouse USB de hardware próprio; rodada disse fora do escopo". O código **confirma** a expectativa: é um servidor MCP que controla exclusivamente o hardware uMouse da Sonicloud via SDK proprietário, com injeção HID por firmware (`include/umouse_sdk.h:312-340`). Não funciona com mouses genéricos.

## 2. Propósito e público

Servidor Model Context Protocol (MCP) que dá a agentes de IA controle sobre um mouse físico real (hardware uMouse) via USB/BLE, incluindo movimentação, cliques, rolagem, arrasto e ditado por voz. O público são desenvolvedores integrando agentes MCP (ZCode, Claude Desktop, Cursor) que precisam de interação física com o desktop Windows x64 através de hardware dedicado. O README diz que exige "compatible uMouse hardware and firmware" (`README.md:13`); o código confirma que sem o dispositivo, as ferramentas de injeção ficam indisponíveis (`mcp/src/shared/daemon.ts:262`).

## 3. Arquitetura e stack

Arquitetura em duas camadas principais:

1. **Modo legado (stdio)**: Node.js → Koffi (FFI) → DLL do SDK → USB/BLE. Ponto de entrada `mcp/dist/index.js` (`package.json:6`).
2. **Modo shared-v2**: Daemon HTTP/Pipe compartilhado (`mcp/src/shared/daemon-main.ts:23-45`) → Host nativo C++ (`mcp/sdk-host/src/main.cpp:255-300`) → Plugin ABI (`mcp/sdk-host/include/umcp_plugin.h:32-46`) → SDK C → Hardware.

Stack: TypeScript/Node.js 22+, C++17 (host nativo), Zod para validação de esquemas (`package.json:31`), MCP SDK `@modelcontextprotocol/sdk ^1.12.0` (`package.json:27`), Koffi para FFI legado (`package.json:29`). Plataforma exclusiva: Windows x64 (`README.md:8`, uso de `GetAsyncKeyState`, `CreateJobObjectW`, `SPI_GETMOUSE` no código C++).

## 4. Funcionalidades principais

### 4.1 Servidor MCP stdio (legado)
Onde: `mcp/src/index.ts:17-90`. Carrega configuração, tenta tomar posse do SDK matando processos antigos se habilitado (`mcp/src/index.ts:28-38`), cria ponte SDK (`mcp/src/index.ts:40`), registra ferramentas e conecta transporte stdio (`mcp/src/index.ts:74-80`). Falha no SDK não mata o processo; erro fica visível via `umouse_status` (`mcp/src/index.ts:44-47`).

### 4.2 Registro de ferramentas e instruções ao modelo
Onde: `mcp/src/server.ts:14-77`. Cria `McpServer` com instruções detalhadas em chinês orientando o agente a chamar `umouse_status` → `umouse_get_capabilities` → `umouse_list_devices` antes de qualquer ação (`mcp/src/server.ts:19-51`). Ferramentas são divididas em sempre-visíveis e gateadas por capacidade (`mcp/src/server.ts:54-57`).

### 4.3 Daemon compartilhado (shared-v2)
Onde: `mcp/src/shared/daemon.ts:45-450`. Classe `SharedDaemon` escuta HTTP na porta configurada (padrão 47192) e Named Pipe autenticado. Autentica clientes via Bearer token comparado em tempo constante com SHA-256 (`mcp/src/shared/daemon.ts:173-177`). Rejeita requisições com header Origin para bloquear navegadores (`mcp/src/shared/daemon.ts:367`). Gerencia ciclo de vida ocioso: sem conexões, recolhe o worker; persistindo vazio, encerra a si mesmo (`mcp/src/shared/daemon.ts:111-130`).

### 4.4 Controle exclusivo de tarefa
Onde: `mcp/src/shared/control-session.ts:5-36`. Classe `ControlSession` implementa exclusividade: apenas uma tarefa pode dirigir o mouse/teclado por vez (`mcp/src/shared/control-session.ts:4`). `begin` adquire lease via `ResourceArbiter`; falha se outro owner detém o controle (`mcp/src/shared/control-session.ts:8-16`). `require` valida token UUID antes de cada ação (`mcp/src/shared/control-session.ts:22-27`).

### 4.5 Injeção de ações de mouse (hardware)
Onde: `mcp/src/shared/input-manager.ts:89-97` (orquestação TS) e `mcp/sdk-host/src/hardware_action.hpp:80-408` (execução C++). A função `hardwareAction` implementa loop de posicionamento fechado: lê cursor via `GetCursorPos`, calcula delta usando curva balística adaptativa de 11 buckets (`mcp/sdk-host/src/hardware_action.hpp:35-38`), envia frame via `um_inject_mouse`, espera feedback. Tolerância standard ≤4px, high ≤1px (`mcp/sdk-host/src/hardware_action.hpp:204`). Verifica integridade de botão via contadores de borda Raw Input (`mcp/sdk-host/src/hardware_action.hpp:103-132`). Retorna `effectConfirmed: false` sempre (`mcp/sdk-host/src/hardware_action.hpp:393`).

### 4.6 Curva balística adaptativa
Onde: `mcp/sdk-host/src/hardware_action.hpp:26-75`. Semente inicial lida das configurações de ponteiro do Windows (`mcp/sdk-host/src/umouse_plugin.cpp:243-250`). Aprendizado online frame a frame com mistura adaptativa limitada a [0.125, 10.0] (`mcp/sdk-host/src/hardware_action.hpp:290-294`). Decaimento para semente após 60s de inatividade (`mcp/sdk-host/src/hardware_action.hpp:211`).

### 4.7 Ditado por voz e ASR plugável
Onde: `mcp/src/asr-service.ts:42-52` define interface `StreamingAsrProvider` (begin/writePcm/finishInput/cancel). Implementações: batch WAV (`mcp/src/asr-service.ts:97-153`), Sinicloud streaming WebSocket (`mcp/src/sinicloud-asr.ts:126-344`), windows-speech, whisper-cpp, http (`README.md:106-112`). Coordenador de sessão em `mcp/src/voice-session.ts:120-450` gerencia máquina de estados de voz com destinos `agent-reply` ou `cursor-dictation`.

### 4.8 Gate de capacidades
Onde: `mcp/src/capability-gate.ts:34-83`. Classe `CapabilityGate` verifica antes de cada escrita se o dispositivo suporta `mouse_control` ou `keyboard_control`. Retorna códigos de erro explícitos: `capability_unknown`, `capability_unsupported`, `device_offline`, `device_generation_changed` (`mcp/src/capability-gate.ts:42-74`).

### 4.9 Host nativo C++ e ABI de plugin
Onde: `mcp/sdk-host/src/main.cpp:175-253` (`hostMain`) carrega manifest, valida hashes SHA-256 dos plugins (`mcp/sdk-host/src/main.cpp:100`), cria Job Object para suicídio se pai morrer (`mcp/sdk-host/src/main.cpp:179-184`), watchdog monitora processo pai (`mcp/sdk-host/src/main.cpp:183-184`). ABI estável em `mcp/sdk-host/include/umcp_plugin.h:32-46` (create/call/stop/destroy).

### 4.10 SDK C (uMouse)
Onde: `include/umouse_sdk.h:68-348`. API pura C para init/close/config/callbacks. Injeção via `um_inject_mouse` (flag 0xF0) e `um_inject_keyboard` (flag 0xF1) enviando frames HID de 12 bytes pelo firmware (`include/umouse_sdk.h:312-340`). Suporta múltiplos dispositivos (até 8) com identificação por SN.

### 4.11 Takeover de processos legados
Onde: `mcp/src/takeover.ts:125-150`. Enumera processos Node, filtra por linha de comando apontando para `mcp/dist/index.js` (`mcp/src/takeover.ts:21-40`), verifica identidade do pacote via `package.json` (`mcp/src/takeover.ts:86-95`), termina apenas os estritamente mais antigos (`mcp/src/takeover.ts:56-61`). No Windows usa PowerShell Get-CimInstance (`mcp/src/takeover.ts:65-76`).

### 4.12 Laboratório de aceitação
Onde: `mcp/acceptance/run-matrix.mjs:1-211`. Abre Edge, carrega página lab, executa 32+ casos de teste (hover, click left/right/middle, double, scroll, drag, precision bullseye) verificando eventos DOM reais contra recibos MCP (`mcp/acceptance/run-matrix.mjs:110-191`).

## 5. Modelo de extensão / integrações / APIs expostas

**API MCP (ferramentas)**: `umouse_status`, `umouse_list_devices`, `umouse_input_status`, `umouse_control`, `umouse_mouse_action`, `umouse_input_sequence`, `umouse_voice_start/wait/finish/cancel/status` (`mcp/src/shared/daemon.ts:245-331`). Validação via Zod (`mcp/src/hardware-contract.ts:84-92`).

**Plugin ABI C**: `umcp_plugin_v1` permite carregar plugins dinâmicos no host nativo (`mcp/sdk-host/include/umcp_plugin.h:32-46`). Plugins são validados por hash SHA-256 antes do load (`mcp/sdk-host/src/main.cpp:100-101`).

**ASR Provider Factory**: Interface TypeScript `AsrProviderFactory` (`mcp/src/asr-service.ts:52`) permite adicionar novos motores de reconhecimento trocando uma função fábrica.

**Admin HTTP**: Endpoint `/admin` aceita operações `status`, `quiesce`, `shutdown`, `resume`, `reload-clients` (`mcp/src/shared/daemon.ts:374-419`). Exige permissão `admin` e método POST.

**Pipe Auth v2**: Handshake HMAC-SHA256 com nonces para conectar ao daemon via Named Pipe (`mcp/src/shared/pipe-auth.ts:12-17`).

## 6. Estado, persistência, memória

Persistência em arquivo system para diagnóstico e recuperação:
- `input-uncertain.json`: journal de incerteza de input com esquema v2, escrito atomicamente via tmp+rename (`mcp/src/shared/input-manager.ts:136-147`).
- `native-input-quarantine.json`: quarentena diagnóstica do plugin C++ (`mcp/sdk-host/src/input_quarantine.hpp:19-35`).
- `sdk-running.json`: marcador de execução para detectar crashes anteriores (`mcp/sdk-host/src/umouse_plugin.cpp:128-150`).
- `delivery/`: ledger de entrega de texto digitado (`mcp/src/shared/native-runtime.ts:54`).
- Memória de posicionamento por dispositivo mantida em `std::map<string, PositioningMemory>` no plugin C++ (`mcp/sdk-host/src/umouse_plugin.cpp:61`), persistida entre ações mas não em disco.
- Estado de sessão MCP mantido em memória (`ClientRegistry`, `Map<connectionId, Connection>` em `mcp/src/shared/daemon.ts:46-51`).

## 7. Segurança

Pontos fortes lidos no código:
- Tokens comparados em tempo constante via `timingSafeEqual` (`mcp/src/shared/daemon.ts:176`).
- Nonce de 64 hex chars para pipe auth, verificado com `timingSafeEqual` (`mcp/src/shared/pipe-auth.ts:15-17`).
- Header Origin rejeitado para impedir acesso de navegador (`mcp/src/shared/daemon.ts:367`).
- Hash SHA-256 obrigatório para carregar plugins nativos (`mcp/sdk-host/src/main.cpp:100`).
- Job Object garante que host nativo morre se o pai morrer (`mcp/sdk-host/src/main.cpp:179-184`).
- Peer verification via TCP table para confirmar SID do Windows (`mcp/sdk-host/src/main.cpp:267-285`).
- `effectConfirmed` hardcoded `false`: sucesso de transporte não implica efeito na aplicação (`mcp/sdk-host/src/hardware_action.hpp:393`).
- Credenciais ASR lidas por sessão, nunca logadas (`mcp/src/sinicloud-asr.ts:23-26`).
- Recovery exige flag `--hardware-reset-confirmed` (`mcp/sdk-host/src/main.cpp:258-266`).

Riscos:
- O daemon escuta em porta TCP local (47192). Embora restrinja a 127.0.0.1 e exija Bearer, qualquer processo local pode tentar conexão.
- Injeção HID é hardware-level: contorna proteções de software do SO. O código confia que o agente LLM não fará ações maliciosas.
- Takeover de processos usa SIGKILL/SIGTERM baseado em parsing de linha de comando (`mcp/src/takeover.ts:98-123`).

## 8. Build, testes, CI

Build: `tsc -p tsconfig.json` (`package.json:11`). Host nativo via PowerShell script (`package.json:11`).
Testes: `node --test` rodando 10+ arquivos `.test.mjs` (`package.json:12`). Testes de shared-v2 separados (`package.json:21`). Testes nativos exigem Windows e binário compilado (`mcp/test/native-host.test.mjs:17`).
Aceitação: `run-matrix.mjs` automatiza 32+ casos contra Edge real (`mcp/acceptance/run-matrix.mjs:1-211`).
CI: pasta `.github` existe (1 arquivo no digest), mas conteúdo não fornecido na evidência [NÃO-VERIFICADO].

## 9. Pontos de atenção e riscos

- **Licença**: MIT (`LICENSE:1-12`). Permite cópia/modificação. Porém, o README avisa que "native SDK binaries have separate terms" (`README.md:13`). O SDK C (`include/umouse_sdk.h`) e os binários DLL não têm licença clara no clone [NÃO-VERIFICADO].
- **Exclusividade Windows**: Uso pesado de Win32 API (GetAsyncKeyState, CreateJobObjectW, SPI_GETMOUSE, Named Pipes `\\.\pipe\`, PowerShell CIM). Portar para POSIX exigiria reescrita total do host nativo.
- **Dependência de hardware proprietário**: Sem o uMouse físico, o servidor é inútil para injeção. SDK requer VID/PID específicos (padrão 0xABC9/0xCA89, `include/umouse_sdk.h:135-136`).
- **Complexidade extrema**: 193 arquivos, curvas balísticas adaptativas, máquinas de estado de voz com 15+ estados, journals atômicos de quarentena. Superengenharia para um problema de nicho.
- **Risco de segurança física**: O agente LLM ganha controle real do mouse. Um prompt injection poderia mover o cursor e clicar em qualquer lugar da tela do usuário.

## 10. Escopo da leitura

Lido integralmente: `LICENSE`, `README.md`, `package.json`, `mcp/src/index.ts`, `mcp/src/server.ts`, `mcp/src/shared/daemon-main.ts`, `mcp/src/shared/daemon.ts`, `mcp/src/shared/control-session.ts`, `mcp/src/shared/input-manager.ts`, `mcp/src/shared/native-client.ts`, `mcp/src/shared/native-runtime.ts`, `mcp/src/shared/socket-transport.ts`, `mcp/src/shared/resource-arbiter.ts`, `mcp/src/shared/pipe-auth.ts`, `mcp/src/sdk-bridge.ts`, `mcp/src/hardware-contract.ts`, `mcp/src/takeover.ts`, `mcp/src/capability-gate.ts`, `mcp/src/action-context.ts`, `mcp/src/asr-service.ts`, `mcp/src/voice-session.ts`, `mcp/src/sinicloud-asr.ts`, `mcp/sdk-host/src/main.cpp`, `mcp/sdk-host/src/umouse_plugin.cpp`, `mcp/sdk-host/src/hardware_action.hpp`, `mcp/sdk-host/src/input_quarantine.hpp`, `mcp/sdk-host/src/window_guard.hpp`, `mcp/sdk-host/src/button_feedback.hpp`, `mcp/sdk-host/include/umcp_plugin.h`, `include/umouse_sdk.h`, `mcp/test/native-host.test.mjs`, `mcp/test/shared-lifecycle.test.mjs`, `mcp/acceptance/run-matrix.mjs`.
Fora do escopo (não fornecidos/não lidos): demais 160+ arquivos (outros testes, scripts MJS, headers auxiliares C++, arquivos .rs, .py, .cs, .ps1, .github/*, doc/*, mcpb/*).

## 11. Para o zylos-next (F34): o que construir, como (em Rust) e por quê; o que o zylos já tem na área; veredito final

A rodada esperava "MCP para mouse USB de hardware próprio" e classificou como "fora do escopo". O código confirma: é um projeto altamente especializado para vender hardware Sonicloud, acoplado a Windows, com SDK proprietária e dependência física. Não há mecanismo reutilizável para o zylos.

**O que o zylos já tem na área:**
- `crates/zylos-computer-view`: gerenciamento de sessões de visualização remota de desktop com controle humano.
- `crates/zylos-browser-takeover`: proxy CDP WebSocket com auditoria e handoff agente→humano.
- `crates/zylos-ferramentas`: contrato de ferramentas com Perfil/Efeito e política de aprovação.
- `crates/zylos-approval`: gates HITL para ações externas.
- `crates/zylos-agent-shield`: camada de segurança com filtragem de conteúdo.
- Buscas por `ControlSession`, `ResourceArbiter`, `HardwareContract`, `NativeBridge`, `PipeAuth` retornaram SEM OCORRÊNCIAS no zylos.

**O que construir (se houvesse necessidade):** Nada. O conceito de "lease exclusivo de recurso físico" (`mcp/src/shared/resource-arbiter.ts:5-17`) já é coberto filosoficamente pelo `zylos-approval` e pelo arbiter interno do `zylos-agente`. A curva balística adaptativa e o journal de quarentena de input são específicos demais para hardware HID proprietário.

Se o zylos precisasse de controle de desktop real (não browser), usaria o `zylos-computer-view` existente combinado com protocolos padrão (VNC/RDP/Wayland), não injeção HID via firmware proprietário.

**Veredito final em uma linha:** FORA DO ESCOPO: hardware proprietário Windows-only com SDK fechada; nenhuma arquitetura reutilizável para o zylos, que já cobre controle de agente via computer-view e approval gates.

## 12. Verificação das âncoras

Checagem mecânica no clone e no zylos (arquivo existe, linha existe, símbolo citado na frase aparece a até 3 linhas da âncora), sem executar código.

| Medida | Valor |
|---|---|
| Âncoras no relatório | 92 |
| Corretas de primeira | 91 |
| Caminho completado (sufixo único no clone) | 0 |
| Realocadas para a linha real do símbolo | 1 |
| Rebaixadas para [NÃO-VERIFICADO] | 0 |
| Problemas restantes após o conserto | 0 |
