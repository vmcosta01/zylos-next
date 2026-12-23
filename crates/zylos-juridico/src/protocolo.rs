//! Portão mecânico antes de protocolar (F66.10, F82.2): pedidos, valor da causa e excesso de
//! execução conforme o tipo da peça, pedido certo, impugnação específica e remissão de fls.

use crate::normas::sem_acento;
use regex::Regex;
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// O tipo decide o que a conferência exige.
pub enum TipoPeca {
    Inicial,
    Contestacao,
    Replica,
    Recurso,
    EmbargosDeclaracao,
    ImpugnacaoCumprimento,
    EmbargosExecucao,
    Manifestacao,
    Ciencia,
    Desconhecida,
}

/// Nomes de peça sem acento, da expressão mais longa para a mais curta.
const NOMES: &[(&str, TipoPeca)] = &[
    ("embargos a acao monitoria", TipoPeca::Contestacao),
    ("excecao de pre-executividade", TipoPeca::Manifestacao),
    ("impugnacao ao cumprimento", TipoPeca::ImpugnacaoCumprimento),
    ("impugnacao a contestacao", TipoPeca::Replica),
    ("impugnacao a execucao", TipoPeca::ImpugnacaoCumprimento),
    ("manifestacao de ciencia", TipoPeca::Ciencia),
    ("especificacao de provas", TipoPeca::Manifestacao),
    ("cumprimento de sentenca", TipoPeca::Manifestacao),
    ("embargos de declaracao", TipoPeca::EmbargosDeclaracao),
    ("embargos declaratorios", TipoPeca::EmbargosDeclaracao),
    ("embargos de divergencia", TipoPeca::Recurso),
    ("embargos do executado", TipoPeca::EmbargosExecucao),
    ("embargos do devedor", TipoPeca::EmbargosExecucao),
    ("embargos de terceiro", TipoPeca::Inicial),
    ("embargos a execucao", TipoPeca::EmbargosExecucao),
    ("embargos monitorios", TipoPeca::Contestacao),
    ("mandado de seguranca", TipoPeca::Inicial),
    ("razoes de apelacao", TipoPeca::Recurso),
    ("razoes de recurso", TipoPeca::Recurso),
    ("razoes do recurso", TipoPeca::Recurso),
    ("razoes recursais", TipoPeca::Recurso),
    ("alegacoes finais", TipoPeca::Manifestacao),
    ("peticao de ciencia", TipoPeca::Ciencia),
    ("razoes finais", TipoPeca::Manifestacao),
    ("peticao inicial", TipoPeca::Inicial),
    ("contrarrazoes", TipoPeca::Recurso),
    ("contraminuta", TipoPeca::Recurso),
    ("manifestacao", TipoPeca::Manifestacao),
    ("contestacao", TipoPeca::Contestacao),
    ("reconvencao", TipoPeca::Inicial),
    ("memoriais", TipoPeca::Manifestacao),
    ("apelacao", TipoPeca::Recurso),
    ("recurso ", TipoPeca::Recurso),
    ("peticao", TipoPeca::Manifestacao),
    ("replica", TipoPeca::Replica),
    ("ciencia", TipoPeca::Ciencia),
    ("inicial", TipoPeca::Inicial),
    ("agravo", TipoPeca::Recurso),
    (ACAO, TipoPeca::Inicial),
];
/// Título fraco: "Ação de cobrança" também nomeia o processo na peça do réu.
const ACAO: &str = "acao ";

fn tem_numero_cnj(texto: &str) -> bool {
    // CNJ: 7 dígitos, 2 dígitos, 4 dígitos, 1 dígito, 2 dígitos
    static R: OnceLock<Option<Regex>> = OnceLock::new();
    let re = R.get_or_init(|| Regex::new(r"\d{7}-\d{2}\.\d{4}\.\d\.\d{2}\.\d{4}").ok());
    re.as_ref().is_some_and(|r| r.is_match(texto))
}

fn tipo_do_titulo(limpo: &str) -> Option<TipoPeca> {
    let mut fraco = None;
    for linha in limpo.lines().filter(|l| !l.trim().is_empty()).take(40) {
        let titulo = linha.trim_start_matches(['#', '*', ' ', '\t']);
        if titulo.chars().count() > 120 {
            continue;
        }
        let Some((nome, tipo)) = NOMES.iter().find(|(n, _)| titulo.starts_with(n)) else {
            continue;
        };
        if *nome != ACAO {
            return Some(*tipo);
        }
        let processo =
            titulo.contains("processo") || titulo.contains("autos") || tem_numero_cnj(titulo);
        if !processo {
            fraco = fraco.or(Some(*tipo));
        }
    }
    fraco
}

/// Pelo verbo no corpo: "vem apresentar contestação", "propor a presente ação".
fn tipo_do_corpo(limpo: &str) -> TipoPeca {
    static R: OnceLock<Option<Regex>> = OnceLock::new();
    let re = R.get_or_init(|| {
        let nomes: Vec<String> = NOMES.iter().map(|(n, _)| regex::escape(n)).collect();
        Regex::new(&format!(
            r"(?s)\b(?:propor|ajuizar|apresentar|oferecer|ofertar|opor|interpor)\b.{{0,40}}?\b({})",
            nomes.join("|")
        ))
        .ok()
    });
    let achado = re
        .as_ref()
        .and_then(|r| r.captures(limpo))
        .and_then(|c| c.get(1));
    if let Some((_, tipo)) = achado.and_then(|a| NOMES.iter().find(|(n, _)| *n == a.as_str())) {
        return *tipo;
    }
    const CIENCIA: &[&str] = &[
        "da-se por ciente",
        "dar ciencia",
        "manifestar ciencia",
        "declarar ciencia",
        "toma ciencia",
        "ciente da",
    ];
    if CIENCIA.iter().any(|c| limpo.contains(c)) {
        return TipoPeca::Ciencia;
    }
    if limpo.contains("manifestar-se") {
        return TipoPeca::Manifestacao;
    }
    TipoPeca::Desconhecida
}

/// O tipo da peça: primeiro pelo título, depois pelo verbo do pedido.
pub fn tipo_da_peca(peca: &str) -> TipoPeca {
    let limpo = sem_acento(peca);
    tipo_do_titulo(&limpo).unwrap_or_else(|| tipo_do_corpo(&limpo))
}

static RES: OnceLock<Vec<Option<Regex>>> = OnceLock::new();
fn re(i: usize) -> Option<&'static Regex> {
    let v = RES.get_or_init(|| {
[
r"(?im)^[\s#*]*(?:[IVX]+\s*[-–.]\s*)?(?:dos?\s+)?pedidos?\b",
r"(?i)o que (?:mais )?de direito|demais comina[çc][õo]es|tudo o mais que",
r"(?i)(?:valor da causa|[àa] causa,? o valor).{0,40}?R\$\s?\d",
r"(?i)nega (?:todos os|integralmente os) fatos|impugna(?:-se)? genericamente|contesta(?:-se)? por negação geral",
r"(?i)fls?\.\s*(\d+)(?:\s*[–-]\s*(\d+))?",
// Daqui para baixo, sobre o texto sem acento.
r"(?m)^[\s#*]*(?:contestacao (?:com|e) (?:pedido de )?reconvencao|(?:[ivx\d]+\s*[-–.)]\s*)?(?:d[ae]\s+)?reconvencao[^\n.,;]{0,40}$)",
r"\b(?:requer|requerem|pede|pedem|pugna|pugnam|postula|postulam)\b",
r"\bexcesso (?:de execucao|na execucao|do calculo|de calculo|no calculo)\b",
r"\b(?:valor correto|valor devido|valor que entende|entende devido|entende correto|reconhece como devid[oa]|montante correto|montante devido|quantia devida|quantia correta|correto e|devido e)\b[^.]{0,60}?r\$ ?\d",
r"r\$ ?[\d.,]+[^.\n]{0,20}?\b(?:como|e o|e a|sao o|seria o) (?:valor |montante |quantia )?(?:corret[oa]|devid[oa])\b",
].iter().map(|p| Regex::new(p).ok()).collect()
});
    v.get(i).and_then(|o| o.as_ref())
}
/// Problemas mecânicos da peça antes de protocolar, conforme o tipo dela. Vazio = pode protocolar.
pub fn portao(peca: &str, paginas_dos_autos: Option<u32>) -> Vec<String> {
    let mut out = Vec::new();
    let tipo = tipo_da_peca(peca);
    let limpo = sem_acento(peca);
    let tem = |i: usize, texto: &str| re(i).is_some_and(|r| r.is_match(texto));
    let g = |i: usize| -> Vec<String> {
        match re(i) {
            Some(r) => r
                .captures_iter(peca)
                .filter_map(|c| c.get(0).map(|m| m.as_str().to_owned()))
                .collect(),
            None => Vec::new(),
        }
    };
    // Valor da causa: inicial, embargos à execução e reconvenção (CPC, arts. 291, 292 e 319, V).
    let e_acao = matches!(tipo, TipoPeca::Inicial | TipoPeca::EmbargosExecucao);
    if !tem(2, peca) {
        if e_acao {
            out.push("sem valor da causa em reais".to_owned());
        } else if tipo == TipoPeca::Contestacao && tem(5, &limpo) {
            out.push("reconvenção sem valor da causa em reais".to_owned());
        }
    }
    // Quem propõe a ação precisa da seção; nas outras basta pedir. Manifestação e ciência, nem isso.
    let dispensa = matches!(
        tipo,
        TipoPeca::Manifestacao | TipoPeca::Ciencia | TipoPeca::Desconhecida
    );
    if !dispensa && !tem(0, peca) && (e_acao || !tem(6, &limpo)) {
        out.push("sem seção de pedidos".to_owned());
    }
    if matches!(tipo, TipoPeca::Desconhecida) {
        out.push("não reconheci o tipo da peça: não dá para saber se ela precisa de valor da causa e de pedidos (ponha o nome da peça no título)".to_owned());
    }
    for t in g(1) {
        out.push(format!("pedido genérico: {t}"));
    }
    if tipo == TipoPeca::Contestacao {
        for t in g(3) {
            out.push(format!(
                "negativa geral: {t} (impugnação deve ser específica)"
            ));
        }
    }
    if matches!(
        tipo,
        TipoPeca::ImpugnacaoCumprimento | TipoPeca::EmbargosExecucao
    ) && tem(7, &limpo)
        && !tem(8, &limpo)
        && !tem(9, &limpo)
    {
        out.push("alega excesso sem dizer o valor correto em reais (arts. 525, § 4º, e 917, § 3º, do CPC)".to_owned());
    }
    if let Some(n) = paginas_dos_autos {
        if let Some(r) = re(4) {
            for c in r.captures_iter(peca) {
                let folhas = [c.get(1), c.get(2)].into_iter().flatten();
                let numeros = folhas.filter_map(|m| m.as_str().parse::<u32>().ok());
                if let Some(x) = numeros.filter(|x| *x == 0 || *x > n).max() {
                    out.push(format!("fls. {x} fora dos autos ({n} páginas)"));
                }
            }
        }
    }
    out
}
#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn contestacao_sem_valor_passa() {
        let peca = "CONTESTAÇÃO\n\nA ré requer a improcedência do pedido.";
        assert!(portao(peca, None).is_empty());
    }
    #[test]
    fn embargos_declaracao_com_requer_passa() {
        let peca = "EMBARGOS DE DECLARAÇÃO\n\nRequer a declaração dos pontos omissos.";
        assert!(portao(peca, None).is_empty());
    }
    #[test]
    fn ciencia_passa() {
        let peca = "CIÊNCIA\n\nTomo ciência do despacho.";
        assert!(portao(peca, None).is_empty());
    }
    #[test]
    fn inicial_sem_valor_reprova() {
        let peca = "PETIÇÃO INICIAL\n\nDOS PEDIDOS\nA condenação do réu.";
        let erros = portao(peca, None);
        assert_eq!(erros.len(), 1);
        assert!(erros
            .iter()
            .any(|e| e.contains("sem valor da causa em reais")));
    }
    #[test]
    fn contestacao_com_reconvencao_sem_valor_reprova() {
        let peca = "CONTESTAÇÃO\n\nRECONVENÇÃO\n\nA ré pede a condenação do autor.";
        let erros = portao(peca, None);
        assert!(erros
            .iter()
            .any(|e| e.contains("reconvenção sem valor da causa em reais")));
    }
    #[test]
    fn impugnacao_excesso_sem_valor_correto_reprova() {
        let peca = "IMPUGNAÇÃO AO CUMPRIMENTO DE SENTENÇA\n\nAlega excesso de execução.";
        let erros = portao(peca, None);
        assert!(erros
            .iter()
            .any(|e| e.contains("alega excesso sem dizer o valor correto em reais")));
    }
    #[test]
    fn impugnacao_excesso_com_valor_correto_passa() {
        let peca = "IMPUGNAÇÃO AO CUMPRIMENTO DE SENTENÇA\n\nAlega excesso de execução, sendo o valor correto de R$ 1.000,00. Requer a redução.";
        assert!(portao(peca, None).is_empty());
    }
    #[test]
    fn impugnacao_excesso_so_valor_cobrado_reprova() {
        let peca = "IMPUGNAÇÃO AO CUMPRIMENTO DE SENTENÇA\n\nAlega excesso de execução. O valor cobrado é de R$ 5.000,00.";
        let erros = portao(peca, None);
        assert!(erros
            .iter()
            .any(|e| e.contains("alega excesso sem dizer o valor correto em reais")));
    }
    #[test]
    fn peca_desconhecida_diz_que_nao_reconheceu() {
        let peca = "DOCUMENTO SEM TÍTULO\n\nTexto qualquer.";
        let erros = portao(peca, None);
        assert!(erros
            .iter()
            .any(|e| e.contains("não reconheci o tipo da peça")));
    }
    #[test]
    fn titulo_acao_de_cobranca_seguido_de_contestacao_e_contestacao() {
        let peca =
            "AÇÃO DE COBRANÇA - Processo nº 1\n\nCONTESTAÇÃO\n\nA ré requer a improcedência.";
        assert_eq!(tipo_da_peca(peca), TipoPeca::Contestacao);
    }
    #[test]
    fn inicial_com_valor_e_pedidos_passa() {
        let peca = "PETIÇÃO INICIAL\n\nValor da causa: R$ 10.000,00.\n\nPEDIDOS\n\nPede a condenação do réu.";
        assert!(portao(peca, None).is_empty());
    }
    #[test]
    fn inicial_sem_pedidos_reprova() {
        let peca =
            "PETIÇÃO INICIAL\n\nValor da causa: R$ 10.000,00.\n\nO autor pede a condenação do réu.";
        let erros = portao(peca, None);
        assert!(erros.iter().any(|e| e.contains("sem seção de pedidos")));
    }
    #[test]
    fn inicial_com_pedido_generico_reprova() {
        let peca = "PETIÇÃO INICIAL\n\nValor da causa: R$ 10.000,00.\n\nPEDIDOS\n\nRequer o que de direito.";
        let erros = portao(peca, None);
        assert!(erros.iter().any(|e| e.contains("pedido genérico")));
    }
    #[test]
    fn negativa_geral_em_contestacao_reprova() {
        let peca = "CONTESTAÇÃO\n\nO réu nega todos os fatos. Requer a improcedência.";
        let erros = portao(peca, None);
        assert!(erros.iter().any(|e| e.contains("negativa geral")));
    }
    #[test]
    fn inicial_com_fls_fora_dos_autos_reprova() {
        let peca = "PETIÇÃO INICIAL\n\nValor da causa: R$ 10.000,00.\n\nPEDIDOS\n\nPede a condenação do réu. Vide fls. 999.";
        let erros = portao(peca, Some(10));
        assert!(erros.iter().any(|e| e.contains("fls. 999 fora dos autos")));
    }

    #[test]
    fn tipo_pelo_corpo_e_titulo_fraco() {
        for (texto, tipo) in [
            (
                "FULANO vem apresentar contestação à ação de cobrança.",
                TipoPeca::Contestacao,
            ),
            (
                "FULANO vem propor a presente AÇÃO DE COBRANÇA.",
                TipoPeca::Inicial,
            ),
            (
                "Ação revisional movida por Fulano\n\n# Réplica",
                TipoPeca::Replica,
            ),
            (
                "AÇÃO DE COBRANÇA\n\nFulano pede a condenação.",
                TipoPeca::Inicial,
            ),
            ("O autor dá-se por ciente da decisão.", TipoPeca::Ciencia),
        ] {
            assert_eq!(tipo_da_peca(texto), tipo, "{texto}");
        }
    }

    #[test]
    fn valor_indevido_nao_e_o_valor_correto() {
        let peca = "EMBARGOS À EXECUÇÃO\n\nHá excesso de execução: cobrança indevida e abusiva, \
                    valor indevido e exorbitante de R$ 5.000,00.\n\nDOS PEDIDOS\nRedução.\n\
                    Valor da causa: R$ 5.000,00.";
        let erros = portao(peca, None);
        assert_eq!(erros.len(), 1, "{erros:?}");
        assert!(erros.iter().any(|e| e.starts_with("alega excesso")));
    }

    #[test]
    fn valor_dado_a_causa_e_folhas_do_intervalo() {
        let peca = "PETIÇÃO INICIAL\n\nDOS PEDIDOS\nCondenação. Ver fls. 12-9.\n\n\
                    Dá-se à causa o valor de R$ 1.000,00.";
        let erros = portao(peca, Some(10));
        assert_eq!(erros, ["fls. 12 fora dos autos (10 páginas)"]);
    }
}
