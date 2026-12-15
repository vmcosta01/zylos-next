Tarefa: escrever a parte 2 do arquivo `crates/zylos-ferramentas/src/patch.rs` de um projeto Rust (edição 2021). Comentários e mensagens em português do Brasil; identificadores sem acento. A parte 1 (já escrita no mesmo arquivo, não reescreva) tem:

```
pub struct Trecho { pub dica: Option<String>, pub antes: Vec<String>, pub depois: Vec<String>, pub fim_do_arquivo: bool }
pub enum Operacao {
    Criar { caminho: String, conteudo: String },
    Apagar { caminho: String },
    Mudar { caminho: String, mover_para: Option<String>, trechos: Vec<Trecho> },
}
impl Operacao { pub fn caminho(&self) -> &str }
pub enum ErroPatch { Formato { linha: usize, motivo: String }, TrechoNaoAchado { caminho: String, numero: usize, dica: String } } // thiserror, Display
pub fn analisar(texto: &str) -> Result<Vec<Operacao>, ErroPatch>;
pub fn aplicar_trechos(caminho: &str, original: &str, trechos: &[Trecho]) -> Result<String, ErroPatch>;
```
O formato do patch: `*** Begin Patch`, `*** Add File: p`, `*** Delete File: p`, `*** Update File: p`, `*** Move to: q`, trechos `@@`, `*** End Patch`.

Já existe no crate e você DEVE usar:
- `crate::arquivos::resolver(raiz: &Path, relativo: &str) -> Result<PathBuf, ErroFerramenta>` (recusa sair da pasta de trabalho e links perigosos).
- `crate::arquivos::raiz(ctx: &Contexto) -> Result<PathBuf, ErroFerramenta>`.
- `crate::pontos::guardar_antes(id_execucao: &str, raiz: &Path, caminho: &Path)` (foto do arquivo antes de mexer, para o dono voltar atrás depois; nunca falha).
- `crate::armazem::Armazem` (trait, `Send + Sync`): `fn ler(&self, caminho: &str) -> Result<Vec<u8>, ErroFerramenta>`; `fn escrever(&self, caminho: &str, conteudo: &[u8]) -> Result<(), ErroFerramenta>`; `fn apagar(&self, caminho: &str) -> Result<bool, ErroFerramenta>`; `fn metadados(&self, caminho: &str) -> Result<Option<Metadados>, ErroFerramenta>` (None = não existe).
- `crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida}`. `Contexto` tem `pub id_execucao: String`, `pub pasta_trabalho: Option<PathBuf>`, `pub armazem: Option<Arc<dyn Armazem>>`, e `Default`. `ErroFerramenta::falhou(String)` e `ErroFerramenta::ArgumentosInvalidos(String)`. `Saida::texto(String)` e `.com_dados(serde_json::Value)`.
- Trait `Ferramenta` (com `#[async_trait]`): `fn perfil(&self) -> &Perfil; async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta>;`
- Macro do crate para declarar a ferramenta (já em escopo, use assim):
```
ferramenta!(
    AplicarPatch,
    "arquivos.aplicar_patch",
    "descrição...",
    json!({ ...esquema... }),
    Efeito::EscritaLocal,
    que_grava(&["patch"])
);
```

Escreva:

1. `pub fn caminhos_do_patch(texto: &str) -> Vec<String>`: tolerante (não exige patch válido): todas as linhas que, sem espaços nas pontas, começam com `*** Add File:`, `*** Delete File:`, `*** Update File:` ou `*** Move to:` dão o caminho (resto da linha, sem espaços). Ordenado, sem repetidos. Serve para a checagem de pastas protegidas ver os caminhos que o patch toca.

2. Trait privado `Area` com `fn ler(&self, rel: &str) -> Result<Option<String>, String>` (None = não existe; não UTF-8 é erro), `fn gravar(&self, rel: &str, texto: &str) -> Result<(), String>`, `fn apagar(&self, rel: &str) -> Result<(), String>`. Duas implementações:
   - `Disco { raiz: PathBuf, id_execucao: String }`: resolve com `resolver`; pasta é erro; antes de gravar ou apagar chama `guardar_antes`; gravar cria as pastas pais.
   - `NoArmazem(Arc<dyn Armazem>)`: usa `metadados` para saber se existe.

3. `#[derive(Debug, Default, serde::Serialize)] pub struct Resumo { pub criados: Vec<String>, pub mudados: Vec<String>, pub apagados: Vec<String>, pub movidos: Vec<(String, String)> }`.

4. `fn aplicar_em(area: &dyn Area, ops: &[Operacao], falhar_na_escrita: Option<usize>) -> Result<Resumo, String>` em duas fases:
   - Fase 1 (só memória, nada no disco): lê cada arquivo uma vez; Criar em arquivo que já existe é erro; Apagar ou Mudar de arquivo que não existe é erro; Mover para destino que já existe é erro; aplica `aplicar_trechos`. Junta a lista final de escritas em ordem: `(rel, Option<String>)` onde None = apagar (o Mover é gravar o destino + apagar a origem). Guarda o original de cada rel tocado (`Option<String>`). Qualquer erro aqui: devolve `Err("nada foi alterado: {motivo}")`.
   - Fase 2: executa as escritas em ordem. `falhar_na_escrita: Some(n)` faz a escrita de índice n (começando em 0) falhar de propósito (para teste). Se uma escrita falhar: desfaz TODAS as escritas já feitas, da última para a primeira, voltando cada rel ao original (gravar o texto original, ou apagar se não existia). Devolve `Err("não deu para gravar {rel}: {erro}; tudo foi desfeito")`; se alguma volta também falhar, a mensagem diz quais arquivos não voltaram.

5. `pub fn aplicar(area_disco_raiz: &Path, id_execucao: &str, texto: &str) -> Result<Resumo, String>` (analisa + aplica no disco, sem falha simulada).

6. A ferramenta `AplicarPatch` ("arquivos.aplicar_patch"), argumento único obrigatório `patch` (string, minLength 1, maxLength 2000000), `additionalProperties: false`. Descrição: muda vários arquivos de uma vez no formato `*** Begin Patch` ... `*** End Patch` (criar, apagar, mudar com trechos @@, mover); tudo ou nada. `executar`: analisa (erro de formato → `ArgumentosInvalidos`); usa `NoArmazem` se `ctx.armazem` existir, senão `Disco` com `raiz(ctx)?`; erro → `ErroFerramenta::falhou`. Saída: texto curto ("Patch aplicado: N criado(s), N mudado(s), N apagado(s), N movido(s).") com `com_dados(serde_json::to_value(&resumo))`.

7. Testes em `#[cfg(test)] mod testes_disco` (use `tempfile::tempdir()` e `tokio::test` para a ferramenta):
   - O ACEITE do plano: 10 arquivos `f0.txt`..`f9.txt` com conteúdo conhecido; um patch com 10 trechos (um Update por arquivo); `aplicar_em(&Disco{..}, &ops, Some(4))` (falha na 5ª escrita) dá erro e TODOS os 10 arquivos continuam byte a byte iguais ao original, e nenhum arquivo novo apareceu na pasta.
   - Mesmo cenário com um Add e um Move no meio e falha simulada no fim: o criado some, o movido volta à origem.
   - Patch bom: criar, mudar, apagar e mover funcionam e o Resumo confere.
   - Trecho que não bate no 3º arquivo: nada muda (fase 1).
   - Caminho `../fora.txt`: erro, nada muda.
   - `caminhos_do_patch` devolve os caminhos de Add/Delete/Update/Move, mesmo num patch inválido (sem End Patch).
   - A ferramenta pela via `executar` com `Contexto { id_execucao: "t".into(), pasta_trabalho: Some(dir), ..Default::default() }` aplica um patch simples.

Sem `unwrap()` fora dos testes. Entregue só a parte 2 (os `use` que ela precisa no começo, como bloco separado marcado com o comentário `// usos da parte 2`).
FORMATO DA RESPOSTA (obrigatório, a resposta passa por um canal que perde espaços no começo da linha e linhas curtas):
- Responda SÓ com código Rust, sem explicação e sem cercas ```.
- Comece CADA linha com "¦ " (barra quebrada e um espaço), inclusive linhas vazias ("¦ ").
- Troque cada espaço de recuo no começo da linha por "·" (ponto do meio). Ex.: "¦ ····let x = 1;".
- Não deixe nenhuma linha de fora, nem as que só fecham bloco ("}", "});").
