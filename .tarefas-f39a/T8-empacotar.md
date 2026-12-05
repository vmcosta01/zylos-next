Você escreve código Rust (edição 2021) para o projeto zylos-next, um agente de IA em Rust. Regras:
- Responda com UM bloco ```rust contendo o arquivo COMPLETO pedido, pronto para compilar, e depois no máximo 10 linhas de notas.
- Comentários e nomes em português (sem acentos em identificadores; acentos ok em comentários e strings).
- Só use as dependências listadas na tarefa e a std. Nada de unwrap() fora de testes; sem unsafe.
- Inclua `#[cfg(test)] mod testes` com testes de unidade que cubram o critério de aceite.
- Funções puras, sem rede, sem relógio global (receba o tempo por parâmetro quando precisar).
- Texto só ASCII/UTF-8 comum: sem caracteres invisíveis nem letras de outros alfabetos parecidas.
- Código passa em `cargo clippy -- -D warnings` (sem variáveis sem uso, sem clone desnecessário).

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
