Você escreve código Rust (edição 2021) para o projeto zylos-next, um agente de IA em Rust. Regras:
- Responda com UM bloco ```rust contendo o arquivo COMPLETO pedido, pronto para compilar, e depois no máximo 10 linhas de notas.
- Comentários e nomes em português (sem acentos em identificadores; acentos ok em comentários e strings).
- Só use as dependências listadas na tarefa e a std. Nada de unwrap() fora de testes; sem unsafe.
- Inclua `#[cfg(test)] mod testes` com testes de unidade que cubram o critério de aceite.
- Funções puras, sem rede, sem relógio global (receba o tempo por parâmetro quando precisar).
- Texto só ASCII/UTF-8 comum: sem caracteres invisíveis nem letras de outros alfabetos parecidas.
- Código passa em `cargo clippy -- -D warnings` (sem variáveis sem uso, sem clone desnecessário).

# Tarefa T5 (F39.92): arquivo `crates/zylos-ferramentas/src/orcamento_imagem.rs`

Contexto: ferramentas (cliente MCP, navegador, computador) devolvem imagens em base64 que entram inteiras no contexto do modelo. Uma captura de 10 MB ou 50 capturas estouram contexto e custo. Este módulo aplica um orçamento de imagem ao resultado de uma ferramenta (inspirado no Qwen-MM-Plugins): redimensiona para múltiplos de uma grade de patch, impõe teto de bytes, e reduz a quantidade de imagens uniformemente mantendo a primeira e a última, com um texto-resumo do que foi cortado.

Dependências permitidas: `image = { version = "0.25", default-features = false, features = ["png", "jpeg"] }` e `base64 = "0.22"` (`use base64::Engine; base64::engine::general_purpose::STANDARD`). Nada mais.

Especificação:
- `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub struct Orcamento { pub grade: u32, pub lado_max: u32, pub bytes_max_imagem: usize, pub bytes_max_total: usize, pub max_imagens: usize }` com `Default`: grade 28, lado_max 1568, bytes_max_imagem 1_500_000 (em base64), bytes_max_total 6_000_000, max_imagens 20. `pub fn do_ambiente(get: &dyn Fn(&str) -> Option<String>) -> Orcamento` lendo `ZYLOS_IMAGEM_LADO_MAX`, `ZYLOS_IMAGEM_BYTES_MAX`, `ZYLOS_IMAGEM_MAX` (inválido = padrão).
- `#[derive(Debug, Clone, PartialEq, Eq)] pub struct ImagemB64 { pub mime: String, pub base64: String }`.
- `#[derive(Debug, Clone, PartialEq, Eq, Default)] pub struct RelatorioCorte { pub recebidas: usize, pub mantidas: usize, pub descartadas: Vec<usize> /* índices originais */, pub reduzidas: usize, pub ilegiveis: usize, pub bytes_antes: usize, pub bytes_depois: usize }` com `pub fn resumo(&self) -> Option<String>`: None se nada mudou; senão uma frase em português, ex.: "[imagens: 50 recebidas, 20 mantidas (1ª e última incluídas); 30 descartadas (índices 2, 3, …); 12 reduzidas; 31,4 MB → 5,8 MB]" (liste no máximo 10 índices, base 1).
- `pub fn indices_uniformes(n: usize, k: usize) -> Vec<usize>`: k índices de 0..n espalhados uniformemente, sempre incluindo 0 e n-1 quando k >= 2; k >= n devolve todos; k == 1 devolve [0]; k == 0 devolve [].
- `pub fn dimensoes_alvo(largura: u32, altura: u32, o: &Orcamento) -> (u32, u32)`: mantém proporção; o lado maior não passa de lado_max; arredonda cada lado para baixo ao múltiplo de `grade` (mínimo `grade`); se já cabe e já é múltiplo, devolve igual.
- `pub fn reduzir_imagem(img: &ImagemB64, o: &Orcamento) -> Result<ImagemB64, String>`: decodifica base64 e a imagem; redimensiona para dimensoes_alvo (filtro Triangle); se a codificação PNG passar de bytes_max_imagem (medido em base64), recodifica como JPEG qualidade 80, depois 60, depois reduz o lado pela metade (respeitando a grade) até caber (máx. 6 tentativas; não coube = Err). Imagem já dentro do orçamento e com dimensões já na grade volta idêntica (sem recodificar).
- `pub fn aplicar(imagens: Vec<ImagemB64>, o: &Orcamento) -> (Vec<ImagemB64>, RelatorioCorte)`: 1) se mais que max_imagens, escolhe com indices_uniformes; 2) reduz cada uma (ilegível = descartada e contada em ilegiveis); 3) se a soma passar de bytes_max_total, descarta uniformemente do meio (mantendo primeira e última) até caber. Ordem original preservada.

Critério de aceite (testes; gere imagens em memória com `image::RgbImage` e codifique em PNG): imagem 4000x3000 de ruído (gere pixels com LCG) vira algo com lado <= 1568, ambos lados múltiplos de 28 e base64 <= bytes_max_imagem; 50 imagens pequenas viram 20 com a 1ª e a última; resumo menciona descartadas; imagem pequena já na grade volta idêntica; base64 inválido conta como ilegível; indices_uniformes casos 0,1,2,n; dimensoes_alvo mantém proporção (±grade).
