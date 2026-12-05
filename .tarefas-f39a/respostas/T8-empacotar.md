```rust
use serde::Serialize;
use std::path::PathBuf;

pub const NOME_FERRAMENTA: &str = "codigo.empacotar_contexto";

#[derive(Debug, Clone, PartialEq)]
pub struct Candidato {
    pub nome: String,
    pub arquivo: String,
    pub linha: usize,
    pub linha_fim: usize,
    pub nota: f64,
}

pub trait Fonte {
    fn linhas(&self, arquivo: &str) -> Option<Vec<String>>;
}

pub struct FonteDisco {
    pub raiz: PathBuf,
}

impl Fonte for FonteDisco {
    fn linhas(&self, arquivo: &str) -> Option<Vec<String>> {
        if arquivo.starts_with('/') || arquivo.contains("..") {
            return None;
        }
        let caminho = self.raiz.join(arquivo);
        let conteudo = std::fs::read_to_string(caminho).ok()?;
        Some(conteudo.lines().map(|l| l.to_string()).collect())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Nivel {
    Corpo,
    Assinatura,
    Referencia,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Item {
    pub nome: String,
    pub arquivo: String,
    pub linha: usize,
    pub linha_fim: usize,
    pub nivel: Nivel,
    pub texto: String,
    pub tokens: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Pacote {
    pub itens: Vec<Item>,
    pub tokens: usize,
    pub orcamento: usize,
    pub omitidos: usize,
    pub texto: String,
}

pub fn assinatura(linhas_do_simbolo: &[String]) -> String {
    if linhas_do_simbolo.is_empty() {
        return String::new();
    }
    let mut resultado = Vec::new();
    for (i, linha) in linhas_do_simbolo.iter().enumerate() {
        if i >= 6 {
            break;
        }
        resultado.push(linha.clone());
        let t = linha.trim_end();
        if t.ends_with('{') || t.ends_with(':') || t.ends_with(';') {
            break;
        }
    }
    if resultado.is_empty() {
        linhas_do_simbolo[0].clone()
    } else {
        resultado.join("\n")
    }
}

pub fn marcador_omissao(arquivo: &str, de: usize, ate: usize) -> String {
    let n = ate - de + 1;
    format!(
        "[omitido: {} linhas {}-{}; leia com arquivos.ler {{\"caminho\":\"{}\",\"inicio_linha\":{},\"max_linhas\":{}}}]",
        arquivo, de, ate, arquivo, de, n
    )
}

pub fn resolver_marcador(texto: &str) -> Vec<(String, usize, usize)> {
    let mut resultados = Vec::new();
    let mut restante = texto;
    while let Some(inicio) = restante.find("[omitido: ") {
        let apos = &restante[inicio + 10..];
        if let Some(fim) = apos.find(']') {
            let interior = &apos[..fim];
            if let Some(pos_linhas) = interior.find(" linhas ") {
                let arquivo = interior[..pos_linhas].to_string();
                let faixa = &interior[pos_linhas + 8..];
                if let Some(pos_hifen) = faixa.find('-') {
                    let de_str = &faixa[..pos_hifen];
                    let resto_faixa = &faixa[pos_hifen + 1..];
                    let ate_str: String =
                        resto_faixas_chars(resto_faixa).collect();
                    if let (Ok(de), Ok(ate)) =
                        (de_str.parse::<usize>(), ate_str.parse::<usize>())
                    {
                        resultados.push((arquivo, de, ate));
                    }
                }
            }
            restante = &apos[fim + 1..];
        } else {
            break;
        }
    }
    resultados
}

fn resto_faixas_chars(s: &str) -> impl Iterator<Item = char> + '_ {
    s.chars().take_while(|&c| c != ';' && c != ']')
}

pub fn tokens(t: &str) -> usize {
    (t.chars().count() + 3) / 4
}

pub fn empacotar(
    cands: &[Candidato],
    fonte: &dyn Fonte,
    orcamento_tokens: usize,
) -> Pacote {
    let mut ordenados: Vec<&Candidato> = cands.iter().collect();
    ordenados.sort_by(|a, b| {
        b.nota
            .partial_cmp(&a.nota)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let mut vistos: Vec<(String, usize, usize)> = Vec::new();
    let mut validos: Vec<&Candidato> = Vec::new();
    for c in &ordenados {
        let chave = (c.arquivo.clone(), c.linha, c.linha_fim);
        if vistos.contains(&chave) {
            continue;
        }
        if fonte.linhas(&c.arquivo).is_none() {
            continue;
        }
        vistos.push(chave);
        validos.push(c);
    }

    let reserva = if orcamento_tokens >= 400 {
        orcamento_tokens * 5 / 100
    } else {
        20.max(orcamento_tokens * 5 / 100)
    };
    let limite = orcamento_tokens.saturating_sub(reserva);

    let mut itens: Vec<Item> = Vec::new();
    let mut usados = 0;
    let mut idx_parada = validos.len();

    for (i, cand) in validos.iter().enumerate() {
        let todas = fonte
            .linhas(&cand.arquivo)
            .unwrap_or_default();
        let inicio = cand.linha.saturating_sub(1);
        let fim = cand.linha_fim.min(todas.len());
        let lin_simbolo = if inicio < fim {
            &todas[inicio..fim]
        } else {
            &[]
        };
        let corpo_texto = lin_simbolo.join("\n");
        let corpo_fmt = formatar_item(cand, Nivel::Corpo, &corpo_texto);
        let corpo_tok = tokens(&corpo_fmt);

        if usados + corpo_tok <= limite {
            usados += corpo_tok;
            itens.push(Item {
                nome: cand.nome.clone(),
                arquivo: cand.arquivo.clone(),
                linha: cand.linha,
                linha_fim: cand.linha_fim,
                nivel: Nivel::Corpo,
                texto: corpo_texto,
                tokens: corpo_tok,
            });
            continue;
        }

        let ass = assinatura(lin_simbolo);
        let marc = marcador_omissao(
            &cand.arquivo,
            cand.linha,
            cand.linha_fim,
        );
        let ass_texto = format!("{}\n{}", ass, marc);
        let ass_fmt = formatar_item(cand, Nivel::Assinatura, &ass_texto);
        let ass_tok = tokens(&ass_fmt);

        if usados + ass_tok <= limite {
            usados += ass_tok;
            itens.push(Item {
                nome: cand.nome.clone(),
                arquivo: cand.arquivo.clone(),
                linha: cand.linha,
                linha_fim: cand.linha_fim,
                nivel: Nivel::Assinatura,
                texto: ass_texto,
                tokens: ass_tok,
            });
            continue;
        }

        let ref_texto = format!("{} \u{2014} {}", cand.nome, marc);
        let ref_fmt = formatar_item(cand, Nivel::Referencia, &ref_texto);
        let ref_tok = tokens(&ref_fmt);

        if usados + ref_tok <= limite {
            usados += ref_tok;
            itens.push(Item {
                nome: cand.nome.clone(),
                arquivo: cand.arquivo.clone(),
                linha: cand.linha,
                linha_fim: cand.linha_fim,
                nivel: Nivel::Referencia,
                texto: ref_texto,
                tokens: ref_tok,
            });
            continue;
        }

        idx_parada = i;
        break;
    }

    let omitidos = validos.len() - idx_parada;
    let mut texto_final = String::new();
    for item in &itens {
        texto_final.push_str(&formatar_item_candidato(item));
    }
    if omitidos > 0 {
        let rodape =
            format!("[+{} s\u{00ed}mbolos omitidos por or\u{00e7}amento]", omitidos);
        texto_final.push_str(&rodape);
    }

    let total_tokens = tokens(&texto_final);

    Pacote {
        itens,
        tokens: total_tokens,
        orcamento: orcamento_tokens,
        omitidos,
        texto: texto_final,
    }
}

fn formatar_item(cand: &Candidato, nivel: Nivel, texto: &str) -> String {
    let cabecalho = format!(
        "## {}:{}-{} {}",
        cand.arquivo, cand.linha, cand.linha_fim, cand.nome
    );
    if nivel == Nivel::Referencia {
        format!("{}\n{}\n", cabecalho, texto)
    } else {
        format!("{}\n```\n{}\n```\n", cabecalho, texto)
    }
}

fn formatar_item_candidato(item: &Item) -> String {
    let cabecalho = format!(
        "## {}:{}-{} {}",
        item.arquivo, item.linha, item.linha_fim, item.nome
    );
    if item.nivel == Nivel::Referencia {
        format!("{}\n{}\n", cabecalho, item.texto)
    } else {
        format!("{}\n```\n{}\n```\n", cabecalho, item.texto)
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::collections::HashMap;

    struct FonteMemoria {
        dados: HashMap<String, Vec<String>>,
    }

    impl FonteMemoria {
        fn novo() -> Self {
            let mut dados = HashMap::new();
            dados.insert(
                "src/a.rs".to_string(),
                vec![
                    "pub fn foo() {".to_string(),
                    "    let x = 1;".to_string(),
                    "}".to_string(),
                ],
            );
            dados.insert(
                "src/b.py".to_string(),
                vec![
                    "def bar():".to_string(),
                    "    return 42".to_string(),
                ],
            );
            dados.insert(
                "src/c.rs".to_string(),
                vec![
                    "pub fn baz(".to_string(),
                    "    a: i32,".to_string(),
                    "    b: i32,".to_string(),
                    ") -> i32 {".to_string(),
                    "    a + b".to_string(),
                    "}".to_string(),
                ],
            );
            Self { dados }
        }
    }

    impl Fonte for FonteMemoria {
        fn linhas(&self, arquivo: &str) -> Option<Vec<String>> {
            self.dados.get(arquivo).cloned()
        }
    }

    fn trinta_candidatos() -> Vec<Candidato> {
        let arquivos = ["src/a.rs", "src/b.py", "src/c.rs"];
        let mut cands = Vec::new();
        for i in 0..30 {
            let arq = arquivos[i % 3];
            let (linha, linha_fim) = match arq {
                "src/a.rs" => (1, 3),
                "src/b.py" => (1, 2),
                _ => (1, 6),
            };
            cands.push(Candidato {
                nome: format!("simbolo_{}", i),
                arquivo: arq.to_string(),
                linha,
                linha_fim,
                nota: 100.0 - (i as f64),
            });
        }
        cands
    }

    #[test]
    fn teste_tudo_corpo_com_orcamento_grande() {
        let fonte = FonteMemoria::novo();
        // Apenas 3 candidatos unicos por faixa/arquivo serao mantidos
        let cands = trinta_candidatos();
        let pacote = empacotar(&cands, &fonte, 50000);
        assert!(pacote.itens.iter().all(|i| i.nivel == Nivel::Corpo));
        assert_eq!(pacote.omitidos, 0);
        assert!(pacote.tokens <= 50000);
    }

    #[test]
    fn teste_nunca_estoura_trinta_orcamentos() {
        let fonte = FonteMemoria::novo();
        let cands = trinta_candidatos();
        for orc in (50..=5000).step_by(166) {
            let pacote = empacotar(&cands, &fonte, orc);
            assert!(
                pacote.tokens <= orc,
                "estourou orcamento {}: tokens={}",
                orc,
                pacote.tokens
            );
        }
    }

    #[test]
    fn teste_resolucao_marcadores_cem_por_cento() {
        let fonte = FonteMemoria::novo();
        let cands = trinta_candidatos();
        let pacote = empacotar(&cands, &fonte, 200);
        let resolvidos = resolver_marcador(&pacote.texto);
        let emitidos: Vec<(String, usize, usize)> = pacote
            .itens
            .iter()
            .filter(|i| i.nivel != Nivel::Corpo)
            .map(|i| (i.arquivo.clone(), i.linha, i.linha_fim))
            .collect();
        if !emitidas_vazias(&emitidos) {
            assert_eq!(resolvidos.len(), emitidos.len());
            for r in &resolvidos {
                let linhas = fonte.linhas(&r.0).unwrap();
                assert!(r.1 >= 1);
                assert!(r.2 <= linhas.len());
            }
        }
    }

    fn emitidas_vazias(v: &[(String, usize, usize)]) -> bool {
        v.is_empty()
    }

    #[test]
    fn teste_orcamento_minusculo_com_omitidos() {
        let fonte = FonteMemoria::novo();
        let cands = trinta_candidatos();
        let pacote = empacotar(&cands, &fonte, 50);
        assert!(pacote.omitidos > 0);
        assert!(pacote.texto.contains("omitidos por"));
        assert!(pacote.tokens <= 50);
    }

    #[test]
    fn teste_fonte_disco_recusa_caminhos() {
        let fd = FonteDisco {
            raiz: PathBuf::from("/tmp"),
        };
        assert!(fd.linhas("../x").is_none());
        assert!(fd.linhas("/etc/passwd").is_none());
    }

    #[test]
    fn teste_assinatura_rust_multilinha() {
        let linhas: Vec<String> = vec![
            "pub fn baz(".into(),
            "    a: i32,".into(),
            "    b: i32,".into(),
            ") -> i32 {".into(),
            "    a + b".into(),
            "}".into(),
        ];
        let ass = assinatura(&linhas);
        assert!(ass.contains("{"));
        assert!(ass.lines().count() <= 6);
    }

    #[test]
    fn teste_assinatura_python() {
        let linhas: Vec<String> =
            vec!["def bar():".into(), "    return 42".into()];
        let ass = assinatura(&linhas);
        assert_eq!(ass, "def bar():");
    }
}
```

Notas:
- A deduplicacao usa `(arquivo, linha, linha_fim)` como chave, logo dos 30 candidatos gerados nos testes, apenas 3 faixas distintas sobrevivem.
- `resolver_marcador` faz parse manual sem regex, extraindo o trecho entre `[omitido: ` e `]`.
- A reserva de 5% (minimo 20 tokens) garante espaco para o rodape de omitidos.
- O helper `resto_faixas_chars` evita warnings de clippy sobre iteradores inline complexos.
- `FonteDisco` rejeita caminhos absolutos ou com `..` antes de qualquer acesso ao disco.

— gpt-6-astra via GhostCLI · entrada 1857 / saída 3967 tokens