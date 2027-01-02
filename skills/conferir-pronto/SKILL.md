---
name: conferir-pronto
version: "1.0.0"
author: zylos
license: MIT
description: "Confere uma mudança com o zylos aberto antes de dizer que está pronta: usar como a pessoa usaria, tentar quebrar e contar o que foi visto. Não serve para mudança só de texto."
metadata:
  zylos:
    tags: [conferencia, aceite, pronto, teste-real]
    related_skills: [metodo-abrir-pr, mordida-protocol, isolated-audit, professional-loop]
---

# Conferir pronto

Siga antes de dizer "pronto", de tirar um PR do rascunho ou de marcar um item com ✅. É o único roteiro de conferência do repositório.

Se a mudança é só de documentação ou comentário, não ligue nada e escreva: "Só texto, não abri o zylos".

Teste automático verde não substitui este roteiro, e este roteiro não substitui os testes.

## 1. Diga o que deve mudar

Leia o diff e escreva, em até três linhas, o que a pessoa via antes e o que vai ver agora. Depois escolha por onde conferir:

| O que mudou | Onde conferir |
|---|---|
| Painel (`apps/zylos-cockpit`) ou rota que uma tela usa | Na tela, pelo navegador |
| Linha de comando (`apps/zylos-cli`) | No `zylos-cli`, digitando o comando |
| Serviço, bots ou ferramentas (`apps/zylos-gateway`, `crates`) | Numa tarefa dada a um bot e na tela onde o resultado aparece |
| Só Windows, celular, placa de vídeo ou app instalado | A nuvem não alcança: confira o que der e diga o que ficou sem conferir |

## 2. Ligue um zylos separado

Na raiz do repositório, com a mudança já no lugar:

```bash
export CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0   # sem isso o disco da nuvem enche
cargo build -p zylos-gateway -p zylos-cli -p zylos-cockpit-navegador
(cd apps/zylos-cockpit && trunk build)
./target/debug/zylos-cockpit-navegador --ligar --pasta /tmp/conferencia   # em segundo plano
```

Espere a linha `PRONTO`. A primeira compilação leva de 10 a 20 minutos. O comando sobe o gateway e o painel de verdade, com dados só dessa pasta, um bot chamado `teste` e um modelo de mentira. Ele mostra o endereço do painel e cria `/tmp/conferencia/zylos-cli`. Use esse: o `zylos-cli` chamado direto liga outro zylos e mexe nos dados de quem roda.

- **Falta pacote do sistema:** instale os do job `navegador`, em `.github/workflows/ci.yml`.
- **Falta o `trunk`:** baixe o pronto em `github.com/trunk-rs/trunk/releases`. O `wasm-opt` do Ubuntu gera painel quebrado; deixe o `trunk` baixar o dele.
- **`ld terminated with signal 7`:** o disco encheu.
- **Compilação que falhou:** o programa antigo continua na pasta e liga sem reclamar. Só ligue depois de um `Finished` e confira a linha "Gateway compilado há N min".

O modelo de mentira não pensa: ele responde o que está em `/tmp/conferencia/roteiro.json`, um passo por pedido. Mudar o arquivo recomeça do primeiro passo:

```json
[
  {"ferramenta": "arquivos.escrever", "args": {"caminho": "a.txt", "conteudo": "oi"}},
  {"texto": "Acabei.", "espera": 5},
  {"status": 400}
]
```

Antes de um trabalho, o zylos pergunta ao modelo se falta a pessoa escolher algo; o modelo de mentira diz "nenhuma". Para ver o bot perguntar e planejar, comece o roteiro com `{"escolhas": "- estilo do site\nassunto: site"}`; `{"faltas": "- as fotos"}` faz a conferência da entrega reclamar.

O que ele recebeu fica em `pedidos.jsonl`, na mesma pasta. Ele não prova a qualidade das respostas: se a mudança depende disso, escreva "falta modelo de verdade".

## 3. Use como a pessoa usaria

Ela não programa: abre o painel, escreve em português comum e clica. Faça o caminho inteiro, do começo ao resultado, sem atalho pela API. No navegador, use o Playwright com o Chromium e anote erro no console e resposta 4xx ou 5xx.

Tire a captura e **abra a imagem**. Texto achado pelo programa pode estar ilegível, cortado ou atrás de outra coisa na tela.

Em conserto de defeito, faça o mesmo caminho no master, compilado inteiro em outra cópia do repositório (`git worktree add`). O defeito tem de aparecer lá e sumir aqui; se não aparece lá, a conferência não prova o conserto.

## 4. Tente quebrar

Pelo menos três, os que mais combinam com a mudança:

- campo vazio, ou 10 mil letras com acento, aspas e emoji;
- dois cliques seguidos, ou a mesma coisa feita duas vezes;
- recarregar ou voltar no meio;
- modelo que demora (`espera`) ou devolve erro (`status`);
- desligar e ligar de novo com a mesma `--pasta`;
- recusar quando o zylos pede aprovação, ou agir fora da ordem esperada;
- tela de celular (375 px) e tema escuro.

Defeito da mudança: conserte, compile e volte ao passo 3. Defeito que já existia: não esconda, anote no relato.

## 5. Conte o que viu

Ponha este bloco na descrição do PR e resuma-o na resposta à pessoa:

```text
### Conferido com o zylos aberto
- Liguei: programa e commit
- Usei: o caminho feito
- Vi: o que apareceu, antes e depois
- Tentei quebrar: cada tentativa e o que aconteceu
- Não conferi: o que ficou de fora e por quê
```

- Só escreva que funciona o que você viu funcionar. Teste automático não entra em "Vi".
- Se não abriu, a mudança não está pronta: escreva "Não abriu", cole o erro e deixe o PR em rascunho.
- O repositório é público: a captura vai na conversa, e o relato não leva chave, dado pessoal nem caminho do computador de ninguém.

No fim, desligue só o que você ligou e apague a pasta da conferência.

## No zylos

- **Onde o resultado mora:** na descrição do PR e na resposta à pessoa.
- **Como o bot carrega:** `skills.ler conferir-pronto`. Claude Code: `/conferir-pronto`.
- **Gatilho:** a tabela do [AGENTS.md](../../AGENTS.md).

## Autoconferência

- [ ] O programa ligado tem a última mudança.
- [ ] Fiz o caminho inteiro pela tela ou pelo comando que a pessoa usa.
- [ ] Abri as capturas e olhei.
- [ ] Em conserto, vi o defeito no master.
- [ ] Tentei quebrar de três jeitos ou mais.
- [ ] O relato diz o que não conferi.
