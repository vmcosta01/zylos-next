### 2026-12-16 — F50.8: desvio entre o plano e o código

| Item | Status | Evidência |
|---|---|---|
| 50.8 Relatório de desvio plano × código | 🟡 | `zylos_evolucao::desvio`: 4 tipos (função ausente, modelo incompleto, atalho, arquitetura diferente). Por regra, sem modelo: `funcoes_ausentes` (nome citado entre crases no plano, fora de cercas de código, que nenhum arquivo define; comandos e nomes de arquivo como `Cargo.toml` não contam) e `atalhos` (`todo!(`, `unimplemented!(` e comentário de simulação/stub fora de teste; `//` dentro de string não conta). Para o modelo: `pedido_modelo` (às cegas, plano e código como dado, teto de tamanho com aviso) e `ler_resposta` estrita (resposta cortada, vazia, sem JSON, `verificado: false` ou tipo desconhecido viram "não verificado", nunca "sem desvio"). `juntar` tira repetidos; `relatorio` em markdown com a linha do plano. 7 testes em `desvio.rs`. Falta: ligar ao fim do laço de revisão (zylos-prs) e rodar com modelo real no PC. |

Escrita na GhostCLI: rascunho GLM-5.3 (tinha erros de compilação e de lógica; arquivo reescrito). Simplificador Hy4-preview: 3 sugestões cosméticas, não aplicadas (uma olhava trecho já trocado). Revisão MiMo-V2.6-Pro, 8 achados conferidos:
- Corrigidos: `Cargo.toml` virava nome de código; `//` dentro de string virava comentário; testes com `#[test]` sem `#[cfg(test)]` eram varridos; a linha do plano casava com nome mais longo (`registrar_outro` para `registrar`); o pedido passava do teto por causa do aviso; o relatório não mostrava a linha do plano.
- Descartados: definição quebrada em duas linhas e cercas de 4 crases (raros; ficam como limite conhecido).

Testes: zylos-evolucao `desvio` 7/7; clippy `-D warnings` em zylos-evolucao limpo.
