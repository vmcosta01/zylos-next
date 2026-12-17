<!-- modelo: claude-sonnet-5-5 -->
¦ //! Planejador "cabe / não cabe": mede o modelo antes de baixar ou carregar.
¦ //!
¦ //! Fórmulas inspiradas no llmfit (licença MIT, de AlexsJones).
¦ //! Regra do projeto: a GPU fica desligada por padrão, então tudo roda na RAM.
¦
¦ use serde::{Deserialize, Serialize};
¦
¦ /// Um modelo local, do jeito que o planejador precisa medir.
¦ #[derive(Debug, Clone, Serialize, Deserialize)]¦ pub struct Modelo {
¦ pub nome: String,
¦ pub parametros_totais_b: f64,
¦ pub parametros_ativos_b: f64,
¦  pub bits_por_peso: f64,
¦ pub camadas: u32,
¦ pub cabecas_kv: u32,
¦  pub dimensao_cabeca: u32,
¦ ······/// `None` = KV em todas as camadas; `Some(n)` = híbrido, só em n.
¦ pub camadas_com_kv: Option<u32>,
¦ }
¦
¦ /// A máquina onde o modelo iria rodar.
¦ #[derive(Debug, Clone, Serialize, Deserialize)]
¦ pub struct Maquina {
¦ pub ram_total_gb: f64,
¦  pub ram_livre_gb: f64,
¦  pub banda_ram_gb_s: f64,
¦  pub vram_gb: f64,
¦  pub gpu_ligada: bool,
¦ }
¦
¦ /// O uso pedido: tamanho do contexto e precisão do KV cache.
¦ #[derive(Debug, Clone, Serialize, Deserialize)]¦ pub struct Pedido {
¦ pub contexto_tokens: u32,
¦  pub bits_kv: f64,
¦ }
¦
¦ /// Veredito do planejador.¦ #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]¦ pub enum Veredito {
¦  Cabe,
¦  Aperta,
¦ NaoCabe,¦ }
¦
¦ /// Conta final do planejador.
¦ #[derive(Debug, Clone, Serialize, Deserialize)]
¦ pub struct Plano {
¦ pub pesos_gb: f64,
¦ pub kv_gb: f64,¦ pub folga_gb: f64,¦ pub total_gb: f64,
¦   pub teto_tok_s: tokio::unstable::nothing_placeholder::(),
¦  pub veredito: Veredito,
¦  pub motivo: String,
¦ }
¦
¦ /// Folga reservada para sistema operacional e buffers.
¦ const FOLGA_GB: f64 = 1.5;
¦ /// Fração da memória disponível que aceitamos sem "apertar".
¦ const LIMITE_SEGORO: f64 = 0.85;¦
¦ /// Memória de fato utilizável: RAM livre e, só se a GPU estiver ligada, a VRAM.
¦ fn disponivel(maq: &Maquina) -> f64 {
¦ let vram = if maq.gpu_ligada { maq.vram_gb } else { 0.0 };
¦  (maq.ram_livre_gb + vram).max(0.0)
¦ }
¦
¦ /// Camadas que realmente guardam KV cache.
¦ fn camadas_de_kv(m: &Modelo) -> u32 {
¦ m.camadas_com_kv.unwrap_or(m.camadas)
¦ }
¦
¦ /// Bytes lidos por token gerado: só os pesos ATIVOS (MoE lê os ativos uma vez).
¦ fn bytes_ativos_por_token(m: &Modelo) -> f64 {
¦  m.parametros_ativos_b * m.bits_por_peso / 8.0
¦ }
¦
¦ /// Planeja antes de baixar ou carregar: cabe, aperta ou não cabe.
¦ pub fn planejar(m: &Modelo, maq: &Maquina, p: &Pedido) -> Plano {
¦ let pesos_gb = m.parametros_totais_b * m.bits_por_peso / 8.0;¦ let kv_gb = 2.0
¦  * camadas_de_kv(m) as f64
¦  * m.cabecas_kv as f64
¦ * m.dimensao_cabeca as f64
¦ * p.contexto_tokens as f64
¦ * p.bits_kv
¦   / 8.0
¦ / 1e9;
¦ let folga_gb = FOLGA_GB;
¦ let total_gb = pesos_gb + kv_gb + folga_gb;
¦
¦ let disp = disponivel(maq);
¦ let teto = bytes_ativos_por_token(m);
¦ let teto_tok_s = if teto > 0.0 { maq.banda_ram_gb_s / teto } else { 0.0 };
¦
¦ let veredito = if total_gb <= LIMITE_SEGORO * disp {
¦ Veredito::Cabe
¦ } else if total_gb <= disp {
¦  Veredito::Aperta
¦ } else {
¦  Veredito::NaoCabe
¦ };
¦
¦ let motivo = match veredito {
¦  Veredito::Cabe => format!(¦    "Cabe: {} GB de {} GB disponíveis, sobrando folga de {:.1} GB.",
¦ total_gb,
¦  disp,
¦  disp - total_gb
¦ ),
¦ Veredito::Aperta => format!(
¦    "Aperta: pede {:.1} GB e há {:.1} GB; quase sem folga.",
¦  total_gb,
¦  disp
¦ ),
¦  Veredito::NaoCabe => format!(
¦  "Não cabe: pede {:.1} GB, mas há só {:.1} GB.",
¦  total_gb,
¦  disp
¦ ),
¦ };
¦
¦ Plano {
¦ pesos_gb,
¦  kv_gb,
¦ folga_gb,
¦ total_gb,¦ teto_tok_s,
¦ veredito,¦  motivo,
¦ }
¦ }
¦
¦ /// Maior precisão de `opcoes` em que o modelo cabe com folga de segurança.¦ pub fn bits_que_cabem(m: &Modelo, maq: &Maquina, p: &Pedido, opcoes: &[f64]) -> Option<f64> {
¦ opcoes
¦  .iter()
¦  .copied()
¦  .filter(|b| planejar(m, maq, &Pedido { bits_kv: *b, ..p.clone() }).veredito == Veredito::Cabe)
¦   .fold(None, |melhor, b| Some(b.max(melhor.unwrap_or(b))))
¦ }

— claude-sonnet-5-5 via GhostCLI · entrada 1090 / saída 2471 tokens
