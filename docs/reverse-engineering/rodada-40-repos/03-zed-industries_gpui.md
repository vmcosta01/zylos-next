## zed-industries/gpui (e167b90, 2026-12-11, Rust, Apache-2.0)
**O que é:** Framework de UI em Rust acelerado por GPU (origem do editor Zed), com backends macOS (Metal), Windows (D3D11), Linux (wgpu) e Web (WebGPU/WebGL2). v0.3.0, dividido em crates por plataforma.
**Como funciona por dentro:**
- `crates/gpui/src/app/context.rs`, `async_context.rs`: modelo de entidades `Entity<T>`/`Context<T>`, contexto assíncrono com `Weak<AppCell>`.
- `crates/gpui_scheduler/src/executor.rs`: executor próprio sobre `async_task`, cancelamento por drop, scheduler determinístico com seeds para testes e benches.
- `crates/gpui/src/bench.rs` + `crates/bench_metrics` + `.agents/skills/gpui-bench/SKILL.md`: benchmarks com contadores por thread (instruções, trocas de contexto, alocações), renderizador headless real; regra "bench nunca puxa test-support".
- `crates/gpui/src/window.rs`, `inspector.rs`, `visual_test_context.rs`: inspetor integrado e testes visuais fora da tela (screenshot via render_to_image).
**Ideias que o zylos ainda NÃO tem:**
- Benchmarks com contadores por thread e orçamento de frame — `crates/bench_metrics`. Estende 26.7/44.7.
- Regra verificável de isolamento de features (código de medição não contamina produção, via `cargo tree`) — skill gpui-bench-contributing. Estende F26.
- Scheduler de testes reproduzível com SEED — `crates/gpui/src/seeds.rs`. Útil para 34.18/F36.
- Trocar Leptos/Tauri por GPUI? Não: GPUI é desktop nativo, o cockpit é web; API pré-1.0 em ruptura. Manter Tauri + web.
**Veredito:** garimpar (só método de benchmark/testes visuais).
