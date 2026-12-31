//! O trabalho de construir uma ponte, passo a passo, em código síncrono: cada passo confere a
//! autorização, registra o que achou no livro e só então guarda o estado.
//!
//! Regra dos dados: valor de linha nunca vai para o livro nem para o estado. A única exceção é a
//! foto `antes`, que existe só entre as duas fotos e é apagada na segunda.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, Utc};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use zylos_bancos_locais::{BancoLocal, ClasseErro, ErroBanco, Resultado, Tabela, Valor};
use zylos_egress::pessoal::{etiquetar, Categoria};
use zylos_evidence_ledger::certeza::{Autoridade, Certeza, Cobertura, Confianca};
use zylos_evidence_ledger::desconhecidos::{Estado, Lista, Mudanca};
use zylos_evidence_ledger::fatos::{self, Fato};

use crate::autorizacao::{self, Autorizacao, Entrada};
use crate::escada::{self, Avaliacao, Escolha, Uso};
use crate::fonte::{self, Origem, Tetos};
use crate::foto::{
    self, Diff, DiffTabela, Foto, FotoArquivos, FotoTabela, MudancaArquivo, MudancaLinha,
};
use crate::mapa::{self, ConferenciaTela, Detalhes, Mapa, Prova};
use crate::pasta::{ErroPasta, Pasta};
use crate::{anonimo, codigo, registro, varredor};

const TENANT_DO_DONO: &str = "local";
const AMOSTRA: usize = 50;
const PAGINA: usize = 500;
/// Pastas de troca mostradas por pasta autorizada; mais que isso a resposta diz que parou.
const MAX_TROCAS: usize = 50;

/// O que a oficina pede ao zylos: cofre das pontes e livro de provas.
pub trait Apoio: Send + Sync {
    fn ler_segredo(&self, tenant: &str, nome: &str) -> Result<Option<String>, String>;
    fn guardar_segredo(&self, tenant: &str, nome: &str, valor: &str) -> Result<(), String>;
    fn registrar(&self, tenant: &str, tipo: &str, conteudo: Value) -> Result<(), String>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Quem {
    pub tenant: String,
    pub pessoa: String,
}

/// O banco da ponte e, se conhecido, o executável que diz a versão do programa.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fonte {
    pub origem: Origem,
    pub executavel: Option<String>,
}

/// O que uma ação mudou, sem nenhum valor de linha.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Observacao {
    pub acao: String,
    pub versao_programa: Option<String>,
    pub diff: Diff,
    pub em: DateTime<Utc>,
}

#[derive(Serialize, Deserialize)]
struct FotoAntes {
    acao: String,
    foto: Foto,
}

/// Resumo e corpo. O corpo pode ser grande: quem chama o entrega em partes.
pub type Feito = Resultado<(String, String)>;

/// Tabela → coluna → categoria.
pub(crate) type Pessoais = BTreeMap<String, BTreeMap<String, Categoria>>;

pub struct Oficina<'a> {
    pub pasta: Pasta,
    pub nome: String,
    pub quem: Quem,
    pub apoio: &'a dyn Apoio,
    pub segredo_de_execucao: &'a dyn Fn(&str) -> Option<String>,
}

pub(crate) fn selecao(mensagem: impl Into<String>, remedio: impl Into<String>) -> ErroBanco {
    ErroBanco::novo(ClasseErro::Selecao, mensagem, remedio)
}

pub(crate) fn da_pasta(e: ErroPasta) -> ErroBanco {
    let classe = match &e {
        ErroPasta::Nome(_) => ClasseErro::Selecao,
        ErroPasta::Corrompido { .. } => ClasseErro::Malformado,
        ErroPasta::Io(_) => ClasseErro::Io,
    };
    ErroBanco::novo(classe, e.to_string(), "confira a pasta de dados do zylos")
}

fn observado(cobertura: Cobertura, autoridade: Autoridade) -> Certeza {
    Certeza {
        confianca: Confianca::Observado,
        autoridade,
        limitacoes: Vec::new(),
        cobertura,
    }
}

impl Oficina<'_> {
    pub(crate) fn autorizada(&self) -> Resultado<Autorizacao> {
        autorizacao::exigir(&self.pasta).map_err(|e| match e {
            autorizacao::SemAutorizacao::Ausente => {
                ErroBanco::novo(ClasseErro::Acesso, e.to_string(), "use ponte.autorizar")
            }
            autorizacao::SemAutorizacao::Pasta(e) => da_pasta(e),
        })
    }

    pub(crate) fn ler<T: DeserializeOwned + Default>(&self, arquivo: &str) -> Resultado<T> {
        Ok(self
            .pasta
            .ler(arquivo)
            .map_err(da_pasta)?
            .unwrap_or_default())
    }

    pub(crate) fn guardar<T: Serialize>(&self, arquivo: &str, v: &T) -> Resultado<()> {
        self.pasta.gravar(arquivo, v).map_err(da_pasta)
    }

    /// Registra o fato e devolve o digest dele. Sem livro não há prova: quem chama para aqui.
    pub(crate) fn livro(&self, tipo: &str, conteudo: Value) -> Resultado<String> {
        let fato = Fato {
            tipo: tipo.to_string(),
            conteudo,
            certeza: None,
        };
        let digest = fatos::digest(&fato);
        let registro = json!({
            "ponte": self.nome,
            "quem": self.quem.pessoa,
            "digest": digest,
            "conteudo": fato.conteudo,
        });
        self.apoio
            .registrar(&self.quem.tenant, tipo, registro)
            .map_err(|e| {
                ErroBanco::novo(
                    ClasseErro::Io,
                    format!("o livro de provas não gravou: {e}"),
                    "nada foi guardado; resolva o livro e repita",
                )
            })?;
        Ok(digest)
    }

    pub(crate) fn mapa(&self) -> Resultado<Mapa> {
        self.pasta
            .ler("mapa.json")
            .map_err(da_pasta)?
            .ok_or_else(|| selecao("a ponte ainda não tem mapa", "use ponte.fonte primeiro"))
    }

    pub(crate) fn fonte_atual(&self) -> Resultado<Fonte> {
        self.pasta
            .ler("fonte.json")
            .map_err(da_pasta)?
            .ok_or_else(|| {
                selecao(
                    "a ponte ainda não sabe onde está o banco",
                    "ache com ponte.procurar e informe em ponte.fonte",
                )
            })
    }

    pub(crate) fn banco(&self, a: &Autorizacao, f: &Fonte) -> Resultado<Box<dyn BancoLocal>> {
        let endereco = match &f.origem {
            Origem::Servidor { segredo } => (self.segredo_de_execucao)(segredo),
            _ => None,
        };
        fonte::abrir(a, &f.origem, endereco.as_deref(), &Tetos::default())
    }

    pub(crate) fn versao(&self, a: &Autorizacao, f: &Fonte) -> Resultado<Option<String>> {
        f.executavel
            .as_deref()
            .map(|e| fonte::sha_do_programa(a, e))
            .transpose()
    }

    /// Guarda o mapa, abre as dúvidas novas, fecha as que `fato` respondeu e refaz os textos.
    fn salvar_mapa(&self, mapa: &Mapa, fato: &str) -> Resultado<()> {
        let agora = Utc::now();
        let recusou = |e: &dyn std::fmt::Display| {
            ErroBanco::novo(
                ClasseErro::Malformado,
                format!("a lista de dúvidas recusou a mudança: {e}"),
                "confira duvidas.json na pasta da ponte",
            )
        };
        let mut lista: Lista = self.ler("duvidas.json")?;
        let mut em_aberto = BTreeSet::new();
        for (pergunta, como) in mapa.perguntas() {
            let d = lista
                .abrir(&pergunta, &como, agora)
                .map_err(|e| recusou(&e))?;
            em_aberto.insert(d.id.clone());
        }
        let respondidas: Vec<(String, u32)> = lista
            .pendentes()
            .into_iter()
            .filter(|d| !em_aberto.contains(&d.id))
            .map(|d| (d.id.clone(), d.versao))
            .collect();
        for (id, versao) in respondidas {
            let m = Mudanca {
                estado: Estado::Resolvido,
                a_favor: vec![fato.to_string()],
                contra: Vec::new(),
                motivo: "o mapa já responde".into(),
            };
            lista
                .mudar(&id, versao, m, agora)
                .map_err(|e| recusou(&e))?;
        }
        self.guardar("mapa.json", mapa)?;
        self.guardar("duvidas.json", &lista)?;
        let textos = [
            ("BRIDGE.md", mapa.bridge_md()),
            ("UNKNOWNS.md", lista.markdown("O que ainda não se sabe")),
        ];
        for (arquivo, texto) in textos {
            self.pasta
                .gravar_bytes(arquivo, texto.as_bytes())
                .map_err(da_pasta)?;
        }
        Ok(())
    }

    /// Só o dono da máquina autoriza: as pastas são do computador dele.
    pub fn autorizar(&self, p: autorizacao::Pedido) -> Feito {
        if self.quem.tenant != TENANT_DO_DONO {
            return Err(ErroBanco::novo(
                ClasseErro::Acesso,
                "só o dono deste computador autoriza uma ponte",
                "peça a ele",
            ));
        }
        let a = autorizacao::conferir(p, &self.quem.pessoa, Utc::now())
            .map_err(|e| selecao(e.to_string(), "pergunte à pessoa e corrija o campo"))?;
        let anterior: Option<Autorizacao> =
            self.pasta.ler(autorizacao::ARQUIVO).map_err(da_pasta)?;
        if let Some(anterior) = anterior {
            if anterior.pedido.programa != a.pedido.programa {
                return Err(selecao(
                    format!("esta ponte é do programa {}", anterior.pedido.programa),
                    "use outro nome de ponte para outro programa",
                ));
            }
        }
        self.livro(
            "ponte.autorizada",
            json!({
                "programa": a.pedido.programa,
                "finalidade": a.pedido.finalidade,
                "entradas": a.pedido.entradas,
                "pastas": a.pedido.pastas.len(),
            }),
        )?;
        autorizacao::gravar(&self.pasta, &a).map_err(da_pasta)?;
        let corpo = autorizacao::protecao_md(&a);
        Ok((
            "autorização gravada; agora use ponte.procurar".into(),
            corpo,
        ))
    }

    /// Onde o programa parece guardar os dados.
    pub fn procurar(&self) -> Feito {
        let a = self.autorizada()?;
        let mut corpo = String::new();
        let mut completo = true;
        let mut motores = BTreeMap::new();
        for (i, pasta) in a.pedido.pastas.iter().enumerate() {
            let achado = varredor::varrer(pasta, &varredor::Limites::default())?;
            completo &= achado.completo;
            for (motor, forca) in achado.motores() {
                let maior = motores.entry(motor).or_insert(forca);
                *maior = forca.max(*maior);
            }
            corpo += &format!(
                "# Pasta {}: {}\n{} entradas vistas\n",
                i + 1,
                pasta.display(),
                achado.vistas
            );
            for r in &achado.rastros {
                corpo += &format!(
                    "- {:?} ({:?}): {} — {}\n",
                    r.motor, r.forca, r.onde, r.motivo
                );
            }
            for c in &achado.conexoes {
                corpo += &format!(
                    "- conexão em {}: motor {}, servidor {}, banco {}, usuário {}{}\n",
                    c.onde,
                    c.motor.map_or("?".into(), |m| format!("{m:?}")),
                    c.servidor.as_deref().unwrap_or("?"),
                    c.banco.as_deref().unwrap_or("?"),
                    c.usuario.as_deref().unwrap_or("?"),
                    if c.tem_senha {
                        ", com senha gravada (não lida)"
                    } else {
                        ""
                    }
                );
            }
            for e in &achado.executaveis {
                corpo += &format!("- executável: {e}\n");
            }
            let trocas = escada::pastas_de_troca(pasta, MAX_TROCAS);
            if trocas.len() == MAX_TROCAS {
                completo = false;
                corpo += &format!(
                    "- arquivos de troca: só as primeiras {MAX_TROCAS} pastas; pode haver mais\n"
                );
            }
            for (onde, formato, quantos) in trocas {
                corpo += &format!("- arquivos de troca em {onde}: {formato:?}, {quantos}\n");
            }
            for n in &achado.nao_vistas {
                corpo += &format!("- não deu para olhar: {n}\n");
            }
        }
        for r in registro::do_registro(&a.pedido.programa) {
            corpo += &format!(
                "- registro do Windows: {:?} ({:?}): {} — {}\n",
                r.motor, r.forca, r.onde, r.motivo
            );
        }
        let achados: Vec<String> = motores
            .iter()
            .map(|(m, f)| format!("{m:?} ({f:?})"))
            .collect();
        let mut resumo = if achados.is_empty() {
            "nenhum banco reconhecido".to_string()
        } else {
            format!("motores: {}", achados.join(", "))
        };
        if !completo {
            resumo += "; não terminei de olhar as pastas";
        }
        Ok((resumo, corpo))
    }

    /// Guarda qual é o banco, depois de conseguir abri-lo.
    pub fn fonte(&self, f: Fonte) -> Feito {
        let a = self.autorizada()?;
        let pode = [Entrada::BancoAberto, Entrada::BancoComSenhaEntregue]
            .iter()
            .any(|e| a.pedido.entradas.contains(e));
        if !pode {
            return Err(ErroBanco::novo(
                ClasseErro::Acesso,
                "a autorização não inclui ler o banco",
                "autorize com banco_aberto ou banco_com_senha_entregue, ou use outro caminho",
            ));
        }
        let banco = self.banco(&a, &f)?;
        let tabelas = banco.tabelas()?;
        let versao = self.versao(&a, &f)?;
        let nome = match &f.origem {
            Origem::Sqlite { arquivo } => format!(
                "SQLite {}",
                arquivo.file_name().unwrap_or_default().to_string_lossy()
            ),
            Origem::Dbf { pasta, .. } => format!(
                "dBase/FoxPro, pasta {}",
                pasta.file_name().unwrap_or_default().to_string_lossy()
            ),
            Origem::Access { arquivo, .. } => format!(
                "Access {}",
                arquivo.file_name().unwrap_or_default().to_string_lossy()
            ),
            Origem::Servidor { segredo } => format!("servidor no segredo {segredo}"),
        };
        let fato = self.livro(
            "ponte.fonte",
            json!({"fonte": nome, "tabelas": tabelas.len(), "versao_programa": versao}),
        )?;
        let anterior: Option<Fonte> = self.pasta.ler("fonte.json").map_err(da_pasta)?;
        let mut mapa = match self.pasta.ler("mapa.json").map_err(da_pasta)? {
            Some(m) => m,
            None => Mapa::novo(&a.pedido.programa),
        };
        if anterior.is_some_and(|x| x.origem != f.origem) {
            // As provas valiam para o outro banco.
            for t in mapa.tabelas.values_mut() {
                t.estrutura = None;
                t.diffs.clear();
                t.tela.clear();
            }
        }
        mapa.fonte = Some(nome.clone());
        self.guardar("fonte.json", &f)?;
        self.salvar_mapa(&mapa, &fato)?;
        let versao = versao.map_or(
            "sem executável: a versão do programa não será conferida".into(),
            |v| format!("versão do programa: {v}"),
        );
        Ok((
            format!("{nome}: {} tabelas; {versao}", tabelas.len()),
            String::new(),
        ))
    }

    /// Sem nomes, lista as tabelas; com nomes, descreve e grava a prova de estrutura.
    pub fn estrutura(&self, nomes: &[String]) -> Feito {
        let a = self.autorizada()?;
        let banco = self.banco(&a, &self.fonte_atual()?)?;
        if nomes.is_empty() {
            let tabelas = banco.tabelas()?;
            let corpo = tabelas.iter().map(em_uma_linha).collect();
            return Ok((format!("{} tabelas", tabelas.len()), corpo));
        }
        let mut lidas = Vec::new();
        for nome in nomes {
            let t = banco.tabela(nome)?;
            if let Some(motivo) = &t.ilegivel {
                return Err(ErroBanco::novo(
                    ClasseErro::NaoSuportado,
                    format!("a tabela {nome} não dá para ler: {motivo}"),
                    "deixe-a fora ou use outro caminho para ela",
                ));
            }
            lidas.push(t);
        }
        let mut mapa = self.mapa()?;
        let fato = self.livro("ponte.estrutura", json!({ "tabelas": lidas }))?;
        let mut corpo = String::new();
        let mut mudaram = Vec::new();
        for t in lidas {
            corpo += &em_uma_linha(&t);
            for c in &t.colunas {
                corpo += &format!(
                    "  - {} {}{}{}\n",
                    c.nome,
                    c.tipo,
                    if c.anulavel { "" } else { " obrigatória" },
                    c.chave.map_or(String::new(), |n| format!(" chave {n}"))
                );
            }
            for i in banco.indices(&t.nome)? {
                corpo += &format!(
                    "  - índice {}: {}{}\n",
                    i.nome,
                    i.expressao,
                    if i.unico { " (único)" } else { "" }
                );
            }
            let mudou = mapa.estrutura_mudou(&t.nome, &t);
            let nome = t.nome.clone();
            let guardada = mapa.tabela(&nome, "");
            if mudou && guardada.estrutura.is_some() {
                guardada.tela.clear();
                guardada.diffs.clear();
                guardada.codigo.clear();
                guardada
                    .campos
                    .retain(|_, coluna| t.colunas.iter().any(|c| c.nome == *coluna));
                mudaram.push(nome);
            }
            let prova = Prova {
                fato: fato.clone(),
                resumo: format!("{} colunas lidas do banco", t.colunas.len()),
                certeza: observado(Cobertura::Completa, Autoridade::Artefato),
            };
            guardada.estrutura = Some((t, prova));
        }
        self.salvar_mapa(&mapa, &fato)?;
        let mut resumo = format!("estrutura provada de {} tabelas", nomes.len());
        if !mudaram.is_empty() {
            resumo += &format!(
                "; mudou desde a última vez: {} (as outras provas delas foram apagadas)",
                mudaram.join(", ")
            );
        }
        Ok((resumo, corpo))
    }

    /// Procura nos arquivos do programa os comandos que citam as tabelas. Sem nomes, usa as que
    /// já têm estrutura.
    pub fn codigo(&self, nomes: &[String]) -> Feito {
        let a = self.autorizada()?;
        let mut mapa = self.mapa()?;
        let nomes: Vec<String> = if nomes.is_empty() {
            mapa.tabelas.keys().cloned().collect()
        } else {
            nomes.to_vec()
        };
        if let Some(n) = nomes.iter().find(|n| !mapa.tabelas.contains_key(*n)) {
            return Err(selecao(
                format!("a tabela {n} ainda não tem estrutura provada"),
                "use ponte.estrutura com o nome dela",
            ));
        }
        if nomes.is_empty() {
            return Err(selecao("nenhuma tabela no mapa", "use ponte.estrutura"));
        }
        let mut corpo = String::new();
        let mut por_tabela: BTreeMap<&String, Vec<Value>> = BTreeMap::new();
        let mut completo = true;
        for (i, pasta) in a.pedido.pastas.iter().enumerate() {
            let busca = codigo::procurar(pasta, &nomes, &codigo::Limites::default())?;
            completo &= busca.completo;
            for nome in &nomes {
                for c in busca.da_tabela(nome) {
                    let arquivo = com_pasta(i, &c.arquivo);
                    corpo += &format!("{nome}: {arquivo}:{} {}\n", c.posicao, c.trecho);
                    por_tabela.entry(nome).or_default().push(json!({
                        "arquivo": arquivo, "posicao": c.posicao, "verbo": c.verbo,
                    }));
                }
            }
            for n in &busca.nao_lidos {
                corpo += &format!("não lido: {}\n", com_pasta(i, n));
            }
        }
        let fato = self.livro(
            "ponte.codigo",
            json!({"tabelas": nomes, "comandos": por_tabela, "completo": completo}),
        )?;
        let cobertura = if completo {
            Cobertura::Completa
        } else {
            Cobertura::Parcial
        };
        for (nome, comandos) in &por_tabela {
            mapa.tabela(nome, "").codigo = vec![Prova {
                fato: fato.clone(),
                resumo: format!("{} comandos do programa citam a tabela", comandos.len()),
                certeza: observado(cobertura, Autoridade::Artefato),
            }];
        }
        self.salvar_mapa(&mapa, &fato)?;
        let mut resumo = format!(
            "{} de {} tabelas citadas no código do programa",
            por_tabela.len(),
            nomes.len()
        );
        if !completo {
            resumo += "; não terminei de olhar os arquivos";
        }
        Ok((resumo, corpo))
    }

    /// `antes`, a pessoa faz UMA ação no programa, `depois`: o que mudou é obra dela.
    pub fn fotografar(&self, momento: &str, acao: &str) -> Feito {
        let a = self.autorizada()?;
        let fonte = self.fonte_atual()?;
        let acao = acao.trim();
        if acao.is_empty() {
            return Err(selecao(
                "falta dizer a ação",
                "descreva em uma frase, sem dados de pessoas",
            ));
        }
        match momento {
            "antes" => {
                let foto = self.foto(&a, &fonte)?;
                let tabelas = foto.banco.as_ref().map_or(0, |b| b.tabelas.len());
                let antes = FotoAntes {
                    acao: acao.to_string(),
                    foto,
                };
                self.guardar("foto-antes.json", &antes)?;
                Ok((
                    format!("foto tirada ({tabelas} tabelas); faça só esta ação no programa: {acao}. Depois chame com momento depois"),
                    String::new(),
                ))
            }
            "depois" => self.foto_depois(&a, &fonte, acao),
            _ => Err(selecao(
                format!("momento desconhecido: {momento}"),
                "use antes ou depois",
            )),
        }
    }

    fn foto(&self, a: &Autorizacao, f: &Fonte) -> Resultado<Foto> {
        let limites = foto::Limites::default();
        let mut arquivos = FotoArquivos {
            arquivos: BTreeMap::new(),
            pastas_listadas: BTreeSet::new(),
            pastas_em_aberto: BTreeSet::new(),
            completo: true,
        };
        for (i, pasta) in a.pedido.pastas.iter().enumerate() {
            let uma = foto::fotografar_arquivos(pasta, &limites)?;
            let no_indice = |p: String| com_pasta(i, &p);
            arquivos
                .arquivos
                .extend(uma.arquivos.into_iter().map(|(p, v)| (no_indice(p), v)));
            arquivos
                .pastas_listadas
                .extend(uma.pastas_listadas.into_iter().map(no_indice));
            arquivos
                .pastas_em_aberto
                .extend(uma.pastas_em_aberto.into_iter().map(no_indice));
            arquivos.completo &= uma.completo;
        }
        Ok(Foto {
            em: Utc::now(),
            banco: Some(foto::fotografar_banco(
                self.banco(a, f)?.as_ref(),
                &limites,
            )?),
            arquivos,
        })
    }

    fn foto_depois(&self, a: &Autorizacao, f: &Fonte, acao: &str) -> Feito {
        let antes: FotoAntes = self
            .pasta
            .ler("foto-antes.json")
            .map_err(da_pasta)?
            .ok_or_else(|| selecao("falta a foto de antes", "chame com momento antes"))?;
        if antes.acao != acao {
            return Err(selecao(
                format!("a foto de antes é de outra ação: {}", antes.acao),
                "repita o texto dela ou recomece com momento antes",
            ));
        }
        let depois = self.foto(a, f)?;
        let versao = self.versao(a, f)?;
        // Tem dado de verdade: some já, também quando o que vem depois falhar.
        self.pasta.apagar("foto-antes.json").map_err(da_pasta)?;
        let diff = foto::comparar(&antes.foto, &depois);
        let corpo = self.mostrar(&diff, &antes.foto, &depois)?;
        if diff.vazio() {
            return Ok((
                "nada mudou. O programa pode gravar só ao fechar a tela: repita antes, ação e depois"
                    .into(),
                corpo,
            ));
        }
        let diff = sem_valores(diff);
        let contagens: BTreeMap<&String, Value> = diff
            .tabelas
            .iter()
            .map(|(nome, t)| {
                let quantas =
                    |f: fn(&MudancaLinha) -> bool| t.mudancas.iter().filter(|m| f(m)).count();
                let c = json!({
                    "criadas": quantas(|m| matches!(m, MudancaLinha::Criada { .. })),
                    "alteradas": quantas(|m| matches!(m, MudancaLinha::Alterada { .. })),
                    "apagadas": quantas(|m| matches!(m, MudancaLinha::Apagada { .. })),
                });
                (nome, c)
            })
            .collect();
        let mut mapa = self.mapa()?;
        let fato = self.livro(
            "ponte.acao_observada",
            json!({
                "acao": acao,
                "versao_programa": versao,
                "tabelas": contagens,
                "indecisas": diff.indecisas.keys().collect::<Vec<_>>(),
                "arquivos": diff.arquivos,
            }),
        )?;
        let cobertura = if diff.indecisas.is_empty() && depois.arquivos.completo {
            Cobertura::Completa
        } else {
            Cobertura::Parcial
        };
        for (nome, contagem) in &contagens {
            mapa.tabela(nome, "").diffs.push(Prova {
                fato: fato.clone(),
                resumo: format!("{acao}: {contagem}"),
                certeza: observado(cobertura, Autoridade::ObservacaoAoVivo),
            });
        }
        mapa.versoes_programa.extend(versao.clone());
        let mut observacoes: BTreeMap<String, Observacao> = self.ler("observacoes.json")?;
        let resumo = format!(
            "fato {fato}: {} tabelas e {} arquivos mudaram{}",
            diff.tabelas.len(),
            diff.arquivos.len(),
            if diff.indecisas.is_empty() {
                String::new()
            } else {
                format!("; {} tabelas não deu para comparar", diff.indecisas.len())
            }
        );
        observacoes.insert(
            fato.clone(),
            Observacao {
                acao: acao.to_string(),
                versao_programa: versao,
                diff,
                em: Utc::now(),
            },
        );
        self.guardar("observacoes.json", &observacoes)?;
        self.salvar_mapa(&mapa, &fato)?;
        Ok((resumo, corpo))
    }

    /// O que mudou, com os dados de pessoas etiquetados.
    fn mostrar(&self, diff: &Diff, antes: &Foto, depois: &Foto) -> Resultado<String> {
        let pessoais: Pessoais = self.ler("pessoais.json")?;
        let vazias = BTreeMap::new();
        let mut s = String::new();
        for (nome, t) in &diff.tabelas {
            let marcadas = pessoais.get(nome).unwrap_or(&vazias);
            let ver = |coluna: &str, v: &Valor| {
                let c = marcadas
                    .get(coluna)
                    .copied()
                    .or_else(|| anonimo::categoria(coluna, std::slice::from_ref(v)));
                visivel(c, v)
            };
            let chave = [depois, antes]
                .iter()
                .find_map(|f| f.banco.as_ref()?.tabelas.get(nome))
                .map_or(&[][..], |f: &FotoTabela| &f.chave);
            s += &format!("# {nome}\n");
            for m in &t.mudancas {
                s += &match m {
                    MudancaLinha::Criada { valores, .. } => {
                        format!("- criou: {}\n", campos(valores, &ver))
                    }
                    MudancaLinha::Apagada { valores, .. } => {
                        format!("- apagou: {}\n", campos(valores, &ver))
                    }
                    MudancaLinha::Alterada {
                        chave: da_linha,
                        campos,
                    } => {
                        let partes: Vec<String> =
                            serde_json::from_str(da_linha).unwrap_or_default();
                        let onde: Vec<String> = chave
                            .iter()
                            .zip(partes)
                            .map(|(c, v)| format!("{c}={}", ver(c, &Valor::Texto(v))))
                            .collect();
                        let trocas: Vec<String> = campos
                            .iter()
                            .map(|(c, (x, y))| format!("{c}: {} → {}", ver(c, x), ver(c, y)))
                            .collect();
                        format!("- alterou ({}): {}\n", onde.join(", "), trocas.join("; "))
                    }
                };
            }
        }
        for (nome, motivo) in &diff.indecisas {
            s += &format!("não comparei {nome}: {motivo}\n");
        }
        for m in &diff.arquivos {
            s += &match m {
                MudancaArquivo::Criado { caminho } => format!("arquivo criado: {caminho}\n"),
                MudancaArquivo::Apagado { caminho } => format!("arquivo apagado: {caminho}\n"),
                MudancaArquivo::Alterado { caminho } => format!("arquivo alterado: {caminho}\n"),
                MudancaArquivo::NaoConfirmado { caminho, motivo } => {
                    format!("arquivo sem confirmação: {caminho} ({motivo})\n")
                }
            };
        }
        Ok(s)
    }

    /// Compara uma linha do banco com o que a pessoa leu na tela do programa.
    pub fn conferir_tela(
        &self,
        tabela: &str,
        chave: &BTreeMap<String, String>,
        visto: &BTreeMap<String, String>,
    ) -> Feito {
        let a = self.autorizada()?;
        let mut mapa = self.mapa()?;
        if mapa
            .tabelas
            .get(tabela)
            .is_none_or(|t| t.estrutura.is_none())
        {
            return Err(selecao(
                format!("a tabela {tabela} ainda não tem estrutura provada"),
                "use ponte.estrutura com o nome dela",
            ));
        }
        let banco = self.banco(&a, &self.fonte_atual()?)?;
        let (colunas, linha) = achar(banco.as_ref(), tabela, chave)?;
        let errado = |e| selecao(e, "use nomes de colunas da estrutura");
        let bateu = mapa::conferir_tela(&colunas, &linha, visto).map_err(errado)?;
        // Pelos valores do banco: a mesma linha dá a mesma marca, como quer que a chave foi escrita.
        let mut h = Sha256::new();
        for (c, v) in colunas.iter().zip(&linha) {
            if chave.contains_key(c) {
                h.update(json!([c, v.texto()]).to_string());
            }
        }
        let marca = hex::encode(h.finalize());
        let fato = self.livro(
            "ponte.tela_conferida",
            json!({"tabela": tabela, "linha": marca, "campos": bateu}),
        )?;
        let corpo = bateu
            .iter()
            .map(|(c, b)| format!("{c}: {}\n", if *b { "bate" } else { "NÃO bate" }))
            .collect();
        let certas = bateu.values().filter(|b| **b).count();
        let resumo = format!("{certas} de {} colunas batem com a tela", bateu.len());
        mapa.tabela(tabela, "").tela.push(ConferenciaTela {
            chave: marca,
            campos: bateu,
            em: Utc::now(),
        });
        self.salvar_mapa(&mapa, &fato)?;
        Ok((resumo, corpo))
    }

    /// Dá nome público à tabela e aos campos (nome público → coluna) e marca os dados pessoais.
    pub fn mapear(
        &self,
        tabela: &str,
        area: &str,
        recurso: &str,
        campos: BTreeMap<String, String>,
        pessoais: BTreeMap<String, Categoria>,
        detalhes: Option<Detalhes>,
    ) -> Feito {
        let a = self.autorizada()?;
        let mut mapa = self.mapa()?;
        let colunas: Vec<String> = mapa
            .tabelas
            .get(tabela)
            .and_then(|t| t.estrutura.as_ref())
            .map(|(t, _)| t.colunas.iter().map(|c| c.nome.clone()).collect())
            .ok_or_else(|| {
                selecao(
                    format!("a tabela {tabela} ainda não tem estrutura provada"),
                    "use ponte.estrutura com o nome dela",
                )
            })?;
        if let Some(n) = std::iter::once(recurso)
            .chain(campos.keys().map(String::as_str))
            .find(|n| !nome_publico(n))
        {
            return Err(selecao(
                format!("nome público inválido: {n}"),
                "comece por letra e use só minúsculas sem acento, números e _, até 40",
            ));
        }
        if campos.is_empty() {
            return Err(selecao("nenhum campo", "informe nome público → coluna"));
        }
        if let Some(c) = campos
            .values()
            .chain(pessoais.keys())
            .find(|c| !colunas.contains(c))
        {
            return Err(selecao(
                format!("a coluna {c} não existe em {tabela}"),
                "use os nomes de ponte.estrutura",
            ));
        }
        if let Some((outra, _)) = mapa
            .tabelas
            .iter()
            .find(|(n, t)| *n != tabela && t.recurso == recurso)
        {
            return Err(selecao(
                format!("o recurso {recurso} já é da tabela {outra}"),
                "escolha outro nome",
            ));
        }
        let amostra = self
            .banco(&a, &self.fonte_atual()?)?
            .ler(tabela, None, AMOSTRA)?;
        let mut marcas: Pessoais = self.ler("pessoais.json")?;
        let da_tabela = marcas.entry(tabela.to_string()).or_default();
        da_tabela.extend(pessoais);
        let mut sozinhas = Vec::new();
        for (i, coluna) in amostra.colunas.iter().enumerate() {
            if da_tabela.contains_key(coluna) {
                continue;
            }
            let valores: Vec<Valor> = amostra.linhas.iter().map(|l| l[i].clone()).collect();
            if let Some(c) = anonimo::categoria(coluna, &valores) {
                da_tabela.insert(coluna.clone(), c);
                sozinhas.push(format!("{coluna} ({})", c.nome()));
            }
        }
        let fato = self.livro(
            "ponte.tabela_mapeada",
            json!({
                "tabela": tabela, "area": area, "recurso": recurso,
                "campos": campos, "pessoais": da_tabela,
            }),
        )?;
        let corpo = campos
            .iter()
            .map(|(publico, coluna)| {
                let pessoal = da_tabela
                    .get(coluna)
                    .map_or(String::new(), |c| format!(" (pessoal: {})", c.nome()));
                format!("{publico} = {coluna}{pessoal}\n")
            })
            .collect();
        let t = mapa.tabela(tabela, area);
        t.recurso = recurso.to_string();
        t.campos = campos;
        if let Some(d) = detalhes {
            t.detalhes = d;
        }
        let provada = t.provada();
        // As marcas antes do mapa: uma queda no meio esconde demais, nunca de menos.
        self.guardar("pessoais.json", &marcas)?;
        self.salvar_mapa(&mapa, &fato)?;
        let mut resumo = format!("{tabela} é o recurso {recurso}");
        if !sozinhas.is_empty() {
            resumo += &format!("; marquei como dado pessoal: {}", sozinhas.join(", "));
        }
        if !provada {
            resumo += "; ainda faltam provas, veja ponte.duvidas";
        }
        Ok((resumo, corpo))
    }

    /// Mostra o que não se sabe ou registra uma resposta (id da dúvida e a mudança).
    pub fn duvidas(&self, resposta: Option<(String, Mudanca)>) -> Feito {
        self.autorizada()?;
        let mut lista: Lista = self.ler("duvidas.json")?;
        if let Some((id, m)) = resposta {
            let versao = lista
                .atual(&id)
                .map(|d| d.versao)
                .ok_or_else(|| selecao(format!("não há dúvida {id}"), "veja a lista"))?;
            lista
                .mudar(&id, versao, m.clone(), Utc::now())
                .map_err(|e| selecao(e.to_string(), "corrija a resposta"))?;
            self.livro(
                "ponte.duvida",
                json!({"id": id, "estado": m.estado, "a_favor": m.a_favor, "contra": m.contra}),
            )?;
            self.guardar("duvidas.json", &lista)?;
            self.pasta
                .gravar_bytes(
                    "UNKNOWNS.md",
                    lista.markdown("O que ainda não se sabe").as_bytes(),
                )
                .map_err(da_pasta)?;
        }
        let pendentes = lista.pendentes();
        let corpo = pendentes
            .iter()
            .map(|d| {
                format!(
                    "{} [{:?}] {} — {}\n",
                    d.id, d.estado, d.pergunta, d.como_responder
                )
            })
            .collect();
        Ok((format!("{} dúvidas em aberto", pendentes.len()), corpo))
    }

    /// Escolhe por onde ler ou gravar uma área, do melhor caminho para o pior.
    pub fn caminho(&self, area: &str, uso: Uso, avaliacoes: Vec<Avaliacao>) -> Feito {
        let a = self.autorizada()?;
        let licitas: Vec<Entrada> = a
            .pedido
            .entradas
            .iter()
            .copied()
            .filter(|e| e.licita())
            .collect();
        let escolha = escada::escolher(area, uso, avaliacoes, &licitas)
            .map_err(|e| selecao(e, "avalie cada degrau uma vez, com motivo"))?;
        let mut mapa = self.mapa()?;
        let fato = self.livro("ponte.caminho", json!(escolha))?;
        let nome_uso = match uso {
            Uso::Ler => "ler",
            Uso::Gravar => "gravar",
        };
        let texto = escolha.texto();
        let mut caminhos: BTreeMap<String, Escolha> = self.ler("caminhos.json")?;
        caminhos.insert(format!("{area}/{nome_uso}"), escolha);
        self.guardar("caminhos.json", &caminhos)?;
        if uso == Uso::Ler {
            mapa.caminhos.insert(area.to_string(), texto.clone());
        }
        self.salvar_mapa(&mapa, &fato)?;
        Ok((texto, String::new()))
    }
}

/// O valor como vai ao modelo: dado de pessoa só dentro da etiqueta.
pub(crate) fn visivel(c: Option<Categoria>, v: &Valor) -> String {
    match (c, v) {
        (_, Valor::Nulo) => "nulo".into(),
        (Some(c), v) => etiquetar(c, &v.texto()),
        (None, v) => v.texto(),
    }
}

fn campos(valores: &BTreeMap<String, Valor>, ver: &dyn Fn(&str, &Valor) -> String) -> String {
    let partes: Vec<String> = valores
        .iter()
        .map(|(c, v)| format!("{c}: {}", ver(c, v)))
        .collect();
    partes.join("; ")
}

/// Caminhos da primeira pasta ficam como estão (é nela que se grava); os das outras dizem qual é.
/// `:` não existe em nome de arquivo do Windows, então não há confusão.
fn com_pasta(i: usize, caminho: &str) -> String {
    match i {
        0 => caminho.to_string(),
        _ => format!("pasta{}:/{caminho}", i + 1),
    }
}

fn em_uma_linha(t: &Tabela) -> String {
    let linhas = t.linhas.map_or(String::new(), |n| format!(", {n} linhas"));
    match &t.ilegivel {
        Some(m) => format!("{}: não dá para ler ({m})\n", t.nome),
        None => format!("{}: {} colunas{linhas}\n", t.nome, t.colunas.len()),
    }
}

fn nome_publico(n: &str) -> bool {
    n.len() <= 40
        && n.starts_with(|c: char| c.is_ascii_lowercase())
        && n.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

/// Troca todo valor por nulo e a chave por uma marca; nome de arquivo também pode ter gente, e
/// dele ficam só a pasta e a extensão.
fn sem_valores(mut diff: Diff) -> Diff {
    let marca = |t: &str| hex::encode(Sha256::digest(t))[..12].to_string();
    let limpar = |valores: &mut BTreeMap<String, Valor>| {
        valores.values_mut().for_each(|v| *v = Valor::Nulo);
    };
    for DiffTabela { mudancas, .. } in diff.tabelas.values_mut() {
        for m in mudancas {
            let chave = match m {
                MudancaLinha::Criada { chave, valores }
                | MudancaLinha::Apagada { chave, valores } => {
                    limpar(valores);
                    chave
                }
                MudancaLinha::Alterada { chave, campos } => {
                    for v in campos.values_mut() {
                        *v = (Valor::Nulo, Valor::Nulo);
                    }
                    chave
                }
            };
            *chave = marca(chave);
        }
    }
    for m in &mut diff.arquivos {
        let (MudancaArquivo::Criado { caminho }
        | MudancaArquivo::Apagado { caminho }
        | MudancaArquivo::Alterado { caminho }
        | MudancaArquivo::NaoConfirmado { caminho, .. }) = m;
        let (pasta, nome) = caminho.rsplit_once('/').unwrap_or(("", caminho));
        let extensao = nome.rsplit_once('.').map_or("", |(_, e)| e);
        let barra = if pasta.is_empty() { "" } else { "/" };
        *caminho = format!("{pasta}{barra}{}.{extensao}", marca(nome));
    }
    diff
}

/// A única linha com esses valores. Duas iguais não provam nada: pede uma chave melhor.
fn achar(
    banco: &dyn BancoLocal,
    tabela: &str,
    chave: &BTreeMap<String, String>,
) -> Resultado<(Vec<String>, Vec<Valor>)> {
    let mut achada = None;
    let mut olhadas = 0;
    let mut depois = None;
    loop {
        let pagina = banco.ler(tabela, depois.as_deref(), PAGINA)?;
        for linha in pagina.linhas {
            olhadas += 1;
            let bate = mapa::conferir_tela(&pagina.colunas, &linha, chave)
                .map_err(|e| selecao(e, "use na chave nomes de colunas da estrutura"))?
                .values()
                .all(|b| *b);
            if bate && achada.replace((pagina.colunas.clone(), linha)).is_some() {
                return Err(selecao(
                    "mais de uma linha tem essa chave",
                    "acrescente outra coluna à chave",
                ));
            }
        }
        depois = pagina.continuacao;
        if depois.is_none() {
            break;
        }
        if olhadas >= Tetos::default().varridas {
            return Err(ErroBanco::novo(
                ClasseErro::NaoSuportado,
                format!("não terminei de olhar: parei em {olhadas} linhas"),
                "confira por enquanto uma tabela menor",
            ));
        }
    }
    achada.ok_or_else(|| {
        selecao(
            "nenhuma linha tem essa chave",
            "confira a chave na tela e na estrutura",
        )
    })
}

#[cfg(test)]
pub(crate) mod testes {
    use super::*;
    use std::path::{Path, PathBuf};
    use std::sync::Mutex;

    /// Cofre e livro em memória, com falha sob encomenda.
    #[derive(Default)]
    pub(crate) struct Falso {
        pub cofre: Mutex<BTreeMap<String, String>>,
        pub livro: Mutex<Vec<(String, Value)>>,
        pub cofre_falha: Mutex<bool>,
        pub livro_falha: Mutex<bool>,
    }

    impl Apoio for Falso {
        fn ler_segredo(&self, t: &str, n: &str) -> Result<Option<String>, String> {
            Ok(self.cofre.lock().unwrap().get(&format!("{t}/{n}")).cloned())
        }
        fn guardar_segredo(&self, t: &str, n: &str, v: &str) -> Result<(), String> {
            if *self.cofre_falha.lock().unwrap() {
                return Err("cofre fechado".into());
            }
            self.cofre
                .lock()
                .unwrap()
                .insert(format!("{t}/{n}"), v.into());
            Ok(())
        }
        fn registrar(&self, _: &str, tipo: &str, c: Value) -> Result<(), String> {
            if *self.livro_falha.lock().unwrap() {
                return Err("sem espaço".into());
            }
            self.livro.lock().unwrap().push((tipo.into(), c));
            Ok(())
        }
    }

    pub(crate) struct Loja {
        _d: tempfile::TempDir,
        pub programa: PathBuf,
        pub apoio: std::sync::Arc<Falso>,
        dados: PathBuf,
    }

    pub(crate) fn mapa_de(p: &[(&str, &str)]) -> BTreeMap<String, String> {
        p.iter()
            .map(|(a, b)| (a.to_string(), b.to_string()))
            .collect()
    }

    impl Loja {
        pub fn nova() -> Self {
            let d = tempfile::tempdir().unwrap();
            let programa = d.path().join("loja");
            std::fs::create_dir(&programa).unwrap();
            std::fs::write(programa.join("loja.exe"), b"MZ versao 1").unwrap();
            std::fs::write(
                programa.join("consultas.sql"),
                "UPDATE CLI SET NOMECLI = :n WHERE ID = :i;\nSELECT ID, NOMECLI FROM CLI;",
            )
            .unwrap();
            let l = Self {
                programa,
                apoio: Default::default(),
                dados: d.path().join("dados"),
                _d: d,
            };
            l.sql(
                "CREATE TABLE CLI (ID INTEGER PRIMARY KEY, NOMECLI TEXT, SALDO TEXT, OBS TEXT);
                 INSERT INTO CLI VALUES (1,'Ana Inventada','1987.65',NULL),
                 (2,'Bruno Fictício','0',NULL),(3,'Carla Suposta','7','x');",
            );
            l
        }

        pub fn dados(&self) -> PathBuf {
            self.dados.clone()
        }

        pub fn banco(&self) -> PathBuf {
            self.programa.join("loja.db")
        }

        pub fn sql(&self, s: &str) {
            rusqlite::Connection::open(self.banco())
                .unwrap()
                .execute_batch(s)
                .unwrap();
        }

        pub fn oficina(&self, tenant: &str) -> Oficina<'_> {
            Oficina {
                pasta: Pasta::nova(&self.dados, tenant, "loja").unwrap(),
                nome: "loja".into(),
                quem: Quem {
                    tenant: tenant.into(),
                    pessoa: "teste".into(),
                },
                apoio: self.apoio.as_ref(),
                segredo_de_execucao: &|_| None,
            }
        }

        pub fn autorizar(&self) {
            self.oficina("local")
                .autorizar(pedido(&self.programa))
                .unwrap();
        }

        /// Do zero até `clientes` provado.
        pub fn provada(&self) {
            self.autorizar();
            let o = self.oficina("local");
            o.fonte(Fonte {
                origem: Origem::Sqlite {
                    arquivo: self.banco(),
                },
                executavel: Some("loja.exe".into()),
            })
            .unwrap();
            o.estrutura(&["CLI".into()]).unwrap();
            o.codigo(&[]).unwrap();
            o.fotografar("antes", "trocar o nome de um cliente")
                .unwrap();
            self.sql("UPDATE CLI SET NOMECLI = 'Ana Trocada' WHERE ID = 1");
            o.fotografar("depois", "trocar o nome de um cliente")
                .unwrap();
            for (id, nome) in [
                ("1", "Ana Trocada"),
                ("2", "Bruno Fictício"),
                ("3", "Carla Suposta"),
            ] {
                let (r, _) = o
                    .conferir_tela(
                        "CLI",
                        &mapa_de(&[("ID", id)]),
                        &mapa_de(&[("NOMECLI", nome)]),
                    )
                    .unwrap();
                assert!(r.starts_with("1 de 1"), "{r}");
            }
            o.mapear(
                "CLI",
                "cadastro",
                "clientes",
                mapa_de(&[("codigo", "ID"), ("nome", "NOMECLI"), ("saldo", "SALDO")]),
                BTreeMap::new(),
                None,
            )
            .unwrap();
        }
    }

    fn pedido(pasta: &Path) -> autorizacao::Pedido {
        autorizacao::Pedido {
            programa: "Loja".into(),
            pastas: vec![pasta.to_path_buf()],
            dono: "Dona Inventada da Silva".into(),
            autorizado_por: "Dona Inventada da Silva".into(),
            finalidade: "ler os clientes da própria loja para emitir relatório".into(),
            oferta_oficial: "nenhuma".into(),
            entradas: vec![Entrada::BancoAberto],
            dados_pessoais: vec![],
        }
    }

    #[test]
    fn do_zero_ate_a_tabela_provada_sem_guardar_valores() {
        let l = Loja::nova();
        l.provada();
        let o = l.oficina("local");
        let mapa = o.mapa().unwrap();
        assert!(
            mapa.tabelas["CLI"].provada(),
            "{:?}",
            mapa.tabelas["CLI"].faltas()
        );
        assert_eq!(mapa.versoes_programa.len(), 1);
        let marcas: Pessoais = o.ler("pessoais.json").unwrap();
        assert_eq!(marcas["CLI"]["NOMECLI"], Categoria::Nome);
        assert!(!o.pasta.caminho().join("foto-antes.json").exists());

        let mut tudo = serde_json::to_string(&*l.apoio.livro.lock().unwrap()).unwrap();
        for e in std::fs::read_dir(o.pasta.caminho()).unwrap() {
            tudo += &std::fs::read_to_string(e.unwrap().path()).unwrap();
        }
        for valor in [
            "Ana Trocada",
            "Ana Inventada",
            "Fictício",
            "Suposta",
            // Fora do formato de uma hora: "10.50" aparecia em "20:21:10.50", a data de um registro.
            "1987.65",
        ] {
            assert!(!tudo.contains(valor), "{valor} ficou guardado");
        }
    }

    #[test]
    fn a_foto_mostra_o_nome_so_na_etiqueta() {
        let l = Loja::nova();
        l.provada();
        let o = l.oficina("local");
        o.fotografar("antes", "editar").unwrap();
        assert!(o.fotografar("depois", "outra coisa").is_err());
        l.sql("UPDATE CLI SET NOMECLI='Dora Falsa', SALDO='9' WHERE ID=2");
        let (_, corpo) = o.fotografar("depois", "editar").unwrap();
        assert!(corpo.contains("[[pessoal:nome|Dora Falsa]]"), "{corpo}");
        assert_eq!(corpo.matches("Dora Falsa").count(), 1);
        assert!(
            corpo.contains("SALDO: 0 → 9") && corpo.contains("ID=2"),
            "{corpo}"
        );
        assert!(
            o.fotografar("depois", "editar").is_err(),
            "a foto some depois do uso"
        );
    }

    #[test]
    fn sem_autorizacao_tudo_recusa_e_so_o_dono_autoriza() {
        let l = Loja::nova();
        let o = l.oficina("local");
        for r in [
            o.procurar(),
            o.estrutura(&[]),
            o.codigo(&[]),
            o.fotografar("antes", "x"),
            o.duvidas(None),
        ] {
            assert_eq!(r.unwrap_err().classe, ClasseErro::Acesso);
        }
        let outro = l.oficina("outra-empresa");
        let r = outro.autorizar(pedido(&l.programa));
        assert_eq!(r.unwrap_err().classe, ClasseErro::Acesso);
    }

    #[test]
    fn livro_que_falha_nao_muda_o_estado() {
        let l = Loja::nova();
        l.provada();
        let o = l.oficina("local");
        let antes = o.mapa().unwrap();
        *l.apoio.livro_falha.lock().unwrap() = true;
        assert!(o.estrutura(&["CLI".into()]).is_err());
        assert!(o
            .conferir_tela("CLI", &mapa_de(&[("ID", "1")]), &mapa_de(&[("SALDO", "1")]))
            .is_err());
        assert_eq!(o.mapa().unwrap(), antes);
    }

    #[test]
    fn coluna_nova_apaga_as_provas_e_reabre_as_duvidas() {
        let l = Loja::nova();
        l.provada();
        let o = l.oficina("local");
        let (antes, _) = o.duvidas(None).unwrap();
        l.sql("ALTER TABLE CLI ADD COLUMN EMAIL TEXT");
        let (r, _) = o.estrutura(&["CLI".into()]).unwrap();
        assert!(r.contains("mudou desde a última vez: CLI"), "{r}");
        assert!(!o.mapa().unwrap().tabelas["CLI"].provada());
        assert_ne!(o.duvidas(None).unwrap().0, antes);
    }

    #[test]
    fn chave_repetida_e_nome_ruim_recusam() {
        let l = Loja::nova();
        l.provada();
        let o = l.oficina("local");
        l.sql("INSERT INTO CLI VALUES (4,'Carla Suposta','7','x')");
        let r = o.conferir_tela(
            "CLI",
            &mapa_de(&[("NOMECLI", "Carla Suposta")]),
            &mapa_de(&[("SALDO", "7")]),
        );
        assert!(r.unwrap_err().mensagem.contains("mais de uma"));
        for (recurso, campo, coluna) in [
            ("Clientes", "nome", "NOMECLI"),
            ("clientes", "Nome", "NOMECLI"),
            ("clientes", "nome", "NAOEXISTE"),
        ] {
            let campos = mapa_de(&[(campo, coluna)]);
            assert!(o
                .mapear("CLI", "a", recurso, campos, BTreeMap::new(), None)
                .is_err());
        }
    }

    #[test]
    fn arquivo_observado_perde_o_nome_e_guarda_a_pasta() {
        let d = sem_valores(Diff {
            tabelas: BTreeMap::new(),
            indecisas: BTreeMap::new(),
            arquivos: vec![MudancaArquivo::Criado {
                caminho: "importar/Ana Inventada.txt".into(),
            }],
            sem_mudanca: 0,
        });
        let MudancaArquivo::Criado { caminho } = &d.arquivos[0] else {
            panic!("{d:?}")
        };
        assert!(caminho.starts_with("importar/") && caminho.ends_with(".txt"));
        assert!(!caminho.contains("Ana"));
        assert_eq!(com_pasta(0, "a/b"), "a/b");
        assert_eq!(com_pasta(1, "a/b"), "pasta2:/a/b");
    }
}
