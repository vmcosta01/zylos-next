Você é revisor de código Rust do projeto zylos-next (agente de IA em Rust). Um OUTRO modelo escreveu o arquivo abaixo a partir da especificação abaixo. Revise em duas etapas, nesta ordem:

1. Conformidade com a especificação: liste cada requisito da especificação e diga se o código cumpre (SIM/NÃO/PARCIAL), citando a função. Requisito faltando ou diferente é problema.
2. Qualidade: bugs (off-by-one, pânico possível, overflow, fatias de string em byte que não é limite de char, laços infinitos, divisão por zero), testes que não testam o que dizem, código que não compila com rustc estável ou que falha no `cargo clippy -- -D warnings`, desempenho ruim óbvio.

Formato da resposta:
- Primeira linha exatamente: `VEREDITO: APROVADO` ou `VEREDITO: CORRIGIR`.
- Depois a lista de conformidade (curta).
- Depois os problemas, numerados, cada um com: gravidade (alta/média/baixa), onde (função), o que está errado, e a correção exata (trecho de código substituto).
Não reescreva o arquivo inteiro. Não invente problemas: se estiver bom, aprove.

## Especificação

# Tarefa T8 (F39.73 + F39.75): arquivo `crates/zylos-grafo-codigo/src/empacotar.rs`

Contexto: quando o agente precisa de contexto de código, queremos UMA ferramenta que devolva um pacote que cabe no orçamento de tokens do turno, montado a partir de símbolos já ranqueados (outro módulo faz o ranking). Quando não cabe tudo, degrada em níveis: corpo inteiro → só assinatura → só referência, e cada omissão leva um marcador que a ferramenta de leitura de arquivo consegue resolver (arquivo e faixa de linhas). Inspirado no cxpak.

Dependências permitidas: serde (Serialize). Nada mais. Não dependa de outros módulos do crate: o módulo recebe tudo por parâmetro.

Especificação:
- `#[derive(Debug, Clone, PartialEq)] pub struct Candidato { pub nome: String, pub arquivo: String, pub linha: usize /* 1-base */, pub linha_fim: usize /* inclusiva */, pub nota: f64 }`.
- Trait de leitura para testar sem disco: `pub trait Fonte { fn linhas(&self, arquivo: &str) -> Option<Vec<String>>; }` e `pub struct FonteDisco { pub raiz: std::path::PathBuf }` que implementa lendo `raiz.join(arquivo)` (arquivo relativo; recuse caminhos com ".." ou absolutos devolvendo None).
- `#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)] #[serde(rename_all = "snake_case")] pub enum Nivel { Corpo, Assinatura, Referencia }`.
- `pub fn assinatura(linhas_do_simbolo: &[String]) -> String`: as linhas até e incluindo a primeira que contém '{' ou ':' no fim (Python) ou ';', no máx. 6 linhas; se nenhuma, a primeira linha.
- `pub fn marcador_omissao(arquivo: &str, de: usize, ate: usize) -> String` = `"[omitido: {arquivo} linhas {de}-{ate}; leia com arquivos.ler {{\"caminho\":\"{arquivo}\",\"inicio_linha\":{de},\"max_linhas\":{n}}}]"` onde `n = ate - de + 1` (os argumentos reais da ferramenta arquivos.ler são caminho, inicio_linha e max_linhas; linhas contadas a partir de 1).
- `pub fn resolver_marcador(texto: &str) -> Vec<(String, usize, usize)>`: acha todos os marcadores num texto e devolve (arquivo, de, ate), lendo de/ate do trecho "linhas {de}-{ate}" — sem regex, parse manual.
- `#[derive(Debug, Clone, PartialEq, Serialize)] pub struct Item { pub nome: String, pub arquivo: String, pub linha: usize, pub linha_fim: usize, pub nivel: Nivel, pub texto: String, pub tokens: usize }`.
- `#[derive(Debug, Clone, PartialEq, Serialize)] pub struct Pacote { pub itens: Vec<Item>, pub tokens: usize, pub orcamento: usize, pub omitidos: usize, pub texto: String }`.
- `pub fn tokens(t: &str) -> usize` = (chars + 3) / 4.
- `pub fn empacotar(cands: &[Candidato], fonte: &dyn Fonte, orcamento_tokens: usize) -> Pacote`: 
  1. ordena por nota desc (estável), descarta duplicados (mesmo arquivo e faixa) e candidatos cujo arquivo a fonte não lê;
  2. fill-then-overflow: primeira passada põe cada candidato no nível Corpo se couber no que resta; se não couber, tenta Assinatura (texto = assinatura + "\n" + marcador do corpo omitido); se não couber, Referencia (texto = só o marcador, `"{nome} — " + marcador`); se nem isso couber, para e conta os restantes como omitidos;
  3. Reserve 5% do orçamento (mín. 20 tokens) para um rodapé: se houve omitidos, `texto` termina com "[+N símbolos omitidos por orçamento]".
  4. `texto` do pacote: para cada item, cabeçalho `"## {arquivo}:{linha}-{linha_fim} {nome}"` + "\n```\n" + texto + "\n```\n" (nível Referencia sem cerca). `tokens` do pacote = tokens(texto) e nunca passa de orcamento_tokens.
- Constante `pub const NOME_FERRAMENTA: &str = "codigo.empacotar_contexto";`.

Critério de aceite (testes com uma Fonte em memória de 3 arquivos e 30 candidatos): orçamento grande = tudo em Corpo; orçamento médio mistura níveis e nunca estoura (teste 30 orçamentos de 50 a 5000 tokens); ≥90% dos marcadores emitidos são resolvidos por resolver_marcador e apontam para faixas existentes na fonte (na verdade 100%); orçamento minúsculo devolve rodapé com omitidos; FonteDisco recusa "../x" e "/etc/passwd"; assinatura de fn Rust multi-linha e def Python.

## Arquivo (crates/zylos-grafo-codigo/src/empacotar.rs)
```rust
//! Pacote de contexto de código (F39.73, ideia do cxpak): monta, a partir de símbolos já
//! ranqueados, um pacote que cabe no orçamento de tokens do turno. Quando não cabe tudo, degrada
//! em níveis (corpo inteiro, só assinatura, só referência) e cada omissão leva um marcador que
//! `arquivos.ler` resolve (caminho, inicio_linha, max_linhas).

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
        let p = std::path::Path::new(arquivo);
        if p.is_absolute()
            || arquivo.starts_with('/')
            || arquivo.starts_with('\\')
            || p.components()
                .any(|c| !matches!(c, std::path::Component::Normal(_)))
        {
            return None;
        }
        let caminho = self.raiz.join(arquivo);
        let conteudo = std::fs::read_to_string(caminho).ok()?;
        Some(conteudo.lines().map(|l| l.to_string()).collect())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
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
    let n = (ate + 1).saturating_sub(de);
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
                    let ate_str: String = resto_faixa
                        .chars()
                        .take_while(|&c| c != ';' && c != ']')
                        .collect();
                    if let (Ok(de), Ok(ate)) = (de_str.parse::<usize>(), ate_str.parse::<usize>()) {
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

pub fn tokens(t: &str) -> usize {
    t.chars().count().div_ceil(4)
}

pub fn empacotar(cands: &[Candidato], fonte: &dyn Fonte, orcamento_tokens: usize) -> Pacote {
    let mut ordenados: Vec<&Candidato> = cands.iter().collect();
    ordenados.sort_by(|a, b| {
        b.nota
            .partial_cmp(&a.nota)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let mut vistos: std::collections::HashSet<(&str, usize, usize)> = Default::default();
    let mut lidos: std::collections::HashMap<&str, Option<Vec<String>>> = Default::default();
    let mut validos: Vec<&Candidato> = Vec::new();
    for c in &ordenados {
        if !vistos.insert((c.arquivo.as_str(), c.linha, c.linha_fim)) {
            continue;
        }
        let legivel = lidos
            .entry(c.arquivo.as_str())
            .or_insert_with(|| fonte.linhas(&c.arquivo))
            .is_some();
        if legivel {
            validos.push(c);
        }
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
        let todas: &[String] = lidos
            .get(cand.arquivo.as_str())
            .and_then(|o| o.as_deref())
            .unwrap_or(&[]);
        let inicio = cand.linha.saturating_sub(1);
        let fim = cand.linha_fim.min(todas.len());
        let lin_simbolo = if inicio < fim {
            &todas[inicio..fim]
        } else {
            &[]
        };
        let corpo_texto = lin_simbolo.join("\n");
        let corpo_fmt = formatar(cand, Nivel::Corpo, &corpo_texto);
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
        let marc = marcador_omissao(&cand.arquivo, cand.linha, cand.linha_fim);
        let ass_texto = format!("{}\n{}", ass, marc);
        let ass_fmt = formatar(cand, Nivel::Assinatura, &ass_texto);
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

        let ref_texto = format!("{} — {}", cand.nome, marc);
        let ref_fmt = formatar(cand, Nivel::Referencia, &ref_texto);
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
        texto_final.push_str(&formatar_partes(
            &item.arquivo,
            item.linha,
            item.linha_fim,
            &item.nome,
            item.nivel,
            &item.texto,
        ));
    }
    if omitidos > 0 {
        let rodape = format!("[+{} símbolos omitidos por orçamento]", omitidos);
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

fn formatar(cand: &Candidato, nivel: Nivel, texto: &str) -> String {
    formatar_partes(
        &cand.arquivo,
        cand.linha,
        cand.linha_fim,
        &cand.nome,
        nivel,
        texto,
    )
}

fn formatar_partes(
    arquivo: &str,
    linha: usize,
    linha_fim: usize,
    nome: &str,
    nivel: Nivel,
    texto: &str,
) -> String {
    let cabecalho = format!("## {arquivo}:{linha}-{linha_fim} {nome}");
    if nivel == Nivel::Referencia {
        format!("{cabecalho}\n{texto}\n")
    } else {
        format!("{cabecalho}\n```\n{texto}\n```\n")
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::collections::HashMap;

    /// 3 arquivos com 10 funções cada: Rust de 31 linhas (assinatura em 4) e Python de 17.
    struct FonteMemoria(HashMap<String, Vec<String>>);

    impl Fonte for FonteMemoria {
        fn linhas(&self, arquivo: &str) -> Option<Vec<String>> {
            self.0.get(arquivo).cloned()
        }
    }

    fn fonte_e_candidatos() -> (FonteMemoria, Vec<Candidato>) {
        let mut dados = HashMap::new();
        let mut cands = Vec::new();
        for (a, arq) in ["src/a.rs", "src/b.py", "src/c.rs"].iter().enumerate() {
            let mut linhas = Vec::new();
            for f in 0..10 {
                let nome = format!("f{a}_{f}");
                let ini = linhas.len() + 1;
                if arq.ends_with(".py") {
                    linhas.push(format!("def {nome}(x):"));
                    for k in 0..15 {
                        linhas.push(format!("    y{k} = x * {k} + calcular_algo(x, {k})"));
                    }
                    linhas.push("    return y1 + 1".to_string());
                } else {
                    linhas.push(format!("pub fn {nome}("));
                    linhas.push("    a: i32,".to_string());
                    linhas.push("    b: i32,".to_string());
                    linhas.push(") -> i32 {".to_string());
                    for k in 0..25 {
                        linhas.push(format!("    let v{k} = a * {k} + b - outra_funcao({k});"));
                    }
                    linhas.push("    a + b * 2 - 1".to_string());
                    linhas.push("}".to_string());
                }
                cands.push(Candidato {
                    nome,
                    arquivo: arq.to_string(),
                    linha: ini,
                    linha_fim: linhas.len(),
                    nota: ((a * 10 + f) * 7 % 30) as f64,
                });
            }
            dados.insert(arq.to_string(), linhas);
        }
        (FonteMemoria(dados), cands)
    }

    #[test]
    fn orcamento_grande_tudo_em_corpo() {
        let (fonte, cands) = fonte_e_candidatos();
        let p = empacotar(&cands, &fonte, 50_000);
        assert_eq!(p.itens.len(), 30);
        assert!(p.itens.iter().all(|i| i.nivel == Nivel::Corpo));
        assert_eq!(p.omitidos, 0);
        assert!(!p.texto.contains("omitidos por"));
    }

    #[test]
    fn trinta_orcamentos_nunca_estouram_e_misturam_niveis() {
        let (fonte, cands) = fonte_e_candidatos();
        let mut misturou = false;
        for k in 0..30 {
            let orc = 50 + k * (5000 - 50) / 29;
            let p = empacotar(&cands, &fonte, orc);
            assert!(p.tokens <= orc, "orçamento {orc}: {} tokens", p.tokens);
            assert_eq!(p.tokens, tokens(&p.texto));
            assert_eq!(p.itens.len() + p.omitidos, 30);
            let niveis: std::collections::HashSet<_> = p.itens.iter().map(|i| i.nivel).collect();
            misturou |= niveis.len() >= 2;
        }
        assert!(misturou);
    }

    #[test]
    fn marcadores_resolvem_para_faixas_existentes() {
        let (fonte, cands) = fonte_e_candidatos();
        let mut emitidos = 0;
        for orc in [150, 300, 600, 900] {
            let p = empacotar(&cands, &fonte, orc);
            let esperados: Vec<_> = p
                .itens
                .iter()
                .filter(|i| i.nivel != Nivel::Corpo)
                .map(|i| (i.arquivo.clone(), i.linha, i.linha_fim))
                .collect();
            let achados = resolver_marcador(&p.texto);
            assert_eq!(achados, esperados);
            for (arq, de, ate) in &achados {
                let n = fonte.linhas(arq).map(|l| l.len()).unwrap_or(0);
                assert!(*de >= 1 && de <= ate && *ate <= n);
            }
            emitidos += achados.len();
        }
        assert!(emitidos > 0);
    }

    #[test]
    fn marcador_usa_argumentos_de_arquivos_ler() {
        let m = marcador_omissao("src/a.rs", 7, 12);
        assert!(m.contains("\"inicio_linha\":7,\"max_linhas\":6"));
        assert_eq!(resolver_marcador(&m), vec![("src/a.rs".to_string(), 7, 12)]);
    }

    #[test]
    fn orcamento_minusculo_tem_rodape() {
        let (fonte, cands) = fonte_e_candidatos();
        let p = empacotar(&cands, &fonte, 50);
        assert!(p.omitidos > 0);
        assert!(p.texto.ends_with(&format!(
            "[+{} símbolos omitidos por orçamento]",
            p.omitidos
        )));
        assert!(p.tokens <= 50);
    }

    #[test]
    fn duplicados_e_ilegiveis_saem() {
        let (fonte, mut cands) = fonte_e_candidatos();
        cands.push(cands[0].clone());
        cands.push(Candidato {
            arquivo: "nao/existe.rs".into(),
            ..cands[1].clone()
        });
        let p = empacotar(&cands, &fonte, 50_000);
        assert_eq!(p.itens.len(), 30);
    }

    #[test]
    fn fonte_disco_recusa_caminhos_fora() {
        let fd = FonteDisco {
            raiz: PathBuf::from("."),
        };
        assert!(fd.linhas("../x").is_none());
        assert!(fd.linhas("/etc/passwd").is_none());
        assert!(fd.linhas("a/../../x").is_none());
        assert!(fd.linhas("src/lib.rs").is_some());
    }

    #[test]
    fn assinatura_rust_multilinha_e_python() {
        let rust: Vec<String> = [
            "pub fn baz(",
            "    a: i32,",
            "    b: i32,",
            ") -> i32 {",
            "    a + b",
            "}",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        assert_eq!(
            assinatura(&rust),
            "pub fn baz(\n    a: i32,\n    b: i32,\n) -> i32 {"
        );
        let py: Vec<String> = vec!["def bar():".into(), "    return 42".into()];
        assert_eq!(assinatura(&py), "def bar():");
        let sem_fim: Vec<String> = (0..10).map(|i| format!("x{i}")).collect();
        assert_eq!(assinatura(&sem_fim).lines().count(), 6);
    }
}
```
