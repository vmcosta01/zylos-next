//! O estado do painel e o que cada botão faz.

use futures::future::{AbortHandle, AbortRegistration, Abortable};
use leptos::prelude::*;
use leptos::task::spawn_local;
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::{json, Value};
use zylos_extensao_nucleo::mensagem::{Metodo, Situacao};
use zylos_extensao_nucleo::pagina::Pagina;
use zylos_extensao_nucleo::sites::{avaliar, host_da_url, Site, Veredito};

use crate::canal::Canal;
use crate::conversa::Conversa;
use crate::fazer::Fazer;
use crate::leitura::{ler_aba, Lida};
use crate::maos::{Conducao, NaAba};
use crate::navegador::{largar_permissoes, pedir_permissao, Aba, Chrome, Navegador};

const MAX_ANEXOS: usize = 5;
/// Letras da pergunta que viram o nome da conversa nova.
const MAX_NOME: usize = 60;

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Bot {
    pub nome: String,
    #[serde(default)]
    pub modelo: Option<String>,
}

/// Uma conversa guardada no zylos.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Guardada {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub bot_id: String,
}

/// Um projeto do zylos, sugerido como nome de coleção.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Projeto {
    pub nome: String,
}

/// Uma petição que o zylos já conferiu e a pessoa pode levar ao tribunal (F86).
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Peticao {
    pub id: String,
    situacao: String,
    pub dados: DadosDaPeticao,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct DadosDaPeticao {
    pub numero: String,
    #[serde(default)]
    pub representado: String,
}

/// O que o painel tem a dizer fora da conversa.
#[derive(Clone, Debug, PartialEq)]
pub enum Aviso {
    Frase(String),
    /// O navegador ainda não deixa ver a aba.
    SemAcesso,
    /// O site não está liberado no zylos; dá para pedir.
    NaoLiberado(String),
}

/// De onde vem o anexo.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Alvo {
    AbaAtual,
    Trecho,
    Aba(i32),
}

#[derive(Clone, Copy)]
pub struct Tela {
    canal: StoredValue<Canal, LocalStorage>,
    pub situacao: Signal<Situacao>,
    pub bots: RwSignal<Vec<Bot>>,
    pub bot: RwSignal<String>,
    pub guardadas: RwSignal<Vec<Guardada>>,
    pub projetos: RwSignal<Vec<Projeto>>,
    /// As petições prontas para o tribunal.
    pub peticoes: RwSignal<Vec<Peticao>>,
    /// Preencher e clicar na página.
    pub fazer: Fazer,
    /// A conversa aberta no zylos; vazio enquanto a nova não tem pergunta.
    pub conversa_id: RwSignal<String>,
    pub conversa: RwSignal<Conversa>,
    pub(crate) sites: RwSignal<Vec<Site>>,
    /// As abas da janela, enquanto a pessoa escolhe.
    pub abas: RwSignal<Vec<Aba>>,
    pub anexos: RwSignal<Vec<Lida>>,
    pub aviso: RwSignal<Option<Aviso>>,
    /// Como parar a resposta em andamento.
    parar: RwSignal<Option<AbortHandle>>,
}

impl Tela {
    pub fn abrir() -> Self {
        let canal = Canal::abrir();
        let situacao = canal.situacao();
        let tela = Self {
            canal: StoredValue::new_local(canal),
            situacao,
            bots: RwSignal::default(),
            bot: RwSignal::default(),
            guardadas: RwSignal::default(),
            projetos: RwSignal::default(),
            peticoes: RwSignal::default(),
            fazer: Fazer::novo(),
            conversa_id: RwSignal::default(),
            conversa: RwSignal::default(),
            sites: RwSignal::default(),
            abas: RwSignal::default(),
            anexos: RwSignal::default(),
            aviso: RwSignal::default(),
            parar: RwSignal::default(),
        };
        Effect::new(move || match situacao.get() {
            Situacao::Ligada => spawn_local(tela.carregar()),
            Situacao::Recusada => tela.largar_tudo(),
            _ => {}
        });
        tela
    }

    pub fn rodando(&self) -> bool {
        self.parar.with(Option::is_some)
    }

    /// Lê a página ou o trecho e põe junto da próxima pergunta.
    pub fn anexar(self, alvo: Alvo) {
        self.aviso.set(None);
        if self.anexos.with_untracked(Vec::len) >= MAX_ANEXOS {
            return self.avisar(format!("São no máximo {MAX_ANEXOS} páginas por pergunta."));
        }
        spawn_local(async move {
            match self.ler(alvo).await {
                Ok(lida) => self.anexos.update(|anexos| {
                    // Duas leituras podem ter corrido juntas.
                    if anexos.len() < MAX_ANEXOS {
                        anexos.push(lida);
                    }
                }),
                Err(aviso) => self.aviso.set(Some(aviso)),
            }
        });
    }

    pub fn tirar_anexo(self, indice: usize) {
        self.anexos.update(|anexos| {
            if indice < anexos.len() {
                anexos.remove(indice);
            }
        });
    }

    pub fn mostrar_abas(self) {
        spawn_local(async move {
            match Chrome.abas().await {
                Ok(abas) => self.abas.set(abas),
                Err(erro) => self.avisar(erro),
            }
        });
    }

    /// Pede ao navegador acesso aos sites liberados. O pedido sai já, no próprio clique.
    pub fn dar_acesso(self) {
        let sites = self.sites.get_untracked();
        if sites.is_empty() {
            return self.avisar("Nenhum site está liberado no zylos ainda.");
        }
        let resposta = pedir_permissao(&sites);
        spawn_local(async move {
            match resposta.await {
                Ok(true) => {
                    self.aviso.set(None);
                    if !self.abas.with_untracked(Vec::is_empty) {
                        self.mostrar_abas();
                    }
                }
                Ok(false) => self.avisar("O navegador não deu o acesso."),
                Err(erro) => self.avisar(erro),
            }
        });
    }

    pub fn pedir_para_liberar(self, host: String) {
        spawn_local(async move {
            let pedido = json!({ "site": host });
            match self.postar("/api/v1/extensao/sites/pedir", pedido).await {
                Ok(_) => self.avisar("Pedido enviado. Diga sim no zylos."),
                Err(erro) => self.avisar(erro),
            }
        });
    }

    /// Guarda a página da aba atual, ou o trecho selecionado, numa coleção do zylos.
    pub fn guardar(self, alvo: Alvo, colecao: String) {
        // Preparar a busca pode levar vários segundos na primeira vez.
        self.avisar("Guardando...");
        spawn_local(async move {
            let feito = async {
                let lida = self.ler(alvo).await?;
                // Os quadros não vão: o documento guardado é a página do endereço.
                let pedido = json!({ "colecao": colecao.trim(), "pagina": lida.paginas.first() });
                let resposta = self.postar("/api/v1/extensao/guardar", pedido).await;
                resposta.map_err(Aviso::Frase)
            };
            self.aviso.set(Some(match feito.await {
                Ok(documento) if documento["novo"] == false => {
                    Aviso::Frase("Já estava guardada.".to_string())
                }
                Ok(_) => Aviso::Frase("Guardada.".to_string()),
                Err(aviso) => aviso,
            }));
        });
    }

    /// Começa a preencher e clicar na aba atual, com o bot escolhido.
    pub fn pedir_na_pagina(self, pedido: &str) {
        let bot = self.bot.get_untracked();
        if bot.is_empty() {
            return self.avisar("Escolha um bot primeiro.");
        }
        let pedido = pedido.trim().to_string();
        if !pedido.is_empty() {
            self.fazer_na_pagina(Conducao::Modelo { bot, pedido });
        }
    }

    /// Começa a levar uma petição pronta ao tribunal, na aba atual.
    pub fn levar_peticao(self, id: String) {
        if !id.is_empty() {
            self.fazer_na_pagina(Conducao::Peticao { id });
        }
    }

    fn fazer_na_pagina(self, conducao: Conducao) {
        self.aviso.set(None);
        spawn_local(async move {
            match self.achar_aba(Alvo::AbaAtual).await {
                Ok((aba, sites)) => {
                    let canal = self.canal.get_value();
                    let maos = NaAba::nova(canal, Chrome, aba.id, sites, conducao);
                    self.fazer.comecar(maos);
                }
                Err(aviso) => self.aviso.set(Some(aviso)),
            }
        });
    }

    pub fn conversa_nova(self) {
        self.conversa_id.set(String::new());
        self.conversa.set(Conversa::default());
    }

    /// Traz do zylos uma conversa guardada.
    pub fn abrir_conversa(self, id: String) {
        self.conversa_nova();
        if id.is_empty() {
            return;
        }
        let guardada = |g: &Guardada| (g.id == id).then(|| g.bot_id.clone());
        let bot = self
            .guardadas
            .with_untracked(|gs| gs.iter().find_map(guardada));
        if let Some(bot) = bot.filter(|b| !b.is_empty()) {
            self.bot.set(bot);
        }
        self.conversa_id.set(id.clone());
        spawn_local(async move {
            let mensagens = self.buscar(&format!("/api/v1/threads/{id}/messages")).await;
            if self.conversa_id.get_untracked() != id {
                return;
            }
            match mensagens {
                Ok(mensagens) => self.conversa.set(Conversa::do_zylos(&mensagens)),
                Err(erro) => {
                    self.conversa_nova();
                    self.avisar(erro);
                }
            }
        });
    }

    /// Manda a pergunta. Devolve `false` se ela não saiu, para o texto continuar na caixa.
    pub fn perguntar(self, pergunta: &str) -> bool {
        let pergunta = pergunta.trim().to_string();
        if pergunta.is_empty() || self.parar.with_untracked(Option::is_some) {
            return false;
        }
        let bot = self.bot.get_untracked();
        if bot.is_empty() {
            self.avisar("Escolha um bot primeiro.");
            return false;
        }
        self.aviso.set(None);
        let anexos = self.anexos.get_untracked();
        let paginas: Vec<Pagina> = anexos.into_iter().flat_map(|a| a.paginas).collect();
        let historico = self.conversa.with_untracked(Conversa::historico);
        self.conversa
            .update(|c| c.perguntar(&pergunta, paginas.clone()));
        let pedido = json!({
            "bot": bot,
            "pergunta": pergunta,
            "historico": historico,
            "paginas": paginas,
            "ja_leu_pagina": self.conversa.with_untracked(|c| c.ja_leu_pagina),
        });
        let (parar, registro) = AbortHandle::new_pair();
        self.parar.set(Some(parar.clone()));
        spawn_local(async move {
            let feito = self.responder(&pergunta, pedido, registro).await;
            // Depois do "Parar" a tela já pode estar noutra pergunta.
            if parar.is_aborted() {
                return;
            }
            if let Err(erro) = feito {
                self.conversa.update(|c| c.erro = Some(erro));
            }
            self.parar.set(None);
        });
        true
    }

    /// Para na hora; o cancelamento no zylos segue por trás.
    pub fn parar(self) {
        if let Some(parar) = self.parar.get_untracked() {
            parar.abort();
            self.parar.set(None);
        }
    }

    async fn responder(
        self,
        pergunta: &str,
        mut pedido: Value,
        registro: AbortRegistration,
    ) -> Result<(), String> {
        let id = self.guardar_pergunta(pergunta).await?;
        if registro.handle().is_aborted() {
            return Ok(());
        }
        pedido["conversa_id"] = json!(id);
        let execucao = self.postar("/api/v1/extensao/perguntar", pedido).await?;
        let campo = |nome: &str| {
            execucao[nome]
                .as_str()
                .ok_or("O zylos não começou a resposta.")
        };
        let (execucao_id, eventos) = (campo("execucao_id")?, campo("eventos")?);
        let canal = self.canal.get_value();
        let ouvir = canal.ouvir(eventos, |evento| {
            self.conversa.update(|c| c.aplicar(&evento))
        });
        let Ok(ouvido) = Abortable::new(ouvir, registro).await else {
            let cancelar = format!("/api/v1/execucoes/{execucao_id}/cancelar");
            return self.postar(&cancelar, json!({})).await.map(|_| ());
        };
        ouvido?;
        let resposta = self.conversa.try_update(Conversa::terminar);
        match resposta.filter(|r| !r.is_empty()) {
            Some(resposta) => self.guardar_mensagem(&id, "assistant", &resposta).await,
            None => Ok(()),
        }
    }

    /// Grava a pergunta na conversa do zylos, criada agora se for a primeira, e devolve o id. O
    /// texto das páginas não é gravado.
    async fn guardar_pergunta(self, pergunta: &str) -> Result<String, String> {
        let mut id = self.conversa_id.get_untracked();
        if id.is_empty() {
            let nome: String = pergunta.chars().take(MAX_NOME).collect();
            let nova = json!({ "name": nome, "bot_id": self.bot.get_untracked() });
            let nova = self.postar("/api/v1/threads", nova).await?;
            let nova: Guardada = serde_json::from_value(nova).map_err(|e| e.to_string())?;
            id.clone_from(&nova.id);
            self.guardadas.update(|gs| gs.insert(0, nova));
            self.conversa_id.set(id.clone());
        }
        self.guardar_mensagem(&id, "user", pergunta).await?;
        Ok(id)
    }

    async fn guardar_mensagem(self, id: &str, de: &str, texto: &str) -> Result<(), String> {
        let mensagem = json!({ "role": de, "content": texto });
        self.postar(&format!("/api/v1/threads/{id}/messages"), mensagem)
            .await
            .map(|_| ())
    }

    /// A aba do alvo, se pode ser lida, e os sites liberados agora.
    async fn achar_aba(self, alvo: Alvo) -> Result<(Aba, Vec<Site>), Aviso> {
        // A lista pode ter mudado no zylos desde a última leitura.
        self.buscar_sites().await.map_err(Aviso::Frase)?;
        let sites = self.sites.get_untracked();
        let abas = Chrome.abas().await.map_err(Aviso::Frase)?;
        let aba = abas.into_iter().find(|a| match alvo {
            Alvo::AbaAtual | Alvo::Trecho => a.ativa,
            Alvo::Aba(id) => a.id == id,
        });
        let aba = aba.ok_or_else(|| Aviso::Frase("Esta aba foi fechada.".to_string()))?;
        match impedimento(&aba.url, &sites) {
            Some(aviso) => Err(aviso),
            None => Ok((aba, sites)),
        }
    }

    async fn ler(self, alvo: Alvo) -> Result<Lida, Aviso> {
        let (aba, sites) = self.achar_aba(alvo).await?;
        let lida = ler_aba(&Chrome, aba.id, alvo == Alvo::Trecho, &sites).await;
        let mut lida = lida.map_err(Aviso::Frase)?;
        for pagina in lida.paginas.iter_mut().filter(|p| p.pdf.is_some()) {
            let resposta = self.postar("/api/v1/extensao/pdf", json!(pagina)).await;
            *pagina = resposta.and_then(entender).map_err(Aviso::Frase)?;
        }
        if lida.titulo.is_empty() {
            lida.titulo = lida
                .paginas
                .first()
                .map(|p| p.titulo.clone())
                .unwrap_or_default();
        }
        Ok(lida)
    }

    async fn carregar(self) {
        let feito = async {
            self.buscar_sites().await?;
            self.bots
                .set(campo(self.buscar("/api/v1/bots").await?, "bots")?);
            let guardadas = self.buscar("/api/v1/threads").await?;
            self.guardadas.set(campo(guardadas, "threads")?);
            let projetos = self.buscar("/api/v1/projetos").await?;
            self.projetos.set(campo(projetos, "projetos")?);
            // Zylos sem a parte do tribunal não tem esta rota.
            if let Ok(peticoes) = self.buscar("/api/v1/peticoes").await {
                let mut peticoes: Vec<Peticao> = campo(peticoes, "protocolos")?;
                peticoes.retain(|p| ["conferido", "nao_confirmado"].contains(&p.situacao.as_str()));
                self.peticoes.set(peticoes);
            }
            Ok::<_, String>(())
        };
        if let Err(erro) = feito.await {
            self.avisar(erro);
        }
    }

    async fn buscar_sites(self) -> Result<(), String> {
        let resposta = self.buscar("/api/v1/extensao/sites").await?;
        self.sites.set(campo(resposta, "sites")?);
        Ok(())
    }

    /// A pessoa desligou a extensão no zylos.
    fn largar_tudo(self) {
        self.parar();
        self.fazer.parar();
        self.conversa_nova();
        self.anexos.set(Vec::new());
        self.abas.set(Vec::new());
        self.sites.set(Vec::new());
        self.peticoes.set(Vec::new());
        spawn_local(async move {
            if let Err(erro) = largar_permissoes().await {
                self.avisar(erro);
            }
        });
    }

    pub(crate) async fn buscar(self, rota: &str) -> Result<Value, String> {
        let canal = self.canal.get_value();
        canal.pedir(Metodo::Get, rota, None).await
    }

    pub(crate) async fn postar(self, rota: &str, corpo: Value) -> Result<Value, String> {
        let canal = self.canal.get_value();
        canal.pedir(Metodo::Post, rota, Some(corpo)).await
    }

    pub(crate) fn avisar(self, frase: impl Into<String>) {
        self.aviso.set(Some(Aviso::Frase(frase.into())));
    }
}

/// Por que a página em `url` não pode ser lida.
fn impedimento(url: &str, sites: &[Site]) -> Option<Aviso> {
    if url.is_empty() {
        return Some(Aviso::SemAcesso);
    }
    let frase = |frase: &str| Some(Aviso::Frase(frase.to_string()));
    let Some(host) = host_da_url(url) else {
        return frase("Esta aba não é uma página de site.");
    };
    match avaliar(url, sites) {
        Veredito::Liberado => None,
        Veredito::NaoLiberado => Some(Aviso::NaoLiberado(host)),
        Veredito::Bloqueado { .. } => frase("O zylos não lê páginas de banco, senha ou login."),
    }
}

pub(crate) fn campo<T: DeserializeOwned>(mut resposta: Value, nome: &str) -> Result<T, String> {
    entender(resposta[nome].take())
}

fn entender<T: DeserializeOwned>(resposta: Value) -> Result<T, String> {
    serde_json::from_value(resposta)
        .map_err(|_| "O zylos respondeu algo que o painel não entende.".to_string())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn cada_impedimento_diz_o_que_a_pessoa_pode_fazer() {
        let sites = [Site {
            host: "liberado.test".into(),
            com_subdominios: false,
        }];
        let porque = |url| impedimento(url, &sites);
        assert_eq!(porque("https://liberado.test/a"), None);
        assert_eq!(porque(""), Some(Aviso::SemAcesso));
        assert_eq!(
            porque("https://outro.test/a"),
            Some(Aviso::NaoLiberado("outro.test".into()))
        );
        let frase = |f: &str| Some(Aviso::Frase(f.into()));
        assert_eq!(
            porque("https://www.itau.com.br/"),
            frase("O zylos não lê páginas de banco, senha ou login.")
        );
        assert_eq!(
            porque("chrome://settings"),
            frase("Esta aba não é uma página de site.")
        );
    }
}
