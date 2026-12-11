## crmne/zapfast (d22b88e, Rust, MIT)
**O que é:** Cliente WhatsApp nativo em Rust/egui (Linux, macOS, Windows) que entra como dispositivo vinculado via `whatsapp-rust`, sem navegador, sem servidor e sem automação.
**Como funciona:**
- `src/backend/worker.rs` + `src/archive.rs`: runtime tokio por conta, traduz o protocolo em eventos e arquiva em SQLite cifrado (SQLCipher, chave no chaveiro do SO, `src/archive/encryption.rs`).
- `src/ui/` + `src/app.rs`: a interface só emite ações; mídia decodificada no processo (mp4/openh264, OGG/Opus), chamadas de voz/vídeo com cancelamento de eco (`src/call_audio/echo.rs`).
- `src/safety.rs`, `src/backend/worker/link_preview.rs`: valida URLs e anexos; prévia de links com DNS guardado contra SSRF (`GuardedResolver`).
**Ideias novas para o zylos:**
- Caminho oficial de "dispositivo vinculado" em Rust para o WhatsApp pessoal (protocolo multi-device) — relevante para a parte Meta que o Victor deixou para depois do F29; avaliar risco de banimento e termos.
- Arquivo local cifrado (SQLCipher + chave no chaveiro do SO) — estende F16/F18.
- DNS guardado contra SSRF em buscas HTTP de ferramentas — estende 28.7/34.15.
**Veredito:** garimpar (guardar para a fase Meta/WhatsApp).
