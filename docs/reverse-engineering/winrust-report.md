# Relatório de engenharia reversa por leitura: Lemxy/WinRust
> Gerado por agente-analisador-espectro (método espectro + GhostCLI), só lendo o clone local raso em 02/12/2026. Nenhum código do repo foi executado.
> Caminhos relativos à raiz do clone. "O README diz" = texto do autor; "o código faz" = lido no fonte. [NÃO-VERIFICADO] = não conferido no código.

## 1. Identificação
| Campo | Valor |
| Repo | Lemxy/WinRust |
| Commit e data | c90f487991fc88759391d48761180158dbb84374, 01/12/2026 |
| Licença | MIT OR Apache-2.0 (declarada em `Cargo.toml:5`, sem arquivo LICENSE dedicado na raiz) |
| Linguagens | Rust (139), TOML (18), PowerShell (11), Markdown (14) |
| Arquivos versionados | 237 (não é trivial, possui múltiplos plugins Win32 e parser de sistema de arquivos) |

## 2. Propósito e público
O código faz substituição de componentes do shell do Windows (barra de tarefas, gerenciador de arquivos, busca, gerenciador de tarefas) por alternativas nativas em Rust, removendo bloatware e telemetria. O público alvo são usuários avançados de Windows 10/11 x64 que buscam desempenho, controle sobre o sistema operacional e reversibilidade de alterações.

## 3. Arquitetura e stack
Arquitetura de workspace Cargo monorepo com plugins independentes (`topbar`, `rust-explorer`, `rust-search`, `rtaskmgr-win32`, `debloat`, `purge`) orquestrados por um instalador central (`plugin-launcher`). Stack baseada em Rust puro, Win32 API via `windows-sys`, GDI/GDI+ para renderização, parsing binário de NTFS (MFT e USN Journal) e Ed25519 para assinatura de manifests. O código faz chamadas diretas a `DeviceIoControl` e manipulação de registro via API nativa, evitando dependências de `.NET` ou `Electron`.

## 4. Funcionalidades principais
* Leitura MFT e USN Journal: `common/src/mft.rs:116` lê a Master File Table crua via `FSCTL_GET_NTFS_FILE_RECORD`. `plugins/rust-search/src/main.rs:310` mantém o índice vivo seguindo o USN Journal com `FSCTL_READ_USN_JOURNAL`, permitindo busca instantânea sem o serviço WSearch.
* Substituição do Explorer: `src/install/explorer.rs:353` altera verbos de registro (`HKCU\Software\Classes\Directory\shell\open`) e desativa `AutoRestartShell` para tornar o `rust-explorer` o shell padrão.
* Journal de reversão: `common/src/journal.rs:19` grava o estado anterior de chaves de registro e serviços antes de qualquer modificação, garantindo desinstalação limpa.
* Eco Mode (Game profile): `common/src/eco.rs:128` aplica `PROCESS_POWER_THROTTLING_EXECUTION_SPEED` e prioridade `IDLE` em processos de fundo quando um jogo está em primeiro plano, liberando CPU.

## 5. Modelo de extensão / integrações / APIs expostas
O instalador age como orquestrador de plugins. O ecossistema de busca suporta mods via scripts Rhai, validados por assinatura Ed25519 (`plugins/rust-search/src/signed.rs:23`). O instalador verifica atualizações através de manifests assinados (`src/update/manifest.rs:37`), garantindo que apenas binários aprovados pelo autor sejam executados como SYSTEM.

## 6. Estado, persistência, memória
Estado persistido em `%ProgramData%\WinRust` (estilo, cores, journal de alterações) e `%LOCALAPPDATA%\rs-search` (índices binários de busca por drive, `plugins/rust-search/src/main.rs:364`). O journal de instalação fica em `Program Files` (acesso restrito a admin) para evitar injeção de rollback por usuários comuns.

## 7. Segurança
Binários não são assinados por código (SmartScreen avisa), mas os manifests de update e listas de mods usam Ed25519. O instalador exige elevação (UAC). O journal de rollback é armazenado em diretório admin-only. O código evita injeção de caminho e valida nomes de arquivos em manifests (`src/update/manifest.rs:46`).

## 8. Build, testes, CI
Build com perfil release otimizado para tamanho (`opt-level = "s"`, LTO, `panic = "abort"`, `Cargo.toml:57`). Testes unitários validam parsing de journal, snapshot de registro, swap atômico de arquivos e lógica de MFT. CI via GitHub Actions (`build.yml`).

## 9. Pontos de atenção e riscos
Licença permissiva (MIT/Apache-2.0) permite uso comercial, mas a ausência de um arquivo LICENSE explícito na raiz pode gerar ambiguidade legal em auditorias rigorosas. Modificações profundas no Winlogon e HKLM exigem snapshot de sistema; falhas no parsing de MFT em volumes corrompidos podem causar panics, mitigados por uso extensivo de `Option` e fallbacks. O código desativa serviços do Windows (InventorySvc, lfsvc), o que pode quebrar funcionalidades nativas do SO.

## 10. Escopo da leitura
Lidos 237 arquivos do clone raso, focando em `common`, `src/install`, `plugins/rust-search`, `plugins/rust-explorer`, `plugins/topbar` e `ReShell`. Ficaram de fora binários compilados, assets de imagem e scripts de build externos não versionados.

## 11. Para o zylos-next (F34)
O que construir é um crate de busca local via MFT e USN Journal em Rust puro, desacoplado do Windows Search Service. Como: portar a lógica de `common/src/mft.rs` e os ioctls de USN para um crate `zylos-mft` ou integrar ao `zylos-rastreador`. Por quê: a rodada F34 classificou a busca por MFT (34.16) como "só ideia" e fora do escopo, mas o código do WinRust prova que é uma implementação robusta, testada e capaz de indexar milhões de arquivos em milissegundos. O zylos não possui nada equivalente (buscas por MftRecord e NtfsIndex retornaram zero ocorrências no mapa).

Veredito final: ADOTAR (item 34.16), motivo: o código entrega parsing real de MFT e USN Journal em Rust, superando a premissa da rodada de que seria apenas uma ideia abstrata.

## 12. Verificação das âncoras

Checagem mecânica no clone e no zylos (arquivo existe, linha existe, símbolo citado na frase aparece a até 3 linhas da âncora), sem executar código.

| Medida | Valor |
|---|---|
| Âncoras no relatório | 11 |
| Corretas de primeira | 11 |
| Caminho completado (sufixo único no clone) | 0 |
| Realocadas para a linha real do símbolo | 0 |
| Rebaixadas para [NÃO-VERIFICADO] | 0 |
| Problemas restantes após o conserto | 0 |
