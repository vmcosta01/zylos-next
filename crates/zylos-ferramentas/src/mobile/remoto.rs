//! O aparelho pelo app Zylos no celular, via gateway (`cel:<id>`).
//!
//! Cada método vira uma [`Acao`] do canal e espera o [`Desfecho`]. O tenant vem do
//! [`Contexto`] e decide quem vê o aparelho: o gateway filtra por ele.

use std::sync::{Arc, OnceLock};
use std::time::Duration;

use async_trait::async_trait;
use base64::Engine;
use serde_json::Value;
use zylos_celular_canal::{Acao, Desfecho, Retrato};

use super::*;

/// Prazo de uma ação pelo canal; a captura é mais lenta.
const PRAZO: Duration = Duration::from_secs(15);
const PRAZO_CAPTURA: Duration = Duration::from_secs(30);

/// Um celular ligado, como o gateway o anuncia.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CelularLigado {
    pub id: String,
    pub nome: String,
    pub controle: bool,
    pub permitido: bool,
}

/// Quem atende os pedidos ao celular pelo gateway.
#[async_trait]
pub trait Celulares: Send + Sync {
    fn ligados(&self, tenant: Option<&str>) -> Vec<CelularLigado>;
    async fn pedir(
        &self,
        tenant: Option<&str>,
        id: &str,
        acao: Acao,
        prazo: Duration,
        c: &Cancelamento,
    ) -> Result<Desfecho, String>;
}

static INSTALADO: OnceLock<Arc<dyn Celulares>> = OnceLock::new();

/// O gateway chama uma vez; a primeira instalação ganha.
pub fn instalar(c: Arc<dyn Celulares>) {
    let _ = INSTALADO.set(c);
}

pub fn instalados() -> Option<Arc<dyn Celulares>> {
    INSTALADO.get().cloned()
}

/// O [`Aparelho`] de um celular pelo app.
pub struct AparelhoRemoto {
    celulares: Arc<dyn Celulares>,
    tenant: Option<String>,
    id: String,
    leitor: Option<Arc<dyn localizar::LeitorTexto>>,
}

impl std::fmt::Debug for AparelhoRemoto {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AparelhoRemoto")
            .field("id", &self.id)
            .field("tenant", &self.tenant)
            .field("leitor", &self.leitor.is_some())
            .finish()
    }
}

impl AparelhoRemoto {
    pub fn novo(
        celulares: Arc<dyn Celulares>,
        tenant: Option<String>,
        id: String,
        leitor: Option<Arc<dyn localizar::LeitorTexto>>,
    ) -> Self {
        Self {
            celulares,
            tenant,
            id,
            leitor,
        }
    }

    /// Manda a ação e traduz o desfecho para o erro do aparelho.
    async fn pedir(
        &self,
        acao: Acao,
        prazo: Duration,
        c: &Cancelamento,
    ) -> Result<Value, ErroFerramenta> {
        if c.is_cancelled() {
            return Err(ErroFerramenta::Cancelada);
        }
        let desfecho = self
            .celulares
            .pedir(self.tenant.as_deref(), &self.id, acao, prazo, c)
            .await
            .map_err(|m| falha(m))?;
        match desfecho {
            Desfecho::Feito { dados } => Ok(dados),
            Desfecho::Recusado { motivo, detalhe } => Err(falha(format!(
                "recusado_no_aparelho: {}: {detalhe}",
                motivo.frase().trim_end_matches('.')
            ))),
            Desfecho::Falhou { erro } => Err(falha(erro)),
        }
    }
}

#[async_trait]
impl Aparelho for AparelhoRemoto {
    fn leitor(&self) -> Option<Arc<dyn localizar::LeitorTexto>> {
        self.leitor.clone()
    }

    fn nome(&self) -> String {
        format!("cel:{}", self.id)
    }

    fn intervalo(&self) -> Duration {
        Duration::from_millis(400)
    }

    async fn tela(&self, c: &Cancelamento) -> Result<Vec<Elemento>, ErroFerramenta> {
        let dados = self.pedir(Acao::Tela, PRAZO, c).await?;
        let retrato: Retrato =
            serde_json::from_value(dados).map_err(|e| falha(format!("tela sem formato: {e}")))?;
        Ok(retrato
            .nos
            .into_iter()
            .enumerate()
            .map(|(numero, n)| Elemento {
                numero,
                texto: n.texto,
                id: n.id,
                descricao: n.descricao,
                classe: n.classe,
                clicavel: n.clicavel,
                ativo: n.ativo,
                marcado: n.marcado,
                senha: n.senha,
                focado: n.focado,
                limites: n.limites,
                pacote: n.pacote,
            })
            .collect())
    }

    async fn tocar_em(&self, x: i32, y: i32, c: &Cancelamento) -> Result<(), ErroFerramenta> {
        self.pedir(Acao::Tocar { x, y }, PRAZO, c).await.map(|_| ())
    }

    async fn digitar(&self, texto: &str, c: &Cancelamento) -> Result<(), ErroFerramenta> {
        self.pedir(
            Acao::Digitar {
                texto: texto.to_string(),
            },
            PRAZO,
            c,
        )
        .await
        .map(|_| ())
    }

    async fn tecla(&self, codigo: &str, c: &Cancelamento) -> Result<(), ErroFerramenta> {
        let codigo: u32 = codigo.parse().map_err(|_| {
            ErroFerramenta::ArgumentosInvalidos(format!(
                "código de tecla {codigo:?} não é um número"
            ))
        })?;
        self.pedir(Acao::Tecla { codigo }, PRAZO, c)
            .await
            .map(|_| ())
    }

    async fn limpar_campo(&self, c: &Cancelamento) -> Result<(), ErroFerramenta> {
        self.pedir(Acao::LimparCampo, PRAZO, c).await.map(|_| ())
    }

    async fn deslizar(
        &self,
        de: (i32, i32),
        para: (i32, i32),
        ms: u32,
        c: &Cancelamento,
    ) -> Result<(), ErroFerramenta> {
        self.pedir(
            Acao::Deslizar {
                de: [de.0, de.1],
                para: [para.0, para.1],
                ms,
            },
            PRAZO,
            c,
        )
        .await
        .map(|_| ())
    }

    async fn tamanho(&self, c: &Cancelamento) -> Result<(i32, i32), ErroFerramenta> {
        let dados = self.pedir(Acao::Tamanho, PRAZO, c).await?;
        let medida: zylos_celular_canal::Medida = serde_json::from_value(dados)
            .map_err(|e| falha(format!("tamanho sem formato: {e}")))?;
        Ok((medida.largura, medida.altura))
    }

    async fn abrir_app(&self, pacote: &str, c: &Cancelamento) -> Result<(), ErroFerramenta> {
        self.pedir(
            Acao::AbrirApp {
                pacote: pacote.to_string(),
            },
            PRAZO,
            c,
        )
        .await
        .map(|_| ())
    }

    async fn abrir_url(&self, url: &str, c: &Cancelamento) -> Result<(), ErroFerramenta> {
        self.pedir(
            Acao::AbrirUrl {
                url: url.to_string(),
            },
            PRAZO,
            c,
        )
        .await
        .map(|_| ())
    }

    async fn parar_app(&self, pacote: &str, c: &Cancelamento) -> Result<(), ErroFerramenta> {
        self.pedir(
            Acao::PararApp {
                pacote: pacote.to_string(),
            },
            PRAZO,
            c,
        )
        .await
        .map(|_| ())
    }

    async fn limpar_app(&self, pacote: &str, c: &Cancelamento) -> Result<(), ErroFerramenta> {
        let _ = c;
        Err(falha(format!(
 "o Android não deixa um app apagar os dados de outro ({pacote}); use o adb: adb shell pm clear {pacote}"
 )))
    }

    async fn captura(&self, c: &Cancelamento) -> Result<Vec<u8>, ErroFerramenta> {
        let dados = self.pedir(Acao::Captura, PRAZO_CAPTURA, c).await?;
        let imagem: zylos_celular_canal::Imagem = serde_json::from_value(dados)
            .map_err(|e| falha(format!("captura sem formato: {e}")))?;
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(&imagem.png_base64)
            .map_err(|e| falha(format!("captura não é base64: {e}")))?;
        // Assinatura PNG: 8 bytes fixos. Sem ela, o modelo recebe lixo.
        if bytes.len() < 8 || bytes[..8] != [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a] {
            return Err(falha("captura não é um PNG"));
        }
        Ok(bytes)
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::sync::Mutex;
    use zylos_celular_canal::Motivo;

    #[derive(Default)]
    struct Falso {
        ligados: Vec<CelularLigado>,
        pedidos: Mutex<Vec<Acao>>,
        desfecho: Mutex<Option<Desfecho>>,
    }

    #[async_trait]
    impl Celulares for Falso {
        fn ligados(&self, tenant: Option<&str>) -> Vec<CelularLigado> {
            if tenant == Some("t1") {
                self.ligados.clone()
            } else {
                Vec::new()
            }
        }

        async fn pedir(
            &self,
            _tenant: Option<&str>,
            _id: &str,
            acao: Acao,
            _prazo: Duration,
            _c: &Cancelamento,
        ) -> Result<Desfecho, String> {
            self.pedidos.lock().unwrap().push(acao);
            Ok(self
                .desfecho
                .lock()
                .unwrap()
                .take()
                .unwrap_or(Desfecho::Feito { dados: Value::Null }))
        }
    }

    fn aparelho(f: Arc<Falso>) -> (AparelhoRemoto, Arc<Falso>) {
        let a = AparelhoRemoto::novo(f.clone(), Some("t1".into()), "cel-1".into(), None);
        (a, f)
    }

    fn cancelar() -> Cancelamento {
        Cancelamento::new()
    }

    #[tokio::test]
    async fn toque_chega_como_acao_tocar() {
        let f = Arc::new(Falso::default());
        let (a, f) = aparelho(f);
        a.tocar_em(10, 20, &cancelar()).await.unwrap();
        assert_eq!(
            f.pedidos.lock().unwrap().as_slice(),
            [Acao::Tocar { x: 10, y: 20 }]
        );
    }

    #[tokio::test]
    async fn recusa_vira_texto_com_motivo_e_detalhe() {
        let f = Arc::new(Falso::default());
        *f.desfecho.lock().unwrap() = Some(Desfecho::Recusado {
            motivo: Motivo::ControleDesligado,
            detalhe: "ligue o controle no PC".into(),
        });
        let (a, _) = aparelho(f);
        let e = a.tocar_em(1, 2, &cancelar()).await.unwrap_err();
        assert_eq!(
            e.to_string(),
            "recusado_no_aparelho: O controle remoto está desligado: ligue o controle no PC"
        );
    }

    #[tokio::test]
    async fn digitar_com_acento_passa() {
        let f = Arc::new(Falso::default());
        let (a, f) = aparelho(f);
        a.digitar("olá, çãõ", &cancelar()).await.unwrap();
        assert_eq!(
            f.pedidos.lock().unwrap().as_slice(),
            [Acao::Digitar {
                texto: "olá, çãõ".into()
            }]
        );
    }

    #[tokio::test]
    async fn tela_converte_retrato_com_numero_da_posicao() {
        let f = Arc::new(Falso::default());
        *f.desfecho.lock().unwrap() = Some(Desfecho::Feito {
            dados: json!({
            "nos": [{
              "texto": "Entrar", "id": "app:id/entrar", "descricao": "",
             "classe": "android.widget.Button", "clicavel": true, "ativo": true,
            "marcado": false, "senha": false, "focado": false,
               "limites": [10, 20, 30, 40], "pacote": "com.exemplo"
            }],
              "largura": 1080, "altura": 2400, "degradado": null
              }),
        });
        let (a, _) = aparelho(f);
        let tela = a.tela(&cancelar()).await.unwrap();
        assert_eq!(tela.len(), 1);
        assert_eq!(tela[0].numero, 0);
        assert_eq!(tela[0].texto, "Entrar");
        assert_eq!(tela[0].limites, [10, 20, 30, 40]);
    }

    #[tokio::test]
    async fn captura_rejeita_sem_assinatura_png() {
        let f = Arc::new(Falso::default());
        *f.desfecho.lock().unwrap() = Some(Desfecho::Feito {
            dados: json!({ "png_base64": base64::engine::general_purpose::STANDARD.encode(b"nada de png") }),
        });
        let (a, _) = aparelho(f);
        assert!(a.captura(&cancelar()).await.is_err());
    }

    #[tokio::test]
    async fn limpar_app_explica_o_adb() {
        let (a, _) = aparelho(Arc::new(Falso::default()));
        let e = a.limpar_app("com.exemplo", &cancelar()).await.unwrap_err();
        assert!(e.to_string().contains("adb"));
    }

    fn dispositivo(permitido: bool) -> (Arc<Dispositivo>, Arc<Falso>) {
        let f = Arc::new(Falso {
            ligados: vec![CelularLigado {
                id: "cel-1".into(),
                nome: "Celular de teste".into(),
                controle: true,
                permitido,
            }],
            ..Default::default()
        });
        let d = Dispositivo {
            adb: "adb-que-nao-existe".into(),
            celulares: Some(Ponte(f.clone())),
            ..Default::default()
        };
        (Arc::new(d), f)
    }

    fn ctx(tenant: &str) -> Contexto {
        Contexto {
            tenant: Some(tenant.into()),
            ..Default::default()
        }
    }

    #[tokio::test]
    async fn escolhe_o_celular_do_tenant_e_so_com_permissao() {
        let a = json!({"aparelho": "cel:cel-1"});
        let (d, f) = dispositivo(true);
        let ap = escolher(&d, &a, true, &ctx("t1")).await.unwrap();
        ap.tocar_em(1, 2, &cancelar()).await.unwrap();
        assert_eq!(f.pedidos.lock().unwrap().len(), 1);
        let e = escolher(&d, &a, true, &ctx("t2")).await.err().unwrap();
        assert!(!e.to_string().contains("Celular de teste"), "{e}");

        let (d, f) = dispositivo(false);
        let e = escolher(&d, &a, false, &ctx("t1")).await.err().unwrap();
        assert!(e.to_string().contains("Bots podem usar"), "{e}");
        assert!(f.pedidos.lock().unwrap().is_empty());
        let ruim = json!({"aparelho": "cel:../x"});
        assert!(escolher(&d, &ruim, false, &ctx("t1")).await.is_err());
    }

    #[tokio::test]
    async fn lista_o_celular_do_app_mesmo_sem_adb() {
        let (d, _) = dispositivo(true);
        let f = ferramentas((*d).clone())
            .into_iter()
            .find(|f| f.perfil().nome == "mobile.dispositivos")
            .unwrap();
        let s = f.executar(json!({}), &ctx("t1")).await.unwrap();
        let texto = format!("{:?}", s.partes);
        assert!(texto.contains("cel:cel-1 (app, Celular de teste)"));
        assert!(f.executar(json!({}), &ctx("t2")).await.is_err());
    }
}
