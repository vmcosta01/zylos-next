<!-- modelo: z-ai/glm-5.3[1m] -->
=== BUSCAR apps/zylos-desktop/src-tauri/src/computador/regras.rs
····/// Pedaços de título que bloqueiam a janela (sem diferença de maiúsculas e acentos).
····pub titulos_bloqueados: Vec<String>,
}
=== TROCAR
····/// Pedaços de título que bloqueiam a janela (sem diferença de maiúsculas e acentos).
····pub titulos_bloqueados: Vec<String>,
····/// Minutos que uma execução pode controlar o computador desde a primeira ação; depois a pessoa precisa liberar de novo (nova execução). 0 = sem prazo.
····pub prazo_min: u32,
}
=== FIM

¦ === BUSCAR apps/zylos-desktop/src-tauri/src/computador/regras.rs
¦ ············titulos_bloqueados: BLOQUEADOS_PADRAO.iter().map(|s| s.to_string()).collect(),
¦ ········}
¦ ····}
¦ }
¦ === TROCAR
¦ ············titulos_bloqueados: BLOQUEADOS_PADRAO.iter().map(|s| s.to_string()).collect(),
¦ ············prazo_min: 30,
¦ ········}
¦ ····}
¦ }
¦ === FIM
¦ 
¦ === BUSCAR apps/zylos-desktop/src-tauri/src/computador/regras.rs
¦ ····#[test]
¦ ····fn padrao_vem_desligado_e_com_bloqueios() {
¦ ········let r = ControleComputador::default();
¦ ········assert!(!r.ligado);
¦ ········assert!(r.titulos_bloqueados.iter().any(|t| t == "senha"));
¦ ········let lido: ControleComputador = serde_json::from_str("{}").unwrap();
¦ ········assert_eq!(lido, r);
¦ ····}
¦ }
¦ === TROCAR
¦ ····#[test]
¦ ····fn padrao_vem_desligado_e_com_bloqueios() {
¦ ········let r = ControleComputador::default();
¦ ········assert!(!r.ligado);
¦ ········assert!(r.titulos_bloqueados.iter().any(|t| t == "senha"));
¦ ········let lido: ControleComputador = serde_json::from_str("{}").unwrap();
¦ ········assert_eq!(lido, r);
¦ ····}
¦ 
¦ ····#[test]
¦ ····fn prazo_min_padrao_e_trinta() {
¦ ········assert_eq!(ControleComputador::default().prazo_min, 30);
¦ ········let lido: ControleComputador = serde_json::from_str("{}").unwrap();
¦ ········assert_eq!(lido.prazo_min, 30);
¦ ····}
¦ }
¦ === FIM
¦ 
¦ === BUSCAR apps/zylos-desktop/src-tauri/src/computador/maquina.rs
¦ ····/// O foco do teclado está num campo de senha? (`false` quando o sistema não diz.)
¦ ····fn campo_senha_em_foco(&self) -> bool;
¦ }
¦ === TROCAR
¦ ····/// O foco do teclado está num campo de senha? (`false` quando o sistema não diz.)
¦ ····fn campo_senha_em_foco(&self) -> bool;
¦ ····/// A pessoa está segurando Shift, Ctrl, Alt ou a tecla do sistema agora?
¦ ····fn modificador_apertado(&self) -> bool { false }
¦ }
¦ === FIM
¦ 
¦ === BUSCAR apps/zylos-desktop/src-tauri/src/computador/maquina.rs
¦ ····fn campo_senha_em_foco(&self) -> bool {
¦ ········sistema::campo_senha_em_foco()
¦ ····}
¦ }
¦ === TROCAR
¦ ····fn campo_senha_em_foco(&self) -> bool {
¦ ········sistema::campo_senha_em_foco()
¦ ····}
¦ 
¦ ····fn modificador_apertado(&self) -> bool {
¦ ········sistema::modificador_apertado()
¦ ····}
¦ }
¦ === FIM
¦ 
¦ === BUSCAR apps/zylos-desktop/src-tauri/src/computador/maquina.rs
¦ ····/// `ES_PASSWORD` dos controles de edição do Win32.
¦ ····const ES_PASSWORD: i32 = 0x0020;
¦ === TROCAR
¦ ····/// `ES_PASSWORD` dos controles de edição do Win32.
¦ ····const ES_PASSWORD: i32 = 0x0020;
¦ 
¦ ····use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
¦ ········GetAsyncKeyState, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
¦ ····};
¦ 
¦ ····pub fn modificador_apertado() -> bool {
¦ ········// SAFETY: GetAsyncKeyState só lê o estado do teclado; um código inválido só devolve 0.
¦ ········unsafe {
¦ ············(GetAsyncKeyState(VK_SHIFT as i32) as u16) & 0x8000 != 0
¦ ················|| (GetAsyncKeyState(VK_CONTROL as i32) as u16) & 0x8000 != 0
¦ ················|| (GetAsyncKeyState(VK_MENU as i32) as u16) & 0x8000 != 0
¦ ················|| (GetAsyncKeyState(VK_LWIN as i32) as u16) & 0x8000 != 0
¦ ················|| (GetAsyncKeyState(VK_RWIN as i32) as u16) & 0x8000 != 0
¦ ········}
¦ ····}
¦ === FIM
¦ 
¦ === BUSCAR apps/zylos-desktop/src-tauri/src/computador/maquina.rs
¦ ····pub fn campo_senha_em_foco() -> bool {
¦ ········// O macOS liga a "entrada segura" em campos de senha: nada digitado chega lá.
¦ ········false
¦ ····}
¦ }
¦ === TROCAR
¦ ····pub fn campo_senha_em_foco() -> bool {
¦ ········// O macOS liga a "entrada segura" em campos de senha: nada digitado chega lá.
¦ ········false
¦ ····}
¦ 
¦ ····pub fn modificador_apertado() -> bool {
¦ ········// sem leitura do teclado físico aqui
¦ ········false
¦ ····}
¦ }
¦ === FIM
¦ 
¦ === BUSCAR apps/zylos-desktop/src-tauri/src/computador/maquina.rs
¦ ····pub fn campo_senha_em_foco() -> bool {
¦ ········false
¦ ····}
¦ }
¦ === TROCAR
¦ ····pub fn campo_senha_em_foco() -> bool {
¦ ········false
¦ ····}
¦ 
¦ ····pub fn modificador_apertado() -> bool {
¦ ········// sem leitura do teclado físico aqui
¦ ········false
¦ ····}
¦ }
¦ === FIM
¦ 
¦ === BUSCAR apps/zylos-desktop/src-tauri/Cargo.toml
¦ windows-sys = { version = "0.59", features = [
¦ ··"Win32_Foundation",
¦ ··"Win32_Security",
¦ ··"Win32_System_JobObjects",
¦ ··"Win32_System_Threading",
¦ ··"Win32_UI_WindowsAndMessaging",
¦ ] }
¦ === TROCAR
¦ windows-sys = { version = "0.59", features = [
¦ ··"Win32_Foundation",
¦ ··"Win32_Security",
¦ ··"Win32_System_JobObjects",
¦ ··"Win32_System_Threading",
¦ ··"Win32_UI_Input_KeyboardAndMouse",
¦ ··"Win32_UI_WindowsAndMessaging",
¦ ] }
¦ === FIM
¦ 
¦ === BUSCAR apps/zylos-desktop/src-tauri/src/computador/mod.rs
¦ struct Sessao {
¦ ····passos: u32,
¦ ····parada: bool,
¦ ····ultima: Instant,
¦ === TROCAR
¦ struct Sessao {
¦ ····passos: u32,
¦ ····parada: bool,
¦ ····inicio: Instant,
¦ ····ultima: Instant,
¦ === FIM
¦ 
¦ === BUSCAR apps/zylos-desktop/src-tauri/src/computador/mod.rs
¦ ····/// Começa (ou continua) a sessão da execução; recusa se a pessoa parou.
¦ ····fn tocar_sessao(&self, execucao: &str) -> Result<u32, Recusa> {
¦ ········let mut s = self.sessoes.lock().unwrap_or_else(|e| e.into_inner());
¦ ········let x = s.entry(execucao.to_string()).or_insert(Sessao {
¦ ············passos: 0,
¦ ············parada: false,
¦ ············ultima: Instant::now(),
¦ ············alvo: None,
¦ ········});
¦ ········if x.parada {
¦ ············return Err(Recusa::negada(
¦ ················"a pessoa parou o controle do computador (Esc) nesta execução",
¦ ············));
¦ ········}
¦ ········x.passos += 1;
¦ ········x.ultima = Instant::now();
¦ ········Ok(x.passos)
¦ ····}
¦ === TROCAR
¦ ····/// Começa (ou continua) a sessão da execução; recusa se a pessoa parou ou o prazo venceu.
¦ ····fn tocar_sessao(&self, execucao: &str, prazo_min: u32) -> Result<u32, Recusa> {
¦ ········let mut s = self.sessoes.lock().unwrap_or_else(|e| e.into_inner());
¦ ········let x = s.entry(execucao.to_string()).or_insert(Sessao {
¦ ············passos: 0,
¦ ············parada: false,
¦ ············inicio: Instant::now(),
¦ ············ultima: Instant::now(),
¦ ············alvo: None,
¦ ········});
¦ ········if x.parada {
¦ ············return Err(Recusa::negada(
¦ ················"a pessoa parou o controle do computador (Esc) nesta execução",
¦ ············));
¦ ········}
¦ ········if prazo_min > 0
¦ ············&& x.inicio.elapsed() >= Duration::from_secs(u64::from(prazo_min) * 60)
¦ ········{
¦ ············x.parada = true;
¦ ············return Err(Recusa::negada(format!(
¦ ················"a liberação do controle do computador para esta execução venceu ({prazo_min} min); peça à pessoa para liberar de novo"
¦ ············)));
¦ ········}
¦ ········x.passos += 1;
¦ ········x.ultima = Instant::now();
¦ ········Ok(x.passos)
¦ ····}
¦ 
¦ ····/// Recusa mexer no mouse ou teclado enquanto a pessoa segura um modificador: a tecla
¦ ····/// dela somaria com a do agente (Ctrl + clique, Shift + texto).
¦ ····fn sem_pessoa_no_teclado(&self) -> Result<(), Recusa> {
¦ ········if self.maquina.modificador_apertado() {
¦ ············return Err(Recusa::negada(
¦ ················"a pessoa está segurando Shift, Ctrl, Alt ou a tecla do sistema; espere e tente de novo",
¦ ············));
¦ ········}
¦ ········Ok(())
¦ ····}
¦ === FIM
¦ 
¦ === BUSCAR apps/zylos-desktop/src-tauri/src/computador/mod.rs
¦ ········let passo = self.tocar_sessao(&p.execucao)?;
¦ === TROCAR
¦ ········let passo = self.tocar_sessao(&p.execucao, regras.prazo_min)?;
¦ === FIM
¦ 
¦ === BUSCAR apps/zylos-desktop/src-tauri/src/computador/mod.rs
¦ ············"clicar" => {
¦ ················let x = a["x"].as_u64().ok_or_else(|| Recusa::invalida("falta x"))? as u32;
¦ === TROCAR
¦ ············"clicar" => {
¦ ················self.sem_pessoa_no_teclado()?;
¦ ················let x = a["x"].as_u64().ok_or_else(|| Recusa::invalida("falta x"))? as u32;
¦ === FIM
¦ 
¦ === BUSCAR apps/zylos-desktop/src-tauri/src/computador/mod.rs
¦ ············"digitar" => {
¦ ················let texto = a["texto"]
¦ === TROCAR
¦ ············"digitar" => {
¦ ················self.sem_pessoa_no_teclado()?;
¦ ················let texto = a["texto"]
¦ === FIM
¦ 
¦ === BUSCAR apps/zylos-desktop/src-tauri/src/computador/mod.rs
¦ ············"tecla" => {
¦ ················let tecla = a["tecla"]
¦ === TROCAR
¦ ············"tecla" => {
¦ ················self.sem_pessoa_no_teclado()?;
¦ ················let tecla = a["tecla"]
¦ === FIM
¦ 
¦ === BUSCAR apps/zylos-desktop/src-tauri/src/computador/mod.rs
¦ ····struct Falsa {
¦ ········foco_titulo: Mutex<String>,
¦ ········/// Janela com o foco (0 = a do Bloco de Notas).
¦ ········foco_em: Mutex<u32>,
¦ ········senha: bool,
¦ ········feitos: Mutex<Vec<String>>,
¦ ····}
¦ === TROCAR
¦ ····struct Falsa {
¦ ········foco_titulo: Mutex<String>,
¦ ········/// Janela com o foco (0 = a do Bloco de Notas).
¦ ········foco_em: Mutex<u32>,
¦ ········senha: bool,
¦ ········feitos: Mutex<Vec<String>>,
¦ ········modificador: std::sync::atomic::AtomicBool,
¦ ····}
¦ === FIM
¦ 
¦ === BUSCAR apps/zylos-desktop/src-tauri/src/computador/mod.rs
¦ ········fn campo_senha_em_foco(&self) -> bool {
¦ ············self.senha
¦ ········}
¦ ····}
¦ === TROCAR
¦ ········fn campo_senha_em_foco(&self) -> bool {
¦ ············self.senha
¦ ········}
¦ ········fn modificador_apertado(&self) -> bool {
¦ ············self.modificador.load(Ordering::SeqCst)
¦ ········}
¦ ····}
¦ === FIM
¦ 
¦ === BUSCAR apps/zylos-desktop/src-tauri/src/computador/mod.rs
¦ ····#[test]
¦ ····fn nomes_de_pasta_seguros() {
¦ === TROCAR
¦ ····#[tokio::test]
¦ ····async fn modificador_da_pessoa_bloqueia_mouse_e_teclado() {
¦ ········let (c, m, _, _d) = montar(false, true);
¦ ········m.modificador.store(true, Ordering::SeqCst);
¦ ········for (acao, args) in [
¦ ············("clicar", json!({"x": 100, "y": 100})),
¦ ············("digitar", json!({"texto": "oi"})),
¦ ············("tecla", json!({"tecla": "enter"})),
¦ ········] {
¦ ············let e = c
¦ ················.atender(Some(&aut(&c)), pedido(acao, args))
¦ ················.await
¦ ················.unwrap_err();
¦ ············assert!(e.negada && e.erro.contains("segurando"), "{acao}: {e:?}");
¦ ········}
¦ ········assert!(m.feitos.lock().unwrap().is_empty());
¦ ········m.modificador.store(false, Ordering::SeqCst);
¦ ········c.atender(Some(&aut(&c)), pedido("digitar", json!({"texto": "oi"})))
¦ ············.await
¦ ············.unwrap();
¦ ········assert_eq!(m.feitos.lock().unwrap()[0], "digitar oi");
¦ ····}
¦ 
¦ ····#[tokio::test]
¦ ····async fn liberacao_vence_no_prazo() {
¦ ········let (c, _, _, _d) = montar(false, true);
¦ ········c.atender(Some(&aut(&c)), pedido("listar_janelas", json!({})))
¦ ············.await
¦ ············.unwrap();
¦ ········c.sessoes.lock().unwrap().get_mut("exec-1").unwrap().inicio =
¦ ············Instant::now() - Duration::from_secs(31 * 60);
¦ ········let e = c
¦ ············.atender(Some(&aut(&c)), pedido("listar_janelas", json!({})))
¦ ············.await
¦ ············.unwrap_err();
¦ ········assert!(e.negada && e.erro.contains("venceu"), "{e:?}");
¦ ········let e = c
¦ ············.atender(Some(&aut(&c)), pedido("listar_janelas", json!({})))
¦ ············.await
¦ ············.unwrap_err();
¦ ········assert!(e.negada, "{e:?}");
¦ ····}
¦ 
¦ ····#[test]
¦ ····fn nomes_de_pasta_seguros() {
¦ === FIM

— z-ai/glm-5.3 via GhostCLI · entrada 18787 / saída 6114 tokens
