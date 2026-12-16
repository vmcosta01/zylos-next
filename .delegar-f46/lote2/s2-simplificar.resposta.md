<!-- modelo: XiaomiMiMo/MiMo-V2.6-Pro[1m] -->
=== BUSCAR apps/zylos-desktop/src-tauri/src/computador/maquina.rs
 pub fn modificador_apertado() -> bool { // SAFETY: GetAsyncKeyState só lê o estado do teclado; um código inválido só devolve 0. unsafe { (GetAsyncKeyState(VK_SHIFT as i32) as u16) & 0x8000 != 0 || (GetAsyncKeyState(VK_CONTROL as i32) as u16) & 0x8000 != 0 || (GetAsyncKeyState(VK_MENU as i32) as u16) & 0x8000 != 0
 || (GetAsyncKeyState(VK_LWIN as i32) as u16) & 0x8000!= 0 || (GetAsyncKeyState(VK_RWIN as i32) as u16) & 0x8000!= 0
 } }
=== TROCAR
 pub fn modificador_apertado() -> bool {
 const TECLAS: [i32; 5] = [VK_SHIFT, VK_CONTROL, VK_MENU, VK_LWIN, VK_RWIN]; TECLAS.iter().any(|&tecla| {
 // SAFETY: GetAsyncKeyState só lê o estado do teclado; um código inválido só devolve 0. (unsafe { GetAsyncKeyState(tecla) } as u16) & 0x8000!= 0
 }) }
=== FIM

Blocos: na função Windows `modificador_apertado`, as cinco chamadas repetidas a `GetAsyncKeyState` viraram uma iteração sobre uma lista de códigos de tecla — mesma semântica (basta uma pressionada), sem repetição do padrão `& 0x8000!= 0`. Nada mais no diff vale a pena mudar: os `early return` de `Recusa` já são diretos, os stubs de macOS/Linux são mínimos, e os testes seguem o estilo existente.

— XiaomiMiMo/MiMo-V2.6-Pro via GhostCLI · entrada 3382 / saída 453 tokens
