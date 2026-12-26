//! A pasta do cérebro: criar, ler, gravar, renomear e achar páginas.
//!
//! Toda operação começa conferindo a pasta, dentro de uma transação de escrita. Arquivo mudado
//! por fora (Obsidian, ou queda no meio de uma gravação) vira uma versão antes de mais nada.

mod arrumar;
mod caixa;
mod esquecer;

use std::collections::{HashMap, HashSet};
use std::io::{ErrorKind, Write as _};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use rusqlite::{params, Connection, OptionalExtension as _, Transaction, TransactionBehavior};
use sha2::{Digest as _, Sha256};
use uuid::Uuid;

use crate::cabecalho::{juntar, separar, Cabecalho, Tipo};
use crate::ligacoes::{achar, trocar};
use crate::Erro;

pub use arrumar::{Mapa, Ponto};
pub use caixa::{Anotado, Duvida, Escolha, Lugar, NaCaixa, Recado};

const MIGRACOES: &[&str] = &[
    include_str!("../migracoes/001_cerebro.sql"),
    include_str!("../migracoes/002_caixa.sql"),
];
/// Para onde vai o que foi apagado. É a mesma lixeira do Obsidian.
const LIXEIRA: &str = ".trash";
const ANEXOS: &str = "anexos";
/// Pasta do que não é de cliente nenhum.
const GERAL: &str = "geral";
const MAX_NOME: usize = 80;
const MAX_BYTES: usize = 200;

/// Quem escreveu uma versão.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Autor {
    Pessoa,
    Zylos,
}

impl Autor {
    fn nome(self) -> &'static str {
        match self {
            Self::Pessoa => "pessoa",
            Self::Zylos => "zylos",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Nova<'a> {
    pub autor: Autor,
    pub tipo: Tipo,
    /// `None` = não é de cliente nenhum, e todos os clientes enxergam.
    pub cliente: Option<&'a str>,
    /// Subpasta dentro da pasta do cliente; vazio = nenhuma.
    pub caderno: &'a str,
    pub titulo: &'a str,
    pub corpo: &'a str,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Pagina {
    pub id: String,
    pub tipo: Tipo,
    pub cliente: Option<String>,
    pub titulo: String,
    pub apelidos: Vec<String>,
    /// Caminho dentro da pasta do cérebro, com `/`.
    pub arquivo: String,
    pub etiquetas: Vec<String>,
    pub fixada: bool,
    pub versao: i64,
    /// Quando a versão atual foi gravada (RFC 3339).
    pub mudou_em: String,
    pub corpo: String,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Versao {
    pub versao: i64,
    pub quando: String,
    pub autor: Autor,
    /// O arquivo inteiro, com o cabeçalho.
    pub texto: String,
}

pub struct Cerebro {
    pasta: PathBuf,
    banco: Mutex<Connection>,
}

impl Cerebro {
    pub fn abrir(pasta: &Path) -> Result<Self, Erro> {
        let interno = pasta.join(".zylos");
        std::fs::create_dir_all(&interno)?;
        let banco = Connection::open(interno.join("cerebro.db"))?;
        zylos_migracoes::aplicar(&banco, MIGRACOES)?;
        let cerebro = Self {
            pasta: pasta.to_path_buf(),
            banco: Mutex::new(banco),
        };
        // Um recado que não entra não impede de abrir: ele continua na caixa, e a tela tenta de novo.
        let _ = cerebro.retomar_recados();
        Ok(cerebro)
    }

    pub fn criar(&self, nova: &Nova<'_>) -> Result<Pagina, Erro> {
        let id = Uuid::new_v4().to_string();
        self.operar(|tx, _| self.incluir(tx, id, nova))
    }

    /// Traz uma nota de outro lugar, com o `id` que ela tinha lá. `false` se ela já veio um dia,
    /// mesmo que a pessoa a tenha apagado depois.
    pub fn importar(&self, id: &str, nova: &Nova<'_>) -> Result<bool, Erro> {
        self.operar(|tx, _| {
            if conhecidos(tx)?.contains_key(id) {
                return Ok(false);
            }
            self.incluir(tx, id.to_string(), nova)?;
            Ok(true)
        })
    }

    fn incluir(&self, tx: &Transaction<'_>, id: String, nova: &Nova<'_>) -> Result<Pagina, Erro> {
        let pasta = pasta_do_caderno(nova.cliente, nova.caderno)?;
        let cabecalho = Cabecalho {
            id,
            tipo: nova.tipo,
            titulo: numa_linha(nova.titulo),
            ..Cabecalho::default()
        };
        let texto = juntar(&cabecalho, nova.corpo)?;
        let nome = nome_de_arquivo(&cabecalho.titulo)?;
        let arquivo = self.arquivo_livre(&pasta, &nome, "md", None)?;
        let criada = self.guardar(tx, &cabecalho.id, &arquivo, 1, nova.autor, &texto)?;
        Ok(criada.pagina)
    }

    pub fn ler(&self, id: &str) -> Result<Pagina, Erro> {
        self.operar(|_, paginas| Ok(achar_id(paginas, id)?.clone().pagina))
    }

    /// Troca o corpo. O cabeçalho fica como está no arquivo, byte a byte.
    pub fn gravar(
        &self,
        id: &str,
        corpo: &str,
        versao_lida: i64,
        autor: Autor,
    ) -> Result<Pagina, Erro> {
        self.operar(|tx, paginas| {
            let atual = na_versao(paginas, id, versao_lida)?;
            if autor == Autor::Zylos && atual.pagina.tipo == Tipo::Nota {
                return Err(Erro::Invalido("nota é da pessoa: o zylos não muda".into()));
            }
            self.trocar_corpo(tx, atual, corpo, autor)
        })
    }

    /// O corpo volta a ser o da versão `para`, como versão nova.
    pub fn voltar(&self, id: &str, para: i64, versao_lida: i64) -> Result<Pagina, Erro> {
        self.operar(|tx, paginas| {
            let atual = na_versao(paginas, id, versao_lida)?;
            let texto: String = tx
                .query_row(
                    "SELECT texto FROM versoes WHERE pagina_id = ?1 AND versao = ?2",
                    params![id, para],
                    |l| l.get(0),
                )
                .optional()?
                .ok_or_else(|| Erro::NaoExiste(format!("versão {para}")))?;
            let corpo = separar(&texto).map_or(texto.as_str(), |(_, corpo)| corpo);
            self.trocar_corpo(tx, atual, corpo, Autor::Pessoa)
        })
    }

    pub fn versoes(&self, id: &str) -> Result<Vec<Versao>, Erro> {
        self.operar(|tx, paginas| {
            achar_id(paginas, id)?;
            let mut consulta = tx.prepare(
                "SELECT versao, quando, autor, texto FROM versoes \
                 WHERE pagina_id = ?1 ORDER BY versao",
            )?;
            let linhas = consulta.query_map([id], |l| {
                let autor: String = l.get(2)?;
                Ok(Versao {
                    versao: l.get(0)?,
                    quando: l.get(1)?,
                    autor: if autor == Autor::Zylos.nome() {
                        Autor::Zylos
                    } else {
                        Autor::Pessoa
                    },
                    texto: l.get(3)?,
                })
            })?;
            Ok(linhas.collect::<Result<_, _>>()?)
        })
    }

    /// As páginas que `cliente` enxerga: as dele e as gerais.
    pub fn listar(&self, cliente: Option<&str>) -> Result<Vec<Pagina>, Erro> {
        self.operar(|_, paginas| Ok(vistas(paginas, cliente).cloned().collect()))
    }

    /// Todas as páginas, de todos os clientes, como estão agora.
    pub(crate) fn fotografia(&self) -> Result<Vec<Arquivo>, Erro> {
        self.operar(|_, paginas| Ok(paginas.to_vec()))
    }

    /// Se o arquivo de `![[alvo]]`, numa página de `cliente`, está no disco.
    pub(crate) fn tem_anexo(&self, cliente: Option<&str>, alvo: &str) -> bool {
        [cliente, None]
            .into_iter()
            .filter_map(|c| pasta_do_caderno(c, ANEXOS).ok())
            .any(|p| {
                let nome = alvo.strip_prefix(&format!("{p}/")).unwrap_or(alvo);
                !nome.contains(['/', '\\', ':']) && self.pasta.join(p).join(nome).is_file()
            })
    }

    /// Todas as páginas com esse nome que `cliente` enxerga. Mais de uma: pergunte qual é.
    pub fn resolver(&self, nome: &str, cliente: Option<&str>) -> Result<Vec<Pagina>, Erro> {
        self.operar(|_, paginas| {
            let achadas = Nomes::novo(paginas).resolver(nome, cliente);
            Ok(achadas.into_iter().cloned().collect())
        })
    }

    /// As páginas que `cliente` enxerga e que têm uma ligação para esta.
    pub fn apontam_para(&self, id: &str, cliente: Option<&str>) -> Result<Vec<Pagina>, Erro> {
        self.operar(|_, paginas| {
            achar_id(paginas, id)?;
            let nomes = Nomes::novo(paginas);
            Ok(vistas(paginas, cliente)
                .filter(|p| p.id != id)
                .filter(|p| {
                    achar(&p.corpo)
                        .iter()
                        .any(|l| nomes.unica(&l.alvo, p.cliente.as_deref()) == Some(id))
                })
                .cloned()
                .collect())
        })
    }

    /// As páginas que esta cita, na ordem do texto. Ligação ambígua ou sem página fica de fora.
    pub fn citadas_por(&self, id: &str) -> Result<Vec<Pagina>, Erro> {
        self.operar(|_, paginas| {
            let pagina = &achar_id(paginas, id)?.pagina;
            let nomes = Nomes::novo(paginas);
            let mut vistos = HashSet::from([id]);
            achar(&pagina.corpo)
                .iter()
                .filter_map(|l| nomes.unica(&l.alvo, pagina.cliente.as_deref()))
                .filter(|alvo| vistos.insert(*alvo))
                .map(|alvo| Ok(achar_id(paginas, alvo)?.pagina.clone()))
                .collect()
        })
    }

    /// Os clientes que têm página, em ordem alfabética.
    pub fn clientes(&self) -> Result<Vec<String>, Erro> {
        self.operar(|_, paginas| {
            let nomes = paginas.iter().filter_map(|a| a.pagina.cliente.clone());
            let unicos: std::collections::BTreeSet<String> = nomes.collect();
            Ok(unicos.into_iter().collect())
        })
    }

    /// A ligação que o zylos escreve numa página de `cliente` para chegar a esta.
    pub fn ligacao_para(&self, id: &str, cliente: Option<&str>) -> Result<String, Erro> {
        self.operar(|_, paginas| {
            let pagina = &achar_id(paginas, id)?.pagina;
            if !enxerga(cliente, pagina) {
                return Err(Erro::Invalido("a página é de outro cliente".into()));
            }
            let alvo = alvo_para(&Nomes::novo(paginas), pagina, cliente);
            Ok(if alvo.contains('/') {
                // Um título escrito por fora pode não ter letra nenhuma.
                let rotulo = nome_de_arquivo(&pagina.titulo)
                    .unwrap_or_else(|_| nome_do_arquivo(&pagina.arquivo).to_string());
                format!("[[{alvo}|{rotulo}]]")
            } else {
                format!("[[{alvo}]]")
            })
        })
    }

    /// Muda título e arquivo. O nome antigo vira nome alternativo, e as ligações das páginas do
    /// zylos passam para o nome novo. O texto das notas não muda.
    pub fn renomear(
        &self,
        id: &str,
        titulo: &str,
        versao_lida: i64,
        autor: Autor,
    ) -> Result<Pagina, Erro> {
        self.operar(|tx, antes| {
            let atual = na_versao(antes, id, versao_lida)?;
            let velha = &atual.pagina;
            let mut cabecalho = atual.cabecalho.clone().unwrap_or_default();
            cabecalho.titulo = numa_linha(titulo);
            // O nome do arquivo também: `[[Ana (2)]]` numa nota tem de continuar achando.
            for nome in [velha.titulo.as_str(), nome_do_arquivo(&velha.arquivo)] {
                cabecalho.apelidos.push(nome.to_string());
            }
            let mut vistos = HashSet::from([dobrar(&cabecalho.titulo)]);
            cabecalho.apelidos.retain(|a| vistos.insert(dobrar(a)));
            let nome = nome_de_arquivo(titulo)?;
            let pasta = pasta_de(&velha.arquivo);
            let arquivo = self.arquivo_livre(pasta, &nome, "md", Some(&velha.arquivo))?;
            self.mudar(tx, antes, atual, &arquivo, cabecalho, autor)
        })
    }

    /// Põe a página em `caderno`, uma pasta dentro da do cliente (`""` = a própria pasta dele).
    /// O cliente dono não muda.
    pub fn mover(&self, id: &str, caderno: &str, versao_lida: i64) -> Result<Pagina, Erro> {
        self.operar(|tx, antes| {
            let atual = na_versao(antes, id, versao_lida)?;
            let velha = &atual.pagina;
            let pasta = pasta_do_caderno(velha.cliente.as_deref(), caderno)?;
            if pasta == pasta_de(&velha.arquivo) {
                return Ok(velha.clone());
            }
            let nome = nome_do_arquivo(&velha.arquivo);
            let arquivo = self.arquivo_livre(&pasta, nome, "md", None)?;
            let cabecalho = atual.cabecalho.clone().unwrap_or_default();
            self.mudar(tx, antes, atual, &arquivo, cabecalho, Autor::Pessoa)
        })
    }

    pub fn marcar(
        &self,
        id: &str,
        etiquetas: &[String],
        fixada: bool,
        versao_lida: i64,
    ) -> Result<Pagina, Erro> {
        self.operar(|tx, antes| {
            let atual = na_versao(antes, id, versao_lida)?;
            let mut cabecalho = atual.cabecalho.clone().unwrap_or_default();
            let mut vistas = HashSet::from([String::new()]);
            // O Obsidian não aceita espaço em etiqueta.
            cabecalho.etiquetas = etiquetas
                .iter()
                .map(|e| numa_linha(e.trim_start_matches('#')).replace(' ', "-"))
                .filter(|e| vistas.insert(dobrar(e)))
                .collect();
            cabecalho.fixada = fixada;
            let arquivo = &atual.pagina.arquivo;
            self.mudar(tx, antes, atual, arquivo, cabecalho, Autor::Pessoa)
        })
    }

    /// Grava a página com outro cabeçalho e outro lugar, e acerta as ligações.
    fn mudar(
        &self,
        tx: &Transaction<'_>,
        antes: &[Arquivo],
        atual: &Arquivo,
        arquivo: &str,
        mut cabecalho: Cabecalho,
        autor: Autor,
    ) -> Result<Pagina, Erro> {
        let velha = &atual.pagina;
        let id = velha.id.as_str();
        cabecalho.id = id.to_string();
        cabecalho.tipo = velha.tipo;
        if cabecalho.titulo.is_empty() {
            cabecalho.titulo.clone_from(&velha.titulo);
        }
        let texto = juntar(&cabecalho, &velha.corpo)?;
        // Mover antes de escrever: numa queda aqui, há um arquivo só com este `id`.
        if arquivo != velha.arquivo {
            std::fs::rename(self.pasta.join(&velha.arquivo), self.pasta.join(arquivo))?;
        }
        let nova = self.guardar(tx, id, arquivo, velha.versao + 1, autor, &texto)?;
        if arquivo == velha.arquivo && cabecalho.titulo == velha.titulo {
            return Ok(nova.pagina);
        }
        let mut depois = antes.to_vec();
        for a in depois.iter_mut().filter(|a| a.pagina.id == id) {
            *a = nova.clone();
        }
        self.refazer_ligacoes(tx, id, antes, &depois)?;
        // A própria página pode ter ligação para si, e aí ganhou mais uma versão.
        Ok(achar_id(&self.sincronizar(tx)?, id)?.pagina.clone())
    }

    /// Manda o arquivo para a lixeira. As versões ficam, e [`Self::restaurar`] desfaz.
    pub fn apagar(&self, id: &str, versao_lida: i64) -> Result<(), Erro> {
        self.operar(|_, paginas| self.para_a_lixeira(&na_versao(paginas, id, versao_lida)?.pagina))
    }

    fn para_a_lixeira(&self, pagina: &Pagina) -> Result<(), Erro> {
        std::fs::create_dir_all(self.pasta.join(LIXEIRA))?;
        let origem = self.pasta.join(&pagina.arquivo);
        Ok(std::fs::rename(origem, self.na_lixeira(&pagina.id))?)
    }

    pub fn restaurar(&self, id: &str) -> Result<Pagina, Erro> {
        self.operar(|tx, paginas| {
            self.da_lixeira(tx, paginas, id)?;
            Ok(achar_id(&self.sincronizar(tx)?, id)?.pagina.clone())
        })
    }

    fn da_lixeira(&self, tx: &Transaction<'_>, paginas: &[Arquivo], id: &str) -> Result<(), Erro> {
        let apagada = self.na_lixeira(id);
        let vaga = apagada.exists() && achar_id(paginas, id).is_err();
        let onde = conhecidos(tx)?.remove(id).filter(|_| vaga);
        let onde = onde
            .ok_or_else(|| Erro::NaoExiste(format!("página {id} na lixeira")))?
            .arquivo;
        let arquivo = self.arquivo_livre(pasta_de(&onde), nome_do_arquivo(&onde), "md", None)?;
        Ok(std::fs::rename(apagada, self.pasta.join(arquivo))?)
    }

    /// O `id` pode ter vindo de um cabeçalho escrito à mão, e não serve de nome de arquivo.
    fn na_lixeira(&self, id: &str) -> PathBuf {
        self.pasta.join(LIXEIRA).join(format!("{}.md", resumo(id)))
    }

    /// Guarda um arquivo ao lado das páginas e devolve o caminho, para `![[caminho]]`.
    pub fn anexar(&self, cliente: Option<&str>, nome: &str, dados: &[u8]) -> Result<String, Erro> {
        let pasta = pasta_do_caderno(cliente, ANEXOS)?;
        let (base, extensao) = match nome.rsplit_once('.') {
            Some((b, e)) if (1..=10).contains(&e.len()) => (b, e.to_lowercase()),
            _ => (nome, String::new()),
        };
        let extensao = match extensao.as_str() {
            // Um `.md` ali apareceria como nota.
            "md" => "txt",
            e if !e.is_empty() && e.chars().all(|c| c.is_ascii_alphanumeric()) => e,
            _ => "bin",
        };
        let base = nome_de_arquivo(base)?;
        self.operar(|_, _| {
            let caminho = self.arquivo_livre(&pasta, &base, extensao, None)?;
            escrever_atomico(&self.pasta.join(&caminho), dados)?;
            Ok(caminho)
        })
    }

    pub fn ler_anexo(&self, cliente: Option<&str>, caminho: &str) -> Result<Vec<u8>, Erro> {
        let (pasta, nome) = caminho.rsplit_once('/').unwrap_or_default();
        // Só as duas pastas de anexos que `cliente` enxerga, e nenhum desvio dentro do nome.
        let enxerga = [cliente, None]
            .into_iter()
            .any(|c| pasta_do_caderno(c, ANEXOS).is_ok_and(|p| p == pasta));
        let simples = !nome.starts_with('.') && !nome.contains(['\\', ':']);
        let arquivo = self.pasta.join(caminho);
        // Atalho poderia sair da pasta.
        let comum = std::fs::symlink_metadata(&arquivo).is_ok_and(|m| m.is_file());
        if !(enxerga && simples && comum) {
            return Err(Erro::NaoExiste(format!("anexo {caminho}")));
        }
        Ok(std::fs::read(arquivo)?)
    }

    /// Reescreve, nas páginas do zylos, a ligação para a renomeada e a que o nome novo deixou
    /// ambígua.
    fn refazer_ligacoes(
        &self,
        tx: &Transaction<'_>,
        renomeada: &str,
        antes: &[Arquivo],
        depois: &[Arquivo],
    ) -> Result<(), Erro> {
        let (nomes_antes, nomes_depois) = (Nomes::novo(antes), Nomes::novo(depois));
        for arquivo in depois.iter().filter(|a| a.pagina.tipo != Tipo::Nota) {
            let cliente = arquivo.pagina.cliente.as_deref();
            let corpo = trocar(&arquivo.pagina.corpo, |ligacao| {
                let alvo = nomes_antes.unica(&ligacao.alvo, cliente)?;
                if alvo != renomeada && nomes_depois.unica(&ligacao.alvo, cliente) == Some(alvo) {
                    return None;
                }
                let pagina = &achar_id(depois, alvo).ok()?.pagina;
                Some(alvo_para(&nomes_depois, pagina, cliente))
            });
            if corpo != arquivo.pagina.corpo {
                self.trocar_corpo(tx, arquivo, &corpo, Autor::Zylos)?;
            }
        }
        Ok(())
    }

    fn trocar_corpo(
        &self,
        tx: &Transaction<'_>,
        atual: &Arquivo,
        corpo: &str,
        autor: Autor,
    ) -> Result<Pagina, Erro> {
        let pagina = &atual.pagina;
        let texto = format!("{}{corpo}", atual.topo);
        let versao = pagina.versao + 1;
        let nova = self.guardar(tx, &pagina.id, &pagina.arquivo, versao, autor, &texto)?;
        Ok(nova.pagina)
    }

    /// Versão no banco e depois o arquivo. O commit vem no fim de `operar`: se ele não chegar,
    /// a próxima conferência vê o arquivo como mudado por fora.
    fn guardar(
        &self,
        tx: &Transaction<'_>,
        id: &str,
        arquivo: &str,
        versao: i64,
        autor: Autor,
        texto: &str,
    ) -> Result<Arquivo, Erro> {
        let quando = registrar(tx, id, arquivo, versao, autor, texto)?;
        escrever_atomico(&self.pasta.join(arquivo), texto.as_bytes())?;
        Ok(montar(
            id.to_string(),
            arquivo.to_string(),
            versao,
            quando,
            texto,
        ))
    }

    fn operar<T>(
        &self,
        f: impl FnOnce(&Transaction<'_>, &[Arquivo]) -> Result<T, Erro>,
    ) -> Result<T, Erro> {
        // Um pânico no meio desfaz a transação; a conexão continua boa.
        let mut banco = self.banco.lock().unwrap_or_else(PoisonError::into_inner);
        let tx = banco.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let paginas = self.sincronizar(&tx)?;
        let resultado = f(&tx, &paginas)?;
        tx.commit()?;
        Ok(resultado)
    }

    /// Lê a pasta, decide quem é cada arquivo e registra o que mudou por fora.
    fn sincronizar(&self, tx: &Transaction<'_>) -> Result<Vec<Arquivo>, Erro> {
        let mut lidos = Vec::new();
        ler_pasta(&self.pasta, "", &mut lidos)?;
        lidos.sort();
        let conhecidos = conhecidos(tx)?;
        let ids = identificar(&lidos, &conhecidos);
        let mut arquivos = Vec::with_capacity(lidos.len());
        for ((caminho, texto), id) in lidos.into_iter().zip(ids) {
            let (versao, quando) = match conhecidos.get(&id) {
                Some(c) if c.resumo == resumo(&texto) => {
                    if c.arquivo != caminho {
                        tx.execute(
                            "UPDATE paginas SET arquivo = ?2 WHERE id = ?1",
                            params![id, caminho],
                        )?;
                    }
                    (c.versao, c.quando.clone())
                }
                outro => {
                    let versao = outro.map_or(1, |c| c.versao + 1);
                    let quando = registrar(tx, &id, &caminho, versao, Autor::Pessoa, &texto)?;
                    (versao, quando)
                }
            };
            arquivos.push(montar(id, caminho, versao, quando, &texto));
        }
        Ok(arquivos)
    }

    /// `pasta/nome.ext`, ou `nome (2).ext` se já há um arquivo com esse nome. `atual` é o arquivo
    /// que está sendo renomeado, que não conta.
    fn arquivo_livre(
        &self,
        pasta: &str,
        nome: &str,
        extensao: &str,
        atual: Option<&str>,
    ) -> Result<String, Erro> {
        let no_disco = self.pasta.join(pasta);
        std::fs::create_dir_all(&no_disco)?;
        let atual = atual.map(|a| a.rsplit('/').next().unwrap_or(a).to_lowercase());
        let mut usados = HashSet::new();
        for item in std::fs::read_dir(&no_disco)? {
            // No Windows, maiúscula não separa um nome do outro.
            usados.insert(item?.file_name().to_string_lossy().to_lowercase());
        }
        if let Some(atual) = atual {
            usados.remove(&atual);
        }
        let livre = std::iter::once(format!("{nome}.{extensao}"))
            .chain((2..).map(|n| format!("{nome} ({n}).{extensao}")))
            .find(|n| !usados.contains(&n.to_lowercase()))
            .unwrap_or_default();
        Ok(if pasta.is_empty() {
            livre
        } else {
            format!("{pasta}/{livre}")
        })
    }
}

/// Uma página e o que é preciso para gravar por cima sem mexer no resto do arquivo.
#[derive(Debug, Clone)]
pub(crate) struct Arquivo {
    pub(crate) pagina: Pagina,
    cabecalho: Option<Cabecalho>,
    /// O texto do arquivo antes do corpo.
    topo: String,
}

impl AsRef<Pagina> for Arquivo {
    fn as_ref(&self) -> &Pagina {
        &self.pagina
    }
}

fn montar(id: String, arquivo: String, versao: i64, mudou_em: String, texto: &str) -> Arquivo {
    let (cabecalho, corpo) = match separar(texto) {
        Some((c, corpo)) => (Some(c), corpo),
        None => (None, texto),
    };
    let topo = texto[..texto.len() - corpo.len()].to_string();
    let c = cabecalho.clone().unwrap_or_default();
    let titulo = if c.titulo.trim().is_empty() {
        nome_do_arquivo(&arquivo).to_string()
    } else {
        c.titulo
    };
    let cliente = arquivo
        .split_once('/')
        .map(|(pasta, _)| pasta)
        .filter(|p| p.to_lowercase() != GERAL)
        .map(str::to_string);
    Arquivo {
        pagina: Pagina {
            id,
            tipo: c.tipo,
            cliente,
            titulo,
            apelidos: c.apelidos,
            arquivo,
            etiquetas: c.etiquetas,
            fixada: c.fixada,
            versao,
            mudou_em,
            corpo: corpo.to_string(),
        },
        cabecalho,
        topo,
    }
}

struct Conhecido {
    arquivo: String,
    resumo: String,
    versao: i64,
    quando: String,
}

fn conhecidos(tx: &Transaction<'_>) -> Result<HashMap<String, Conhecido>, Erro> {
    let mut consulta = tx.prepare("SELECT id, arquivo, resumo, versao, quando FROM paginas")?;
    let linhas = consulta.query_map([], |l| {
        Ok((
            l.get(0)?,
            Conhecido {
                arquivo: l.get(1)?,
                resumo: l.get(2)?,
                versao: l.get(3)?,
                quando: l.get(4)?,
            },
        ))
    })?;
    Ok(linhas.collect::<Result<_, _>>()?)
}

fn registrar(
    tx: &Transaction<'_>,
    id: &str,
    arquivo: &str,
    versao: i64,
    autor: Autor,
    texto: &str,
) -> Result<String, Erro> {
    let quando = chrono::Utc::now().to_rfc3339();
    tx.execute(
        "INSERT INTO versoes (pagina_id, versao, quando, autor, texto) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![id, versao, quando, autor.nome(), texto],
    )?;
    tx.execute(
        "INSERT INTO paginas (id, arquivo, resumo, versao, quando) VALUES (?1, ?2, ?3, ?4, ?5) \
         ON CONFLICT (id) DO UPDATE SET arquivo = ?2, resumo = ?3, versao = ?4, quando = ?5",
        params![id, arquivo, resumo(texto), versao, quando],
    )?;
    Ok(quando)
}

/// O `id` de cada arquivo lido, na mesma ordem. O arquivo da pessoa não ganha cabeçalho: sem
/// `id` nele, quem diz é o banco, pelo caminho ou pelo conteúdo de um arquivo que sumiu.
fn identificar(lidos: &[(String, String)], conhecidos: &HashMap<String, Conhecido>) -> Vec<String> {
    let mut ids: Vec<Option<String>> = vec![None; lidos.len()];
    let mut usados = HashSet::new();
    let no_arquivo: Vec<String> = lidos
        .iter()
        .map(|(_, texto)| separar(texto).map(|(c, _)| c.id).unwrap_or_default())
        .collect();
    // Cópia feita no Obsidian repete o `id`: fica com ele o arquivo que já era o dono.
    for so_o_dono in [true, false] {
        for (i, id) in no_arquivo.iter().enumerate() {
            let dono = conhecidos.get(id).is_some_and(|c| c.arquivo == lidos[i].0);
            if !id.is_empty() && (dono || !so_o_dono) && usados.insert(id.clone()) {
                ids[i] = Some(id.clone());
            }
        }
    }
    let mut por_caminho = HashMap::new();
    for (id, c) in conhecidos {
        por_caminho.insert(c.arquivo.as_str(), id);
    }
    for (i, (caminho, _)) in lidos.iter().enumerate() {
        if let (None, Some(id)) = (&ids[i], por_caminho.get(caminho.as_str())) {
            if usados.insert((*id).clone()) {
                ids[i] = Some((*id).clone());
            }
        }
    }
    let mut sumidos: HashMap<&str, &String> = HashMap::new();
    for (id, c) in conhecidos.iter().filter(|(id, _)| !usados.contains(*id)) {
        sumidos.insert(&c.resumo, id);
    }
    lidos
        .iter()
        .zip(ids)
        .map(|((_, texto), id)| {
            // Duas notas vazias não são a mesma nota.
            id.or_else(|| {
                (!texto.trim().is_empty())
                    .then(|| sumidos.remove(resumo(texto).as_str()).cloned())
                    .flatten()
            })
            .unwrap_or_else(|| Uuid::new_v4().to_string())
        })
        .collect()
}

fn ler_pasta(raiz: &Path, relativo: &str, lidos: &mut Vec<(String, String)>) -> Result<(), Erro> {
    for item in std::fs::read_dir(raiz.join(relativo))? {
        let item = item?;
        let Some(nome) = item.file_name().to_str().map(str::to_string) else {
            continue;
        };
        // `.obsidian`, `.trash`, `.zylos` e os temporários. Atalho poderia sair da pasta.
        let tipo = item.file_type()?;
        if nome.starts_with('.') || tipo.is_symlink() {
            continue;
        }
        let caminho = if relativo.is_empty() {
            nome
        } else {
            format!("{relativo}/{nome}")
        };
        if tipo.is_dir() {
            ler_pasta(raiz, &caminho, lidos)?;
        } else if caminho.to_lowercase().ends_with(".md") {
            match std::fs::read_to_string(item.path()) {
                Ok(texto) => lidos.push((caminho, texto)),
                // Apagado agora mesmo, ou não é texto UTF-8.
                Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::InvalidData) => {}
                Err(e) => return Err(e.into()),
            }
        }
    }
    Ok(())
}

fn escrever_atomico(destino: &Path, dados: &[u8]) -> Result<(), Erro> {
    if let Some(pai) = destino.parent() {
        std::fs::create_dir_all(pai)?;
    }
    let temporario = destino.with_file_name(format!(".{}.tmp", Uuid::new_v4()));
    let escrito = std::fs::File::create(&temporario)
        .and_then(|mut f| f.write_all(dados).and_then(|()| f.sync_all()))
        .and_then(|()| std::fs::rename(&temporario, destino));
    if escrito.is_err() {
        let _ = std::fs::remove_file(&temporario);
    }
    Ok(escrito?)
}

fn resumo(texto: &str) -> String {
    format!("{:x}", Sha256::digest(texto.as_bytes()))
}

fn achar_id<'a>(paginas: &'a [Arquivo], id: &str) -> Result<&'a Arquivo, Erro> {
    paginas
        .iter()
        .find(|a| a.pagina.id == id)
        .ok_or_else(|| Erro::NaoExiste(format!("página {id}")))
}

fn na_versao<'a>(paginas: &'a [Arquivo], id: &str, lida: i64) -> Result<&'a Arquivo, Erro> {
    let achada = achar_id(paginas, id)?;
    if achada.pagina.versao != lida {
        return Err(Erro::Mudou {
            esperada: lida,
            atual: achada.pagina.versao,
        });
    }
    Ok(achada)
}

pub(crate) fn enxerga(cliente: Option<&str>, pagina: &Pagina) -> bool {
    match &pagina.cliente {
        None => true,
        Some(dono) => cliente.is_some_and(|c| c.to_lowercase() == dono.to_lowercase()),
    }
}

pub(crate) fn vistas<'a>(
    paginas: &'a [Arquivo],
    cliente: Option<&'a str>,
) -> impl Iterator<Item = &'a Pagina> {
    paginas
        .iter()
        .map(|a| &a.pagina)
        .filter(move |p| enxerga(cliente, p))
}

/// Nome dobrado -> páginas que atendem por ele.
pub(crate) struct Nomes<'a> {
    por_nome: HashMap<String, Vec<&'a Pagina>>,
    por_caminho: HashMap<String, Vec<&'a Pagina>>,
}

impl<'a> Nomes<'a> {
    pub(crate) fn novo(paginas: &'a [Arquivo]) -> Self {
        let mut por_nome: HashMap<String, Vec<&Pagina>> = HashMap::new();
        let mut por_caminho: HashMap<String, Vec<&Pagina>> = HashMap::new();
        for pagina in paginas.iter().map(|a| &a.pagina) {
            por_caminho
                .entry(sem_extensao(&dobrar(&pagina.arquivo)).to_string())
                .or_default()
                .push(pagina);
            let nomes: HashSet<String> = [&pagina.titulo]
                .into_iter()
                .chain(&pagina.apelidos)
                .map(|n| dobrar(n))
                .chain([dobrar(nome_do_arquivo(&pagina.arquivo))])
                .collect();
            for nome in nomes {
                por_nome.entry(nome).or_default().push(pagina);
            }
        }
        Self {
            por_nome,
            por_caminho,
        }
    }

    pub(crate) fn resolver(&self, nome: &str, cliente: Option<&str>) -> Vec<&'a Pagina> {
        let nome = dobrar(nome);
        let nome = sem_extensao(&nome);
        let vistas = |mapa: &HashMap<String, Vec<&'a Pagina>>| -> Vec<&'a Pagina> {
            let achadas = mapa.get(nome).into_iter().flatten().copied();
            achadas.filter(|p| enxerga(cliente, p)).collect()
        };
        // O caminho inteiro diz qual é, mesmo havendo outra com o mesmo nome.
        let pelo_caminho = nome.contains('/').then(|| vistas(&self.por_caminho));
        pelo_caminho
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| vistas(&self.por_nome))
    }

    pub(crate) fn unica(&self, nome: &str, cliente: Option<&str>) -> Option<&'a str> {
        match self.resolver(nome, cliente)[..] {
            [pagina] => Some(&pagina.id),
            _ => None,
        }
    }
}

/// O alvo mais curto que leva só a esta página.
pub(crate) fn alvo_para(nomes: &Nomes<'_>, pagina: &Pagina, cliente: Option<&str>) -> String {
    let curto = nome_do_arquivo(&pagina.arquivo);
    if nomes.unica(curto, cliente) == Some(&pagina.id) {
        curto.to_string()
    } else {
        sem_extensao(&pagina.arquivo).to_string()
    }
}

fn sem_extensao(caminho: &str) -> &str {
    let corte = caminho.len().saturating_sub(3);
    match caminho.get(corte..) {
        Some(fim) if fim.eq_ignore_ascii_case(".md") => &caminho[..corte],
        _ => caminho,
    }
}

fn nome_do_arquivo(caminho: &str) -> &str {
    sem_extensao(caminho.rsplit('/').next().unwrap_or(caminho))
}

fn numa_linha(texto: &str) -> String {
    texto.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn pasta_de(caminho: &str) -> &str {
    caminho.rsplit_once('/').map_or("", |(pasta, _)| pasta)
}

/// `cliente/caderno`, com um nível só de caderno.
fn pasta_do_caderno(cliente: Option<&str>, caderno: &str) -> Result<String, Erro> {
    let base = match cliente {
        Some(c) => pasta_do_cliente(c)?,
        None => GERAL.to_string(),
    };
    Ok(if caderno.trim().is_empty() {
        base
    } else {
        format!("{base}/{}", nome_de_arquivo(caderno)?)
    })
}

fn pasta_do_cliente(cliente: &str) -> Result<String, Erro> {
    let pasta = nome_de_arquivo(cliente)?;
    // Trocar um caractere aqui poria dois clientes na mesma pasta.
    if pasta != cliente || pasta.to_lowercase() == GERAL {
        return Err(Erro::Invalido(format!(
            "\"{cliente}\" não serve como nome de pasta de cliente"
        )));
    }
    Ok(pasta)
}

/// Um nome que serve no Windows, no Linux e dentro de `[[...]]`.
fn nome_de_arquivo(titulo: &str) -> Result<String, Erro> {
    let limpo: String = titulo
        .chars()
        .map(|c| {
            if c.is_control() || r#"\/:*?"<>|#^[]"#.contains(c) {
                ' '
            } else {
                c
            }
        })
        .collect();
    let cortado: String = numa_linha(&limpo)
        .trim_start_matches(['.', ' '])
        .chars()
        .take(MAX_NOME)
        // O Linux conta bytes (255, com o ` (2).md`), e um emoji tem quatro.
        .scan(0, |bytes, c| {
            *bytes += c.len_utf8();
            (*bytes <= MAX_BYTES).then_some(c)
        })
        .collect();
    let mut nome = cortado.trim_end_matches(['.', ' ']).to_string();
    if nome.is_empty() {
        return Err(Erro::Invalido("o título não tem letra nem número".into()));
    }
    let base = nome
        .split('.')
        .next()
        .unwrap_or_default()
        .trim_end()
        .to_uppercase();
    let numerado = |p: &str| {
        base.strip_prefix(p)
            .is_some_and(|n| n.len() == 1 && n.starts_with(|c: char| ('1'..='9').contains(&c)))
    };
    if matches!(base.as_str(), "CON" | "PRN" | "AUX" | "NUL") || numerado("COM") || numerado("LPT")
    {
        nome.insert(0, '_');
    }
    Ok(nome)
}

/// Sem maiúscula nem acento, para comparar nomes.
pub fn dobrar(nome: &str) -> String {
    nome.trim()
        .chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            outro => outro,
        })
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn nomes_que_servem_em_todo_sistema() {
        let emojis = nome_de_arquivo(&"😀".repeat(90)).unwrap();
        assert_eq!(emojis.len(), 200);
        for (titulo, nome) in [
            ("Ana/Maria: Silva?", "Ana Maria Silva"),
            ("a [[b]] #c|d", "a b c d"),
            ("../../etc", "etc"),
            (".oculta", "oculta"),
            ("fim. ", "fim"),
            ("con", "_con"),
            ("COM1.txt", "_COM1.txt"),
            ("Conta", "Conta"),
        ] {
            assert_eq!(nome_de_arquivo(titulo).unwrap(), nome);
        }
        let longo = nome_de_arquivo(&"é".repeat(200)).unwrap();
        assert_eq!(longo.chars().count(), MAX_NOME);
        assert!(nome_de_arquivo(" ./? ").is_err());
    }

    #[test]
    fn cliente_que_mudaria_de_nome_e_recusado() {
        assert!(pasta_do_cliente("alfa").is_ok());
        for ruim in ["..", "a/b", "Geral", "", "con", " alfa"] {
            assert!(pasta_do_cliente(ruim).is_err(), "{ruim:?}");
        }
    }

    #[test]
    fn dobrar_e_sem_extensao() {
        assert_eq!(dobrar(" LÚCIA Conceição "), "lucia conceicao");
        assert_eq!(sem_extensao("a/b.MD"), "a/b");
        assert_eq!(sem_extensao("é"), "é");
    }
}
