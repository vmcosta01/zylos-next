# zylos-prs

37.1: o zylos cuida dos próprios PRs (fila de merge em lotes com divisão ao meio, conflitos simples, vigia de CI, merge só com o sim ou por regra aprovada).

## O que tem dentro

- `achados`: Achados de revisão com gravidade e evidência (F50.1), "revisão vazia ou cortada nunca é aprovação" (F58.13) e o sintetizador que junta os achados de vários revisores (F50.2).
- `arquivo`: O arquivo de configuração da fila (`<dados>/prs/config.json`) e a montagem da forja e do clone a partir dele.
- `auditavel`
- `aviso`: Aviso que a fila manda para fora (Telegram, cockpit), com ou sem pedido de sim.
- `carimbo`: Carimbo só na hora do merge (54.11).
- `ci`: Vigia de CI: separa a falha passageira (rede, fila cancelada, runner perdido), que é rodada de novo uma vez, da falha real, que vai para o investigador de CI vermelho (34.5).
- `ci_parado`: CI que fica na fila sem começar (79.2): o prazo, o cancelamento e o aviso.
- `ciclo`: Uma rodada da fila: confere o master depois dos merges anteriores, vigia o CI dos PRs, separa quem pode entrar (sim do Victor ou regra aprovada), testa em lotes, faz o merge na ordem e avisa o que ficou para trás.
- `concessao`: F46.9: permissão de publicar só em prefixos de ramo, com prazo (ideia do `publish grant` do harness do openworker, MIT).
- `conflitos`: Conflito simples é resolvido sozinho; conflito de lógica vai para revisão.
- `conformidade`: Regra escrita que ninguém confere não é seguida.
- `conversa`: O zylos comenta pouco e só fecha issue quando a correção chegou (F57.15).
- `eco`: Anti-eco nos testes que bots escrevem (F58.11).
- `estado`: Estado que a fila guarda entre uma rodada e outra (arquivo JSON na pasta de dados): os "sim" do Victor, os checks já rodados de novo, o gasto do dia e o último merge.
- `excecoes`: As listas de exceção de segurança (90.2).
- `exclusoes`: Filtro fixo de achados de revisão que quase sempre são alarme falso (F78.8).
- `fila`: Fila de merge em lotes com divisão ao meio.
- `forja`: A "forja" é o servidor dos PRs (GitHub).
- `git`: Operações de git num clone dedicado da fila: montar o candidato do lote e testar, atualizar o ramo de um PR com o master, e preparar a reversão de um merge que deixou o master vermelho.
- `instrucoes`: Instruções de revisão por pasta (48.1): o arquivo `.zylos/revisao.toml` do repositório diz o que o revisor deve olhar em cada área, e os guias `AGENTS.md`/`CLAUDE.md` das pastas dos arquivos mudados entram junto, da raiz para a pasta mais funda.
- `issues`: Cuida das issues abertas com as regras de `crate::conversa` (F57.15): aponta a repetida, marca a corrigida no ramo principal e fecha só quando a correção saiu numa versão.
- `jornada`: Jornada do PR (F48.6, ideia do CodeRabbit): o corpo do PR descreve os passos que provam que a mudança funciona; o zylos repete cada passo numa sandbox (32.5) e guarda a prova.
- `laco`: Laço de revisão com parada (F50.4).
- `lentes`: Lentes de revisão (F50.5): trechos que dizem ao revisor de código onde olhar, guardados como texto puro em `lentes/*.md`.
- `licoes`: Lições da construção do zylos levadas para a fila de PRs (F42 42.17).
- `marcador`: F56.6: marcador oculto de revisão no PR (veredito, revisores, commit, diff por assunto, arquivos ignorados com motivo) e a conferência que o check de CI faz.
- `modelo`: Tipos comuns da fila: o pull request como o zylos o enxerga.
- `olhar`: Bloco "o que o Victor precisa olhar" no topo do PR (F58.3, ideia do google/anneal).
- `pedido`: 43.3: texto citado ou encaminhado não vale como pedido; imagem só se veio na própria mensagem.
- `portao`: Portão de gravidade e saída NDJSON da revisão (48.3): decide o código de saída do comando e escreve os achados para máquinas. 0 = passou, 2 = barrado (achado no limiar, ou não revisado com limiar: não revisado nunca passa no portão, F58.13); 1 fica para erro de uso/execução.
- `prova_do_teste`: 85.7: prova de que o teste pega o defeito.
- `quem_pode`: 43.2: quem pode pedir trabalho ao zylos, por lugar (repositório do GitHub, chat do Telegram, mensagem direta), em 3 níveis: explícito (só quando chama o zylos), inferido (o zylos pode deduzir trabalho) e ignorar.
- `regras`: Regras de merge sem perguntar, aprovadas antes pelo Victor (ex.: "só documentação").
- `releitura`: Segunda olhada nos achados que travam o PR (F78.8): o revisor, que só tinha visto o diff, recebe o arquivo inteiro e diz se o achado se sustenta.
- `reproducao`: 54.16: conserto só entra com o erro reproduzido 2 vezes antes e 2 vezes depois.
- `revisao`: Revisão dupla de código antes do lote (F39.9/39.10), com achados por gravidade e evidência (F50.1/50.2), "não revisado nunca é aprovação" (F58.13) e revisão cega presa ao par base × head, em que só o revisor fecha um achado aberto (F58.9).
- `revisao_lote`: Revisão conjunta de um lote: dois PRs verdes sozinhos podem quebrar juntos, porque mexeram no mesmo arquivo.
- `revisor`: Revisor de conflito de lógica.
- `revisor_codigo`: Revisor de código real da revisão dupla (F39.9 com F58.9/58.13): dois modelos diferentes (autor e auditor) numa API compatível com OpenAI (`/chat/completions`).
- `seguranca`: Quem pode entrar na fila e como os logs saem limpos.
- `sintaxe`: Regras de sintaxe do repositório (48.4), no estilo do ast-grep mas em Rust: o arquivo `.zylos/regras-sintaxe.toml` lista chamadas de método e macros que viram achado nos `.rs` mudados do PR, fora de código de teste.
- `triagem`: Triagem dos PRs abertos (48.5): o que cada PR precisa agora, na ordem de prioridade, e um resumo curto para o aviso diário.
- `triagem_autor`: Triagem do autor sobre achados de revisao (item F50.3).
- `vazamento`

## Testar

```sh
cargo test -p zylos-prs
```

## Documentos

- [Runbook — o zylos cuidando dos próprios PRs (fila de merge)](../../runbooks/rb-zylos-prs.md)
- [Runbook: a porta do GitHub (rb-zylos-porta-github)](../../runbooks/rb-zylos-porta-github.md)
- [Runbook: mapa de código, LSP, revisão de código, modo programador, code mode (zylos)](../../runbooks/rb-zylos-mapa-codigo.md)
- [Runbook: checagens automáticas do CI pelo `cargo xtask`](../../runbooks/rb-zylos-checagens-ci.md)
