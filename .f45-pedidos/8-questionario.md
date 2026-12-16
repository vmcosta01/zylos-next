# F45.14 — projeto começa com questionário fixo e regra contra estrutura em excesso (zylos-empresa)

Onde: `crates/zylos-empresa/src/questionario.rs` (novo) e onde o projeto (F31, `projeto.rs`/`Loja`) é criado.

- Perguntas fixas, nesta ordem, com chave: `voz` ("Como os textos devem soar?"), `regras` ("Que regras sempre valem neste projeto?"), `pronto` ("O que é 'pronto' aqui?"), `publico` ("Para quem é o resultado?"), `nao_fazer` ("O que nunca fazer?").
- `Questionario { respostas: BTreeMap<String, String>, respondido_em }` gravado em `questionario.json` na pasta do projeto (`Loja`). `proxima_pergunta(&self) -> Option<(chave, texto)>`; `responder(chave, texto)`; `completo()`; `bloco_para_prompt()` (as respostas viram um bloco curto para o coordenador). Projeto novo pergunta uma vez; com tudo respondido não pergunta de novo (persistido).
- Anti-estrutura em excesso: `pub fn excesso(raiz) -> Vec<String>`: pasta vazia, pasta só com `_index.md`, pasta de etapa sem `CONTEXT.md` nem `output/`, cadeia de pastas com um único filho por 3+ níveis. Liga como nota no relatório do 45.12 se for fácil; senão só a função + testes.
- Testes: projeto novo grava respostas e não repergunta (recarregando da Loja); `bloco_para_prompt` tem as 5 respostas; excesso acha os 4 casos e não acusa estrutura normal.
