Você escreve código Rust (edition 2021) para o crate `zylos-juridico` do projeto zylos. Escreva o arquivo NOVO `crates/zylos-juridico/src/acervo_ctresb.rs`, completo. Dependências disponíveis: serde, serde_json, regex, sha2 0.10, hex 0.4, thiserror, std. Sem outras crates (sem serde_yaml, sem walkdir). Comentários e nomes em português do Brasil, sem acento em identificadores. Testes em `#[cfg(test)] mod testes` no fim, com textos curtos fictícios.

PROTOCOLO DE RESPOSTA (obrigatório): responda só o código, cada linha começando com "¦ " (barra quebrada + espaço), e cada espaço de indentação no começo da linha escrito como "·". Nada de cercas ``` nem explicação.

## Objetivo (item F66.5)
Converter o acervo público ctresb/leis (Markdown com cabeçalho YAML) para o JSONL que o `zylos citacoes` já lê: pasta `jsonl/<categoria>/<id>.jsonl`, uma linha por dispositivo `{"artigo": "...", "texto": "..."}` + campos novos.

## Formato de entrada (ctresb/leis)
Arquivo de lei (ex.: `federal/leis-ordinarias/1990/lei-8078-1990-09-11.md`):
```
---
titulo: "Lei nº 8.078 de 11/09/1990"
tipo: "Lei Ordinária"
numero: "8078"
data: 1990-09-11
revogada: false
versao_texto: "compilada (texto vigente)"
fonte: "https://normas.leg.br/?urn=..."
---
# Lei nº 8.078 de 11/09/1990

### TÍTULO I — DOS DIREITOS DO CONSUMIDOR

**Art. 1º** O presente código estabelece ...

**Art. 2º** Consumidor é toda pessoa ...

**Parágrafo único.** Equipara-se a consumidor ...

**Art. 4º-A.** texto...
**Art. 1.001.** texto...
```
O artigo começa numa linha que começa com `**Art. ` e o rótulo vai até `**`. O texto do artigo é a linha do rótulo (sem o `**...**`) mais todas as linhas seguintes até o próximo `**Art. ` ou até um cabeçalho `#` (cabeçalhos de TÍTULO/CAPÍTULO não entram no texto). Junte as linhas com "\n", tire linhas vazias das pontas.
Chave do artigo: tire "Art.", ordinal (º, °, o, ª depois do número), ponto final e espaços; "1.001" vira "1001"; "4º-A" vira "4-A"; maiúsculas. Ex.: `**Art. 5º**`→"5", `**Art. 1.001.**`→"1001", `**Art. 4º-A.**`→"4-A".
Se a mesma chave aparece de novo no mesmo arquivo, a primeira vence (o resto é anexo/ADCT).

Constituição (`constituicao.md` na raiz) NÃO tem cabeçalho YAML. Ela tem o ADCT depois de um cabeçalho que contém "ATO DAS DISPOSIÇÕES CONSTITUCIONAIS TRANSITÓRIAS" (compare sem acento e em maiúsculas). Tudo antes disso vira a norma `constituicao-federal`; depois, a norma `adct`. Para a Constituição: revogada=false, versao_texto="compilada (texto vigente)", fonte="planalto".

Súmula (`jurisprudencia/stj/sumulas/sumula-1.md`, idem `stf/sumulas-vinculantes/`, `tst/sumulas/`): cabeçalho YAML com `numero`, `revogada`, `versao_texto`, `fonte`; corpo livre. Vira UMA linha: STJ → norma `stj-sumulas-anotadas`, artigo `SUM-<numero>`; STF vinculante → norma `stf-sumulas-vinculantes-pdf`, artigo `SV-<numero>`; TST → norma `tst-livro-completo`, artigo `SUM-<numero>`. Texto = corpo sem o título `#`, linhas vazias compactadas.

## API pública pedida
```rust
/// Cabeçalho YAML simples (só `chave: valor` numa linha; aspas duplas tiradas; booleano como texto).
pub fn cabecalho(md: &str) -> (std::collections::BTreeMap<String, String>, &str /* corpo */);

/// Um dispositivo convertido. Serializa como uma linha do JSONL.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Dispositivo {
    pub artigo: String,
    pub texto: String,
    #[serde(default)] pub revogada: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub versao_texto: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub fonte: Option<String>,
    /// Caminho do .md no ctresb/leis (referência auditável, F66.6).
    #[serde(default, skip_serializing_if = "Option::is_none")] pub caminho: Option<String>,
    /// Linhas (1-based, inclusivas) do dispositivo no .md.
    #[serde(default, skip_serializing_if = "Option::is_none")] pub linhas: Option<(usize, usize)>,
    /// SHA-256 (hex) do arquivo .md inteiro.
    #[serde(default, skip_serializing_if = "Option::is_none")] pub sha256: Option<String>,
}

/// Recortes que o usuário escolhe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Recorte { Constituicao, Codigos, LeisFederais, Sumulas }

/// Para onde vai um arquivo do ctresb: (categoria, id da norma), ou None se fica de fora do recorte.
/// categoria: "constituicao", "codigos", "federal", "sumulas".
pub fn destino(caminho: &str, recortes: &[Recorte]) -> Option<(&'static str, String)>;

/// Converte um .md (caminho relativo ao clone, conteúdo). Devolve (id da norma, dispositivos).
/// Constituição devolve duas normas.
pub fn converter(caminho: &str, md: &str) -> Vec<(String, Vec<Dispositivo>)>;
```
Regras de `destino`:
- `constituicao.md` → ("constituicao", "constituicao-federal") se Recorte::Constituicao.
- `federal/leis-ordinarias/<ano>/lei-<N>-...md`, `federal/decretos-lei/<ano>/...-<N>-...md`, `federal/leis-complementares/...lc-<N>-...md`: pegue o número N (só dígitos, logo depois do primeiro "-" do nome). Se N está na tabela CODIGOS abaixo → ("codigos", id) com Recorte::Codigos. Senão, se é lei ordinária ou complementar e Recorte::LeisFederais → ("federal", id) onde id = valor da tabela OUTRAS se houver, senão "lei-<N>" (lei ordinária) ou "lc-<N>" (complementar). Decretos-lei fora da tabela ficam de fora.
- súmulas STJ/STF vinculantes/TST → ("sumulas", id da súmula acima) com Recorte::Sumulas. Outros tribunais ficam de fora.
- Qualquer caminho com segmento que começa com "_" fica de fora.

Tabela CODIGOS (tipo, número → id): lei 10406 codigo-civil; lei 13105 codigo-processo-civil; decreto-lei 2848 codigo-penal; decreto-lei 3689 codigo-processo-penal; decreto-lei 1001 codigo-penal-militar; decreto-lei 1002 cppm; lei 5172 codigo-tributario; decreto-lei 5452 clt; lei 4737 codigo-eleitoral; lei 12651 codigo-florestal; lei 9503 ctb; lei 8078 cdc; decreto-lei 4657 lindb; lei 8069 eca.
Tabela OUTRAS (lei ordinária N → id): 8245 lei-inquilinato; 9099 lei-9099; 6024 lei-6024; 8987 lei-8987; 7716 lei-7716; 10259 lei-10259; 12153 lei-12153; 8212 lei-8212; 8213 lei-8213; 13709 lgpd; 12965 marco-civil; 11340 maria-da-penha; 12016 mandado-seguranca; 7347 acao-civil-publica; 9307 arbitragem; 8429 improbidade; 11343 lei-drogas; 7210 lep; 14133 licitacoes; 9784 processo-administrativo; 6015 registros-publicos; 11101 falencias; 6404 sociedades-anonimas; 13140 mediacao; 8906 estatuto-oab; 10741 estatuto-idoso; 13146 estatuto-pcd; 10826 estatuto-desarmamento; 10257 estatuto-cidade; 12527 lai; 6830 execucao-fiscal; 8036 fgts; 9656 planos-saude; 8072 crimes-hediondos; 9296 interceptacao; 9613 lavagem-dinheiro; 12850 organizacao-criminosa; 7960 prisao-temporaria; 13869 abuso-autoridade; 4717 acao-popular; 5478 alimentos; 8009 bem-familia; 11788 estagio; 8742 loas. LC: 101 lrf; 123 simples; 116 lc116-iss; 87 lc87-kandir; 150 trabalho-domestico.

`converter` preenche `revogada` ("true"→true), `versao_texto`, `fonte`, `caminho`, `linhas`, `sha256` (do `md` inteiro) em cada dispositivo.

Testes: (1) chaves "5", "1001", "4-A"; (2) texto do art. inclui "Parágrafo único" e não inclui o cabeçalho "### CAPÍTULO"; (3) Constituição com ADCT gera duas normas e o art. 5 do ADCT não sobrescreve o da CF; (4) súmula STJ vira SUM-1 em stj-sumulas-anotadas; (5) destino: lei-10406 → codigos/codigo-civil; lei-99999 só com LeisFederais → federal/lei-99999; caminho com "_fonte" → None; (6) linhas e sha256 preenchidos; (7) revogada "true" vira true.
