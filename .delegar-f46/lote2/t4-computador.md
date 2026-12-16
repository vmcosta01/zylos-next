Tarefa: mudanças pequenas no controle do computador de um app desktop Rust (Tauri v2), item F46.2. Textos e comentários em português do Brasil; identificadores sem acento. Escreva o código já simples (retorno cedo, sem abstração que não faz falta). Sem `unwrap()`/`expect()` fora de testes.

Leia no repositório (worktree) os arquivos reais antes de responder, se a ferramenta permitir anexá-los: apps/zylos-desktop/src-tauri/src/computador/regras.rs, maquina.rs e mod.rs, e apps/zylos-desktop/src-tauri/Cargo.toml. (Para a chamada à GhostCLI: anexe esses 4 arquivos ao pedido.)

O que fazer:

1. Concessão com prazo. Em `ControleComputador` (regras.rs) acrescente `pub prazo_min: u32` com doc "Minutos que uma execução pode controlar o computador desde a primeira ação; depois a pessoa precisa liberar de novo (nova execução). 0 = sem prazo." e padrão 30 no `Default`. Em `Sessao` (mod.rs) acrescente `inicio: Instant`. Troque `tocar_sessao(&self, execucao: &str)` por `tocar_sessao(&self, execucao: &str, prazo_min: u32)`: depois do teste de `parada`, se `prazo_min > 0` e `x.inicio.elapsed() >= Duration::from_secs(u64::from(prazo_min) * 60)`, marque `x.parada = true` e devolva `Recusa::negada(format!("a liberação do controle do computador para esta execução venceu ({prazo_min} min); peça à pessoa para liberar de novo"))`. Atualize a chamada em `atender` para passar `regras.prazo_min`.

2. Não injetar por cima da pessoa. No trait `Maquina` (maquina.rs) acrescente um método com padrão:
    /// A pessoa está segurando Shift, Ctrl, Alt ou a tecla do sistema agora?
    fn modificador_apertado(&self) -> bool { false }
Em `impl Maquina for Real`: `fn modificador_apertado(&self) -> bool { sistema::modificador_apertado() }`. No `mod sistema` do Windows: `pub fn modificador_apertado() -> bool` usando `windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_SHIFT, VK_CONTROL, VK_MENU, VK_LWIN, VK_RWIN}`: verdadeiro se algum tem o bit mais alto ligado (`(GetAsyncKeyState(vk as i32) as u16) & 0x8000 != 0`), dentro de `unsafe` com comentário `// SAFETY:`. Nos `mod sistema` dos outros sistemas: `pub fn modificador_apertado() -> bool { false }` com comentário "sem leitura do teclado físico aqui". No Cargo.toml, acrescente a feature "Win32_UI_Input_KeyboardAndMouse" do windows-sys.
Em `agir` (mod.rs), logo no começo dos braços "clicar", "digitar" e "tecla", chame um método novo `self.sem_pessoa_no_teclado()?;` com doc "Recusa mexer no mouse ou teclado enquanto a pessoa segura um modificador: a tecla dela somaria com a do agente (Ctrl + clique, Shift + texto)." que devolve `Recusa::negada("a pessoa está segurando Shift, Ctrl, Alt ou a tecla do sistema; espere e tente de novo")` quando `self.maquina.modificador_apertado()`.

3. Testes no `mod tests` de mod.rs: na máquina falsa `Falsa` acrescente `modificador: std::sync::atomic::AtomicBool` e no impl dela `fn modificador_apertado(&self) -> bool { self.modificador.load(Ordering::SeqCst) }`. Use os auxiliares existentes `montar`, `pedido`, `aut`. Dois `#[tokio::test]`:
   - `modificador_da_pessoa_bloqueia_mouse_e_teclado`: com `m.modificador` ligado, clicar {"x":100,"y":100}, digitar {"texto":"oi"} e tecla {"tecla":"enter"} dão erro negada com "segurando" e `m.feitos` continua vazio; desligando, digitar funciona.
   - `liberacao_vence_no_prazo`: uma ação listar_janelas funciona; depois volte o `inicio` da sessão "exec-1" em 31 minutos (`c.sessoes.lock().unwrap().get_mut("exec-1").unwrap().inicio = Instant::now() - Duration::from_secs(31 * 60);`) e a próxima ação dá erro negada com "venceu"; a seguinte continua recusada.
   E um `#[test]` em regras.rs: `ControleComputador::default().prazo_min == 30` e um JSON `{}` lido com serde também dá 30.

Entregue SÓ blocos de edição, um por mudança, neste formato exato (o texto de BUSCAR precisa existir igual no arquivo, com a indentação real):
=== BUSCAR <caminho do arquivo>
<texto atual exato>
=== TROCAR
<texto novo>
=== FIM

FORMATO DA RESPOSTA (obrigatório, a resposta passa por um canal que perde espaços no começo da linha e linhas curtas):
- Sem explicação e sem cercas de código.
- Comece CADA linha com "¦ " (barra quebrada e um espaço), inclusive linhas vazias ("¦ ").
- Troque cada espaço de recuo no começo da linha por "·" (ponto do meio). Ex.: "¦ ····let x = 1;".
- Não deixe nenhuma linha de fora, nem as que só fecham bloco ("}", "});").
