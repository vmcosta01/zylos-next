//! Armazém que lê e grava pelo editor, mas lista, mede, procura e apaga no disco.
//!
//! O editor vê o buffer não salvo; o disco, o que já foi gravado. Ler e escrever
//! passam pelo editor, o resto usa o [`Disco`] da pasta aberta.

use std::future::Future;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use serde_json::Value;
use tokio::runtime::Handle;
use tokio_util::sync::CancellationToken;
use zylos_acp::agente::Sessao;
use zylos_ferramentas::armazem::{Armazem, Disco, Entrada, Metadados};
use zylos_ferramentas::arquivos;
use zylos_ferramentas::{Contexto, ErroFerramenta, Saida};

/// Tempo máximo de espera por uma resposta do editor.
const TEMPO_ESPERA: Duration = Duration::from_secs(60);

/// Armazém que lê e grava pelo editor e faz o resto no disco.
pub(super) struct ArmazemEditor {
    sessao: Sessao,
    /// `sessao.cwd` na forma canônica, para conferir os caminhos.
    raiz: PathBuf,
    disco: Disco,
    tokio: Handle,
}

impl ArmazemEditor {
    /// Abre o armazém da pasta da sessão. Chame dentro do tokio.
    pub(super) fn novo(sessao: Sessao) -> std::io::Result<Self> {
        let raiz = std::fs::canonicalize(&sessao.cwd)?;
        Ok(Self {
            disco: Disco::novo(raiz.clone()),
            raiz,
            sessao,
            tokio: Handle::current(),
        })
    }

    /// Espera o editor. [`Armazem`] é síncrono e a sessão não, então o pedido roda numa tarefa
    /// e esta thread sai do rodízio do tokio enquanto espera.
    fn esperar<T: Send + 'static>(
        &self,
        futuro: impl Future<Output = Result<T, ErroFerramenta>> + Send + 'static,
    ) -> Result<T, ErroFerramenta> {
        let (tx, rx) = std::sync::mpsc::sync_channel(1);
        let tarefa = self.tokio.spawn(async move {
            let _ = tx.send(futuro.await);
        });
        tokio::task::block_in_place(|| rx.recv_timeout(TEMPO_ESPERA)).unwrap_or_else(|_| {
            tarefa.abort();
            Err(ErroFerramenta::falhou(format!(
                "o editor não respondeu em {} s; não dá para saber se a ação foi feita",
                TEMPO_ESPERA.as_secs()
            )))
        })
    }
}

/// O caminho como o editor o conhece: a pasta como ele a deu, mais o relativo. A forma canônica
/// do Windows (`\\\\?\\`) não casaria com o arquivo aberto.
fn caminho_no_editor(cwd: &Path, raiz: &Path, resolvido: &Path) -> String {
    let relativo = resolvido.strip_prefix(raiz).unwrap_or(resolvido);
    cwd.join(relativo).to_string_lossy().into_owned()
}

impl Armazem for ArmazemEditor {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn ler(&self, caminho: &str) -> Result<Vec<u8>, ErroFerramenta> {
        let resolvido = arquivos::resolver(&self.raiz, caminho)?;
        // Binário no disco: o editor não guarda buffer de imagem; devolve os bytes.
        if let Ok(bytes) = std::fs::read(&resolvido) {
            if std::str::from_utf8(&bytes).is_err() {
                return Ok(bytes);
            }
        }
        let sessao = self.sessao.clone();
        let no_editor = caminho_no_editor(&sessao.cwd, &self.raiz, &resolvido);
        self.esperar(async move {
            match sessao.ler_arquivo(&no_editor, None, None).await {
                Ok(texto) => Ok(texto.into_bytes()),
                // Há editor que só lê o que está aberto; o resto está no disco.
                Err(erro) => tokio::fs::read(&resolvido).await.map_err(|_| {
                    ErroFerramenta::falhou(format!("o editor não leu {no_editor}: {erro}"))
                }),
            }
        })
    }

    fn escrever(&self, caminho: &str, conteudo: &[u8]) -> Result<(), ErroFerramenta> {
        let resolvido = arquivos::resolver(&self.raiz, caminho)?;
        let texto = std::str::from_utf8(conteudo).map_err(|_| {
            ErroFerramenta::ArgumentosInvalidos(format!("conteúdo de {caminho} não é texto UTF-8"))
        })?;
        if let Some(pai) = resolvido.parent() {
            std::fs::create_dir_all(pai).map_err(|e| {
                ErroFerramenta::falhou(format!(
                    "falha ao criar pastas de {}: {e}",
                    resolvido.display()
                ))
            })?;
        }
        let sessao = self.sessao.clone();
        let no_editor = caminho_no_editor(&sessao.cwd, &self.raiz, &resolvido);
        let texto = texto.to_owned();
        // Nunca grava por fora do editor: apagaria o que a pessoa ainda não salvou.
        self.esperar(async move {
            sessao
                .escrever_arquivo(&no_editor, &texto)
                .await
                .map_err(|erro| {
                    ErroFerramenta::falhou(format!("o editor não gravou {no_editor}: {erro}"))
                })
        })
    }

    fn apagar(&self, caminho: &str) -> Result<bool, ErroFerramenta> {
        self.disco.apagar(caminho)
    }

    fn listar(&self, pasta: &str, recursivo: bool) -> Result<Vec<Entrada>, ErroFerramenta> {
        self.disco.listar(pasta, recursivo)
    }

    fn metadados(&self, caminho: &str) -> Result<Option<Metadados>, ErroFerramenta> {
        self.disco.metadados(caminho)
    }

    fn procurar(
        &self,
        base: &str,
        re: &regex::Regex,
        limite: usize,
    ) -> Result<Vec<zylos_ferramentas::armazem::Achado>, ErroFerramenta> {
        // Procura no que está salvo em disco: o buffer não salvo não entra aqui.
        self.disco.procurar(base, re, limite)
    }
}

/// Roda uma ferramenta de arquivos com o armazém do editor.
pub(super) async fn rodar(
    nome: &str,
    argumentos: Value,
    armazem: Arc<ArmazemEditor>,
    cancelar: CancellationToken,
) -> Result<Saida, ErroFerramenta> {
    const NOMES: [&str; 5] = [
        "arquivos.ler",
        "arquivos.listar",
        "arquivos.escrever",
        "arquivos.editar",
        "arquivos.procurar",
    ];
    if !NOMES.contains(&nome) {
        return Err(ErroFerramenta::Desconhecida(nome.to_owned()));
    }
    let ferramenta = arquivos::todas()
        .into_iter()
        .find(|f| f.perfil().nome == nome)
        .ok_or_else(|| ErroFerramenta::Desconhecida(nome.to_owned()))?;
    let ctx = Contexto {
        cancelar,
        armazem: Some(armazem),
        ..Default::default()
    };
    ferramenta.executar(argumentos, &ctx).await
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn o_editor_recebe_a_pasta_como_ele_a_deu() {
        let caminho = caminho_no_editor(
            Path::new("/atalho"),
            Path::new("/real/projeto"),
            Path::new("/real/projeto/sub/arquivo.txt"),
        );
        assert_eq!(Path::new(&caminho), Path::new("/atalho/sub/arquivo.txt"));
    }
}
