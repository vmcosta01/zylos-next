//! Perfil dos especialistas mais usados, salvo em disco entre sessões
//! (ideia do perfil quente do Tundra, escrita do zero).
//!
//! O cache conta quantas vezes cada especialista foi pedido. O perfil guarda
//! essas contas num arquivo de texto pequeno; ao abrir o modelo de novo, os
//! mais usados de cada camada são lidos para o cache antes da primeira
//! pergunta. O perfil só muda o que está no cache, nunca a resposta.
//!
//! Formato (texto, uma linha por especialista):
//!
//! ```text
//! zylos-perfil-especialistas 1
//! <camada> <especialista> <contagem>
//! ```

use crate::cache::Chave;
use crate::tronco::ModeloMotor;
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

const CABECALHO: &str = "zylos-perfil-especialistas 1";

/// Erro ao ler ou gravar o perfil.
#[derive(Debug)]
pub enum ErroPerfil {
    /// Falha de E/S.
    Io(io::Error),
    /// Arquivo que não segue o formato (linha e motivo).
    Formato(String),
}

impl From<io::Error> for ErroPerfil {
    fn from(e: io::Error) -> Self {
        ErroPerfil::Io(e)
    }
}

/// Contagem de pedidos por especialista.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Perfil {
    contagens: BTreeMap<(u16, u16), u64>,
}

impl Perfil {
    // peça solta: os testes montam um perfil sem rodar o modelo
    /// Perfil a partir das contagens do cache (por exemplo,
    /// `ArquivoEspecialistas::usos`). Chaves repetidas somam.
    pub fn das_contagens(usos: &[(Chave, u64)]) -> Self {
        let mut perfil = Perfil::default();
        perfil.somar(usos);
        perfil
    }

    /// Soma mais contagens ao perfil (por exemplo, as de uma sessão nova
    /// sobre o perfil salvo da anterior).
    pub fn somar(&mut self, usos: &[(Chave, u64)]) {
        for &(chave, n) in usos {
            let atual = self
                .contagens
                .entry((chave.camada, chave.especialista))
                .or_insert(0);
            *atual = atual.saturating_add(n);
        }
    }

    /// Quantos especialistas têm contagem.
    pub fn len(&self) -> usize {
        self.contagens.len()
    }

    /// Se o perfil está vazio.
    pub fn is_empty(&self) -> bool {
        self.contagens.is_empty()
    }

    /// Os até `n` especialistas mais pedidos da camada, do mais pedido ao
    /// menos; empate vai para o menor índice.
    pub fn mais_usados(&self, camada: u16, n: usize) -> Vec<usize> {
        let mut da_camada: Vec<(u16, u64)> = self
            .contagens
            .range((camada, 0)..=(camada, u16::MAX))
            .filter(|&(_, &c)| c > 0)
            .map(|(&(_, e), &c)| (e, c))
            .collect();
        da_camada.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        da_camada
            .into_iter()
            .take(n)
            .map(|(e, _)| e as usize)
            .collect()
    }

    /// Texto do perfil no formato do arquivo.
    pub fn para_texto(&self) -> String {
        let mut texto = String::with_capacity(16 + self.contagens.len() * 16);
        texto.push_str(CABECALHO);
        texto.push('\n');
        for (&(camada, especialista), &n) in &self.contagens {
            texto.push_str(&format!("{camada} {especialista} {n}\n"));
        }
        texto
    }

    /// Lê o texto do perfil, recusando cabeçalho errado, linha malformada e
    /// especialista repetido.
    pub fn do_texto(texto: &str) -> Result<Self, ErroPerfil> {
        let mut linhas = texto.lines();
        if linhas.next() != Some(CABECALHO) {
            return Err(ErroPerfil::Formato("cabeçalho".into()));
        }
        let mut perfil = Perfil::default();
        for (numero, linha) in linhas.enumerate() {
            if linha.trim().is_empty() {
                continue;
            }
            let partes: Vec<&str> = linha.split_whitespace().collect();
            let erro = || ErroPerfil::Formato(format!("linha {}: {linha:?}", numero + 2));
            let [camada, especialista, n] = partes.as_slice() else {
                return Err(erro());
            };
            let camada: u16 = camada.parse().map_err(|_| erro())?;
            let especialista: u16 = especialista.parse().map_err(|_| erro())?;
            let n: u64 = n.parse().map_err(|_| erro())?;
            if perfil.contagens.insert((camada, especialista), n).is_some() {
                return Err(erro());
            }
        }
        Ok(perfil)
    }

    /// Grava o perfil sem deixar arquivo pela metade: escreve num `.tmp` ao
    /// lado, com o número do processo no nome (dois motores abertos não
    /// pisam um no outro), e troca pelo nome final.
    pub fn salvar(&self, caminho: &Path) -> Result<(), ErroPerfil> {
        let mut tmp = caminho.as_os_str().to_os_string();
        tmp.push(format!(".tmp-{}", std::process::id()));
        let tmp = PathBuf::from(tmp);
        {
            let mut arq = File::create(&tmp)?;
            arq.write_all(self.para_texto().as_bytes())?;
            arq.sync_all()?;
        }
        fs::rename(&tmp, caminho)?;
        Ok(())
    }

    /// Lê o perfil gravado. Arquivo que não existe dá perfil vazio.
    pub fn carregar(caminho: &Path) -> Result<Self, ErroPerfil> {
        match fs::read_to_string(caminho) {
            Ok(texto) => Self::do_texto(&texto),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Perfil::default()),
            Err(e) => Err(ErroPerfil::Io(e)),
        }
    }

    /// Os `quantos` pares camada/especialista de maior contagem no total
    /// (empate: menor camada, depois menor especialista), agrupados por
    /// camada em ordem crescente; cada lista na ordem de contagem.
    pub fn mais_usados_no_geral(&self, quantos: usize) -> Vec<(u16, Vec<usize>)> {
        let mut todos: Vec<(u16, u16, u64)> = self
            .contagens
            .iter()
            .filter(|&(_, &c)| c > 0)
            .map(|(&(camada, e), &c)| (camada, e, c))
            .collect();
        todos.sort_by(|a, b| b.2.cmp(&a.2).then(a.0.cmp(&b.0)).then(a.1.cmp(&b.1)));
        todos.truncate(quantos);
        let mut agrupado: BTreeMap<u16, Vec<usize>> = BTreeMap::new();
        for (camada, e, _) in todos {
            agrupado.entry(camada).or_default().push(usize::from(e));
        }
        agrupado.into_iter().collect()
    }

    /// Fixa na placa os especialistas mais usados no geral, até `mb`
    /// megabytes de pesos. Devolve quantos subiram (cada camada sobe só se
    /// couber inteira no que resta da placa).
    pub fn fixar_na_placa(&self, m: &ModeloMotor, mb: usize) -> usize {
        let Some(bytes) = m
            .camadas
            .first()
            .and_then(|c| c.moe.bytes_por_especialista())
            .filter(|&b| b > 0)
        else {
            return 0;
        };
        let quantos = mb.saturating_mul(1 << 20) / bytes;
        self.mais_usados_no_geral(quantos)
            .into_iter()
            .filter_map(|(c, indices)| {
                Some(m.camadas.get(usize::from(c))?.moe.fixar_na_placa(&indices))
            })
            .sum()
    }

    /// Lê para o cache os até `por_camada` especialistas mais usados de
    /// cada camada do modelo (a camada `i` do perfil é a camada `i` do
    /// tronco). Só muda o cache.
    pub fn aquecer(&self, m: &ModeloMotor, por_camada: usize) {
        for (i, camada) in m.camadas.iter().enumerate() {
            let Ok(i) = u16::try_from(i) else {
                break;
            };
            let indices = self.mais_usados(i, por_camada);
            if !indices.is_empty() {
                camada.moe.aquecer(&indices);
            }
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn chave(camada: u16, especialista: u16) -> Chave {
        Chave {
            camada,
            especialista,
        }
    }

    #[test]
    fn texto_vai_e_volta_e_mais_usados_seguem_a_contagem() {
        let mut perfil = Perfil::das_contagens(&[
            (chave(0, 7), 3),
            (chave(0, 2), 9),
            (chave(0, 5), 3),
            (chave(1, 1), 4),
        ]);
        perfil.somar(&[(chave(0, 7), 1)]);
        assert_eq!(perfil.len(), 4);
        assert_eq!(perfil.mais_usados(0, 2), vec![2, 7]);
        // Empate (5 e 7 com 3 antes da soma) vai para o menor índice.
        assert_eq!(perfil.mais_usados(0, 10), vec![2, 7, 5]);
        assert_eq!(perfil.mais_usados(1, 10), vec![1]);
        assert!(perfil.mais_usados(2, 10).is_empty());
        // Contagem zero não ocupa vaga.
        let zero = Perfil::das_contagens(&[(chave(4, 1), 0), (chave(4, 2), 1)]);
        assert_eq!(zero.mais_usados(4, 10), vec![2]);
        let volta = Perfil::do_texto(&perfil.para_texto()).unwrap();
        assert_eq!(volta, perfil);
    }

    #[test]
    fn texto_malformado_e_recusado() {
        for ruim in [
            "",
            "outro 1\n",
            "zylos-perfil-especialistas 1\n0 1\n",
            "zylos-perfil-especialistas 1\n0 1 x\n",
            "zylos-perfil-especialistas 1\n70000 1 2\n",
            "zylos-perfil-especialistas 1\n0 1 2\n0 1 3\n",
        ] {
            assert!(Perfil::do_texto(ruim).is_err(), "{ruim:?}");
        }
        assert!(Perfil::do_texto("zylos-perfil-especialistas 1\n\n")
            .unwrap()
            .is_empty());
    }

    #[test]
    fn salvar_e_carregar_do_disco() {
        let caminho = std::env::temp_dir().join(format!("zylos-perfil-{}.txt", std::process::id()));
        let _ = fs::remove_file(&caminho);
        assert!(Perfil::carregar(&caminho).unwrap().is_empty());
        let perfil = Perfil::das_contagens(&[(chave(3, 4), 5)]);
        perfil.salvar(&caminho).unwrap();
        assert_eq!(Perfil::carregar(&caminho).unwrap(), perfil);
        fs::remove_file(&caminho).unwrap();
    }
}
