### 2027-01-01 — Supervisão à escolha: apagar sem o sim (defeitos 347 e 348)

Achados na prova no PC com o Sonnet (versão 8d357e34, dados inventados).

- 347 🟡 Sem supervisão e com "apagar" preso, o bot apagou um arquivo por `arquivos.aplicar_patch` (`*** Delete File:`) sem perguntar. Agora pedem o sim: o patch que apaga, `memoria.esquecer`, `navegador.roteiros` com `apagar`, código e comando que apagam arquivo também em ferramenta que não pede aprovação, e o clique, a tecla e o arrasto na tela com intenção de pagar, apagar ou enviar. Código: `crates/zylos-agente/src/{apagar,supervisao}.rs`. Testes: `apagar_dentro_de_outra_ferramenta_pede_o_sim`, `clique_com_intencao_grave_pede_o_passo_certo`. aceite: repetir o passo 3 do roteiro no PC.
- 348 🟡 Liberar só "apagar" não bastava para `rm`, `os.remove` e `unlinkSync`. Agora basta quando o nome do arquivo está escrito, é relativo e não sai da pasta; variável, `..`, caminho absoluto, `~`, troca de pasta e qualquer outro código junto continuam pedindo. Testes: `apagar_liberado_vale_para_comando_simples`, `sem_supervisao_apagar_liberado_apaga_o_que_o_bot_gravou`. aceite: repetir o passo 4 do roteiro no PC.
- Não conta como apagar: trocar o conteúdo de um arquivo.
