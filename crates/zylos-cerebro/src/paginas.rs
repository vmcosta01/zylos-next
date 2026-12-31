//! As páginas e notas do caderno como um [`Lugar`] da busca única (F89.4).

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;

use async_trait::async_trait;
use chrono::NaiveDate;
use zylos_rag::{Embeddings, Indice};

use crate::busca::{Achado, Lugar};
use crate::cofre::{Cerebro, Pagina};
use crate::quando;

/// De quantas das melhores páginas os vizinhos também entram.
const COM_VIZINHOS: usize = 2;
/// Letras de uma página vizinha que vão para a comparação.
const TRECHO_VIZINHO: usize = 800;

pub struct Paginas {
    cerebro: Arc<Cerebro>,
    indice: Indice,
    /// Duas buscas ao mesmo tempo não atualizam o índice juntas.
    atualizando: tokio::sync::Mutex<()>,
}

/// Páginas de donos diferentes ficam em coleções diferentes: a busca de um cliente nem lê a
/// coleção do outro.
fn colecao(cliente: Option<&str>) -> String {
    match cliente {
        Some(c) => format!("cliente:{c}"),
        None => "geral".into(),
    }
}

fn como_achado(p: &Pagina, trecho: String) -> Achado {
    Achado {
        lugar: "caderno".into(),
        id: p.id.clone(),
        titulo: p.titulo.clone(),
        trecho: com_validade(&trecho, chrono::Local::now().date_naive()),
        data: Some(p.mudou_em.clone()),
        importante: p.fixada,
        troca: None,
    }
}

/// O trecho com um aviso em cada fato que já deixou de valer (F89.14).
fn com_validade(trecho: &str, hoje: NaiveDate) -> String {
    let linhas = trecho.lines().map(|linha| {
        let fim = crate::corpo::ler_fato(linha).and_then(|f| quando::terminou(&f.texto, hoje));
        match fim {
            Some(d) => format!(
                "{linha} (já não vale: terminou em {})",
                d.format("%d/%m/%Y")
            ),
            None => linha.to_string(),
        }
    });
    linhas.collect::<Vec<_>>().join("\n")
}

/// Roda `f` fora das threads do servidor: o cérebro lê e grava arquivos.
async fn no_disco<T: Send + 'static>(
    f: impl FnOnce() -> Result<T, crate::Erro> + Send + 'static,
) -> Result<T, String> {
    tokio::task::spawn_blocking(f)
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
}

impl Paginas {
    /// O índice é derivado das páginas: apagado, ele se refaz. Recusa `embeddings` de fora,
    /// porque o texto das páginas vai para eles sem máscara (F89.6).
    pub fn abrir(
        cerebro: Arc<Cerebro>,
        indice: &Path,
        embeddings: Arc<dyn Embeddings>,
    ) -> Result<Self, String> {
        if embeddings.de_fora() {
            return Err("as páginas só entram num índice feito nesta máquina".into());
        }
        Ok(Self {
            cerebro,
            indice: Indice::abrir(indice, embeddings)?,
            atualizando: tokio::sync::Mutex::default(),
        })
    }

    /// Põe em dia o índice de todos os clientes. A primeira vez de um caderno grande demora mais
    /// que o prazo de uma busca, então convém rodar isto antes, em segundo plano.
    pub async fn atualizar_tudo(&self) -> Result<(), String> {
        let cerebro = self.cerebro.clone();
        let clientes = no_disco(move || cerebro.clientes()).await?;
        let vivas: HashSet<String> = clientes.iter().map(|c| colecao(Some(c))).collect();
        for c in self.indice.colecoes()? {
            // Cliente que ficou sem página nenhuma.
            if c.nome != colecao(None) && !vivas.contains(&c.nome) {
                self.indice.apagar_colecao(&c.nome)?;
            }
        }
        for cliente in std::iter::once(None).chain(clientes.into_iter().map(Some)) {
            let paginas = self.listar(cliente.as_deref()).await?;
            self.atualizar(cliente.as_deref(), &paginas).await?;
        }
        Ok(())
    }

    /// Depois de [`crate::esquecer`]: o índice e o arquivo dele sem o que saiu.
    pub async fn enxugar(&self) -> Result<(), String> {
        self.atualizar_tudo().await?;
        self.indice.enxugar()
    }

    async fn listar(&self, cliente: Option<&str>) -> Result<Vec<Pagina>, String> {
        let (cerebro, cliente) = (self.cerebro.clone(), cliente.map(str::to_string));
        no_disco(move || cerebro.listar(cliente.as_deref())).await
    }

    /// Põe no índice as páginas de `cliente` que mudaram e tira as que sumiram.
    async fn atualizar(&self, cliente: Option<&str>, paginas: &[Pagina]) -> Result<(), String> {
        let _vez = self.atualizando.lock().await;
        let colecao = colecao(cliente);
        let guardadas: HashMap<String, String> = self
            .indice
            .documentos(&colecao)?
            .into_iter()
            .map(|d| (d.nome, d.origem))
            .collect();
        let mut vivas = HashSet::new();
        for p in paginas.iter().filter(|p| p.cliente.as_deref() == cliente) {
            vivas.insert(p.id.as_str());
            let versao = format!("versão {}", p.versao);
            if guardadas.get(&p.id) != Some(&versao) {
                let texto = format!("# {}\n\n{}", p.titulo, p.corpo);
                self.indice
                    .adicionar_sem_titulo(&colecao, &p.id, &versao, &texto)
                    .await?;
            }
        }
        for id in guardadas.keys().filter(|id| !vivas.contains(id.as_str())) {
            self.indice.remover(&colecao, id)?;
        }
        Ok(())
    }
}

#[async_trait]
impl Lugar for Paginas {
    fn nome(&self) -> &str {
        "caderno"
    }

    async fn buscar(
        &self,
        pergunta: &str,
        cliente: Option<&str>,
        limite: usize,
    ) -> Result<Vec<Achado>, String> {
        let paginas = self.listar(cliente).await?;
        let donos = if cliente.is_some() {
            vec![cliente, None]
        } else {
            vec![None]
        };
        let mut achados = Vec::new();
        for dono in donos {
            self.atualizar(dono, &paginas).await?;
            let deste = self.indice.buscar(&colecao(dono), pergunta, limite).await?;
            achados.extend(deste);
        }
        achados.sort_by(|a, b| b.nota.total_cmp(&a.nota));
        achados.truncate(limite);

        let por_id: HashMap<&str, &Pagina> = paginas.iter().map(|p| (p.id.as_str(), p)).collect();
        let mut vistas: HashSet<String> = HashSet::new();
        let mut melhores = Vec::new();
        for a in &achados {
            if vistas.insert(a.documento.clone()) {
                melhores.push(a.documento.clone());
            }
        }
        let mut saida: Vec<Achado> = achados
            .into_iter()
            .filter_map(|a| Some(como_achado(por_id.get(a.documento.as_str())?, a.texto)))
            .collect();
        // Quem uma boa página cita pode ter a outra metade da resposta sem ter as palavras da
        // pergunta no começo.
        for id in melhores.iter().take(COM_VIZINHOS) {
            let (cerebro, id) = (self.cerebro.clone(), id.clone());
            for v in no_disco(move || cerebro.citadas_por(&id)).await? {
                // Só o que esta busca pode ver, e uma vez só.
                if por_id.contains_key(v.id.as_str()) && vistas.insert(v.id.clone()) {
                    let trecho = v.corpo.chars().take(TRECHO_VIZINHO).collect();
                    saida.push(como_achado(&v, trecho));
                }
            }
        }
        Ok(saida)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn so_o_fato_vencido_ganha_aviso() {
        let hoje = "2026-07-01".parse().unwrap();
        let vencido = "- 2026-01-02 · O contrato vale até 30/06/2026 · [fonte](origem:nota/a)";
        let vale = "- 2026-01-02 · O seguro vale até 30/06/2027 · [fonte](origem:nota/a)";
        let da_pessoa = "O contrato vale até 30/06/2026";
        let texto = [vencido, vale, da_pessoa].join("\n");
        let aviso = format!("{vencido} (já não vale: terminou em 30/06/2026)");
        assert_eq!(
            com_validade(&texto, hoje),
            [&aviso, vale, da_pessoa].join("\n")
        );
    }
}
