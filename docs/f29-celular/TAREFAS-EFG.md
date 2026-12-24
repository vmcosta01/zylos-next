# F29 etapas E, F e G, F53 (resto) e 35.12: tarefas pequenas e contratos

**Data:** 2026-12-24 · Método: cada tarefa vai num pedido novo à GhostCLI (GPTAstra escreve), outro modelo revisa (Opus 5.5), a auditoria da fase é do Fable 5.2. O coordenador aplica, compila e testa. Nada aqui pede o celular do Victor: o que é **[Real]** no PRD fica para o fim do projeto.

## Contratos (as tarefas se encontram aqui)

### Crate `crates/zylos-celular-canal` (protocolo do canal, só `serde`)
Usado pelo gateway, pelas `mobile.*` e pelo app. JSON, um objeto por mensagem de texto do WebSocket.

```rust
pub const VERSAO: u32 = 1;
pub const BATIMENTO_S: u64 = 5;         // cada lado manda; 2 perdidos = queda (<= 15 s)
pub const MAX_MENSAGEM: usize = 16 * 1024 * 1024;

#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Acao { Tela, Tocar { x: i32, y: i32 }, Digitar { texto: String }, LimparCampo,
  Tecla { codigo: u32 }, Deslizar { de: [i32; 2], para: [i32; 2], ms: u32 }, Tamanho,
  AbrirApp { pacote: String }, AbrirUrl { url: String }, PararApp { pacote: String }, Captura }
impl Acao { pub fn so_leitura(&self) -> bool /* Tela, Tamanho, Captura */; pub fn validar(&self) -> Result<(), String> }

#[serde(tag = "msg", rename_all = "snake_case")]
pub enum DoPc { Bemvindo { versao: u32 }, Acao { id: String, prazo_ms: u64, acao: Acao }, Batimento, Erro { codigo: String, mensagem: String } }
#[serde(tag = "msg", rename_all = "snake_case")]
pub enum DoCelular { Hello { versao: u32, capacidades: Vec<String>, controle: bool }, Resultado { id: String, desfecho: Desfecho }, Situacao { controle: bool }, Batimento }

#[serde(tag = "fim", rename_all = "snake_case")]
pub enum Desfecho { Feito { dados: serde_json::Value }, Recusado { motivo: Motivo, detalhe: String }, Falhou { erro: String } }
#[serde(rename_all = "snake_case")]
pub enum Motivo { ControleDesligado, Parado, AppProibido, SobreposicaoDesconhecida, ServicoDesligado, SemCapacidade, PrazoVencido }

pub struct No { texto, id, descricao, classe, pacote: String, clicavel, ativo, marcado, senha, focado: bool, limites: [i32; 4] }
pub struct Retrato { nos: Vec<No>, largura: i32, altura: i32, degradado: Option<String> }   // dados de Tela
pub struct Imagem { png_base64: String }                                                    // dados de Captura
pub struct Medida { largura: i32, altura: i32 }                                             // dados de Tamanho
```

### `zylos-ferramentas::mobile::remoto` (quem usa o canal)
```rust
pub struct CelularLigado { pub id: String, pub nome: String, pub controle: bool, pub permitido: bool }
#[async_trait] pub trait Celulares: Send + Sync {
  fn ligados(&self, tenant: Option<&str>) -> Vec<CelularLigado>;
  async fn pedir(&self, tenant: Option<&str>, id: &str, acao: Acao, prazo: Duration, c: &Cancelamento) -> Result<Desfecho, String>;
}
pub fn instalar(c: Arc<dyn Celulares>);           // o gateway chama uma vez; a primeira ganha
pub fn instalados() -> Option<Arc<dyn Celulares>>;
pub struct AparelhoRemoto { .. }                  // impl Aparelho; nome() = "cel:<id>"
```
`Dispositivo` ganha `celulares: Option<Celulares>`; `do_ambiente` preenche com `instalados()`. O tenant vem do `Contexto`.

### Gateway
- `celular/aparelhos.rs`: `CanaisCelular` (em memória) + `PonteCelular { canais, store }` que implementa `Celulares`.
- `celular/canal.rs`: `GET /api/v1/celular/canal` (WebSocket).
- Rotas novas: `POST /celular/eu/travar`; no PC `POST /hermes/desktop/relay/devices/:id/controle {permitido}` e `/destravar`. `RelayDevice` ganha `controle_permitido`, `travado`, `online`, `controle_ligado`. `GET /celular/eu` ganha `travado` e `controle_permitido`.
- Migração `004_controle.sql` (ADR-F29-12).

### `apps/zylos-celular/nucleo` (`zylos-celular-nucleo`, Rust puro, testável no Linux)
```rust
// tls.rs
pub fn cliente(impressao: &str) -> Result<reqwest::Client, ErroNucleo>;      // aceita só o SHA-256 do DER dado; TLS 1.3
pub fn config_tls(impressao: &str) -> Result<Arc<rustls::ClientConfig>, ErroNucleo>;
pub async fn sondar_impressao(e: SocketAddr) -> Result<String, ErroNucleo>;  // não manda nada: só lê o certificado
// pareamento.rs
pub struct Convite { pub codigo: String, pub enderecos: Vec<SocketAddr>, pub impressao: String, pub nome_pc: String }
pub fn ler_convite(texto: &str) -> Result<Convite, ErroNucleo>;
pub struct Vinculo { pub aparelho: String, pub token: String, pub impressao: String, pub enderecos: Vec<SocketAddr>, pub nome_pc: String }   // Debug não mostra o token
pub async fn parear(c: &Convite, nome: &str) -> Result<(Vinculo, String /* conferência */), ErroNucleo>;
pub async fn situacao(v: &Vinculo) -> Result<Situacao, ErroNucleo>;          // GET /celular/eu
pub async fn desparear(v: &Vinculo) -> Result<(), ErroNucleo>;
// cofre.rs
pub trait Cofre: Send + Sync { fn guardar(&self, nome: &str, valor: &str) -> Result<(), ErroNucleo>; fn ler(&self, nome: &str) -> Result<Option<String>, ErroNucleo>; fn apagar(&self, nome: &str) -> Result<(), ErroNucleo>; }
// pin.rs
pub struct Pin<'a> { cofre: &'a dyn Cofre }  // criar, conferir -> Conferencia { Certo, Errado { restam: u8 }, Travado }
pub struct Liberacao { .. }                  // liberar() vale 30 s e UMA decisão; consumir() -> bool
// proxy.rs
pub struct Proxy { pub endereco: SocketAddr, pub sessao: String }
pub async fn subir(estado: EstadoProxy, parar: CancellationToken) -> Result<Proxy, ErroNucleo>;
// travas.rs
pub enum TipoJanela { App, Teclado, Sistema, Sobreposicao }
pub struct Janela { pub pacote: String, pub tipo: TipoJanela }
pub struct Travas { .. } // controle ligado, parado, proibidos; checar(&Acao, servico: bool, &[Janela], titulo_ativo: Option<&str>) -> Result<(), (Motivo, String)>
// canal.rs
#[async_trait] pub trait Executor: Send + Sync { fn servico_ligado(&self) -> bool; async fn janelas(&self) -> Result<Vec<Janela>, String>; async fn titulo_ativo(&self) -> Option<String>; async fn executar(&self, a: &Acao) -> Result<Value, String>; }
pub async fn manter_canal(v: Arc<Vinculo>, exec: Arc<dyn Executor>, travas: Arc<Travas>, parar: CancellationToken) -> FimCanal; // Parado | Desconectado (401)
// notificar.rs
pub trait Avisador: Send + Sync { fn aprovacao(&self, bot: &str, id: &str); fn retirar(&self, id: &str); fn fora_do_alcance(&self); }
pub async fn vigiar(v: Arc<Vinculo>, a: Arc<dyn Avisador>, parar: CancellationToken) -> FimCanal;
```

## Decisões tomadas na divisão
1. **Digitar o código sem QR** não leva a impressão do certificado. O app pede o endereço do PC, lê a impressão sem mandar nada e mostra os 20 primeiros caracteres; a pessoa confere com o painel do PC e só então o código é enviado (senão um intermediário na rede receberia o código).
2. **Recusar** um pedido não pede PIN nem biometria; **aprovar** pede (ADR-F29-11). Corpo que o proxy não entende conta como aprovação.
3. **`limpar_app` e `parar_app` pelo app:** o Android não deixa um app apagar dados nem encerrar outro. `AparelhoRemoto` devolve erro que diz isso e sugere o `adb`. Por isso o fluxo do 29.F4 é o `docs/exemplos/mobile/ci/configuracoes.yaml` com `cel:`, não o `login.yaml` (que começa com `limpar` e usa um app que não existe no emulador).
4. **53.1:** "o Rust lê por loopback" vira chamada direta do Rust do app ao serviço (plugin Tauri): sem porta aberta no celular.
5. **Token no celular:** `android-native-keyring-store` (Rust, usa o Keystore do Android por JNI), sem Kotlin a mais.
6. **35.12:** assistente e compartilhamento são filtros de `intent` no manifesto, lidos do lado Rust; só o botão do painel rápido precisa de uma classe Kotlin (depende da resposta do Victor de 2026-12-24).

## Tarefas

| # | Item | Tarefa | Arquivos | Prova |
|---|---|---|---|---|
| P1 | 29.F1 | Protocolo do canal | `crates/zylos-celular-canal` | ida e volta do JSON; validação |
| P2 | 29.F1 | `mobile::remoto`, `escolher` e `mobile.dispositivos` com `cel:` | `mobile.rs`, `mobile/remoto.rs` | celular falso: toque vai e volta; recusa vira erro claro; outro tenant não vê |
| P3 | 29.F1 | Registro dos canais | `celular/aparelhos.rs` | duplicado, atrasado e de outra conexão descartados; queda solta quem espera |
| P4 | 29.F1 | Banco: controle permitido e trava de aprovação | `relay_api.rs`, `004_controle.sql`, `celular/acesso.rs` | travado não aprova (403 `travado`); destravar no PC volta |
| P5 | 29.F1 | WebSocket do canal | `celular/canal.rs`, `lib.rs` | cliente falso real por WS: versão errada, queda ≤ 15 s, revogado cai |
| P6 | 53.3 | Última árvore boa (< 750 ms, mesmo app e tela) | `mobile/retrato.rs`, `mobile.rs` | dump que falha logo após um bom devolve o anterior com aviso |
| P7 | 53.8, 53.9 | Árvore cega e grade numerada sobre a captura | `mobile/grade.rs`, `mobile.rs` | WebView opaca troca para captura; toque por célula |
| P8 | 53.15 | `mobile.fluxo` em lote: passos previsíveis com espera interna | `mobile.rs` | 4 passos numa chamada; para no primeiro erro |
| N1 | 29.E1 | TLS fixado | `nucleo/src/tls.rs` | aceita o certo, recusa outro |
| N2 | 29.E2 | Convite, pareamento, vínculo | `nucleo/src/pareamento.rs` | contra o gateway de verdade |
| N3 | 29.E2 | PIN, liberação, cofre | `nucleo/src/pin.rs`, `cofre.rs` | 5 erros travam; liberação vale 30 s e uma vez |
| N4 | 29.E1 | Proxy local | `nucleo/src/proxy.rs` | sem sessão 401 `sessao`; 401 do PC passa como `aparelho` |
| N5 | 29.F3 | Travas | `nucleo/src/travas.rs` | cada motivo de recusa |
| N6 | 29.F1, F3 | Cliente do canal | `nucleo/src/canal.rs` | Parar ≤ 3 s; reconecta com espera de 1 a 60 s |
| N7 | 29.E4 | Aviso de aprovação | `nucleo/src/notificar.rs` | evento vira aviso uma vez; fora do alcance > 5 min avisa uma vez |
| K1 | 29.F2, 53.1 | Plugin: serviço de acessibilidade | `plugin-acessibilidade/` | emulador do CI |
| K2 | 29.E4 | Serviço em primeiro plano com Parar | idem | emulador do CI |
| K3 | 53.4 | Teclado próprio | idem | troca "Android" por "Zylos de Ana" e texto com acento |
| A1 | 29.E1 | App Tauri: partida, comandos, janela | `apps/zylos-celular/src-tauri` | build Android x86_64 no CI |
| C1 | 29.E3 | Cockpit no celular: barra e abas | `apps/zylos-cockpit` | navegador 360×800 e 412×915 |
| C2 | 29.E2 | Telas de primeira abertura e PIN | idem | 6 estados |
| C3 | 29.F3 | Aba Celular | idem | 6 estados |
| C4 | 29.F1 | Painel do PC: online, controle, destravar | `phone_relay_panel.rs` | testes do painel |
| G1 | 29.G1, F4 | E2E no emulador | `tests/celular-e2e/`, `.github/workflows/celular.yml` | verde no CI |
| G2 | 29.G2 | APK no release | `release.yml` | job com `needs` e aviso sem segredo |
| G4 | 29.G4 | Documentos | `docs/celular.md`, runbook, POPs, handoff | links conferidos |
| G5 | 29.G5 | Auditoria isolada | `evals/audits/f29-audit.md` | Fable |
| W1 | 53.14 | Ponte com o android_world | `evals/mobile/android_world/` | roda sem aparelho com ambiente falso; a medida das 116 tarefas pede baixar o emulador deles no PC |
| X1 | 35.12 | Assistente, compartilhar e botão do painel rápido | app e plugin | emulador do CI |
