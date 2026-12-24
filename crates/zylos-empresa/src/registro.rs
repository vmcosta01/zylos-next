//! Registro tipado do projeto, só de acréscimo (F40.6).
//!
//! O coordenador e as conversas anotam o que observaram ([`TipoRegistro::Observado`]), o que
//! é fato verificado ([`TipoRegistro::Fato`]), o que falhou ([`TipoRegistro::Falha`]) e o que
//! é só alegação ([`TipoRegistro::Alegacao`]). A falha registrada evita que outro agente
//! gaste orçamento de novo num caminho já descartado. Fica em `registro.jsonl` na pasta do
//! projeto e nunca é reescrito: cada entrada é uma linha acrescentada. O id é a posição da
//! linha, atribuído na leitura, então duas conversas gravando juntas não disputam id.

use std::io::Write as _;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::projeto::Autor;
use crate::Loja;

/// O que a entrada afirma.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoRegistro {
    Observado,
    Fato,
    Falha,
    Alegacao,
}

/// De quem veio, no texto que o modelo lê.
pub(crate) fn origem(autor: &Autor) -> String {
    match autor {
        Autor::Coordenador => "coordenador".to_string(),
        Autor::Conversa { tarefa } => format!("conversa #{tarefa}"),
        Autor::Pessoa { nome } => format!("pessoa {nome}"),
        Autor::Sistema => "sistema".to_string(),
        Autor::Fora { origem } => format!("de fora: {origem}"),
    }
}

/// Acrescenta uma linha ao arquivo e devolve a posição dela (1, 2, 3...). Chame com
/// [`GRAVANDO`] travada.
pub(crate) fn acrescentar(caminho: &Path, linha: &str) -> Result<u64, String> {
    let antes = std::fs::read(caminho).unwrap_or_default();
    // Linha cortada por uma queda no meio: a nova entrada começa na linha seguinte.
    let cortada = antes.last().is_some_and(|c| *c != b'\n');
    let linhas = antes.iter().filter(|c| **c == b'\n').count() as u64 + u64::from(cortada);
    let inicio = if cortada { "\n" } else { "" };
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(caminho)
        .and_then(|mut f| f.write_all(format!("{inicio}{linha}\n").as_bytes()))
        .map_err(|e| e.to_string())?;
    Ok(linhas + 1)
}

/// Minúsculas e sem acento, para comparar.
pub(crate) fn normalizar(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' | 'à' | 'ã' | 'â' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'õ' | 'ô' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            c => c,
        })
        .collect()
}

impl TipoRegistro {
    /// Rótulo em maiúsculas, para o texto que o modelo lê.
    pub fn rotulo(self) -> &'static str {
        match self {
            TipoRegistro::Observado => "OBSERVADO",
            TipoRegistro::Fato => "FATO",
            TipoRegistro::Falha => "FALHA",
            TipoRegistro::Alegacao => "ALEGAÇÃO",
        }
    }

    /// Lê `observado`, `FATO`, `alegação`... (sem diferença de maiúsculas e acento).
    pub fn de_texto(s: &str) -> Option<Self> {
        match normalizar(s.trim()).as_str() {
            "observado" => Some(TipoRegistro::Observado),
            "fato" => Some(TipoRegistro::Fato),
            "falha" => Some(TipoRegistro::Falha),
            "alegacao" => Some(TipoRegistro::Alegacao),
            _ => None,
        }
    }
}

/// Teto do texto de uma entrada, em caracteres.
pub const MAX_TEXTO: usize = 2_000;
/// Entradas citadas por uma entrada.
pub const MAX_REFS: usize = 10;
const ARQUIVO: &str = "registro.jsonl";
/// Uma gravação por vez no processo: o id devolvido é a linha que a entrada ocupou.
pub(crate) static GRAVANDO: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Uma entrada do registro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Registro {
    /// Posição da linha no arquivo (1, 2, 3...).
    #[serde(skip)]
    pub id: u64,
    pub tipo: TipoRegistro,
    pub autor: Autor,
    pub texto: String,
    pub em: String,
    /// Ids de entradas citadas (ex.: a falha que este fato corrige).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub refs: Vec<u64>,
}

impl Registro {
    /// `#<id> [<RÓTULO>] <autor> <data>: <texto>`, para o modelo.
    pub fn linha(&self) -> String {
        let autor = origem(&self.autor);
        let em: String = self.em.chars().take(16).collect();
        let refs = if self.refs.is_empty() {
            String::new()
        } else {
            let r: Vec<String> = self.refs.iter().map(|r| format!("#{r}")).collect();
            format!(" (sobre {})", r.join(", "))
        };
        // Uma linha só: quebra de linha no texto não abre bloco novo no prompt de quem lê.
        let texto = self.texto.split_whitespace().collect::<Vec<_>>().join(" ");
        format!(
            "#{} [{}] {autor} {em}{refs}: {texto}",
            self.id,
            self.tipo.rotulo()
        )
    }
}

/// Busca estilo grep: alternativas separadas por `|`, cada uma como trecho sem diferença de
/// maiúsculas e acento (vazio casa tudo), filtro opcional por tipo. Devolve as `limite` mais
/// recentes que casam, em ordem cronológica.
pub fn buscar<'a>(
    regs: &'a [Registro],
    padrao: &str,
    tipo: Option<TipoRegistro>,
    limite: usize,
) -> Vec<&'a Registro> {
    let alts: Vec<String> = padrao
        .split('|')
        .map(|a| normalizar(a.trim()))
        .filter(|a| !a.is_empty())
        .collect();
    let mut v: Vec<&Registro> = regs
        .iter()
        .rev()
        .filter(|r| tipo.is_none_or(|t| r.tipo == t))
        .filter(|r| {
            alts.is_empty() || {
                let t = normalizar(&r.texto);
                alts.iter().any(|a| t.contains(a.as_str()))
            }
        })
        .take(limite)
        .collect();
    v.reverse();
    v
}

impl Loja {
    /// Linhas do arquivo (com as ilegíveis), para o próximo id.
    fn linhas_do_registro(&self, nome: &str) -> Vec<String> {
        self.pasta(nome)
            .and_then(|p| std::fs::read_to_string(p.join(ARQUIVO)).ok())
            .map(|t| t.lines().map(str::to_string).collect())
            .unwrap_or_default()
    }

    /// Acrescenta uma entrada e devolve-a com o id que ela tem.
    pub fn registrar(
        &self,
        nome: &str,
        tipo: TipoRegistro,
        autor: Autor,
        texto: &str,
        refs: Vec<u64>,
    ) -> Result<Registro, String> {
        if !self.existe(nome) {
            return Err(format!("não há o projeto {nome}"));
        }
        let texto = texto.trim();
        if texto.is_empty() {
            return Err("registro vazio".into());
        }
        if texto.chars().count() > MAX_TEXTO {
            return Err(format!("o registro passa de {MAX_TEXTO} caracteres"));
        }
        if refs.len() > MAX_REFS {
            return Err(format!("no máximo {MAX_REFS} referências"));
        }
        let _trava = GRAVANDO.lock().unwrap_or_else(|e| e.into_inner());
        let p = self.pasta(nome).ok_or("nome inválido")?.join(ARQUIVO);
        let total = self.linhas_do_registro(nome).len() as u64;
        if let Some(r) = refs.iter().find(|r| **r == 0 || **r > total) {
            return Err(format!("não há a entrada #{r} no registro"));
        }
        let mut r = Registro {
            id: 0,
            tipo,
            autor,
            texto: texto.to_string(),
            em: crate::agora(),
            refs,
        };
        let linha = serde_json::to_string(&r).map_err(|e| e.to_string())?;
        r.id = acrescentar(&p, &linha)?;
        Ok(r)
    }

    /// Todas as entradas, mais velhas primeiro. Linha ilegível fica de fora sem mudar o id
    /// das seguintes.
    pub fn registros(&self, nome: &str) -> Vec<Registro> {
        self.linhas_do_registro(nome)
            .iter()
            .enumerate()
            .filter_map(|(i, l)| {
                let mut r: Registro = serde_json::from_str(l).ok()?;
                r.id = i as u64 + 1;
                Some(r)
            })
            .collect()
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn loja() -> (tempfile::TempDir, Loja) {
        let d = tempfile::tempdir().unwrap();
        let l = Loja::nova(d.path());
        l.gravar(&crate::tests::redacao()).unwrap();
        (d, l)
    }

    fn reg(id: u64, tipo: TipoRegistro, texto: &str) -> Registro {
        Registro {
            id,
            tipo,
            autor: Autor::Sistema,
            texto: texto.into(),
            em: "2026-12-05T10:30:00Z".into(),
            refs: vec![],
        }
    }

    #[test]
    fn grava_em_ordem_so_acrescenta_e_pula_linha_ilegivel() {
        let (d, l) = loja();
        let nome = crate::tests::redacao().nome;
        let a = l
            .registrar(
                &nome,
                TipoRegistro::Falha,
                Autor::Conversa { tarefa: 2 },
                " o build com cargo 1.80 falha ",
                vec![],
            )
            .unwrap();
        assert_eq!(a.id, 1);
        assert_eq!(a.texto, "o build com cargo 1.80 falha");
        let arquivo = d.path().join(&nome).join(ARQUIVO);
        let antes = std::fs::read_to_string(&arquivo).unwrap();
        std::fs::OpenOptions::new()
            .append(true)
            .open(&arquivo)
            .unwrap()
            .write_all(b"lixo {")
            .unwrap();
        let b = l
            .registrar(
                &nome,
                TipoRegistro::Fato,
                Autor::Coordenador,
                "com 1.82 passa",
                vec![1],
            )
            .unwrap();
        assert_eq!(b.id, 3);
        assert!(std::fs::read_to_string(&arquivo)
            .unwrap()
            .starts_with(&antes));
        let v = l.registros(&nome);
        assert_eq!(v.iter().map(|r| r.id).collect::<Vec<_>>(), [1, 3]);
        assert_eq!(v[1].refs, [1]);
        assert_eq!(v[1].autor, Autor::Coordenador);
    }

    #[test]
    fn recusa_o_que_nao_vale() {
        let (_d, l) = loja();
        let nome = crate::tests::redacao().nome;
        let f = TipoRegistro::Fato;
        assert!(l
            .registrar("nao-existe", f, Autor::Sistema, "x", vec![])
            .is_err());
        assert!(l
            .registrar(&nome, f, Autor::Sistema, "   ", vec![])
            .is_err());
        assert!(l
            .registrar(&nome, f, Autor::Sistema, &"a".repeat(MAX_TEXTO + 1), vec![])
            .is_err());
        assert!(l.registrar(&nome, f, Autor::Sistema, "x", vec![0]).is_err());
        assert!(l.registrar(&nome, f, Autor::Sistema, "x", vec![1]).is_err());
        l.registrar(&nome, f, Autor::Sistema, "x", vec![]).unwrap();
        assert!(l
            .registrar(&nome, f, Autor::Sistema, "y", vec![1; MAX_REFS + 1])
            .is_err());
        assert!(l.registrar(&nome, f, Autor::Sistema, "y", vec![1]).is_ok());
        assert!(l.registros("nao-existe").is_empty());
    }

    #[test]
    fn busca_como_grep() {
        let regs = vec![
            reg(1, TipoRegistro::Observado, "Ação rápida necessária"),
            reg(2, TipoRegistro::Fato, "dados normais"),
            reg(3, TipoRegistro::Falha, "falha na CONEXÃO"),
            reg(4, TipoRegistro::Falha, "outra falha"),
        ];
        let ids = |v: Vec<&Registro>| v.iter().map(|r| r.id).collect::<Vec<_>>();
        assert_eq!(ids(buscar(&regs, "acao|conexao", None, 10)), [1, 3]);
        assert_eq!(
            ids(buscar(&regs, "", Some(TipoRegistro::Falha), 10)),
            [3, 4]
        );
        assert_eq!(ids(buscar(&regs, "", None, 2)), [3, 4]);
        assert_eq!(ids(buscar(&regs, " | ", None, 10)), [1, 2, 3, 4]);
        assert!(buscar(&regs, "nada", None, 10).is_empty());
    }

    #[test]
    fn tipos_e_linha() {
        for (s, t) in [
            ("observado", TipoRegistro::Observado),
            ("FATO", TipoRegistro::Fato),
            (" falha", TipoRegistro::Falha),
            ("ALEGAÇÃO", TipoRegistro::Alegacao),
            ("alegacao", TipoRegistro::Alegacao),
        ] {
            assert_eq!(TipoRegistro::de_texto(s), Some(t));
        }
        assert_eq!(TipoRegistro::de_texto("talvez"), None);
        let mut r = reg(5, TipoRegistro::Falha, "que\n\nbrou\n");
        assert!(r.linha().ends_with(": que brou"));
        r.texto = "quebrou".into();
        r.autor = Autor::Conversa { tarefa: 42 };
        assert_eq!(
            r.linha(),
            "#5 [FALHA] conversa #42 2026-12-05T10:30: quebrou"
        );
        r.refs = vec![1, 2];
        r.autor = Autor::Pessoa { nome: "Ana".into() };
        assert_eq!(
            r.linha(),
            "#5 [FALHA] pessoa Ana 2026-12-05T10:30 (sobre #1, #2): quebrou"
        );
    }
}
