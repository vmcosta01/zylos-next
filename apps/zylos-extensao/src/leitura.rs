//! O que pode ser lido, e quando a leitura vai para o lixo.

use zylos_extensao_nucleo::pagina::Pagina;
use zylos_extensao_nucleo::sites::{avaliar, Site, Veredito};

use crate::navegador::{Aba, Navegador};

const MUDOU: &str = "a página mudou durante a leitura";

/// O que saiu de uma aba.
#[derive(Debug, Clone, PartialEq)]
pub struct Lida {
    pub titulo: String,
    pub url: String,
    /// O documento do topo e os quadros de site liberado.
    pub paginas: Vec<Pagina>,
    /// Quadros que ficaram de fora.
    pub quadros_pulados: usize,
}

/// Lê a aba, ou só o trecho selecionado nela. Nada entra na página antes de o site dela estar
/// em `sites`, os que a pessoa liberou no zylos.
pub async fn ler_aba(
    navegador: &impl Navegador,
    id: i32,
    trecho: bool,
    sites: &[Site],
) -> Result<Lida, String> {
    let aba = achar_aba(navegador, id).await?;
    match avaliar(&aba.url, sites) {
        Veredito::Liberado => {}
        Veredito::NaoLiberado => return Err("este site não está liberado".to_string()),
        Veredito::Bloqueado { motivo } => return Err(motivo),
    }
    let mut quadros = navegador.quadros(id).await?;
    // O topo primeiro. Se não é o endereço conferido acima, a aba navegou no meio.
    quadros.sort_by_key(|q| !q.topo);
    if !quadros.first().is_some_and(|q| q.topo && q.url == aba.url) {
        return Err(MUDOU.to_string());
    }
    let total = 1 + quadros.iter().map(|q| q.filhos).sum::<usize>();
    let mut paginas = Vec::new();
    let mut sem_trecho = None;
    for quadro in quadros {
        if avaliar(&quadro.url, sites) != Veredito::Liberado {
            continue;
        }
        match navegador.ler(id, &quadro.documento, trecho).await {
            Ok(pagina) => paginas.push(pagina),
            // A seleção está num documento só; nos outros a leitura falha.
            Err(erro) if trecho => sem_trecho = Some(erro),
            Err(erro) => return Err(erro),
        }
    }
    if achar_aba(navegador, id).await?.url != aba.url {
        return Err(MUDOU.to_string());
    }
    if let (true, Some(erro)) = (paginas.is_empty(), sem_trecho) {
        return Err(erro);
    }
    Ok(Lida {
        titulo: aba.titulo,
        url: aba.url,
        // O visor de PDF do navegador é um quadro, mas não é outra página.
        quadros_pulados: if trecho || paginas.iter().any(|p| p.pdf.is_some()) {
            0
        } else {
            total.saturating_sub(paginas.len())
        },
        paginas,
    })
}

async fn achar_aba(navegador: &impl Navegador, id: i32) -> Result<Aba, String> {
    let abas = navegador.abas().await?;
    abas.into_iter()
        .find(|a| a.id == id)
        .ok_or_else(|| "a aba foi fechada".to_string())
}

#[cfg(test)]
mod testes {
    use std::cell::RefCell;

    use futures::executor::block_on;

    use super::*;
    use zylos_extensao_nucleo::acao::{Desfecho, Passo, Tela};

    use crate::navegador::{Conteudo, Quadro};

    const PAGINA: &str = "https://liberado.test/a";

    /// Navegador com uma aba só; guarda o que foi pedido dentro da página.
    struct Falso {
        /// Endereço da aba em cada consulta; o último se repete.
        enderecos: RefCell<Vec<&'static str>>,
        quadros: Vec<Quadro>,
        /// Documento que tem texto selecionado.
        selecao: Option<&'static str>,
        dentro: RefCell<Vec<String>>,
    }

    impl Navegador for Falso {
        async fn abas(&self) -> Result<Vec<Aba>, String> {
            let mut enderecos = self.enderecos.borrow_mut();
            let url = if enderecos.len() > 1 {
                enderecos.remove(0)
            } else {
                enderecos[0]
            };
            Ok(vec![Aba {
                id: 7,
                titulo: "Título".into(),
                url: url.into(),
                ativa: true,
            }])
        }

        async fn quadros(&self, _aba: i32) -> Result<Vec<Quadro>, String> {
            self.dentro.borrow_mut().push("quadros".into());
            Ok(self.quadros.clone())
        }

        async fn ler(&self, _aba: i32, documento: &str, trecho: bool) -> Result<Pagina, String> {
            self.dentro.borrow_mut().push(documento.into());
            if trecho && self.selecao != Some(documento) {
                return Err("nada está selecionado".into());
            }
            Ok(pagina(documento))
        }

        async fn olhar(&self, _aba: i32, _documento: &str) -> Result<Tela, String> {
            Err("a leitura não olha controles".into())
        }

        async fn agir(
            &self,
            _aba: i32,
            _documento: &str,
            _passo: &Passo,
            _impressao: Option<&str>,
            _conteudos: &[Conteudo],
        ) -> Result<Desfecho, String> {
            Err("a leitura não age".into())
        }
    }

    fn pagina(texto: &str) -> Pagina {
        Pagina {
            url: PAGINA.into(),
            titulo: String::new(),
            texto: texto.into(),
            retirados: 0,
            ocultos: 0,
            cortada: false,
            pdf: None,
        }
    }

    fn quadro(documento: &str, url: &str, filhos: usize) -> Quadro {
        Quadro {
            documento: documento.into(),
            url: url.into(),
            topo: documento == "topo",
            filhos,
        }
    }

    /// Topo liberado com um quadro do mesmo site, um de outro site e um que não abre.
    fn falso(enderecos: &[&'static str]) -> Falso {
        Falso {
            enderecos: RefCell::new(enderecos.to_vec()),
            quadros: vec![
                quadro("outro", "https://anuncio.test/x", 0),
                quadro("topo", PAGINA, 3),
                quadro("mesmo", "https://liberado.test/b", 0),
            ],
            selecao: None,
            dentro: RefCell::default(),
        }
    }

    fn sites() -> Vec<Site> {
        vec![Site {
            host: "liberado.test".into(),
            com_subdominios: false,
        }]
    }

    #[test]
    fn le_o_topo_e_so_os_quadros_de_site_liberado() {
        let navegador = falso(&[PAGINA]);
        let lida = block_on(ler_aba(&navegador, 7, false, &sites())).unwrap();
        assert_eq!(lida.paginas, [pagina("topo"), pagina("mesmo")]);
        assert_eq!(lida.quadros_pulados, 2);
        assert_eq!(*navegador.dentro.borrow(), ["quadros", "topo", "mesmo"]);
    }

    #[test]
    fn site_nao_liberado_ou_bloqueado_nao_e_tocado() {
        for endereco in ["https://outro.test/", "https://www.bb.com.br/", ""] {
            let navegador = falso(&[endereco]);
            assert!(block_on(ler_aba(&navegador, 7, false, &sites())).is_err());
            assert!(navegador.dentro.borrow().is_empty(), "{endereco}");
        }
    }

    #[test]
    fn aba_que_navega_no_meio_e_descartada() {
        // Entre a conferência e a entrada na página.
        let mut antes = falso(&[PAGINA]);
        antes.quadros = vec![quadro("topo", "https://liberado.test/outra", 0)];
        assert_eq!(
            block_on(ler_aba(&antes, 7, false, &sites())),
            Err(MUDOU.to_string())
        );
        assert_eq!(*antes.dentro.borrow(), ["quadros"]);
        // Depois de lida.
        let depois = falso(&[PAGINA, "https://outro.test/"]);
        assert_eq!(
            block_on(ler_aba(&depois, 7, false, &sites())),
            Err(MUDOU.to_string())
        );
    }

    #[test]
    fn trecho_vem_do_documento_que_tem_a_selecao() {
        let mut navegador = falso(&[PAGINA]);
        navegador.selecao = Some("mesmo");
        let lida = block_on(ler_aba(&navegador, 7, true, &sites())).unwrap();
        assert_eq!(lida.paginas, [pagina("mesmo")]);
        navegador.selecao = None;
        let nada = block_on(ler_aba(&navegador, 7, true, &sites()));
        assert_eq!(nada, Err("nada está selecionado".to_string()));
    }
}
