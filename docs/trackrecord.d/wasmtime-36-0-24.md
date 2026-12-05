### 2026-12-05 — Segurança: wasmtime 36.0.23 → 36.0.24 (RUSTSEC-2026-0633, 0634, 0637)

- ✅ wasmtime, wasmtime-wasi, cranelift e dependências da mesma família sobem para 36.0.24 / 0.123.24
  (correção na mesma série 36.x, sem mudança de API; nenhum código precisou mudar).
- ✅ `cargo deny check`: advisories ok, bans ok, licenses ok, sources ok (antes falhava em todos os PRs).
- ✅ `cargo test -p zylos-sandbox`: 72 testes ok; `cargo check -p zylos-assimilator --features wasm` ok.
- ✅ Quarentena de 72 h (F35.11): exceção com motivo em `quarentena.toml` para as 37 crates 36.0.24/0.123.24, aprovada pelo Victor em 2026-12-05 (correção de segurança não pode esperar). Apagar as entradas depois de 2026-12-07 20:06 UTC.
