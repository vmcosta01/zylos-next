# 32.12: o celular fora de casa (túnel pela internet)

**Data:** 2026-12-26 · Aceite do plano: "Celular fora de casa aprova execução do PC sem porta aberta nem servidor guardando conteúdo".

## Desenho

O app continua falando TLS 1.3 com a porta do celular, com o certificado do PC fixado e o token do aparelho. Fora de casa, os mesmos bytes passam por dentro de um túnel QUIC (`iroh`), então a ponte só vê dado cifrado duas vezes. O túnel não abre porta no roteador: os dois lados saem para a ponte e, quando a rede deixa, passam a falar direto.

- **Quem entra:** o PC só aceita túnel de uma chave registrada por um aparelho pareado e ativo, e o token usado por dentro tem de ser do mesmo aparelho. A chave só é registrada pela rede privada (em casa).
- **O que não passa:** parear pelo túnel é recusado.
- **Desligado de fábrica**, em chave separada de "Permitir acesso do celular".
- **Nada é publicado:** não usamos o serviço de nomes do `iroh`. O celular aprende em casa o endereço do PC e a lista de pontes.
- **Ordem:** rede de casa primeiro; o túnel entra quando ela não responde, e o app volta para a rede de casa sozinho.

## Contratos

### `crates/zylos-celular-tunel`
```rust
pub const ALPN: &[u8] = b"zylos/celular/1";
pub const PONTES_PUBLICAS: &[&str];                 // as 4 pontes públicas do projeto iroh
#[derive(Clone)] pub struct Chave(iroh::SecretKey); // Debug não mostra o segredo
impl Chave { pub fn nova() -> Self; pub fn de_hex(&str) -> Result<Self, ErroTunel>; pub fn para_hex(&self) -> String; pub fn id(&self) -> String /* chave pública, 64 hex minúsculos */ }
pub fn id_valido(id: &str) -> bool;
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)] pub struct Destino { pub id: String, pub pontes: Vec<String> }
impl Destino { pub fn validar(&self) -> Result<(), ErroTunel> }  // id válido, 1 a 8 pontes, todas https
pub fn ler_pontes(lista: &str) -> Result<Vec<String>, ErroTunel>; // separadas por vírgula; 1 a 8; só https
pub type Fluxo = tokio::io::Join<iroh::endpoint::RecvStream, iroh::endpoint::SendStream>;
pub struct Ouvinte { .. }                            // lado do PC
impl Ouvinte {
  pub async fn abrir(chave: &Chave, pontes: &[String]) -> Result<Self, ErroTunel>;
  pub fn id(&self) -> String;
  /// `autorizar(id)` é chamado na conexão e de novo a cada fluxo; `None` recusa.
  pub async fn servir<D, A, FA, T>(self, autorizar: A, atender: T, parar: CancellationToken)
  where D: Send + 'static, A: Fn(String) -> FA + Send + Sync + 'static, FA: Future<Output = Option<D>> + Send, T: Fn(Fluxo, D) + Send + Sync + 'static;
}
pub struct Saida { .. }                              // lado do celular: um ouvinte em 127.0.0.1
impl Saida {
  /// Só abre o ouvinte local; o túnel nasce no primeiro uso. Solto (`Drop`), tudo fecha.
  pub async fn abrir(chave: Chave, destino: Destino) -> Result<Self, ErroTunel>;
  pub fn endereco(&self) -> SocketAddr;
}
```

### Gateway
- `ZYLOS_CELULAR_FORA=1` liga (só com `ZYLOS_CELULAR=1`); `ZYLOS_CELULAR_PONTES` troca as pontes.
- `celular/fora.rs`: `ligada()`, `pontes()`, `chave_do_pc(pasta)`, `trocar_chave(pasta)`, `servir(..)`; `pub struct PeloTunel { pub aparelho: String }` é extensão do pedido.
- `RelayState.fora: Arc<RwLock<Option<Destino>>>` e `RelayState.erro_fora: Arc<RwLock<Option<String>>>`.
- `RelayStore::definir_chave_fora(tenant, id, chave)` e `aparelho_da_chave_fora(chave, now) -> Option<String>`; migração `005_fora.sql`.
- `GET /celular/eu` de aparelho ativo ganha `fora: {id, pontes, registrada} | null`, com `registrada: bool` = o aparelho já tem chave.
- `POST /celular/eu/fora {chave}` devolve `{id, pontes}`; 403 `rede` fora da rede privada ou pelo túnel; 409 `desligado` com a chave geral desligada; 400 `chave` inválida.
- `GET /hermes/desktop/relay/celular` ganha `fora: bool` e `erro_fora`.

### Núcleo do app
- `Vinculo.fora: Option<Fora>`, com `Fora { chave: String, destino: Destino }` (`#[serde(default)]`; o vínculo antigo continua lendo).
- `Situacao.fora: Option<ForaDoPc { destino: Destino, registrada: bool }>`.

### Desktop e cockpit
- Preferência `celular_fora` (padrão `false`), comando `definir_celular_fora {ligar}`, chave "Usar fora de casa" embaixo de "Permitir acesso do celular".
