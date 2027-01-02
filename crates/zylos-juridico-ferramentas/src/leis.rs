//! O texto da lei diante do bot (F107.2): a ferramenta `juridico.lei` e o acervo que ela divide
//! com `juridico.citacoes` e `juridico.ficha`.

use std::path::PathBuf;
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use async_trait::async_trait;
use serde_json::{json, Value};
use zylos_ferramentas::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};
use zylos_juridico::{lei_citada, Acervo};

/// O acervo de `ZYLOS_CORPUS_LEIS`, carregado uma vez só, na primeira consulta.
pub struct Leis {
    pasta: Option<PathBuf>,
    carregado: tokio::sync::OnceCell<Arc<Acervo>>,
}

impl Leis {
    pub fn novo(pasta: Option<PathBuf>) -> Self {
        Self {
            pasta,
            carregado: tokio::sync::OnceCell::new(),
        }
    }

    /// O acervo, ou por que ele não abriu, numa frase com ponto final.
    pub async fn obter(&self) -> Result<Arc<Acervo>, String> {
        let Some(pasta) = self.pasta.clone() else {
            return Err("Falta o acervo de leis: defina ZYLOS_CORPUS_LEIS.".into());
        };
        let falha = |e: &dyn std::fmt::Display| format!("Não consegui ler o acervo de leis ({e}).");
        let carregar = || async {
            match tokio::task::spawn_blocking(move || Acervo::carregar(&pasta)).await {
                Ok(Ok(a)) => Ok(Arc::new(a)),
                Ok(Err(e)) => Err(falha(&e)),
                Err(e) => Err(falha(&e)),
            }
        };
        self.carregado.get_or_try_init(carregar).await.cloned()
    }

    /// O texto das leis citadas, ou o aviso de que falta. `None` quando nada é citado.
    pub async fn bloco(&self, citacoes: String) -> Option<String> {
        if !lei_citada::cita(&citacoes) {
            return None;
        }
        let acervo = match self.obter().await {
            Ok(a) => a,
            Err(e) => {
                tracing::warn!(%e, "sem o texto da lei");
                return lei_citada::bloco_sem_acervo(&citacoes);
            }
        };
        let montar = move || lei_citada::bloco(&lei_citada::leis(&citacoes, &acervo));
        tokio::task::spawn_blocking(montar).await.ok().flatten()
    }
}

/// `juridico.lei`.
pub struct Lei(pub Arc<Leis>);

#[async_trait]
impl Ferramenta for Lei {
    fn perfil(&self) -> &Perfil {
        static PERFIL: OnceLock<Perfil> = OnceLock::new();
        PERFIL.get_or_init(|| {
            Perfil::novo(
                "juridico.lei",
                "O texto dos artigos e súmulas, do acervo local. Use ANTES de escrever o que um artigo diz, para todo artigo cujo texto ainda não apareceu na conversa.",
                json!({
                    "type": "object",
                    "properties": {
                        "citacoes": {
                            "type": "string", "minLength": 1, "maxLength": 5000,
                            "description": "os artigos, cada um com a sua lei: \"art. 341 do CPC; art. 18, § 1º, II, do CDC\""
                        }
                    },
                    "required": ["citacoes"],
                    "additionalProperties": false
                }),
                Efeito::Leitura,
            )
            .com_tempo_limite(Duration::from_secs(30))
        })
    }

    async fn executar(&self, a: Value, _ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let citacoes = a["citacoes"].as_str().unwrap_or_default().to_string();
        match self.0.bloco(citacoes).await {
            Some(t) => Ok(Saida::texto(t)),
            None => Err(ErroFerramenta::ArgumentosInvalidos(
                "não achei artigo nem súmula; escreva cada um com a lei, como \"art. 341 do CPC\""
                    .into(),
            )),
        }
    }

    async fn ao_iniciar(&self, pedido: &str, _ctx: &Contexto) -> Option<String> {
        self.0.bloco(pedido.to_string()).await
    }
}
