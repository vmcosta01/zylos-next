//! A Graph API da Meta: a conta profissional do Instagram e a Página do Facebook (93.19).

use std::time::Duration;

use serde_json::Value;
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;

use crate::http::{enviar, Anexo, Corpo, OpcoesHttp, Pedido, RegraSegredo, Segredos};
use crate::ErroFerramenta;

const PRAZO_DO_RECIPIENTE: Duration = Duration::from_secs(300);

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Rede {
    Instagram,
    Facebook,
}

impl Rede {
    pub fn nome(self) -> &'static str {
        match self {
            Rede::Instagram => "Instagram",
            Rede::Facebook => "Facebook",
        }
    }

    /// O nome da credencial no cofre.
    pub fn chave(self) -> &'static str {
        match self {
            Rede::Instagram => "INSTAGRAM_TOKEN",
            Rede::Facebook => "FACEBOOK_PAGINA_TOKEN",
        }
    }
}

#[derive(Clone)]
pub struct Meta {
    pub instagram: String,
    pub facebook: String,
    pub rede: OpcoesHttp,
}

impl Default for Meta {
    fn default() -> Self {
        let rede = OpcoesHttp::default();
        Meta {
            instagram: "https://graph.instagram.com/v27.0".into(),
            facebook: "https://graph.facebook.com/v27.0".into(),
            // O JSON não pode vir cortado.
            rede: OpcoesHttp {
                max_caracteres: rede.max_bytes,
                tempo_limite: Duration::from_secs(120),
                ..rede
            },
        }
    }
}

/// Cada credencial só vai para o endereço da rede dela.
struct SoPara {
    rede: Rede,
    origem: url::Origin,
}

impl RegraSegredo for SoPara {
    fn pode(&self, nome: &str, url: &url::Url) -> Result<(), String> {
        if nome == self.rede.chave() {
            self.host_permitido(url)
        } else {
            Err(format!("o segredo {nome} não vai para a Meta"))
        }
    }

    fn host_permitido(&self, url: &url::Url) -> Result<(), String> {
        if url.origin() == self.origem {
            Ok(())
        } else {
            Err("endereço fora da Meta".into())
        }
    }
}

/// O texto da pessoa não pode puxar um segredo: a credencial sairia publicada.
fn puxa_segredo(c: &Corpo) -> bool {
    let tem = |t: &str| t.contains("{{cofre:");
    match c {
        Corpo::Json(v) => tem(&v.to_string()),
        Corpo::Formulario(campos) | Corpo::Multipart { campos, .. } => {
            campos.iter().any(|(_, v)| tem(v))
        }
        Corpo::Texto(t) => tem(t),
    }
}

/// Um id da Meta que entra no endereço.
fn conferir_caminho(caminho: &str) -> Result<(), ErroFerramenta> {
    let ok = caminho.split('/').all(|p| {
        !p.is_empty()
            && p.chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '='))
    });
    if ok {
        Ok(())
    } else {
        Err(ErroFerramenta::ArgumentosInvalidos(
            "o id não parece um id da Meta; use o que meta.ler devolveu".into(),
        ))
    }
}

pub(super) fn id_da_resposta(v: &Value) -> Result<String, ErroFerramenta> {
    v["id"].as_str().map(str::to_string).ok_or_else(|| {
        ErroFerramenta::falhou(
            "a Meta aceitou o pedido, mas não disse o id; confira na rede antes de repetir",
        )
    })
}

fn erro_da_meta(r: Rede, status: u16, corpo: &str) -> ErroFerramenta {
    let v: Value = serde_json::from_str(corpo).unwrap_or(Value::Null);
    let e = &v["error"];
    let codigo = e["code"].as_i64().unwrap_or(0);
    let motivo = ["error_user_msg", "message"]
        .iter()
        .find_map(|c| e[*c].as_str().filter(|t| !t.is_empty()))
        .unwrap_or("sem explicação");
    let nome = r.nome();
    let chave = r.chave();
    match codigo {
        190 => ErroFerramenta::falhou(format!(
            "a credencial {chave} venceu ou não vale mais. A pessoa gera outra no painel de \
             desenvolvedor da Meta e guarda no Cofre (a do Instagram vale 60 dias). A Meta \
             disse: {motivo}"
        )),
        10 | 200..=299 => ErroFerramenta::falhou(format!(
            "a Meta não deixou: {motivo}. Costuma ser permissão que faltou ao gerar a credencial \
             {chave}, ou mensagem depois das 24 horas em que a pessoa pode ser respondida"
        )),
        4 | 17 | 32 | 613 | 80000..=80009 => ErroFerramenta::passageiro(format!(
            "o {nome} atingiu o limite de uso; tente mais tarde. A Meta disse: {motivo}"
        )),
        _ if status >= 500 => {
            ErroFerramenta::passageiro(format!("o {nome} falhou (código {status}): {motivo}"))
        }
        _ => ErroFerramenta::falhou(format!("o {nome} recusou (código {codigo}): {motivo}")),
    }
}

impl Meta {
    async fn chamar(
        &self,
        r: Rede,
        caminho: &str,
        consulta: Vec<(String, String)>,
        corpo: Option<Corpo>,
        s: &Segredos,
    ) -> Result<Value, ErroFerramenta> {
        conferir_caminho(caminho)?;
        if s.valor(r.chave()).is_none() {
            let qual = match r {
                Rede::Instagram => "da conta profissional do Instagram",
                Rede::Facebook => "da Página do Facebook",
            };
            return Err(ErroFerramenta::falhou(format!(
                "falta a credencial {qual}. A pessoa gera no painel de desenvolvedor da Meta \
                 (developers.facebook.com) e guarda com o nome {} em Preferências → Cofre. A \
                 ligação é a oficial: não usa a senha",
                r.chave()
            )));
        }
        let base = match r {
            Rede::Instagram => &self.instagram,
            Rede::Facebook => &self.facebook,
        };
        let origem = url::Url::parse(base)
            .map_err(|e| ErroFerramenta::falhou(e.to_string()))?
            .origin();
        let pedido = Pedido {
            metodo: match corpo {
                Some(_) => reqwest::Method::POST,
                None => reqwest::Method::GET,
            },
            url: format!("{base}/{caminho}"),
            cabecalhos: vec![(
                "Authorization".into(),
                format!("Bearer {{{{cofre:{}}}}}", r.chave()),
            )],
            consulta,
            corpo,
        };
        let resposta = enviar(&pedido, &self.rede, s, &SoPara { rede: r, origem }).await?;
        if !(200..300).contains(&resposta.status) {
            return Err(erro_da_meta(r, resposta.status, &resposta.corpo));
        }
        serde_json::from_str(&resposta.corpo)
            .map_err(|_| ErroFerramenta::passageiro("a Meta deu uma resposta que não entendi"))
    }

    pub async fn ler(
        &self,
        r: Rede,
        caminho: &str,
        consulta: &[(&str, &str)],
        s: &Segredos,
    ) -> Result<Value, ErroFerramenta> {
        let consulta = consulta
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        self.chamar(r, caminho, consulta, None, s).await
    }

    pub async fn mandar(
        &self,
        r: Rede,
        caminho: &str,
        corpo: Corpo,
        s: &Segredos,
    ) -> Result<Value, ErroFerramenta> {
        if puxa_segredo(&corpo) {
            return Err(ErroFerramenta::Negada(
                "o texto cita um segredo do cofre, que sairia publicado".into(),
            ));
        }
        match self.chamar(r, caminho, Vec::new(), Some(corpo), s).await {
            // O pedido pode ter chegado: repetir sozinho publicaria duas vezes.
            Err(ErroFerramenta::Falhou {
                mensagem,
                repetivel: true,
            }) => Err(ErroFerramenta::falhou(format!(
                "{mensagem}. Confira na rede se já saiu antes de repetir"
            ))),
            outro => outro,
        }
    }

    /// Os dados da conta, se a ligação oficial a atende.
    pub async fn conta(&self, r: Rede, s: &Segredos) -> Result<Value, ErroFerramenta> {
        match r {
            Rede::Instagram => {
                let campos = "user_id,username,name,account_type,followers_count,media_count";
                let v = self.ler(r, "me", &[("fields", campos)], s).await?;
                let tipo = v["account_type"].as_str().unwrap_or_default();
                if ["business", "media_creator"].contains(&tipo.to_ascii_lowercase().as_str()) {
                    return Ok(v);
                }
                Err(ErroFerramenta::Negada(
                    "esta conta do Instagram é pessoal, e a ligação oficial da Meta só atende \
                     conta profissional. A pessoa muda de graça no aplicativo, em Configurações → \
                     Tipo de conta e ferramentas → Mudar para conta profissional"
                        .into(),
                ))
            }
            Rede::Facebook => {
                let campos = "id,name,category,followers_count";
                let pessoal = || {
                    ErroFerramenta::Negada(format!(
                        "a credencial {} é de um perfil pessoal, e a Meta não deixa programas \
                         publicarem em perfil. Precisa ser a credencial de uma Página que a \
                         pessoa administra",
                        r.chave()
                    ))
                };
                match self.ler(r, "me", &[("fields", campos)], s).await {
                    Ok(v) if v["category"].is_string() => Ok(v),
                    Ok(_) => Err(pessoal()),
                    // Um perfil não tem o campo `category`, e a Meta recusa a consulta (código 100).
                    Err(e) if e.to_string().contains("(código 100)") => Err(pessoal()),
                    Err(e) => Err(e),
                }
            }
        }
    }

    /// Sobe uma imagem para a Página sem publicar.
    pub async fn subir_foto(
        &self,
        bytes: Vec<u8>,
        tipo: &str,
        descricao: &str,
        s: &Segredos,
    ) -> Result<String, ErroFerramenta> {
        let mut campos = vec![("published".to_string(), "false".to_string())];
        if !descricao.is_empty() {
            campos.push(("alt_text_custom".into(), descricao.into()));
        }
        let corpo = Corpo::Multipart {
            campos,
            arquivo: Anexo {
                campo: "source".into(),
                nome: "imagem".into(),
                tipo: tipo.into(),
                bytes,
            },
        };
        let v = self.mandar(Rede::Facebook, "me/photos", corpo, s).await?;
        id_da_resposta(&v)
    }

    /// O endereço público de uma foto subida.
    pub async fn endereco_da_foto(&self, id: &str, s: &Segredos) -> Result<String, ErroFerramenta> {
        let v = self
            .ler(Rede::Facebook, id, &[("fields", "images")], s)
            .await?;
        v["images"][0]["source"]
            .as_str()
            .map(str::to_string)
            .ok_or_else(|| ErroFerramenta::falhou("o Facebook não deu o endereço da imagem"))
    }

    /// Espera o Instagram preparar o que vai ser publicado.
    pub async fn esperar_recipiente(
        &self,
        id: &str,
        s: &Segredos,
        cancelar: &CancellationToken,
    ) -> Result<(), ErroFerramenta> {
        let prazo = Instant::now() + PRAZO_DO_RECIPIENTE;
        let campos = [("fields", "status_code,status")];
        loop {
            match self.ler(Rede::Instagram, id, &campos, s).await {
                Ok(v) => match v["status_code"].as_str() {
                    Some("FINISHED") => return Ok(()),
                    Some("ERROR" | "EXPIRED") => {
                        return Err(ErroFerramenta::falhou(format!(
                            "o Instagram não aceitou a mídia: {}. Nada foi publicado",
                            v["status"].as_str().unwrap_or("sem explicação")
                        )))
                    }
                    _ => {}
                },
                Err(ErroFerramenta::Falhou {
                    repetivel: true, ..
                }) => {}
                Err(e) => return Err(e),
            }
            if Instant::now() >= prazo {
                return Err(ErroFerramenta::falhou(
                    "o Instagram não terminou de preparar a mídia em 5 minutos. Nada foi publicado",
                ));
            }
            tokio::select! {
                () = cancelar.cancelled() => return Err(ErroFerramenta::Cancelada),
                () = tokio::time::sleep(Duration::from_secs(3)) => {}
            }
        }
    }
}
