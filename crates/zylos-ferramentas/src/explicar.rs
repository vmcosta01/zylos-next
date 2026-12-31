//! `codigo.explicar` (F92.4): páginas que explicam o projeto em português comum, uma por parte,
//! e a visita guiada que as liga. O modelo barato do bot escreve; cada frase precisa de uma prova
//! no código, e um segundo pedido confere se a prova sustenta a frase. Só a página que cita um
//! arquivo mudado é refeita, e o que a pessoa corrigiu à mão fica.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use async_trait::async_trait;
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use zylos_grafo_codigo::explicacao::{
    ler_conferencia, ler_pagina, partes, pedido_conferir, pedido_pagina, Afirmacao, Parte, Secao,
    SISTEMA_CONFERIR, SISTEMA_PAGINA,
};
use zylos_grafo_codigo::pagina::{
    nome_do_arquivo, pagina_da_parte, pagina_da_visita, Endereco, Pagina, VISITA,
};

use crate::arquivos::{gravar, relativo_a_pub, resolver};
use crate::busca_sentido::{resumos_guardados, Gasto, ModeloDeApoio};
use crate::grafo::Lido;
use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

pub const EXPLICAR: &str = "codigo.explicar";

const PASTA_PADRAO: &str = "docs/explicacao";
const PAGINAS_POR_CHAMADA: u64 = 5;
/// Páginas pedidas juntas: cada grupo é gravado antes do seguinte.
const POR_GRUPO: usize = 5;
/// Com menos frases que isto, a página não explica nada.
const MINIMO_DE_FRASES: usize = 2;

/// O que há no lugar da página de uma parte.
enum Estado {
    Falta,
    /// Feita pelo zylos; com os arquivos citados que mudaram.
    Feita(Pagina, Vec<String>),
    /// Existe e não se lê, não é do zylos ou perdeu o guia do fim: ninguém mexe.
    Alheia,
}

/// As páginas de um projeto e o código de agora.
struct Livro<'a> {
    pasta: PathBuf,
    ate_o_projeto: String,
    lido: &'a Lido,
    textos: HashMap<&'a str, &'a str>,
    partes: Vec<Parte>,
    /// Guarda a versão de antes de cada arquivo, para o desfazer.
    antes_de_gravar: &'a (dyn Fn(&Path) + Send + Sync),
}

/// O que uma chamada fez.
#[derive(Debug, Default)]
struct Feito {
    escritas: Vec<String>,
    /// Partes que o modelo não explicou, ou cuja conferência não veio.
    sem_resposta: Vec<String>,
    /// Frases jogadas fora pela conferência.
    reprovadas: usize,
    faltam: usize,
    com_aviso: usize,
    alheias: Vec<String>,
    gasto: Gasto,
}

impl<'a> Livro<'a> {
    fn novo(
        projeto: &Path,
        pasta: PathBuf,
        lido: &'a Lido,
        antes_de_gravar: &'a (dyn Fn(&Path) + Send + Sync),
    ) -> Self {
        let fundo = pasta
            .strip_prefix(projeto)
            .map_or(0, |p| p.components().count());
        Self {
            pasta,
            ate_o_projeto: "../".repeat(fundo),
            textos: (lido.1.iter())
                .map(|(a, t)| (a.as_str(), t.as_str()))
                .collect(),
            partes: partes(&lido.0, &lido.1),
            lido,
            antes_de_gravar,
        }
    }

    fn estado(&self, nome: &str) -> Estado {
        let lida = match std::fs::read_to_string(self.pasta.join(nome)) {
            Ok(texto) => Pagina::ler(&texto),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Estado::Falta,
            Err(_) => None,
        };
        match lida {
            Some(p) => {
                let mudados = p.mudados(|a| self.textos.get(a).copied());
                let mudados = mudados.into_iter().map(String::from).collect();
                Estado::Feita(p, mudados)
            }
            None => Estado::Alheia,
        }
    }

    /// Grava se o texto for outro.
    fn gravar(&self, nome: &str, texto: &str) -> std::io::Result<()> {
        let arquivo = self.pasta.join(nome);
        if std::fs::read_to_string(&arquivo).is_ok_and(|t| t == texto) {
            return Ok(());
        }
        std::fs::create_dir_all(&self.pasta)?;
        (self.antes_de_gravar)(&arquivo);
        gravar(&arquivo, texto.as_bytes())
    }

    /// Escreve as páginas que faltam e refaz as que citam arquivo mudado, até `max`. Sem modelo,
    /// só põe em dia os avisos e a visita.
    async fn por_em_dia(
        &self,
        modelo: Option<&dyn ModeloDeApoio>,
        resumos: &HashMap<String, String>,
        max: usize,
        cancelar: &CancellationToken,
    ) -> std::io::Result<Feito> {
        let mut feito = Feito::default();
        let mut pendentes: Vec<(&Parte, Option<Pagina>)> = Vec::new();
        for parte in &self.partes {
            match self.estado(&nome_do_arquivo(&parte.nome)) {
                Estado::Falta => pendentes.push((parte, None)),
                Estado::Feita(p, mudados) if !mudados.is_empty() => {
                    pendentes.push((parte, Some(p)))
                }
                Estado::Feita(..) => {}
                Estado::Alheia => feito.alheias.push(parte.nome.clone()),
            }
        }
        if let Some(modelo) = modelo {
            for grupo in pendentes[..max.min(pendentes.len())].chunks(POR_GRUPO) {
                if cancelar.is_cancelled() {
                    break;
                }
                self.escrever(modelo, resumos, grupo, &mut feito, cancelar)
                    .await?;
            }
        }
        feito.faltam = pendentes.len() - feito.escritas.len();
        feito.com_aviso = self.avisar_e_ligar()?;
        Ok(feito)
    }

    async fn escrever(
        &self,
        modelo: &dyn ModeloDeApoio,
        resumos: &HashMap<String, String>,
        grupo: &[(&Parte, Option<Pagina>)],
        feito: &mut Feito,
        cancelar: &CancellationToken,
    ) -> std::io::Result<()> {
        let (pedidos, numerados): (Vec<String>, Vec<Vec<String>>) = grupo
            .iter()
            .map(|(parte, antiga)| {
                let tiradas = antiga.as_ref().map(Pagina::tiradas).unwrap_or_default();
                pedido_pagina(parte, &self.lido.0, &self.textos, resumos, &tiradas)
            })
            .unzip();
        let (respostas, gasto) = modelo.perguntar(SISTEMA_PAGINA, &pedidos, cancelar).await;
        feito.gasto.somar(gasto);
        let afirmacoes: Vec<Vec<Afirmacao>> = respostas
            .iter()
            .zip(&numerados)
            .map(|(r, n)| ler_pagina(r.as_deref().unwrap_or_default(), n, &self.textos))
            .collect();
        let conferir: Vec<String> = afirmacoes
            .iter()
            .filter(|a| !a.is_empty())
            .map(|a| pedido_conferir(a, &self.textos))
            .collect();
        let (votos, gasto) = modelo
            .perguntar(SISTEMA_CONFERIR, &conferir, cancelar)
            .await;
        feito.gasto.somar(gasto);

        let mut votos = votos.into_iter();
        for ((parte, antiga), afirmacoes) in grupo.iter().zip(afirmacoes) {
            let voto = match afirmacoes.is_empty() {
                true => None,
                false => votos.next().flatten(),
            };
            let aprovadas = ler_conferencia(&voto.unwrap_or_default(), afirmacoes.len());
            let todas = afirmacoes.len();
            let mut boas: Vec<Afirmacao> = afirmacoes
                .into_iter()
                .zip(aprovadas)
                .filter_map(|(a, sim)| sim.then_some(a))
                .collect();
            // Abertura reprovada: a primeira frase do que a parte faz abre a página.
            if !boas.iter().any(|a| a.secao == Secao::Resumo) {
                if let Some(a) = boas.iter_mut().find(|a| a.secao == Secao::OQueFaz) {
                    a.secao = Secao::Resumo;
                }
            }
            if boas.len() < MINIMO_DE_FRASES || boas.iter().all(|a| a.secao != Secao::Resumo) {
                feito.sem_resposta.push(parte.nome.clone());
                continue;
            }
            feito.reprovadas += todas - boas.len();
            let onde = Endereco {
                ate_o_projeto: &self.ate_o_projeto,
            };
            let nova = pagina_da_parte(parte, &boas, &onde, |a| self.textos.get(a).copied());
            let pagina = match antiga {
                Some(antiga) => antiga.refeita(nova),
                None => nova,
            };
            self.gravar(&nome_do_arquivo(&parte.nome), &pagina.em_texto(&[]))?;
            feito.escritas.push(parte.nome.clone());
        }
        Ok(())
    }

    /// Põe ou tira o aviso de código mudado em cada página, e refaz a visita. Devolve quantas
    /// ficaram com aviso.
    fn avisar_e_ligar(&self) -> std::io::Result<usize> {
        let mut paradas: Vec<(&str, String)> = Vec::new();
        let mut com_aviso = 0;
        for parte in &self.partes {
            let nome = nome_do_arquivo(&parte.nome);
            if let Estado::Feita(pagina, mudados) = self.estado(&nome) {
                let mudados: Vec<&str> = mudados.iter().map(String::as_str).collect();
                com_aviso += usize::from(!mudados.is_empty());
                self.gravar(&nome, &pagina.em_texto(&mudados))?;
                paradas.push((&parte.nome, pagina.resumo().to_string()));
            }
        }
        if paradas.is_empty() {
            return Ok(0);
        }
        let paradas: Vec<(&str, &str)> = paradas.iter().map(|(n, r)| (*n, r.as_str())).collect();
        let nova = pagina_da_visita(&paradas);
        let visita = match self.estado(VISITA) {
            Estado::Falta => nova,
            Estado::Feita(antiga, _) => antiga.refeita(nova),
            Estado::Alheia => return Ok(com_aviso),
        };
        self.gravar(VISITA, &visita.em_texto(&[]))?;
        Ok(com_aviso)
    }
}

/// `codigo.explicar`.
pub struct Explicar {
    perfil: Perfil,
}

impl Default for Explicar {
    fn default() -> Self {
        Self {
            perfil: Perfil::novo(
                EXPLICAR,
                "Escreve páginas em Markdown que explicam o projeto para quem não programa: uma \
                 por parte do sistema e uma visita guiada com a ordem de leitura. Cada frase cita \
                 arquivo e linha. Refaz só a página que cita arquivo mudado e mantém o que a \
                 pessoa corrigiu à mão. Usa o modelo barato do bot, com custo; faz algumas por \
                 chamada e diz quantas faltam.",
                json!({
                    "type": "object",
                    "properties": {
                        "caminho": {"type": "string", "description": "Pasta do projeto. Padrão: raiz do espaço."},
                        "destino": {"type": "string", "description": "Pasta das páginas, dentro da do projeto. Padrão: docs/explicacao."},
                        "max_paginas": {"type": "integer", "minimum": 0, "maximum": 30, "description": "Páginas nesta chamada. Padrão: 5. Com 0, só confere quais ficaram velhas, sem custo."}
                    },
                    "additionalProperties": false
                }),
                Efeito::EscritaLocal,
            )
            .que_grava(&["destino"]),
        }
    }
}

#[async_trait]
impl Ferramenta for Explicar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let (raiz, projeto) = crate::programador::pasta_arg(&a, ctx)?;
        let destino = a["destino"].as_str().unwrap_or(PASTA_PADRAO);
        let pasta = resolver(&projeto, destino)?;
        let max = a["max_paginas"]
            .as_u64()
            .unwrap_or(PAGINAS_POR_CHAMADA)
            .min(30) as usize;
        let modelo = ctx.apoio.clone().filter(|_| max > 0);
        if modelo.is_none() && max > 0 {
            return Err(ErroFerramenta::falhou(
                "falta o modelo barato do bot (`[modelos] resumo` no bot.toml), que escreve as \
                 páginas. Com `max_paginas` 0 dá para conferir as que já existem",
            ));
        }
        let lido = Arc::new(crate::grafo::ler_codigo(&projeto).await?);
        let resumos = resumos_guardados(&projeto, &lido).await?;
        let (id, espaco) = (ctx.id_execucao.clone(), raiz.clone());
        let antes = move |p: &Path| crate::pontos::guardar_antes(&id, &espaco, p);
        let livro = Livro::novo(&projeto, pasta.clone(), &lido, &antes);
        let feito = livro
            .por_em_dia(modelo.as_deref(), &resumos, max, &ctx.cancelar)
            .await
            .map_err(|e| ErroFerramenta::falhou(format!("não gravei as páginas: {e}")))?;
        let onde = relativo_a_pub(&raiz, &pasta);
        let mut dados = json!({
            "pasta": onde,
            "escritas": feito.escritas,
            "faltam": feito.faltam,
            "com_aviso": feito.com_aviso,
            "sem_resposta": feito.sem_resposta,
            "frases_reprovadas": feito.reprovadas,
            "de_outra_pessoa": feito.alheias,
        });
        feito.gasto.nos_dados(&mut dados);
        Ok(Saida::texto(relato(&feito, &onde)).com_dados(dados))
    }
}

fn relato(f: &Feito, onde: &str) -> String {
    let mut linhas = vec![match f.escritas.len() {
        0 => "Nenhuma página escrita.".to_string(),
        n => format!("{n} páginas escritas em {onde}: {}.", f.escritas.join(", ")),
    }];
    if f.faltam > 0 {
        linhas.push(format!(
            "Faltam {} (novas ou com código mudado); chame de novo para continuar.",
            f.faltam
        ));
    }
    if f.com_aviso > 0 {
        linhas.push(format!(
            "{} estão com o aviso de que o código mudou.",
            f.com_aviso
        ));
    }
    if !f.sem_resposta.is_empty() {
        let partes = f.sem_resposta.join(", ");
        linhas.push(format!("O modelo não explicou com prova: {partes}."));
    }
    if !f.alheias.is_empty() {
        let partes = f.alheias.join(", ");
        linhas.push(format!(
            "Já existe um arquivo que não é do zylos no lugar de: {partes}. Não mexi."
        ));
    }
    if f.faltam == 0 && f.sem_resposta.is_empty() {
        linhas.push(format!("Comece a ler por {onde}/{VISITA}."));
    }
    linhas.join("\n")
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::sync::Mutex;
    use zylos_grafo_codigo::pagina::citacoes;
    use zylos_grafo_codigo::GrafoCodigo;

    /// Explica cada arquivo pela primeira linha, e reprova o que falar em "mentira".
    #[derive(Default)]
    struct Falso(Mutex<Vec<String>>);

    #[async_trait]
    impl ModeloDeApoio for Falso {
        async fn perguntar(
            &self,
            sistema: &str,
            pedidos: &[String],
            _: &CancellationToken,
        ) -> (Vec<Option<String>>, Gasto) {
            self.0.lock().unwrap().extend(pedidos.iter().cloned());
            let responder = |p: &String| {
                if sistema == SISTEMA_CONFERIR {
                    let frases = p.lines().filter(|l| l.starts_with('['));
                    let voto = |f: &str| if f.contains("mentira") { "nao" } else { "sim" };
                    let votos = frases.enumerate();
                    return votos
                        .map(|(i, f)| format!("{}|{}\n", i + 1, voto(f)))
                        .collect();
                }
                let primeira = p.lines().find_map(|l| l.strip_prefix("1: ")).unwrap();
                format!(
                    "R|Esta parte cuida de {primeira}|1:1|{primeira}\n\
                     F|Faz tudo o que diz {primeira}|1:1|{primeira}\n\
                     F|Conta uma mentira sobre o código.|1:1|{primeira}\n"
                )
            };
            (
                pedidos.iter().map(|p| Some(responder(p))).collect(),
                Gasto::default(),
            )
        }
    }

    fn codigo(arquivos: &[(&str, &str)]) -> Lido {
        let textos: Vec<(String, String)> = arquivos
            .iter()
            .map(|(a, t)| (a.to_string(), t.to_string()))
            .collect();
        (GrafoCodigo::de_textos(&textos), textos)
    }

    async fn rodar(d: &Path, lido: &Lido, modelo: Option<&Falso>, max: usize) -> Feito {
        let livro = Livro::novo(d, d.join("docs/explicacao"), lido, &|_| {});
        let modelo = modelo.map(|m| m as &dyn ModeloDeApoio);
        let nada = HashMap::new();
        livro
            .por_em_dia(modelo, &nada, max, &CancellationToken::new())
            .await
            .unwrap()
    }

    const UM: (&str, &str) = (
        "crates/um/src/lib.rs",
        "//! Senhas guardadas.\npub fn a() {}\n",
    );
    const DOIS: (&str, &str) = (
        "crates/dois/src/lib.rs",
        "//! Contas do mês.\npub fn b() {}\n",
    );

    #[tokio::test]
    async fn mudar_um_arquivo_avisa_e_refaz_so_a_pagina_que_o_cita() {
        let d = tempfile::tempdir().unwrap();
        let pagina = |n: &str| std::fs::read_to_string(d.path().join("docs/explicacao").join(n));
        let m = Falso::default();
        let feito = rodar(d.path(), &codigo(&[UM, DOIS]), Some(&m), 9).await;
        assert_eq!(
            (feito.escritas.len(), feito.faltam, feito.reprovadas),
            (2, 0, 2)
        );
        let um = pagina("crates-um.md").unwrap();
        assert!(!um.contains("mentira"));
        assert!(pagina(VISITA)
            .unwrap()
            .contains("[crates/um](crates-um.md): Esta parte"));
        let onde = Endereco {
            ate_o_projeto: "../../",
        };
        assert!(citacoes(&um, &onde)
            .iter()
            .all(|l| l.arquivo == UM.0 && l.linha == 1));

        let dois = pagina("crates-dois.md").unwrap();
        let mudado = codigo(&[UM, (DOIS.0, "//! Contas do ano.\npub fn b() {}\n")]);
        let feito = rodar(d.path(), &mudado, None, 0).await;
        assert_eq!((feito.com_aviso, feito.faltam), (1, 1));
        assert!(pagina("crates-dois.md")
            .unwrap()
            .contains("O código mudou depois"));

        m.0.lock().unwrap().clear();
        let feito = rodar(d.path(), &mudado, Some(&m), 9).await;
        assert_eq!(feito.escritas, ["crates/dois"]);
        assert_eq!((feito.com_aviso, feito.faltam), (0, 0));
        // Um pedido para escrever e um para conferir.
        assert_eq!(m.0.lock().unwrap().len(), 2);
        assert_eq!(pagina("crates-um.md").unwrap(), um);
        assert_ne!(pagina("crates-dois.md").unwrap(), dois);
        assert!(!pagina("crates-dois.md")
            .unwrap()
            .contains("O código mudou depois"));
    }

    #[tokio::test]
    async fn o_teto_vale_e_arquivo_da_pessoa_fica_como_esta() {
        let d = tempfile::tempdir().unwrap();
        let notas = d.path().join("docs/explicacao/crates-um.md");
        std::fs::create_dir_all(notas.parent().unwrap()).unwrap();
        std::fs::write(&notas, "# Minhas notas\n").unwrap();
        let tres = (
            "crates/tres/src/lib.rs",
            "//! Telas do app.\npub fn c() {}\n",
        );
        let lido = codigo(&[UM, DOIS, tres]);
        let m = Falso::default();
        let feito = rodar(d.path(), &lido, Some(&m), 1).await;
        assert_eq!((feito.escritas.len(), feito.faltam), (1, 1));
        assert_eq!(feito.alheias, ["crates/um"]);
        assert_eq!(rodar(d.path(), &lido, Some(&m), 1).await.faltam, 0);
        assert_eq!(std::fs::read_to_string(&notas).unwrap(), "# Minhas notas\n");
    }

    /// As respostas ficam numa pasta: sem a resposta, o pedido é gravado para alguém levar a um
    /// modelo e a página fica para a rodada seguinte.
    struct PorPasta(PathBuf);

    #[async_trait]
    impl ModeloDeApoio for PorPasta {
        async fn perguntar(
            &self,
            sistema: &str,
            pedidos: &[String],
            _: &CancellationToken,
        ) -> (Vec<Option<String>>, Gasto) {
            use sha2::{Digest, Sha256};
            let responder = |p: &String| {
                let nome = &hex::encode(Sha256::digest(p.as_bytes()))[..12];
                let resposta = std::fs::read_to_string(self.0.join(format!("{nome}.md")));
                if resposta.is_err() {
                    let pedido = json!({"sistema": sistema, "prompt": p}).to_string();
                    std::fs::write(self.0.join(format!("{nome}.json")), pedido).unwrap();
                }
                resposta.ok()
            };
            (pedidos.iter().map(responder).collect(), Gasto::default())
        }
    }

    /// Escreve as páginas do próprio zylos em `<pasta>/docs/explicacao`, com as respostas de um
    /// modelo de verdade, e confere se toda citação existe.
    #[tokio::test]
    #[ignore = "precisa das respostas de um modelo: ZYLOS_MEDIDA_EXPLICACAO=<pasta>"]
    async fn medir_no_proprio_zylos() {
        let pasta = PathBuf::from(std::env::var("ZYLOS_MEDIDA_EXPLICACAO").unwrap());
        let max = std::env::var("ZYLOS_MEDIDA_PAGINAS").map_or(6, |n| n.parse().unwrap());
        let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let lido = GrafoCodigo::construir_com_textos(&raiz, &Default::default()).unwrap();
        let livro = Livro::novo(&pasta, pasta.join(PASTA_PADRAO), &lido, &|_| {});
        let resumos = std::fs::read_to_string(pasta.join("resumos.json")).unwrap_or_default();
        let resumos = serde_json::from_str(&resumos).unwrap_or_default();
        let (modelo, cancelar) = (PorPasta(pasta.clone()), CancellationToken::new());
        let feito = livro
            .por_em_dia(Some(&modelo), &resumos, max, &cancelar)
            .await
            .unwrap();
        println!("{} partes; {feito:?}", livro.partes.len());
        let onde = Endereco {
            ate_o_projeto: &livro.ate_o_projeto,
        };
        for parte in &feito.escritas {
            let texto = std::fs::read_to_string(livro.pasta.join(nome_do_arquivo(parte))).unwrap();
            for l in citacoes(&texto, &onde) {
                let linhas = livro.textos[l.arquivo.as_str()].lines().count();
                assert!((1..=linhas).contains(&l.linha), "{l:?}");
            }
        }
    }
}
