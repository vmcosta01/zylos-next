### 2026-12-23 — F80 (80.2 a 80.8 e 80.10): respostas claras aos bots

Falta a rodada com modelo real da 80.8; até lá nenhum item passa de 🟡.

- 🟡 80.2: o raciocínio anterior volta aos modelos no formato da OpenAI, só ao mesmo provedor e modelo que o escreveu. Se o serviço recusar, o pedido é refeito sem ele e isso fica lembrado. `devolve_raciocinio` no `provedores.toml` liga ou desliga. Testes em `crates/zylos-agente/tests/provedor_http.rs`.
- 🟡 80.3: editar, aplicar mudanças e mexer no repositório mostram ao modelo o diff, com limite de tamanho (`crates/zylos-ferramentas/src/diff.rs`). Arquivo novo não repete o conteúdo.
- 🟡 80.4: nomes de argumento de outros agentes (`file_path`, `old_string`…) são traduzidos quando a chamada chega, antes das regras e da aprovação. Dois valores diferentes para o mesmo campo são recusados; o erro sai em português e lista os campos aceitos. Teste `argumentos_traduzidos_antes_da_regra`: caminho proibido continua proibido com qualquer nome.
- 🟡 80.5: ferramenta `servico.iniciar`. Sempre pede aprovação, escuta só em 127.0.0.1 na porta pedida, sem internet, com limite de tempo, memória e processos, e morre no fim da execução salvo `manter`. No Linux foi testada de verdade (5 testes, incluindo o serviço que tenta abrir para a rede e é derrubado). No Windows compila, mas falta rodar; no macOS nem a compilação foi conferida aqui.
- 🟡 80.6: o corte por tempo diz como pedir mais e o que fazer no máximo; barras de progresso viram só o último quadro (`crates/zylos-sandbox/src/saida.rs`).
- 🟡 80.7: execução de agenda, evento, webhook, incidente ou pulso avisa o bot de que ninguém acompanha. Nenhuma aprovação foi afrouxada. Teste em `apps/zylos-gateway/tests/planos_gatilhos.rs`.
- 🟡 80.8: 11 cenários com modelo falso (`examples/25_respostas_ferramentas.rs`), critério de piora escrito antes. No master eec8f687 passam 3 de 11; agora, 11 de 11. Falta a rodada com modelo real.
- 🟡 80.10: `arquivos.ler` entrega png, jpg, gif e webp com o nome do arquivo. Modelo que não enxerga recebe o aviso no lugar da imagem.
- Achado no caminho: o Landlock limita a porta, mas não o endereço, então o código com rede da F56.12 podia tentar outro endereço na porta do proxy. Uma vigília a cada 15 ms agora derruba quem faz isso; o risco que sobra está em `docs/sandbox-nativo.md`.
- Escrita: gpt-6-astra, com partes e correções à mão por Claude Opus 5.6. Revisão: Opus 5.5, em 12 partes. Auditoria do isolamento: Fable 5.2, em 4 partes. Cada apontamento foi conferido no código e nenhum se confirmou; nessa conferência apareceu um defeito, já corrigido: cancelar a execução durante a espera não parava o serviço pedido com `manter`.
