# Relatório de engenharia reversa por leitura: gelenmedya/rustyfiles
> Gerado por agente-analisador-espectro (método espectro + GhostCLI), só lendo o clone local raso em 02/12/2026. Nenhum código do repo foi executado.
> Caminhos relativos à raiz do clone. "O README diz" = texto do autor; "o código faz" = lido no fonte. [NÃO-VERIFICADO] = não conferido no código.

## 1. Identificação
| Campo | Valor |
| Repo | gelenmedya/rustyfiles |
| Commit e data | `637866abe62eb069051389a04b764ca45c2ef153` (2026-12-02) |
| Licença | MIT (`LICENSE:1`) |
| Linguagens | Rust (905), JSON (97), Swift (55), Markdown (38), TOML (16), Python (11) |
| Arquivos versionados | 1221 |

O repositório não é trivial. Contém múltiplas crates de domínio, plataforma e aplicação, totalizando 992 arquivos apenas na pasta `crates/`.

## 2. Propósito e público
O README diz: "A file manager that never waits on the disk", focado em Windows e macOS.
O código faz: Implementa um gerenciador de arquivos desktop completo usando o framework de UI `gpui-kit` (`crates/rf-app/src/lib.rs:104`). O público é o usuário avançado de Windows que lida com pastas de 100.000 arquivos ou mais, exigindo que a interface não congele durante listagens, cópias, extrações ou indexações.

## 3. Arquitetura e stack
* **Workspace Cargo:** `Cargo.toml:1` define crates de núcleo (`rf-core`), plataforma (`rf-win`, `rf-mac`), aplicação (`rf-app`) e subsistemas (`rf-archive`, `rf-player`).
* **UI:** `gpui-kit` (`Cargo.toml:25`).
* **Concorrência:** `rayon` (`Cargo.toml:39`), `crossbeam-channel` (`Cargo.toml:34`), `futures` (`Cargo.toml:35`).
* **APIs de SO:** crate `windows` (`Cargo.toml:60`) para Win32/COM, `notify` (`Cargo.toml:36`) para watchers cross-platform.
* **Formatos:** `zip`, `sevenz-rust2`, `tar`, `flate2`, `zstd`, `hadrís-iso` (`Cargo.toml:54`).

## 4. Funcionalidades principais
* **Listagem Assíncrona em Lotes:** `crates/rf-win/src/listing.rs:41` (`list_dir`) usa `FindFirstFileExW` com `FIND_FIRST_EX_LARGE_FETCH` e dispara callbacks `on_batch` para que a UI pinte os primeiros itens imediatamente sem esperar o fim da leitura.
* **Índice de Nomes (MFT/USN):** `crates/rf-win/src/mft.rs:1` lê a Master File Table do NTFS diretamente (parseando boot sector e run lists). `crates/rf-win/src/usn.rs:1` lê o Change Journal (USN) sem direitos de administrador para atualizar o índice (`crates/rf-win/src/indexer.rs:1`) em segundos, evitando varrer o disco.
* **Motor de Cópia Próprio e Shell:** `crates/rf-win/src/fileops.rs:1` usa `IFileOperation` (Shell COM). Se o Shell falha, `crates/rf-win/src/engine_guard.rs:188` (`supervise_with`) isola a chamada COM em thread separada com timeout para evitar congelamento. `crates/rf-win/src/fastcopy.rs:1` implementa cópia multi-threaded com `CopyFile2`, journaling em disco para resumir após crash e limite de velocidade.
* **Teste de Velocidade (Benchmark):** `crates/rf-app/src/bench.rs:1` e `crates/rf-app/src/bench_view.rs:1` medem o tempo de abertura de pastas e motores de cópia contra o Explorer e outros apps. Usa `PrintWindow` em loop para detectar quando a UI do concorrente assentou.
* **Thumbnails sem bloqueio:** `crates/rf-win/src/thumbs.rs:96` (`keep_gdiplus_alive`) mantém o GDI+ inicializado globalmente para evitar deadlocks com handlers de terceiros que chamam `GdiplusStartup` sob o loader lock.
* **Detecção de Stalls na UI:** `crates/rf-app/src/ui_stall.rs:1` cria uma task de background que acorda a cada 10ms; se a thread de UI demorar a responder, o atraso é logado como stall.
* **Extração de Arquivos Segura:** `crates/rf-archive/src/lib.rs:40` previne zip-slip validando caminhos (rejeitando `..`, `C:`) e renomeando colisões automaticamente.

## 5. Modelo de extensão / integrações / APIs expostas
Não expõe API de rede, MCP ou plugins. É um aplicativo desktop fechado.
Integra-se profundamente com o Shell do Windows: injeta DLL no registro para substituir diálogos Open/Save do sistema (`crates/rf-app/src/lib.rs:216` `dialog_registration`), usa Preview Handlers COM (`crates/rf-app/src/preview.rs:40`) e lê `desktop.ini` para ícones de pastas.

## 6. Estado, persistência, memória
* **Configurações:** TOML lido com retry curto para evitar locks de antivírus (`crates/rf-core/src/lib.rs:40` `read_config`).
* **Cache de Thumbnails:** Memória RAM com limite de budget e evicção LRU (`crates/rf-core/src/thumbcache.rs:46` `eviction_victims`).
* **Índices de Busca:** Persistidos em arquivos `.rfidx` (`crates/rf-win/src/indexer.rs:93`).
* **Journal de Cópia:** Arquivo temporário sincronizado em disco antes do primeiro byte ser copiado, permitindo resume (`crates/rf-win/src/fastcopy.rs:14`).

## 7. Segurança
* **Zip-Slip e Bombas:** `crates/rf-archive/src/lib.rs:40` valida caminhos de extração. `Options::max_bytes` (`crates/rf-archive/src/lib.rs:126`) limita a extração em previews para evitar que arquivos compactados maliciosos lotem o disco temporário.
* **Isolação de Processos COM:** `crates/rf-win/src/engine_guard.rs:216` previne que a thread principal seja sequestrada por janelas modais órfãs do Shell do Windows.
* **Privilégios:** Leitura de MFT e USN Journal é feita sem elevação de administrador quando possível (`FSCTL_READ_UNPRIVILEGED_USN_JOURNAL` em `crates/rf-win/src/usn.rs:89`).

## 8. Build, testes, CI
* Testes unitários embutidos nos módulos (ex: `crates/rf-win/src/listing.rs:190`, `crates/rf-core/src/entry.rs:204`).
* Benchmarks internos que geram pastas de 100.000 arquivos (`crates/rf-app/src/bench.rs:161`).
* `.github/` presente (8 arquivos). `.signpath/` (2 arquivos) indica assinatura de código Windows automatizada.

## 9. Pontos de atenção e riscos
* **Licença:** MIT. Permite uso comercial, modificação e fechamento.
* **Fragilidade de APIs Win32:** O código depende de comportamentos não documentados ou edge cases do Windows (USN Journal, parsing de MFT, hacks de GDI+, injeção de DLL em diálogos do sistema). Atualizações do Windows podem quebrar a injeção de DLL (`crates/rf-app/src/lib.rs:216`) ou o parsing de MFT.
* **Portabilidade:** Os parsers de MFT e USN são estritamente NTFS. Portar a performance de indexação para Linux/macOS exigiria implementações completamente diferentes (ext4/btrfs/APFS).

## 10. Escopo da leitura
* **Lido:** `Cargo.toml`, `LICENSE`, `README.md`, `crates/rf-core/src/` (lib, entry, transfer, sort, namefilter, thumbcache), `crates/rf-win/src/` (lib, listing, fileops, fastcopy, indexer, usn, mft, nameindex, search, bench, thumbs, watch, engine_guard), `crates/rf-app/src/` (main, lib, folder_view, background, bench, bench_view, preview, ui_stall), `crates/rf-archive/src/lib.rs`.
* **Fora:** Código Swift (`macos/`), crates de áudio/vídeo (`rf-player`, `rf-jxl`), scripts de build/empacotamento, `vendor/`.

## 11. Para o zylos-next (F34)
* **O que construir:** Um motor de indexação e manipulação de arquivos em massa para agentes, usando leitura direta de MFT/USN (no Windows) ou `find` paralelo com `rayon` (POSIX), e um sistema de cópia com journaling para tarefas longas de ETL em sandboxes.
* **Como (em Rust):** Adaptar os parsers de `crates/rf-win/src/mft.rs` e `crates/rf-win/src/usn.rs` para um crate `zylos-fs-indexer`. Usar `rayon` e `crossbeam-channel` para streaming de resultados sem bloquear o loop do agente.
* **Por quê:** Agentes que precisam buscar ou mover milhões de arquivos em sandboxes (`zylos-sandbox`) ou hosts locais gastam muito tempo e tokens com `ls` ou `find` recursivo.
* **O que o zylos já tem:** `zylos-ferramentas` (ferramentas básicas), `zylos-sandbox` (isolamento), `zylos-rag` (usa `rayon` em `crates/zylos-rag/src/embeddings_onnx.rs:626`). Não há indexer de MFT/USN (busca por `USN_JOURNAL` e `MFT_ENUM` no zylos deu 0 ocorrências).
* **Veredito final:** SÓ IDEIA (34.13): o app é GUI standalone em GPUI, mas a evicção LRU de thumbnails (`crates/rf-core/src/thumbcache.rs:46`) e o controle de memória do índice MFT (`crates/rf-win/src/mft.rs:423`) inspiram a gestão de RAM e hibernação de caches massivos em agentes, enquanto o journaling de cópia inspira a resiliência de turno (34.10).

## 12. Verificação das âncoras

Checagem mecânica no clone e no zylos (arquivo existe, linha existe, símbolo citado na frase aparece a até 3 linhas da âncora), sem executar código.

| Medida | Valor |
|---|---|
| Âncoras no relatório | 39 |
| Corretas de primeira | 38 |
| Caminho completado (sufixo único no clone) | 0 |
| Realocadas para a linha real do símbolo | 1 |
| Rebaixadas para [NÃO-VERIFICADO] | 0 |
| Problemas restantes após o conserto | 0 |
