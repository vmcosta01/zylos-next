//! As mãos de verdade: uma aba do navegador, e o zylos ou o modelo dizendo o próximo passo.

use std::cell::{Cell, RefCell};

use serde_json::{json, Value};
use zylos_extensao_nucleo::acao::{entender, Desfecho, Passo, Proposta, Tela};
use zylos_extensao_nucleo::mensagem::Metodo;
use zylos_extensao_nucleo::sites::{avaliar, host_da_url, Site, Veredito};

use crate::canal::Canal;
use crate::conversa::Conversa;
use crate::navegador::{Conteudo, Navegador};
use crate::passos::{Feito, Maos, Vista};

/// Limites de `feitos` em `POST /extensao/agir`.
const MAX_FEITOS: usize = 60;
const MAX_FEITO: usize = 300;

const MUDOU: &str = "a página mudou; olhe de novo";

/// Quem propõe os passos.
#[derive(Clone, Debug, PartialEq)]
pub enum Conducao {
    /// O modelo do bot, a partir do pedido da pessoa.
    Modelo { bot: String, pedido: String },
    /// Uma petição pronta: o zylos conhece a ordem das telas (F86).
    Peticao { id: String },
}

pub struct NaAba<N: Navegador> {
    canal: Canal,
    navegador: N,
    aba: i32,
    sites: Vec<Site>,
    conducao: Conducao,
    /// Número deste pedido no registro.
    volta: u64,
    ordem: Cell<u64>,
    /// Quantos feitos a rota da petição já recebeu.
    contados: Cell<usize>,
    /// Arquivos que a pessoa escolheu no cartão.
    escolhidos: RefCell<Vec<Conteudo>>,
    parado: Cell<bool>,
}

impl<N: Navegador> NaAba<N> {
    pub fn nova(
        canal: Canal,
        navegador: N,
        aba: i32,
        sites: Vec<Site>,
        conducao: Conducao,
    ) -> Self {
        Self {
            canal,
            navegador,
            aba,
            sites,
            conducao,
            volta: js_sys::Date::now() as u64,
            ordem: Cell::new(0),
            contados: Cell::new(0),
            escolhidos: RefCell::default(),
            parado: Cell::new(false),
        }
    }

    pub fn escolher_arquivos(&self, conteudos: Vec<Conteudo>) {
        self.escolhidos.replace(conteudos);
    }

    /// Daqui em diante nenhum passo começa.
    pub fn parar(&self) {
        self.parado.set(true);
    }

    pub fn parado(&self) -> bool {
        self.parado.get()
    }

    async fn postar(&self, rota: &str, corpo: Value) -> Result<Value, String> {
        self.canal.pedir(Metodo::Post, rota, Some(corpo)).await
    }

    /// `/api/v1/peticoes/{id}`, quando é uma petição que conduz.
    fn rota_da_peticao(&self) -> Option<String> {
        match &self.conducao {
            Conducao::Peticao { id } => Some(format!("/api/v1/peticoes/{id}")),
            Conducao::Modelo { .. } => None,
        }
    }

    /// Uma pergunta ao modelo; devolve o texto da resposta.
    async fn perguntar(&self, corpo: Value) -> Result<String, String> {
        let execucao = self.postar("/api/v1/extensao/agir", corpo).await?;
        let eventos = execucao["eventos"]
            .as_str()
            .ok_or("O zylos não começou a resposta.")?;
        let mut conversa = Conversa::default();
        self.canal.ouvir(eventos, |e| conversa.aplicar(&e)).await?;
        match conversa.erro.take() {
            Some(erro) => Err(erro),
            None => Ok(conversa.terminar()),
        }
    }

    async fn propor_do_modelo(
        &self,
        bot: &str,
        pedido: &str,
        vista: &Vista,
        antes: &[Feito],
    ) -> Result<Proposta, String> {
        let ultimos = antes
            .iter()
            .skip(antes.len().saturating_sub(MAX_FEITOS - 1));
        let mut feitos: Vec<String> = ultimos.map(|f| cortar(&f.frase())).collect();
        let mut motivo = String::new();
        for _ in 0..2 {
            let corpo = json!({
                "bot": bot, "pedido": pedido, "tela": vista.tela, "feitos": feitos,
            });
            match entender(&self.perguntar(corpo).await?, &vista.tela) {
                Ok(proposta) => return Ok(proposta),
                Err(erro) => motivo = erro,
            }
            feitos.push(cortar(&format!(
                "sua resposta anterior não valeu: {motivo}"
            )));
        }
        Err(format!(
            "O modelo não respondeu do jeito esperado: {motivo}"
        ))
    }

    /// A petição recebe só o que foi feito depois da última proposta dela.
    async fn propor_da_peticao(
        &self,
        rota: &str,
        vista: &Vista,
        antes: &[Feito],
    ) -> Result<Proposta, String> {
        let novos = antes.iter().skip(self.contados.replace(antes.len()));
        let feitos: Vec<Value> = novos
            .map(|f| json!({ "passo": f.passo, "desfecho": f.desfecho }))
            .collect();
        let corpo = json!({ "tela": vista.tela, "feitos": feitos });
        let proposta = self.postar(&format!("{rota}/pje"), corpo).await?;
        serde_json::from_value(proposta).map_err(|e| e.to_string())
    }

    /// O arquivo conferido pela pessoa: escolhido por ela no cartão, ou da petição pronta.
    async fn conteudo(&self, sha256: &str, rota: &str) -> Result<Conteudo, String> {
        if rota.is_empty() {
            let escolhidos = self.escolhidos.borrow();
            let achado = escolhidos.iter().find(|c| c.sha256 == sha256).cloned();
            return achado.ok_or_else(|| "falta escolher o arquivo".to_string());
        }
        let prontos = self.rota_da_peticao().map(|r| format!("{r}/prontos/"));
        if !prontos.is_some_and(|p| rota.starts_with(&p)) {
            return Err("este arquivo não é desta petição".to_string());
        }
        let resposta = self.canal.pedir(Metodo::Get, rota, None).await?;
        serde_json::from_value(resposta).map_err(|e| e.to_string())
    }

    /// Leva para o zylos o arquivo que saiu da página.
    async fn entregar(&self, rota: &str, lido: &str) -> Result<String, String> {
        let conteudo: Conteudo = serde_json::from_str(lido).map_err(|e| e.to_string())?;
        self.postar(rota, json!(conteudo)).await?;
        Ok(conteudo.nome)
    }
}

impl<N: Navegador> Maos for NaAba<N> {
    async fn olhar(&self) -> Result<Vista, String> {
        olhar_aba(&self.navegador, self.aba, &self.sites).await
    }

    async fn propor(&self, vista: &Vista, antes: &[Feito]) -> Result<Proposta, String> {
        match &self.conducao {
            Conducao::Modelo { bot, pedido } => {
                self.propor_do_modelo(bot, pedido, vista, antes).await
            }
            Conducao::Peticao { .. } => {
                let rota = self.rota_da_peticao().unwrap_or_default();
                self.propor_da_peticao(&rota, vista, antes).await
            }
        }
    }

    async fn registrar(
        &self,
        vista: &Vista,
        passo: &Passo,
        sim: bool,
        desfecho: Option<&Desfecho>,
    ) -> Result<(), String> {
        if desfecho.is_none() {
            if self.parado() {
                return Err("Parado.".to_string());
            }
            self.ordem.set(self.ordem.get() + 1);
        }
        let texto = desfecho.map(|d| match d {
            Desfecho::Feito { .. } => "feito".to_string(),
            Desfecho::NaoFeito { motivo } => format!("não feito: {motivo}"),
            Desfecho::Incerto { motivo } => format!("incerto: {motivo}"),
        });
        // O valor digitado não vai para o registro.
        let corpo = json!({
            "volta": self.volta,
            "ordem": self.ordem.get(),
            "fase": if desfecho.is_none() { "intencao" } else { "desfecho" },
            "acao": match passo {
                Passo::Preencher { .. } => "preencher",
                Passo::Escolher { .. } => "escolher",
                Passo::Marcar { .. } => "marcar",
                Passo::Anexar { .. } => "anexar",
                Passo::Clicar { .. } => "clicar",
                Passo::Baixar { .. } => "baixar",
            },
            "controle": vista.nome(passo),
            "site": host_da_url(&vista.tela.url),
            "sim": sim,
            "desfecho": texto,
        });
        self.postar("/api/v1/extensao/registro", corpo)
            .await
            .map(|_| ())
    }

    async fn gastar_sim(&self, sim: &str, vista: &Vista) -> Result<(), String> {
        let rota = self.rota_da_peticao().ok_or("este sim não é daqui")?;
        let corpo = json!({ "sim": sim, "tela": vista.tela });
        self.postar(&format!("{rota}/pje/sim"), corpo)
            .await
            .map(|_| ())
    }

    async fn agir(&self, vista: &Vista, passo: &Passo) -> Result<Desfecho, String> {
        let nao = |motivo: String| Ok(Desfecho::NaoFeito { motivo });
        // A pessoa pode ter parado enquanto a intenção ou o sim iam para o zylos.
        if self.parado() {
            return nao("Parado.".to_string());
        }
        let Some((quadro, selo)) = vista.onde(passo.selo()) else {
            return nao(MUDOU.to_string());
        };
        let mut conteudos = Vec::new();
        if let Passo::Anexar { arquivos, .. } = passo {
            for arquivo in arquivos {
                match self.conteudo(&arquivo.sha256, &arquivo.rota).await {
                    Ok(conteudo) => conteudos.push(conteudo),
                    Err(motivo) => return nao(motivo),
                }
            }
        }
        let recibo = self.rota_da_peticao().map(|r| format!("{r}/pje/recibo"));
        if matches!(passo, Passo::Baixar { rota, .. } if Some(rota) != recibo.as_ref()) {
            return nao("este passo não é permitido".to_string());
        }
        let clique = matches!(passo, Passo::Clicar { .. });
        let impressao = clique.then_some(quadro.impressao.as_str());
        let desfecho = self
            .navegador
            .agir(
                self.aba,
                &quadro.documento,
                &passo.com_selo(selo),
                impressao,
                &conteudos,
            )
            .await?;
        match (passo, desfecho) {
            (Passo::Baixar { rota, .. }, Desfecho::Feito { lido }) => {
                Ok(match self.entregar(rota, &lido).await {
                    Ok(lido) => Desfecho::Feito { lido },
                    Err(motivo) => Desfecho::NaoFeito { motivo },
                })
            }
            (_, desfecho) => Ok(desfecho),
        }
    }

    async fn esperar(&self, ms: u32) {
        gloo_timers::future::TimeoutFuture::new(ms).await;
    }

    fn paciencia(&self) -> f64 {
        match self.conducao {
            _ if self.parado() => 0.0,
            Conducao::Peticao { .. } => 60_000.0,
            // Em página comum o anexo pode não aparecer em lugar nenhum.
            Conducao::Modelo { .. } => 3_000.0,
        }
    }

    fn agora(&self) -> f64 {
        js_sys::Date::now()
    }
}

fn cortar(frase: &str) -> String {
    frase.chars().take(MAX_FEITO).collect()
}

/// Esquema, host e porta.
fn origem(url: &str) -> Option<&str> {
    host_da_url(url)?;
    let inicio = url.find("://")? + 3;
    let fim = url.get(inicio..)?.find(['/', '?', '#']);
    url.get(..fim.map_or(url.len(), |f| inicio + f))
}

/// As telas de uma aba: a do topo e as dos quadros do mesmo endereço que estão à mostra.
async fn olhar_aba(navegador: &impl Navegador, aba: i32, sites: &[Site]) -> Result<Vista, String> {
    let endereco = || async {
        let mut abas = navegador.abas().await?.into_iter();
        let achada = abas.find(|a| a.id == aba).map(|a| a.url);
        achada.ok_or_else(|| "a aba foi fechada".to_string())
    };
    let url = endereco().await?;
    if avaliar(&url, sites) != Veredito::Liberado {
        return Err("a página foi para um site que não está liberado".to_string());
    }
    let mut quadros = navegador.quadros(aba).await?;
    quadros.sort_by_key(|q| !q.topo);
    let mut telas: Vec<(String, Tela)> = Vec::new();
    for quadro in quadros {
        if quadro.topo {
            if quadro.url != url {
                return Err(MUDOU.to_string());
            }
            let tela = navegador.olhar(aba, &quadro.documento).await?;
            telas.push((quadro.documento, tela));
        } else if origem(&quadro.url) == origem(&url) {
            // Quadro que não está à mostra devolve erro.
            if let Ok(tela) = navegador.olhar(aba, &quadro.documento).await {
                telas.push((quadro.documento, tela));
            }
        }
    }
    if endereco().await? != url {
        return Err(MUDOU.to_string());
    }
    Vista::juntar(telas).ok_or_else(|| MUDOU.to_string())
}

#[cfg(test)]
mod testes {
    use super::*;
    use futures::executor::block_on;
    use std::collections::HashMap;

    use crate::navegador::{Aba, Quadro};
    use zylos_extensao_nucleo::pagina::Pagina;

    struct Falso {
        abas: RefCell<Vec<Aba>>,
        quadros: Vec<Quadro>,
        telas: HashMap<String, Result<Tela, String>>,
        mudou: bool,
    }

    impl Falso {
        fn nova() -> Self {
            Self {
                abas: RefCell::new(vec![Aba {
                    id: 1,
                    titulo: "t".to_string(),
                    url: "https://exemplo.com/pagina".to_string(),
                    ativa: true,
                }]),
                quadros: Vec::new(),
                telas: HashMap::new(),
                mudou: false,
            }
        }

        fn com_quadros(mut self, quadros: Vec<Quadro>) -> Self {
            self.quadros = quadros;
            self
        }

        fn com_tela(mut self, documento: &str, tela: Result<Tela, String>) -> Self {
            self.telas.insert(documento.to_string(), tela);
            self
        }
    }

    impl Navegador for Falso {
        async fn abas(&self) -> Result<Vec<Aba>, String> {
            let mut abas = self.abas.borrow().clone();
            if self.mudou {
                if let Some(aba) = abas.iter_mut().find(|a| a.id == 1) {
                    aba.url = "https://exemplo.com/outra".to_string();
                }
            }
            Ok(abas)
        }

        async fn quadros(&self, _aba: i32) -> Result<Vec<Quadro>, String> {
            Ok(self.quadros.clone())
        }

        async fn ler(&self, _aba: i32, _documento: &str, _trecho: bool) -> Result<Pagina, String> {
            Err("sem ler".to_string())
        }

        async fn olhar(&self, _aba: i32, documento: &str) -> Result<Tela, String> {
            match self.telas.get(documento) {
                Some(Ok(tela)) => Ok(tela.clone()),
                Some(Err(motivo)) => Err(motivo.clone()),
                None => Err("sem tela".to_string()),
            }
        }

        async fn agir(
            &self,
            _aba: i32,
            _documento: &str,
            _passo: &Passo,
            _impressao: Option<&str>,
            _conteudos: &[Conteudo],
        ) -> Result<Desfecho, String> {
            Ok(Desfecho::Feito {
                lido: String::new(),
            })
        }
    }

    fn tela(url: &str) -> Tela {
        Tela {
            impressao: String::new(),
            marca: String::new(),
            controles: Vec::new(),
            texto: String::new(),
            retirados: 0,
            cortada: false,
            url: url.to_string(),
            titulo: String::new(),
        }
    }

    fn quadro(documento: &str, url: &str, topo: bool) -> Quadro {
        Quadro {
            documento: documento.to_string(),
            url: url.to_string(),
            topo,
            filhos: 0,
        }
    }

    fn sites() -> Vec<Site> {
        vec![Site {
            host: "exemplo.com".to_string(),
            com_subdominios: false,
        }]
    }

    #[test]
    fn quadro_de_outra_origem_nao_e_olhado() {
        let falso = Falso::nova()
            .com_quadros(vec![
                quadro("topo", "https://exemplo.com/pagina", true),
                quadro("filho", "https://outro.com/quadro", false),
            ])
            .com_tela("topo", Ok(tela("https://exemplo.com/pagina")))
            .com_tela("filho", Ok(tela("https://outro.com/quadro")));
        let vista = block_on(olhar_aba(&falso, 1, &sites())).unwrap();
        assert_eq!(vista.quadros.len(), 1);
    }

    #[test]
    fn quadro_que_falha_e_pulado() {
        let falso = Falso::nova()
            .com_quadros(vec![
                quadro("topo", "https://exemplo.com/pagina", true),
                quadro("filho", "https://exemplo.com/quadro", false),
            ])
            .com_tela("topo", Ok(tela("https://exemplo.com/pagina")))
            .com_tela("filho", Err("sumiu".to_string()));
        let vista = block_on(olhar_aba(&falso, 1, &sites())).unwrap();
        assert_eq!(vista.quadros.len(), 1);
    }

    #[test]
    fn aba_que_muda_de_endereco_no_meio_da_olhada_da_erro() {
        let mut falso = Falso::nova()
            .com_quadros(vec![quadro("topo", "https://exemplo.com/pagina", true)])
            .com_tela("topo", Ok(tela("https://exemplo.com/pagina")));
        falso.mudou = true;
        let erro = block_on(olhar_aba(&falso, 1, &sites())).unwrap_err();
        assert_eq!(erro, "a página mudou; olhe de novo");
    }

    #[test]
    fn site_nao_liberado_nao_e_olhado() {
        let falso =
            Falso::nova().com_quadros(vec![quadro("topo", "https://exemplo.com/pagina", true)]);
        let erro = block_on(olhar_aba(&falso, 1, &[])).unwrap_err();
        assert_eq!(erro, "a página foi para um site que não está liberado");
    }

    #[test]
    fn origem_vai_ate_a_porta() {
        for (url, certa) in [
            ("https://exemplo.com/caminho?x=1", "https://exemplo.com"),
            ("https://exemplo.com:8443?x=/", "https://exemplo.com:8443"),
            ("http://sub.exemplo.com:80", "http://sub.exemplo.com:80"),
        ] {
            assert_eq!(origem(url), Some(certa));
        }
        assert_eq!(origem("about:srcdoc"), None);
    }
}
